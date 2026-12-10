use laravel::console::command;

use super::prelude::*;

/// Drop a held reservation and free its stock.
#[command("karung:release")]
pub async fn release(
    /// The reservation's ID.
    reservation_id: i64,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match inventory.release(reservation_id).await {
        Ok(reservation) => {
            console.success(format!(
                "Reservation {} is {}.",
                reservation.id,
                status_label(reservation.status)
            ));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}
