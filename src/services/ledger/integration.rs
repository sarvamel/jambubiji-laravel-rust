use crate::integration::{HasLedgerAccount, LedgerOwner};
use crate::models::Balance;
use crate::support::normalize_location;

use super::prelude::*;

impl Ledger {
    /// The account a consumer model owns at one location.
    pub async fn balance_for(&self, owner: &impl HasLedgerAccount, location: &str) -> LedgerResult<Option<Balance>> {
        match owner.ledger_owner() {
            Some(owner) => self.balance(owner.as_str(), location).await,
            None => Ok(None),
        }
    }

    /// Loads several accounts at one location in one query.
    pub async fn balances_for(&self, owners: &[LedgerOwner], location: &str) -> LedgerResult<Vec<Balance>> {
        if owners.is_empty() {
            return Ok(Vec::new());
        }

        let location = normalize_location(location)?;
        let items: Vec<String> = owners.iter().map(|owner| owner.as_str().to_owned()).collect();

        Ok(Balance::query()
            .filter(Balance::item.is_in(items))
            .filter(Balance::location.eq(location.as_str()))
            .order_by(Balance::id)
            .get()
            .await?)
    }
}
