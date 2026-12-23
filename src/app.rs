use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, LOCAL_HOSTS, example_middleware, refuse_public_hosts};
use crate::models::User;
use crate::presence::CurrentPresence;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_services(|app| {
            app.singleton(async |_| Ok(CurrentPresence::restore().await));
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let app_host = config
                .app
                .url
                .split_once("://")
                .and_then(|(_, address)| address.split([':', '/']).next());
            middleware.trust_hosts(LOCAL_HOSTS.into_iter().chain(app_host));
            middleware.api(|api| {
                api.prepend(refuse_public_hosts);
            });
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
