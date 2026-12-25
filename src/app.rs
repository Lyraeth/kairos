use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::{HandleInertiaRequests, LOCAL_HOSTS, refuse_public_hosts};
use crate::presence::CurrentPresence;
use crate::rooms::RoomActivity;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|app| {
            app.singleton(async |_| Ok(CurrentPresence::restore().await));
            app.singleton(async |_| Ok(RoomActivity::default()));
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            let app_host = config
                .app
                .url
                .split_once("://")
                .and_then(|(_, address)| address.split([':', '/']).next());
            middleware.trust_hosts(LOCAL_HOSTS.into_iter().chain(app_host));
            // The tunnel or reverse proxy on this computer knows whether a visitor uses HTTPS...
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            middleware.api(|api| {
                api.prepend(refuse_public_hosts);
            });
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
