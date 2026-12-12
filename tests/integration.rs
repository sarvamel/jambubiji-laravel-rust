//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use jambubiji_laravel::{ApplyStock, HasLedgerAccount, LEDGER_ACCOUNT_TABLE, LEDGER_OWNER_COLUMN, Ledger, LedgerOwner};

struct ConsumerStockLine {
    ledger_owner: Option<String>,
}

impl HasLedgerAccount for ConsumerStockLine {
    fn ledger_owner(&self) -> Option<LedgerOwner> {
        self.ledger_owner.clone().map(LedgerOwner::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_a_ledger_account_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
    Ledger::new()
        .apply(ApplyStock::new("stock:latte", "outlet:kemang", 12, "receive"))
        .await?;

    let line = ConsumerStockLine {
        ledger_owner: Some("stock:latte".to_owned()),
    };

    let balance = Ledger::new()
        .balance_for(&line, "outlet:kemang")
        .await?
        .expect("balance for owner");

    assert_eq!(balance.item, "stock:latte");
    assert_eq!(balance.quantity, 12);

    let many = Ledger::new()
        .balances_for(&[LedgerOwner::new("stock:latte")], "outlet:kemang")
        .await?;

    assert_eq!(many.len(), 1);
    assert_eq!(LEDGER_ACCOUNT_TABLE, "jambubiji_balances");
    assert_eq!(LEDGER_OWNER_COLUMN, "ledger_owner");

    Ok(())
}
