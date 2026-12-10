use laravel::console::command;

use super::prelude::*;

/// Register an item that stock operations can use.
#[command("karung:item:create")]
pub async fn create_item(
    /// The stock keeping unit.
    sku: String,
    /// A human-readable name.
    name: String,
    /// The unit stock is counted in, such as `piece` or `box`.
    #[arg(long, default_value = "unit")]
    unit: String,
    /// Warn when a level drops to this quantity.
    #[arg(long, value_name = "QUANTITY")]
    low_stock: Option<i64>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut item = NewItem::new(sku, name).unit(unit);

    if let Some(threshold) = low_stock {
        item = item.low_stock_threshold(threshold);
    }

    match inventory.add_item(item).await {
        Ok(item) => {
            console.success(format!("Created item `{}`.", item.sku));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}
