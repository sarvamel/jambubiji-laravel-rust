use laravel::console::command;

use super::prelude::*;

/// Move stock between two locations.
#[command("karung:transfer")]
pub async fn transfer(
    /// The item's SKU.
    sku: String,
    /// The number of units to move.
    quantity: i64,
    /// The location the stock leaves.
    #[arg(long)]
    from: String,
    /// The location the stock arrives at.
    #[arg(long)]
    to: String,
    /// An external reference, such as a transfer number.
    #[arg(long)]
    reference: Option<String>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = inventory
        .transfer(&sku, &from, &to, quantity, reference.as_deref())
        .await;

    report_level(result, "Transferred", console)
}
