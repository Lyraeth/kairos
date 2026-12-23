use laravel::testing::prelude::*;

fn local_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "local"),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create()
}

#[laravel::test]
async fn the_public_page_is_offline_without_an_agent(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Presence/Show")
        .equals("presence.state", "offline")
        .missing("preview");
}

#[laravel::test(app = local_app)]
async fn previews_show_sample_activity_locally(app: Application) {
    app.get("/preview/claude")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Presence/Show")
        .equals("presence.claude.activity", "working")
        .equals("presence.claude.project", "kairos");
}

#[laravel::test]
async fn previews_are_hidden_outside_the_local_environment(app: Application) {
    app.get("/preview/claude").await.assert_not_found();
}
