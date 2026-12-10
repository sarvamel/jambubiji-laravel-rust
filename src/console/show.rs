use laravel::console::command;

use super::prelude::*;

/// Show one item, its levels, its holds, and its latest movements.
#[command("karung:show")]
pub async fn show(
    /// The item's SKU.
    sku: String,
    inventory: Inject<Inventory>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let item = match inventory.find_item(&sku).await {
        Ok(item) => item,
        Err(error) => {
            console.error(error.to_string());

            return Ok(1);
        }
    };

    console.line(format!("SKU:      {}", item.sku));
    console.line(format!("Name:     {}", item.name));
    console.line(format!("Unit:     {}", item.unit));
    console.line(format!(
        "Low at:   {}",
        item.low_stock_threshold
            .map(|threshold| threshold.to_string())
            .unwrap_or_else(|| "off".to_owned())
    ));

    let levels = inventory.levels(&sku).await?;

    if levels.is_empty() {
        console.info("No levels yet.");
    } else {
        let rows = levels
            .into_iter()
            .map(|level| {
                let available = level.available().to_string();
                let location = level.location;

                [
                    location,
                    level.quantity.to_string(),
                    level.reserved.to_string(),
                    available,
                ]
            })
            .collect::<Vec<_>>();

        console.table(["LOCATION", "ON HAND", "RESERVED", "AVAILABLE"], rows);
    }

    let open = inventory.open_reservations(&sku).await?;

    if !open.is_empty() {
        let rows = open
            .into_iter()
            .map(|reservation| {
                [
                    reservation.id.to_string(),
                    reservation.quantity.to_string(),
                    format!("{}/{}", reservation.owner_type, reservation.owner_id),
                    reservation
                        .expires_at
                        .map(|at| at.to_string())
                        .unwrap_or_else(|| "never".to_owned()),
                ]
            })
            .collect::<Vec<_>>();

        console.table(["HOLD", "QUANTITY", "OWNER", "EXPIRES"], rows);
    }

    let movements = inventory.movements(&sku, 5).await?;

    if movements.is_empty() {
        console.info("No movements yet.");
    } else {
        let rows = movements
            .into_iter()
            .map(|movement| {
                [
                    movement.created_at.to_string(),
                    kind_label(movement.kind).to_owned(),
                    movement.location,
                    movement.quantity.to_string(),
                    movement.reason.unwrap_or_default(),
                ]
            })
            .collect::<Vec<_>>();

        console.table(["WHEN", "KIND", "LOCATION", "CHANGE", "REASON"], rows);
    }

    Ok(0)
}
