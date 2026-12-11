use super::prelude::*;

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> StockResult<T> {
    outcome.map_err(|error| match error.downcast_ref::<StockError>() {
        Some(error) => error.clone(),
        None => StockError::Database(error),
    })
}
