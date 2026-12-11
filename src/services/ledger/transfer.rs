use super::prelude::*;

impl Ledger {
    /// Move stock between two locations of one item.
    ///
    /// The source may not give up units that an active claim holds. The two
    /// balances are locked in key order, so opposite transfers cannot deadlock.
    /// Retrying with the same idempotency key returns the destination balance
    /// without moving stock again.
    ///
    /// The key is stored on the outgoing movement, so it identifies the source
    /// side of the move. A retry with a different destination cannot be told
    /// apart from the original; use a key that is unique per transfer.
    pub async fn transfer(&self, transfer: TransferStock) -> LedgerResult<Balance> {
        let item = normalize_item(&transfer.item)?;
        let from = normalize_location(&transfer.from)?;
        let to = normalize_location(&transfer.to)?;
        let kind = normalize_kind(&transfer.kind)?;
        let reference = normalize_reference(transfer.reference.as_deref())?;
        let key = normalize_idempotency_key(transfer.idempotency_key.as_deref())?;
        let quantity = transfer.quantity;

        if quantity <= 0 {
            return Err(LedgerError::InvalidQuantity(quantity));
        }

        if from == to {
            return Err(LedgerError::SameLocation(from));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<Balance> {
            let (mut from_balance, mut to_balance) = locked_pair(&item, &from, &to).await?;

            if let Some(key) = key.as_deref() {
                let existing = Movement::query()
                    .filter(Movement::idempotency_key.eq(key))
                    .lock_for_update()
                    .first()
                    .await?;

                if let Some(existing) = existing {
                    if existing.item != item
                        || existing.location != from
                        || existing.quantity != -quantity
                        || existing.kind != kind
                        || existing.reference != reference
                        || existing.claim_id.is_some()
                    {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }

                    return Ok(to_balance);
                }
            }

            let claims = active_claims(&item, &from, now().timestamp()).await?;
            let available = (from_balance.quantity - sum_open(&claims)).max(0);

            if available < quantity {
                return Err(LedgerError::InsufficientBalance(item.clone(), from.clone(), quantity, available).into());
            }

            let new_from = from_balance
                .quantity
                .checked_sub(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;
            let new_to = to_balance
                .quantity
                .checked_add(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;

            update!(from_balance { quantity: new_from }).await?;
            update!(to_balance { quantity: new_to }).await?;

            if let Some(key) = key.as_deref() {
                let movement = Movement::first_or_create(
                    Movement::idempotency_key.eq(key),
                    create!(Movement {
                        item: item.clone(),
                        location: from.clone(),
                        quantity: -quantity,
                        kind: kind.clone(),
                        reference: reference.clone(),
                        claim_id: None,
                        ..
                    }),
                )
                .found_or_created()
                .await?;

                if let FoundOrCreated::Found(_) = movement {
                    return Err(LedgerError::KeyConflict(key.to_owned()).into());
                }
            } else {
                create!(Movement {
                    item: item.clone(),
                    location: from,
                    quantity: -quantity,
                    kind: kind.clone(),
                    reference: reference.clone(),
                    claim_id: None,
                })
                .await?;
            }

            create!(Movement {
                item,
                location: to,
                quantity,
                kind,
                reference,
                claim_id: None,
            })
            .await?;

            Ok(to_balance)
        })
        .await;

        unpack(outcome)
    }
}
