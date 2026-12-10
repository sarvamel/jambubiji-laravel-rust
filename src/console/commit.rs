use laravel::console::command;

use super::prelude::*;

/// Take a held reservation out of stock.
#[command("karung:commit")]
pub async fn commit(
    /// The reservation's ID.
    reservation_id: i64,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match inventory.commit(reservation_id).await {
        Ok(reservation) => {
            console.success(format!(
                "Committed reservation {} of {} unit(s).",
                reservation.id, reservation.quantity
            ));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}
