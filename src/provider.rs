use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

laravel::db::migrations!(fn package_migrations = "database/migrations");

/// Registers the package's configuration, migrations, service, commands, and
/// scheduled task.
pub struct KarungServiceProvider;

impl ServiceProvider for KarungServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());

        app.schedule().command("karung:expire").every_five_minutes();

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
