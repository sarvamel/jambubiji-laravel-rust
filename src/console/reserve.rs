use laravel::console::command;

use super::prelude::*;

/// Hold stock for an owner.
#[command("karung:reserve")]
pub async fn reserve(
    /// The item's SKU.
    sku: String,
    /// The number of units to hold.
    quantity: i64,
    /// The location to hold stock at. Defaults to the configured one.
    #[arg(long)]
    location: Option<String>,
    /// The kind of record that holds the stock, such as `order`.
    #[arg(long, default_value = "order")]
    owner_type: String,
    /// The key of the record that holds the stock.
    #[arg(long)]
    owner_id: i64,
    /// How long to hold the stock, in minutes. Defaults to the configured TTL.
    #[arg(long, value_name = "MINUTES")]
    ttl_minutes: Option<i64>,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let owner = Owner::new(owner_type, owner_id);
    let ttl = ttl_minutes.map(|minutes| minutes.minutes());

    match inventory
        .reserve(&sku, location.as_deref(), quantity, &owner, ttl)
        .await
    {
        Ok(reservation) => {
            console.success(format!(
                "Held {} unit(s) of `{}` as reservation {}.",
                reservation.quantity, sku, reservation.id
            ));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}
