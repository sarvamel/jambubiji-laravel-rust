use laravel::console::Console;

use crate::models::StockLevel;

pub(crate) fn report_level(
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
