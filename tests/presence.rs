use app::presence::{CurrentPresence, Mascot, Season, State};
use laravel::storage;
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::Value;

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

fn production_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("CACHE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
            ("APP_URL", "https://status.example.com"),
            ("KAIROS_TOKEN", "test-token"),
        ])
        .create()
}

#[laravel::test(app = production_app)]
async fn the_page_answers_on_its_domain_and_this_computer(app: Application) {
    for host in [
        "https://status.example.com",
        "http://localhost:8001",
        "http://127.0.0.1:8001",
    ] {
        app.get(format!("{host}/")).await.assert_ok();
    }

    app.get("http://other.example.com/").await.assert_bad_request();
}

#[laravel::test(app = production_app)]
async fn updates_are_only_accepted_from_this_computer(app: Application) {
    let update = json!({ "state": "online" });

    for forwarded in ["", "127.0.0.1"] {
        app.put("https://status.example.com/api/presence")
            .header("x-forwarded-host", forwarded)
            .token("test-token")
            .json(update.clone())
            .await
            .assert_not_found();
    }

    app.put("http://127.0.0.1:8001/api/presence")
        .token("test-token")
        .json(update)
        .await
        .assert_no_content();
}

#[laravel::test(app = production_app)]
async fn room_members_can_send_from_other_computers(app: Application) {
    app.put("https://status.example.com/api/rooms/kantor/presence")
        .json(json!({ "state": "online" }))
        .await
        .assert_unauthorized();
}

#[laravel::test(app = app_without_token)]
async fn a_server_without_an_agent_opens_on_its_rooms(app: Application) {
    app.get("/").await.assert_redirect_to("/rooms");
}

#[laravel::test(app = app_without_token)]
async fn redirects_stay_on_https_behind_a_proxy(app: Application) {
    app.get("http://localhost/")
        .header("x-forwarded-proto", "https")
        .await
        .assert_header("location", "https://localhost/rooms");
}

#[laravel::test(app = app_with_token)]
async fn the_public_page_is_offline_until_the_agent_sends(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Presence/Show")
        .equals("presence.state", "offline")
        .missing("preview");
}

#[laravel::test(app = app_with_token)]
async fn the_page_tracks_all_sessions_and_accepts_older_agents(app: Application) {
    let codex = json!({ "tool": "codex", "activity": "working", "project": "docs", "since": "2026-12-25T04:00:00Z" });
    let claude = json!({ "tool": "claude", "activity": "waiting", "project": null, "since": "2026-12-25T04:01:00Z" });
    let idle = json!({ "tool": "claude", "activity": "idle", "project": null, "since": "2026-12-25T04:02:00Z" });
    let sessions = json!([codex, idle, idle]);

    for (update, expected) in [
        (
            json!({ "state": "online", "assistants": sessions, "claude": codex }),
            sessions,
        ),
        (
            json!({ "state": "away", "assistants": [codex, claude] }),
            json!([codex, claude]),
        ),
        (
            json!({ "state": "online", "assistants": [idle], "claude": claude }),
            json!([idle]),
        ),
        (json!({ "state": "online", "claude": claude }), json!([claude])),
        (json!({ "state": "online" }), json!([])),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();
        app.get("/")
            .await
            .assert_inertia()
            .equals("presence.claude", expected[0].clone())
            .equals("presence.assistants", expected);
    }

    let mut invalid = claude;
    invalid["project"] = json!("x".repeat(101));
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "online", "assistants": [codex, invalid] }))
        .await
        .assert_unprocessable();
}

#[laravel::test(app = local_app)]
async fn previews_show_sample_activity_locally(app: Application) {
    app.get("/preview/claude")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Presence/Show")
        .equals("presence.claude.tool", "claude")
        .equals("presence.claude.activity", "working")
        .equals("presence.claude.project", "kairos");

    app.get("/preview/assistants")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("presence.assistants.0.tool", "claude")
        .equals("presence.assistants.1.tool", "codex")
        .equals("presence.assistants.1.activity", "permission")
        .equals("presence.assistants.2.activity", "idle");
}

#[laravel::test]
async fn previews_are_hidden_outside_the_local_environment(app: Application) {
    app.get("/preview/claude").await.assert_not_found();
}

#[laravel::test(app = app_with_token)]
async fn an_agent_update_appears_on_the_public_page(app: Application) {
    app.put("/api/presence")
        .token("test-token")
        .json(json!({
            "state": "online",
            "music": {
                "title": "Resonance",
                "artist": "HOME",
                "started_at": "2026-12-23T04:44:36Z",
                "length_seconds": 212,
            },
        }))
        .await
        .assert_no_content();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.state", "online")
        .equals("presence.music.title", "Resonance")
        .equals("presence.music.started_at", "2026-12-23T04:44:36Z")
        .equals("presence.music.length_seconds", 212);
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
async fn the_page_shows_claude_limits(app: Application) {
    let update = |used_percentage: u8| {
        json!({
            "state": "online",
            "limits": {
                "five_hour": { "used_percentage": used_percentage, "resets_at": "2026-12-23T04:44:36Z" },
                "seven_day": null,
                "gained_since_prompt": 3,
            },
        })
    };

    app.put("/api/presence")
        .token("test-token")
        .json(update(23))
        .await
        .assert_no_content();
    app.put("/api/presence")
        .token("test-token")
        .json(update(101))
        .await
        .assert_unprocessable();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.limits.five_hour.used_percentage", 23)
        .equals("presence.limits.five_hour.resets_at", "2026-12-23T04:44:36Z")
        .equals("presence.limits.seven_day", json!(null))
        .equals("presence.limits.gained_since_prompt", 3)
        .equals("presence.codex_limits", json!(null));
}

#[laravel::test(app = app_with_token)]
async fn codex_limits_are_validated_and_shared_independently_of_claude(app: Application) {
    let window = |used| json!({ "used_percentage": used, "resets_at": "2026-12-25T04:00:00Z" });
    for claude in [json!(null), json!({ "five_hour": window(18) })] {
        app.put("/api/presence")
            .token("test-token")
            .json(json!({
                "state": "online",
                "limits": claude,
                "codex_limits": { "five_hour": window(93), "seven_day": window(73) },
            }))
            .await
            .assert_no_content();
        let page = app.get("/").await;
        let inertia = page.assert_inertia();
        if claude.is_null() {
            inertia.equals("presence.limits", json!(null));
        } else {
            inertia.equals("presence.limits.five_hour", window(18));
        }
        page.assert_inertia()
            .equals("presence.codex_limits.five_hour", window(93))
            .equals("presence.codex_limits.seven_day", window(73));
    }
    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "online", "codex_limits": { "seven_day": window(101) } }))
        .await
        .assert_unprocessable();
}

#[laravel::test(app = app_with_token)]
async fn the_page_shows_time_online_only_when_it_is_sent(app: Application) {
    for (update, shown) in [
        (json!({ "state": "online" }), json!(null)),
        (json!({ "state": "online", "online_minutes_today": 320 }), json!(320)),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();

        app.get("/")
            .await
            .assert_inertia()
            .equals("presence.online_minutes_today", shown);
    }
}

#[laravel::test(app = app_with_token)]
async fn the_page_shows_claude_tokens_only_when_they_are_sent(app: Application) {
    let tokens = json!({ "written": 342_437, "processed": 37_358_223 });

    for (update, shown) in [
        (json!({ "state": "online" }), json!(null)),
        (json!({ "state": "online", "tokens_today": tokens }), tokens),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();

        app.get("/")
            .await
            .assert_inertia()
            .equals("presence.tokens_today", shown);
    }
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
async fn the_profile_stays_while_offline_and_after_a_restart(app: Application) {
    let _disk = storage::fake("local").unwrap();

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.profile", json!({ "name": "kairos", "mascot": "cat" }));

    for update in [
        json!({ "state": "online", "profile": { "name": "Budi", "mascot": "fox" } }),
        json!({ "state": "offline" }),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();
    }

    app.get("/")
        .await
        .assert_inertia()
        .equals("presence.state", "offline")
        .equals("presence.profile", json!({ "name": "Budi", "mascot": "fox" }));

    let restarted = CurrentPresence::restore().await.get().profile.unwrap();
    assert_eq!(restarted.name, "Budi");
    assert_eq!(restarted.mascot, Mascot::Fox);
}

#[laravel::test(app = app_with_token)]
async fn invalid_profiles_are_rejected(app: Application) {
    for profile in [
        json!({ "name": "", "mascot": "cat" }),
        json!({ "name": "a".repeat(31), "mascot": "cat" }),
        json!({ "name": "Budi", "mascot": "dragon" }),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(json!({ "state": "online", "profile": profile }))
            .await
            .assert_unprocessable();
    }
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

#[laravel::test(app = app_with_token)]
async fn viewers_are_told_about_an_update_right_away(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let mut viewer = current.join(None).unwrap();

    app.put("/api/presence")
        .token("test-token")
        .json(json!({ "state": "online" }))
        .await
        .assert_no_content();

    task::timeout(1.seconds(), viewer.next_change(false)).await.unwrap();
    assert!(matches!(current.get().state, State::Online));
}

#[laravel::test]
async fn the_stream_is_refused_while_every_seat_is_taken(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let mut viewers: Vec<_> = std::iter::from_fn(|| current.join(None)).collect();

    app.get("/presence/stream").await.assert_status(503);

    viewers.pop();
    assert!(current.join(None).is_some());
}

#[laravel::test(app = app_with_token)]
async fn the_owner_can_always_count_viewers(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let mut viewers = vec![current.join(Some(1)).unwrap(), current.join(Some(2)).unwrap()];

    for count in [2, 1] {
        app.get("/api/viewers")
            .token("test-token")
            .await
            .assert_ok()
            .assert_json(json!({ "viewers": count }));
        viewers.pop();
    }

    app.get("/api/viewers").await.assert_unauthorized();
}

#[laravel::test]
async fn a_refreshed_tab_counts_once(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let before_refresh = current.join(Some(1)).unwrap();
    let after_refresh = current.join(Some(1)).unwrap();
    let _other_tab = current.join(Some(2)).unwrap();
    assert_eq!(current.viewers(), 2);

    drop(before_refresh);
    assert_eq!(current.viewers(), 2);

    drop(after_refresh);
    assert_eq!(current.viewers(), 1);
}

#[laravel::test]
async fn joining_and_leaving_is_announced_only_while_viewers_are_shared(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let mut viewer = current.join(Some(1)).unwrap();

    let other = current.join(Some(2)).unwrap();
    assert!(
        task::timeout(50.milliseconds(), viewer.next_change(false))
            .await
            .is_err()
    );
    task::timeout(1.seconds(), viewer.next_change(true)).await.unwrap();

    drop(other);
    task::timeout(1.seconds(), viewer.next_change(true)).await.unwrap();
}

#[laravel::test(app = app_with_token)]
async fn viewers_are_public_only_while_the_owner_shares_them(app: Application) {
    let current = app.resolve::<CurrentPresence>().await;
    let _viewer = current.join(None).unwrap();

    for (update, shown) in [
        (json!({ "state": "online" }), None),
        (json!({ "state": "online", "shows_viewers": true }), Some(1)),
        (json!({ "state": "offline", "shows_viewers": true }), None),
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();

        assert_eq!(current.public_viewers(), shown);
        app.get("/").await.assert_inertia().missing("presence.shows_viewers");
    }
}

#[laravel::test(app = app_with_token)]
async fn every_mascot_can_be_chosen(app: Application) {
    let _disk = storage::fake("local").unwrap();

    for mascot in [
        "cat", "fox", "duck", "owl", "chicken", "cow", "goat", "deer", "monkey", "capybara",
    ] {
        app.put("/api/presence")
            .token("test-token")
            .json(json!({ "state": "online", "profile": { "name": "Budi", "mascot": mascot } }))
            .await
            .assert_no_content();

        app.get("/")
            .await
            .assert_inertia()
            .equals("presence.profile.mascot", mascot);

        for image in [
            format!("previews/{mascot}.png"),
            format!("icons/{mascot}-192.png"),
            format!("icons/{mascot}-512.png"),
        ] {
            let path = format!("{}/public/{image}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&path).exists(), "{image} is missing");
        }
        app.get("/badge.svg").await.assert_ok().assert_see_html("<rect x=\"");
    }
}

#[laravel::test(app = production_app)]
async fn shared_links_show_the_profile_but_not_the_activity(app: Application) {
    let _disk = storage::fake("local").unwrap();

    app.put("http://127.0.0.1:8001/api/presence")
        .token("test-token")
        .json(json!({
            "state": "online",
            "note": "lagi ngopi",
            "profile": { "name": "Budi", "mascot": "fox" },
        }))
        .await
        .assert_no_content();

    app.get("http://status.example.com/")
        .await
        .assert_head()
        .title("Budi")
        .link("canonical", "https://status.example.com/")
        .meta("og:title", "Budi")
        .meta("og:description", "Lagi ngapain sekarang? · What am I up to right now?")
        .meta("og:image", "https://status.example.com/previews/fox.png")
        .meta("twitter:card", "summary_large_image");
}

#[laravel::test(app = app_with_token)]
async fn the_installed_app_has_the_name_and_mascot_of_the_owner(app: Application) {
    let _disk = storage::fake("local").unwrap();

    app.put("/api/presence")
        .token("test-token")
        .json(json!({
            "state": "online",
            "note": "secret-note",
            "profile": { "name": "Budi", "mascot": "fox" },
        }))
        .await
        .assert_no_content();

    app.get("/")
        .await
        .assert_head()
        .link("manifest", "/site.webmanifest")
        .link("apple-touch-icon", "/icons/fox-192.png");
    app.get("/site.webmanifest")
        .await
        .assert_ok()
        .assert_header("content-type", "application/manifest+json")
        .assert_header_missing("set-cookie")
        .assert_see("Budi")
        .assert_see("/icons/fox-512.png")
        .assert_dont_see("secret-note");
}

#[laravel::test(app = app_with_token)]
async fn only_the_owner_can_ask_for_the_panel(app: Application) {
    let _disk = storage::fake("local").unwrap();
    let current = app.resolve::<CurrentPresence>().await;
    let _viewer = current.join(Some(1)).unwrap();

    app.put("/api/presence")
        .token("test-token")
        .json(json!({
            "state": "online",
            "music": { "title": "Resonance" },
            "profile": { "name": "Budi", "mascot": "fox" },
        }))
        .await
        .assert_no_content();

    app.get("/api/panel?lang=id")
        .token("test-token")
        .await
        .assert_ok()
        .assert_see("lagi dengerin musik")
        .assert_see("Budi")
        .assert_see("<rect x=")
        .assert_see("\"viewers\":1");
    app.get("/api/panel").await.assert_unauthorized();
}

#[laravel::test(app = app_with_token)]
async fn the_badge_follows_the_status_without_details(app: Application) {
    let _disk = storage::fake("local").unwrap();
    let since = "2026-12-23T10:00:00Z";
    let claude = json!({ "activity": "working", "project": "secret-project", "since": since });
    let codex = json!({ "tool": "codex", "activity": "working", "project": "secret-project", "since": since });
    let coding = json!({ "project": "secret-project", "is_private": false, "since": since });
    let music = json!({ "title": "secret-song" });

    app.get("/badge.svg")
        .await
        .assert_ok()
        .assert_header("content-type", "image/svg+xml")
        .assert_header("cache-control", "no-store")
        .assert_header_missing("set-cookie")
        .assert_see("offline");

    for (details, english, indonesian) in [
        (
            json!({ "claude": claude, "coding": coding }),
            "working with Claude",
            "kerja bareng Claude",
        ),
        (json!({ "claude": codex }), "working with Codex", "kerja bareng Codex"),
        (
            json!({ "coding": coding, "note": "secret-note" }),
            "coding",
            "lagi ngoding",
        ),
        (json!({ "music": music }), "listening to music", "lagi dengerin musik"),
        (
            json!({ "app": { "name": "secret-app", "since": since } }),
            "online",
            "online",
        ),
        (
            json!({ "state": "away", "claude": claude }),
            "away for a bit",
            "pergi sebentar",
        ),
    ] {
        let mut update = json!({ "state": "online", "profile": { "name": "<Budi>", "mascot": "fox" } });
        for (key, value) in details.as_object().unwrap() {
            update[key] = value.clone();
        }
        app.put("/api/presence")
            .token("test-token")
            .json(update)
            .await
            .assert_no_content();

        app.get("/badge.svg")
            .await
            .assert_see(english)
            .assert_see("<Budi>")
            .assert_dont_see("secret");
        app.get("/badge.svg?lang=id").await.assert_see(indonesian);
    }
}

#[test]
fn seasons_last_a_few_days() {
    for (year, month, day, season) in [
        (2026, 12, 19, None),
        (2026, 12, 20, Some(Season::Christmas)),
        (2026, 12, 26, Some(Season::Christmas)),
        (2026, 12, 27, None),
        (2026, 12, 31, Some(Season::NewYear)),
        (2027, 1, 2, Some(Season::NewYear)),
        (2027, 1, 3, None),
    ] {
        assert_eq!(Season::on(date(year, month, day)), season, "{year}-{month}-{day}");
    }
}

#[laravel::test(app = app_with_token)]
async fn the_mascot_dresses_up_unless_the_owner_turned_it_off(app: Application) {
    let _disk = storage::fake("local").unwrap();
    let hat = "class=\"festive\"";
    let choose = async |hats: Value| {
        app.put("/api/presence")
            .token("test-token")
            .json(json!({ "state": "offline", "profile": { "name": "Budi", "mascot": "fox", "hats": hats } }))
            .await
            .assert_no_content();
    };

    app.travel_to(date(2026, 6, 15).at(12, 0, 0, 0).in_tz("UTC").unwrap());
    app.get("/").await.assert_inertia().equals("season", Value::Null);
    app.get("/badge.svg").await.assert_dont_see_html(hat);

    app.travel_to(date(2026, 12, 23).at(12, 0, 0, 0).in_tz("UTC").unwrap());
    app.get("/").await.assert_inertia().equals("season", "christmas");
    app.get("/badge.svg").await.assert_see_html(hat);

    choose(json!(false)).await;
    app.get("/").await.assert_inertia().equals("season", Value::Null);
    app.get("/badge.svg").await.assert_dont_see_html(hat);

    choose(Value::Null).await;
    app.get("/").await.assert_inertia().equals("season", "christmas");
}
