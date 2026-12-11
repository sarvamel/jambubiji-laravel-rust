use super::prelude::*;

impl Inventory {
    pub(crate) fn expires_at(&self, ttl: Option<Span>) -> Timestamp {
        let span = ttl.unwrap_or_else(|| self.reservation_ttl_minutes.minutes());

        now().plus(span).timestamp()
    }
}
