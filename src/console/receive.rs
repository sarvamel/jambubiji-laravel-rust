use laravel::console::command;

use super::prelude::*;

/// Add stock at a location.
#[command("karung:receive")]
pub async fn receive(
    /// The item's SKU.
    sku: String,
    /// The number of units that arrived.
    quantity: i64,
    /// The location that received the stock. Defaults to the configured one.
    #[arg(long)]
    location: Option<String>,
    /// An external reference, such as an order number.
    #[arg(long)]
    reference: Option<String>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = inventory
        .receive(&sku, location.as_deref(), quantity, reference.as_deref())
        .await;

    report_level(result, "Received", console)
}
