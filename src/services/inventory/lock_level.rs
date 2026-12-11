use super::prelude::*;

/// Lock one level row by its key.
pub(crate) async fn lock_level(id: i64) -> laravel::Result<Option<StockLevel>> {
    StockLevel::query()
        .filter(StockLevel::id.eq(id))
        .lock_for_update()
        .first()
        .await
}
