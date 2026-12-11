use super::prelude::*;

impl Ledger {
    /// Turn part of a held claim into a movement.
    ///
    /// `consume` lowers the balance and the claim's open units together, so
    /// availability does not change for other claims. A claim can be consumed
    /// in several calls until its open units reach zero. Retrying with the same
    /// idempotency key returns the claim without consuming again.
    pub async fn consume(&self, input: ConsumeClaim) -> LedgerResult<Claim> {
        let quantity = input.quantity;
        let kind = normalize_kind(&input.kind)?;
        let reference = normalize_reference(input.reference.as_deref())?;
        let key = normalize_idempotency_key(input.idempotency_key.as_deref())?;
        let claim_id = input.claim_id;

        if quantity <= 0 {
            return Err(LedgerError::InvalidQuantity(quantity));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<Claim> {
            let mut claim = locked_claim(claim_id).await?;

            if let Some(key) = key.as_deref() {
                let existing = Movement::query()
                    .filter(Movement::idempotency_key.eq(key))
                    .lock_for_update()
                    .first()
                    .await?;

                if let Some(existing) = existing {
                    if existing.claim_id != Some(claim_id)
                        || existing.quantity != -quantity
                        || existing.kind != kind
                        || existing.reference != reference
                    {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }

                    return Ok(claim);
                }
            }

            if claim.status != ClaimStatus::Held {
                return Err(LedgerError::ClaimClosed(claim_id, claim.status.as_str()).into());
            }

            let open = claim.open();

            if quantity > open {
                return Err(LedgerError::ClaimOverConsumed(claim_id, quantity, open).into());
            }

            if let Some(key) = key.as_deref() {
                let movement = Movement::first_or_create(
                    Movement::idempotency_key.eq(key),
                    create!(Movement {
                        item: claim.item.clone(),
                        location: claim.location.clone(),
                        quantity: -quantity,
                        kind: kind.clone(),
                        reference: reference.clone(),
                        claim_id: Some(claim_id),
                        ..
                    }),
                )
                .found_or_created()
                .await?;

                if let FoundOrCreated::Found(_) = movement {
                    return Err(LedgerError::KeyConflict(key.to_owned()).into());
                }
            }

            let mut balance = locked_balance(&claim.item, &claim.location).await?;

            if balance.quantity < quantity {
                return Err(LedgerError::InsufficientBalance(
                    claim.item.clone(),
                    claim.location.clone(),
                    quantity,
                    balance.quantity,
                )
                .into());
            }

            let new_balance = balance
                .quantity
                .checked_sub(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;
            let new_consumed = claim
                .consumed
                .checked_add(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;
            let status = if new_consumed == claim.quantity {
                ClaimStatus::Consumed
            } else {
                ClaimStatus::Held
            };

            update!(balance { quantity: new_balance }).await?;
            update!(claim {
                consumed: new_consumed,
                status: status
            })
            .await?;

            if key.is_none() {
                create!(Movement {
                    item: claim.item.clone(),
                    location: claim.location.clone(),
                    quantity: -quantity,
                    kind,
                    reference,
                    claim_id: Some(claim_id),
                })
                .await?;
            }

            Ok(claim)
        })
        .await;

        unpack(outcome)
    }
}
