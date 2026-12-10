use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use karung_laravel::KarungServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(KarungServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
            });
        })
}

async fn home() -> &'static str {
    "karung playground"
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::testing::prelude::*;

    fn create() -> Application {
        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([
                ("DB_CONNECTION", "sqlite"),
                ("DATABASE_URL", "sqlite::memory:"),
                ("KARUNG_DEFAULT_LOCATION", "main"),
            ])
            .refresh_database()
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_home_route_responds(app: Application) {
        app.get("/").await.assert_ok().assert_see("karung playground");
    }

    #[laravel::test(app = create)]
    async fn the_package_commands_run(app: Application) {
        app.command("karung:item:create TEA-01 \"Black tea\"")
            .await
            .assert_successful()
            .assert_error_output_contains("Created item `TEA-01`");

        app.command("karung:receive TEA-01 2")
            .await
            .assert_successful()
            .assert_error_output_contains("Received at `main`: 2 on hand");

        app.command("karung:stock")
            .await
            .assert_successful()
            .assert_output_contains("TEA-01");
    }
}
