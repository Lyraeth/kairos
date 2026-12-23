use laravel::testing::prelude::*;

fn app_with_token() -> Application {
    app::testing::configure()
        .with_env("KAIROS_TOKEN", "test-token")
        .create()
}

fn app_without_token() -> Application {
    app::testing::configure().with_env("KAIROS_TOKEN", "").create()
}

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

#[laravel::test(app = app_with_token)]
async fn an_agent_update_appears_on_the_public_page(app: Application) {
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "online", "music": { "title": "Resonance", "artist": "HOME" } }))
        .await
        .assert_no_content();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.state", "online")
        .equals("presence.music.title", "Resonance");
}

#[laravel::test(app = app_with_token)]
async fn the_page_shows_the_language_and_editor(app: Application) {
    app.put("/api/presence")
        .token("test-token")
        .json(json!({
            "state": "online",
            "coding": {
                "project": "kairos",
                "is_private": false,
                "editor": "VS Code",
                "language": "typescriptreact",
                "since": "2026-12-23T04:44:36Z",
            },
        }))
        .await
        .assert_no_content();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.coding.editor", "VS Code")
        .equals("presence.coding.language", "typescriptreact");
}

#[laravel::test(app = app_with_token)]
async fn presence_expires_ninety_seconds_after_the_last_update(app: Application) {
    app.freeze_time();
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "online", "note": "lagi ngopi" }))
        .await
        .assert_no_content();

    app.travel(89.seconds());
    app.get("/").await.assert_inertia().equals("presence.state", "online");

    app.travel(2.seconds());
    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.state", "offline")
        .equals("presence.note", json!(null));
}

#[laravel::test(app = app_with_token)]
async fn going_offline_removes_every_detail(app: Application) {
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "offline", "note": "should not be shown" }))
        .await
        .assert_no_content();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.state", "offline")
        .equals("presence.note", json!(null));
}

#[laravel::test(app = app_with_token)]
async fn updates_need_the_right_token(app: Application) {
    let update = json!({ "state": "online" });

    app.put("/api/presence")
        .json(update.clone())
        .await
        .assert_unauthorized();
    app.put("/api/presence")
        .token("wrong")
        .json(update)
        .await
        .assert_unauthorized();

    app.get("/").await.assert_inertia().equals("presence.state", "offline");
}

#[laravel::test(app = app_without_token)]
async fn updates_are_refused_until_a_token_is_configured(app: Application) {
    app.put("/api/presence")
        .token("")
        .json(json!({ "state": "online" }))
        .await
        .assert_unauthorized();
}

#[laravel::test(app = app_with_token)]
async fn invalid_updates_are_rejected(app: Application) {
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "sleeping" }))
        .await
        .assert_unprocessable();
}
