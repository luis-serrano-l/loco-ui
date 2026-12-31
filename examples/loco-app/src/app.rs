use async_trait::async_trait;
use loco_rs::{
    Result,
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{BootResult, StartMode, create_app},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
    environment::Environment,
    task::Tasks,
};
use migration::Migrator;
use sea_orm::{EntityTrait, PaginatorTrait};
use std::{path::Path, time::Duration};

use crate::{
    controllers,
    models::_entities::{note_tags, notebooks, notes, tags, tasks, users},
    seed, views,
};

pub struct App;

/// Where `users.yaml` is, from the directory the app starts in (the Dockerfile copies it).
const FIXTURES: &str = "src/fixtures";

/// Every row deleted and the demo account written again, what `cargo loco db seed --reset`
/// does, for a running app. The demo account keeps its `pid`, so its sessions stay valid;
/// any other account is gone and its cookie is signed out on the next request.
pub async fn reset(ctx: &AppContext) -> Result<()> {
    App::truncate(ctx).await?;
    App::seed(ctx, Path::new(FIXTURES)).await
}

/// Loco's Tera engine over `assets/views/`, as a generated Loco app has it. Only `/about`
/// uses it: the one page kept in Tera to show components inside a Tera view.
struct TeraViews;

#[async_trait]
impl Initializer for TeraViews {
    fn name(&self) -> String {
        "view-engine".to_string()
    }

    async fn after_routes(&self, router: axum::Router, _ctx: &AppContext) -> Result<axum::Router> {
        use loco_rs::controller::views::{ViewEngine, engines::TeraView};
        Ok(router.layer(axum::Extension(ViewEngine::from(TeraView::build()?))))
    }
}

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    // The one line loco-ui needs: the enhancement script and the capability beacon; and, from
    // `cargo lui auth`, signed-out visits sent to the sign-in form.
    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![
            Box::new(loco_ui::loco::Initializer),
            Box::new(loco_ui::loco::SignIn("/signin")),
            Box::new(TeraViews),
        ])
    }

    /// Every path no route answers gets loco-ui's 404 page, in the app's look.
    async fn before_routes(_ctx: &AppContext) -> Result<axum::Router<AppContext>> {
        Ok(axum::Router::new().fallback(loco_ui::blocks::not_found))
    }

    /// Every page, the account pages and the 404 included, in the app's look.
    async fn after_routes(router: axum::Router, _ctx: &AppContext) -> Result<axum::Router> {
        Ok(router.layer(views::look::LOOK.layer()))
    }

    /// The first start in development seeds the demo account (see `seed`), so a fresh
    /// checkout opens on notes rather than an empty page. A public copy
    /// (`DEMO_RESET_MINUTES`) seeds in any environment and then puts the data back on that
    /// interval, so what one visitor wrote is gone for the next.
    async fn before_run(ctx: &AppContext) -> Result<()> {
        let every = seed::reset_minutes();
        if (ctx.environment == Environment::Development || every.is_some())
            && users::Entity::find().count(&ctx.db).await? == 0
        {
            Self::seed(ctx, Path::new(FIXTURES)).await?;
            tracing::info!(
                "seeded the demo account: {} / {}",
                seed::EMAIL,
                seed::PASSWORD
            );
        }
        if let Some(minutes) = every {
            let ctx = ctx.clone();
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_secs(minutes * 60)).await;
                    match reset(&ctx).await {
                        Ok(()) => tracing::info!("reset the demo data"),
                        Err(e) => tracing::error!("could not reset the demo data: {e}"),
                    }
                }
            });
        }
        Ok(())
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::empty()
            .add_route(controllers::notebooks::routes())
            .add_route(controllers::tasks::routes())
            .add_route(controllers::account::routes())
            .add_route(controllers::notes::routes())
            .add_route(controllers::home::routes())
            .add_route(controllers::about::routes())
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_tasks: &mut Tasks) {}

    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, note_tags::Entity).await?;
        truncate_table(&ctx.db, tags::Entity).await?;
        truncate_table(&ctx.db, notes::Entity).await?;
        truncate_table(&ctx.db, notebooks::Entity).await?;
        truncate_table(&ctx.db, tasks::Entity).await?;
        truncate_table(&ctx.db, users::Entity).await?;
        Ok(())
    }

    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        seed::demo(&ctx.db).await
    }
}
