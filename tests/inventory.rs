//! Integration tests for the inventory engine, the provider, and the commands.

mod common;

use laravel::container::{Inject, resolve};
use laravel::prelude::ToSpan;
use laravel::testing::prelude::*;

use karung_laravel::{Inventory, MovementKind, NewItem, Owner, ReservationStatus, StockError};

async fn stocked() -> Inject<Inventory> {
    let inventory = resolve::<Inventory>().await.unwrap();

    inventory
        .add_item(NewItem::new("TEA-01", "Black tea").unit("box"))
        .await
        .unwrap();

    inventory.receive("TEA-01", None, 10, Some("PO-1")).await.unwrap();

    inventory
}

#[laravel::test(app = common::create)]
async fn receiving_stock_creates_a_level_and_a_movement(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    let level = inventory.level("TEA-01", None).await?;

    assert_eq!(level.location, "main");
    assert_eq!(level.quantity, 10);
    assert_eq!(level.reserved, 0);
    assert_eq!(level.available(), 10);

    let movements = inventory.movements("TEA-01", 10).await?;

    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].kind, MovementKind::Receive);
    assert_eq!(movements[0].quantity, 10);
    assert_eq!(movements[0].reference.as_deref(), Some("PO-1"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn skus_are_upper_cased_and_unique(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    for sku in ["tea-01", " TEA-01 "] {
        let error = inventory.add_item(NewItem::new(sku, "Duplicate")).await.unwrap_err();

        assert!(matches!(error, StockError::AlreadyExists(canonical) if canonical == "TEA-01"));
    }

    let item = inventory.find_item("tea-01").await?;

    assert_eq!(item.sku, "TEA-01");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn locations_are_lower_cased(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    inventory.receive("tea-01", Some("SHOP"), 3, None).await?;

    let level = inventory.level("TEA-01", Some("Shop")).await?;

    assert_eq!(level.location, "shop");
    assert_eq!(level.quantity, 3);

    let levels = inventory.levels("tea-01").await?;

    assert_eq!(levels.len(), 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn issuing_stock_reduces_the_level(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    let level = inventory.issue("TEA-01", None, 4, None).await?;

    assert_eq!(level.quantity, 6);
    assert_eq!(inventory.available("TEA-01", None).await?, 6);

    let movements = inventory.movements("TEA-01", 10).await?;

    assert_eq!(movements[0].kind, MovementKind::Issue);
    assert_eq!(movements[0].quantity, -4);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn issuing_more_than_available_is_rejected(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    let error = inventory.issue("TEA-01", None, 11, None).await.unwrap_err();

    assert!(matches!(
        error,
        StockError::InsufficientStock(sku, location, 11, 10)
            if sku == "TEA-01" && location == "main"
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adjustments_cannot_eat_reserved_stock(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let order = Owner::new("order", 1);

    inventory.reserve("TEA-01", None, 4, &order, None).await?;

    let error = inventory.adjust("TEA-01", None, -7, Some("count")).await.unwrap_err();

    assert!(matches!(error, StockError::ReservedStock(_, _, 4)));

    let level = inventory.adjust("TEA-01", None, -6, Some("count")).await?;

    assert_eq!(level.quantity, 4);
    assert_eq!(level.reserved, 4);
    assert_eq!(level.available(), 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn transfers_move_stock_between_locations(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    inventory.receive("TEA-01", Some("shop"), 3, None).await?;

    let level = inventory.transfer("TEA-01", "main", "shop", 5, Some("TR-9")).await?;

    assert_eq!(level.location, "shop");
    assert_eq!(level.quantity, 8);
    assert_eq!(inventory.available("TEA-01", Some("main")).await?, 5);

    let kinds = inventory
        .movements("TEA-01", 10)
        .await?
        .into_iter()
        .map(|movement| movement.kind)
        .collect::<Vec<_>>();

    assert!(kinds.contains(&MovementKind::TransferOut));
    assert!(kinds.contains(&MovementKind::TransferIn));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn transfers_need_two_locations_and_enough_stock(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    let error = inventory.transfer("TEA-01", "main", "main", 1, None).await.unwrap_err();

    assert!(matches!(error, StockError::SameLocation(_)));

    let error = inventory
        .transfer("TEA-01", "main", "shop", 50, None)
        .await
        .unwrap_err();

    assert!(matches!(error, StockError::InsufficientStock(..)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_reservation_holds_stock_until_it_is_released(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let order = Owner::new(" Order ", 7);

    let hold = inventory.reserve("TEA-01", None, 4, &order, None).await?;

    assert_eq!(hold.status, ReservationStatus::Held);
    assert_eq!(hold.owner_type, "order");
    assert_eq!(hold.owner_id, 7);
    assert!(hold.expires_at.is_some());
    assert_eq!(inventory.available("TEA-01", None).await?, 6);

    let error = inventory.issue("TEA-01", None, 7, None).await.unwrap_err();

    assert!(matches!(error, StockError::InsufficientStock(..)));

    let released = inventory.release(hold.id).await?;

    assert_eq!(released.status, ReservationStatus::Released);
    assert_eq!(inventory.available("TEA-01", None).await?, 10);

    let error = inventory.release(hold.id).await.unwrap_err();

    assert!(matches!(error, StockError::ReservationClosed(_, "released")));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn two_holds_cannot_take_the_same_units(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let first = Owner::new("order", 1);
    let second = Owner::new("order", 2);

    inventory.reserve("TEA-01", None, 8, &first, None).await?;

    let error = inventory.reserve("TEA-01", None, 3, &second, None).await.unwrap_err();

    assert!(matches!(error, StockError::InsufficientStock(_, _, 3, 2)));

    inventory.reserve("TEA-01", None, 2, &second, None).await?;

    assert_eq!(inventory.available("TEA-01", None).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn committing_a_hold_takes_the_stock_out(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let order = Owner::new("order", 3);

    let hold = inventory.reserve("TEA-01", None, 4, &order, None).await?;

    let committed = inventory.commit(hold.id).await?;

    assert_eq!(committed.status, ReservationStatus::Committed);

    let level = inventory.level("TEA-01", None).await?;

    assert_eq!(level.quantity, 6);
    assert_eq!(level.reserved, 0);
    assert_eq!(level.available(), 6);

    let movements = inventory.movements("TEA-01", 10).await?;

    assert_eq!(movements[0].kind, MovementKind::Commit);
    assert_eq!(movements[0].quantity, -4);

    let error = inventory.commit(hold.id).await.unwrap_err();

    assert!(matches!(error, StockError::ReservationClosed(_, "committed")));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn expired_holds_are_freed_by_the_pruner(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let order = Owner::new("order", 4);

    let hold = inventory
        .reserve("TEA-01", None, 5, &order, Some((-1).minutes()))
        .await?;

    assert_eq!(inventory.available("TEA-01", None).await?, 5);

    let expired = inventory.expire().await?;

    assert_eq!(expired, 1);

    let level = inventory.level("TEA-01", None).await?;

    assert_eq!(level.reserved, 0);
    assert_eq!(level.available(), 10);

    let reservations = inventory.reservations(&order).await?;

    assert_eq!(reservations[0].id, hold.id);
    assert_eq!(reservations[0].status, ReservationStatus::Expired);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn committing_an_expired_hold_frees_it_and_fails(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;
    let order = Owner::new("order", 5);

    let hold = inventory
        .reserve("TEA-01", None, 5, &order, Some((-1).minutes()))
        .await?;

    let error = inventory.commit(hold.id).await.unwrap_err();

    assert!(matches!(error, StockError::ReservationExpired(id, _) if id == hold.id));
    assert_eq!(inventory.available("TEA-01", None).await?, 10);

    let level = inventory.level("TEA-01", None).await?;

    assert_eq!(level.reserved, 0);
    assert_eq!(level.quantity, 10);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn quantities_must_be_positive(_app: Application) -> laravel::Result<()> {
    let inventory = stocked().await;

    for quantity in [0, -1] {
        let error = inventory.receive("TEA-01", None, quantity, None).await.unwrap_err();

        assert!(matches!(error, StockError::InvalidQuantity(..)));
    }

    let error = inventory.adjust("TEA-01", None, 0, None).await.unwrap_err();

    assert!(matches!(error, StockError::InvalidQuantity(0)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn unknown_items_are_rejected(_app: Application) -> laravel::Result<()> {
    let inventory = resolve::<Inventory>().await?;

    let error = inventory.find_item("MISSING").await.unwrap_err();

    assert!(matches!(error, StockError::NotFound(sku) if sku == "MISSING"));

    assert_eq!(
        inventory.available("MISSING", None).await.unwrap_err().to_string(),
        "Item `MISSING` does not exist."
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_commands_manage_stock(app: Application) {
    app.command("karung:item:create TEA-01 \"Black tea\" --unit box --low-stock 5")
        .await
        .assert_successful()
        .assert_error_output_contains("Created item `TEA-01`");

    app.command("karung:receive TEA-01 4 --reference PO-1")
        .await
        .assert_successful()
        .assert_error_output_contains("Received at `main`: 4 on hand");

    app.command("karung:reserve TEA-01 1 --owner-id 9 --ttl-minutes 60")
        .await
        .assert_successful()
        .assert_error_output_contains("Held 1 unit(s) of `TEA-01`");

    app.command("karung:stock --low")
        .await
        .assert_successful()
        .assert_output_contains("TEA-01");

    app.command("karung:show TEA-01")
        .await
        .assert_successful()
        .assert_output_contains("Black tea")
        .assert_output_contains("main");
}

#[laravel::test(app = common::create)]
async fn the_expire_command_reports_its_work(app: Application) {
    app.command("karung:expire")
        .await
        .assert_successful()
        .assert_error_output_contains("Expired 0 reservation(s).");
}
