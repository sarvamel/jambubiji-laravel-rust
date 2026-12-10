use super::prelude::*;

impl Inventory {
    /// The default number of minutes a reservation is held.
    pub fn reservation_ttl_minutes(&self) -> i64 {
        self.reservation_ttl_minutes
    }
}
