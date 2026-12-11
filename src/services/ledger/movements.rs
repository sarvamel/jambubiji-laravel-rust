use super::prelude::*;

impl Ledger {
    /// The movements that match a query, newest first.
    ///
    /// Pass `MovementQuery::before(id)` to page: the next call returns rows
    /// older than the ID the previous page ended on. The limit is clamped to
    /// 1–100.
    pub async fn movements(&self, query: MovementQuery) -> LedgerResult<Vec<Movement>> {
        let mut builder = Movement::query();

        if let Some(item) = query.item {
            builder = builder.filter(Movement::item.eq(normalize_item(&item)?));
        }

        if let Some(location) = query.location {
            builder = builder.filter(Movement::location.eq(normalize_location(&location)?));
        }

        if let Some(kind) = query.kind {
            builder = builder.filter(Movement::kind.eq(normalize_kind(&kind)?));
        }

        if let Some(before) = query.before_id {
            if before <= 0 {
                return Err(LedgerError::InvalidCursor(before));
            }

            builder = builder.filter(Movement::id.lt(before));
        }

        Ok(builder
            .order_by(Movement::id.desc())
            .limit(query.limit.clamp(1, 100))
            .get()
            .await?)
    }
}
