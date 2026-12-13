use super::prelude::*;

impl Ledger {
    /// Mark every held claim that ended at or before `at` as expired.
    ///
    /// A claim stops holding capacity at `ends_at`, but nothing rewrites its
    /// status until it is consumed or released, so a finished claim keeps
    /// reading `Held`. `expire_claims(at)` closes that bookkeeping and returns
    /// how many claims it marked. It writes no movement and leaves the balance
    /// alone; availability already ignores a window that has passed.
    ///
    /// A late `consume` or `release` still works on an expired claim, so a
    /// sweep does not block a pickup that happens after the booking window.
    pub async fn expire_claims(&self, at: Timestamp) -> LedgerResult<u64> {
        let at = normalize_timestamp(at);

        let outcome = db::transaction(async |_| -> laravel::Result<u64> {
            let claims = Claim::query()
                .filter(Claim::status.eq(ClaimStatus::Held))
                .filter(Claim::ends_at.le(at))
                .lock_for_update()
                .get()
                .await?;

            let expired = claims.len() as u64;

            for mut claim in claims {
                update!(claim {
                    status: ClaimStatus::Expired
                })
                .await?;
            }

            Ok(expired)
        })
        .await;

        unpack(outcome)
    }
}
