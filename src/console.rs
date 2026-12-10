//! Console commands for items, stock operations, and reservations.

use std::collections::HashMap;

use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::prelude::ToSpan;

use crate::Inventory;
use crate::models::{MovementKind, NewItem, Owner, ReservationStatus, StockItem, StockLevel};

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

/// Free the stock of every reservation whose hold passed.
#[command("karung:expire")]
pub async fn expire(inventory: Inject<Inventory>, console: &mut Console) -> laravel::Result<()> {
    let expired = inventory.expire().await?;

    console.success(format!("Expired {expired} reservation(s)."));

    Ok(())
}

/// List stock levels.
#[command("karung:stock")]
pub async fn stock(
    /// Only show levels at or below their item's low-stock threshold.
    #[arg(long)]
    low: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let items = StockItem::query().order_by(StockItem::sku).get().await?;

    if items.is_empty() {
        console.info("No items.");

        return Ok(());
    }

    let mut items: HashMap<i64, StockItem> = items.into_iter().map(|item| (item.id, item)).collect();

    let mut levels = StockLevel::query().order_by(StockLevel::location).get().await?;

    levels.sort_by_key(|level| {
        items
            .get(&level.item_id)
            .map_or_else(String::new, |item| item.sku.clone())
    });

    let mut rows = Vec::new();

    for level in levels {
        let Some(item) = items.remove(&level.item_id) else {
            continue;
        };

        let low_stock = item
            .low_stock_threshold
            .is_some_and(|threshold| level.quantity <= threshold);

        if low && !low_stock {
            continue;
        }

        let location = level.location.clone();

        rows.push([
            item.sku,
            location,
            level.quantity.to_string(),
            level.reserved.to_string(),
            level.available().to_string(),
            if low_stock { "low" } else { "" }.to_owned(),
        ]);
    }

    if rows.is_empty() {
        console.info("No stock levels.");

        return Ok(());
    }

    console.table(["SKU", "LOCATION", "ON HAND", "RESERVED", "AVAILABLE", "FLAG"], rows);

    Ok(())
}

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

fn report_level(
    result: Result<StockLevel, crate::StockError>,
    verb: &str,
    console: &mut Console,
) -> laravel::Result<u8> {
    match result {
        Ok(level) => {
            console.success(format!(
                "{verb} at `{}`: {} on hand, {} reserved, {} available.",
                level.location,
                level.quantity,
                level.reserved,
                level.available()
            ));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}

fn kind_label(kind: MovementKind) -> &'static str {
    match kind {
        MovementKind::Receive => "receive",
        MovementKind::Issue => "issue",
        MovementKind::Adjust => "adjust",
        MovementKind::TransferIn => "transfer_in",
        MovementKind::TransferOut => "transfer_out",
        MovementKind::Commit => "commit",
    }
}

fn status_label(status: ReservationStatus) -> &'static str {
    match status {
        ReservationStatus::Held => "held",
        ReservationStatus::Committed => "committed",
        ReservationStatus::Released => "released",
        ReservationStatus::Expired => "expired",
    }
}
