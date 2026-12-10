use laravel::console::command;

use super::prelude::*;

/// Free the stock of every reservation whose hold passed.
#[command("karung:expire")]
pub async fn expire(inventory: Inject<Inventory>, console: &mut Console) -> laravel::Result<()> {
    let expired = inventory.expire().await?;

    console.success(format!("Expired {expired} reservation(s)."));

    Ok(())
}
