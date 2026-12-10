use laravel::console::command;

use super::prelude::*;

/// Remove stock that no reservation holds.
#[command("karung:issue")]
pub async fn issue(
    /// The item's SKU.
    sku: String,
    /// The number of units that left.
    quantity: i64,
    /// The location the stock left. Defaults to the configured one.
    #[arg(long)]
    location: Option<String>,
    /// An external reference, such as an order number.
    #[arg(long)]
    reference: Option<String>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = inventory
        .issue(&sku, location.as_deref(), quantity, reference.as_deref())
        .await;

    report_level(result, "Issued", console)
}
