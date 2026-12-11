use super::prelude::*;

impl Ledger {
    /// Drop a held claim and free the units it still holds.
    ///
    /// Release writes no movement. Releasing a claim that is already released
    /// or consumed returns it unchanged, so a retry is safe.
    pub async fn release(&self, claim_id: i64) -> LedgerResult<Claim> {
        if claim_id <= 0 {
            return Err(LedgerError::ClaimNotFound(claim_id));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<Claim> {
            let mut claim = locked_claim(claim_id).await?;

            if claim.status == ClaimStatus::Held {
                update!(claim {
                    status: ClaimStatus::Released
                })
                .await?;
            }

            Ok(claim)
        })
        .await;

        unpack(outcome)
    }
}
