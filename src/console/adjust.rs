use laravel::console::command;

use super::prelude::*;

/// Correct a level by a positive or negative delta.
#[command("karung:adjust")]
pub async fn adjust(
    /// The item's SKU.
    sku: String,
    /// The signed change, such as `-3` or `12`.
    delta: i64,
    /// The location to adjust. Defaults to the configured one.
    #[arg(long)]
    location: Option<String>,
    /// Why the correction was made.
    #[arg(long)]
    reason: Option<String>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = inventory
        .adjust(&sku, location.as_deref(), delta, reason.as_deref())
        .await;

    report_level(result, "Adjusted", console)
}
