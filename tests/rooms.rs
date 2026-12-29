use app::rooms::Room;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn public_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://rooms.example.com")
        .create()
}

async fn join(app: &Application, code: &str, name: &str) -> String {
    let response = app
        .post("/api/rooms/members")
        .json(json!({ "code": code, "profile": { "name": name, "mascot": "fox" } }))
        .await;
    response.assert_ok();

    response.json()["token"].as_str().unwrap().to_owned()
}

/// Opens the link a member's agent gets, and returns the response that lets the browser in.
async fn enter(app: &Application, token: &str) -> TestResponse {
    let link = app.post("/api/rooms/kantor/entries").token(token).await;
    let path = link.json()["path"].as_str().unwrap().to_owned();
    let entered = app.get(&path).await;
    entered.assert_redirect_to("/rooms/kantor");

    app.get(&path).await.assert_forbidden();

    entered
}

#[laravel::test]
async fn members_see_each_other_but_not_private_details(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (_, code) = Room::create("Kantor").await?.unwrap();
    let budi = join(&app, &code, "Budi").await;
    join(&app, &code.to_uppercase(), "Sari").await;

    app.put("/api/rooms/kantor/presence")
        .token(&budi)
        .json(json!({
            "state": "online",
            "note": "lagi ngopi",
            "online_minutes_today": 320,
            "tokens_today": { "written": 1, "processed": 2 },
            "codex_limits": { "five_hour": { "used_percentage": 78, "resets_at": "2026-12-25T04:00:00Z" } },
            "limits": { "five_hour": null, "seven_day": null, "gained_since_prompt": 3 },
            "coding": {
                "project": "kairos",
                "is_private": false,
                "editor": "VS Code",
                "language": "rust",
                "since": "2026-12-25T04:00:00Z",
            },
            "assistants": [
                { "activity": "working", "project": "kairos", "since": "2026-12-25T04:00:00Z" },
                { "tool": "codex", "activity": "permission", "project": null, "since": "2026-12-25T04:01:00Z" },
            ],
        }))
        .await
        .assert_no_content();

    let page = app
        .get("/rooms/kantor")
        .with_cookies_from(&enter(&app, &budi).await)
        .await;
    page.assert_ok();
    let inertia = page.assert_inertia();
    let members = inertia
        .component("Rooms/Show")
        .prop("members")
        .unwrap()
        .as_array()
        .unwrap();
    let named = |name: &str| {
        let member = members
            .iter()
            .find(|member| member["presence"]["profile"]["name"] == name);
        member.unwrap()["presence"].clone()
    };

    assert_eq!(members.len(), 2);
    assert_eq!(named("Sari")["state"], "offline");
    let budi = named("Budi");
    assert_eq!(budi["note"], "lagi ngopi");
    assert_eq!(budi["coding"]["project"], "kairos");
    assert_eq!(budi["claude"]["project"], "kairos");
    assert_eq!(budi["assistants"][0], budi["claude"]);
    assert_eq!(budi["assistants"][1]["tool"], "codex");
    assert!(budi["assistants"][1]["project"].is_null());
    for private in ["online_minutes_today", "tokens_today", "limits", "codex_limits"] {
        assert_eq!(budi[private], json!(null), "{private} should stay private");
    }

    Ok(())
}

#[laravel::test]
async fn only_members_can_look_or_send(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (_, code) = Room::create("Kantor").await?.unwrap();
    let (_, other_code) = Room::create("Kelas").await?.unwrap();
    let outsider = join(&app, &other_code, "Budi").await;
    join(&app, &code, "Sari").await;

    for path in [
        "/rooms/kantor",
        "/rooms/kantor/stream",
        "/rooms/missing",
        "/rooms/kantor/enter/x",
    ] {
        app.get(path).await.assert_forbidden();
    }
    for token in ["", "x", "x.y", "../room.x", &outsider] {
        app.put("/api/rooms/kantor/presence")
            .token(token)
            .json(json!({ "state": "online" }))
            .await
            .assert_unauthorized();
        app.post("/api/rooms/kantor/entries")
            .token(token)
            .await
            .assert_unauthorized();
    }

    Ok(())
}

#[laravel::test]
async fn invalid_invite_codes_are_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (mut room, old_code) = Room::create("Kantor").await?.unwrap();
    let code = room.renew_invite().await?;

    for code in ["kantor", "kantor-", "missing-abc", "../kantor-abc", &old_code] {
        app.post("/api/rooms/members")
            .json(json!({ "code": code, "profile": { "name": "Budi", "mascot": "cat" } }))
            .await
            .assert_not_found();
    }
    join(&app, &code, "Budi").await;

    Ok(())
}

#[laravel::test]
async fn leaving_and_being_removed_take_away_all_access(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (room, code) = Room::create("Kantor").await?.unwrap();

    for is_removed in [false, true] {
        let token = join(&app, &code, "Budi").await;
        let browser = enter(&app, &token).await;

        if is_removed {
            let id = room.members().await?.remove(0).id;
            app.command(&format!("rooms:remove kantor {id}"))
                .await
                .assert_successful();
        } else {
            app.delete("/api/rooms/kantor/member")
                .token(&token)
                .await
                .assert_no_content();
        }

        assert!(room.members().await?.is_empty());
        app.get("/rooms/kantor")
            .with_cookies_from(&browser)
            .await
            .assert_forbidden();
        app.put("/api/rooms/kantor/presence")
            .token(&token)
            .json(json!({ "state": "online", "profile": { "name": "Budi", "mascot": "cat" } }))
            .await
            .assert_unauthorized();
        assert!(room.members().await?.is_empty());
    }

    Ok(())
}

#[laravel::test]
async fn an_entry_link_expires(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (_, code) = Room::create("Kantor").await?.unwrap();
    let token = join(&app, &code, "Budi").await;
    let link = app.post("/api/rooms/kantor/entries").token(&token).await;
    let path = link.json()["path"].as_str().unwrap().to_owned();

    app.travel(3.minutes());
    app.get(&path).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_screen_shows_the_room_until_its_link_is_replaced(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (mut room, _) = Room::create("Kantor").await?.unwrap();
    let key = room.renew_screen().await?;

    let screen = app.get(format!("/rooms/kantor/enter/{key}")).await;
    app.get("/rooms/kantor").with_cookies_from(&screen).await.assert_ok();

    room.renew_screen().await?;
    app.get("/rooms/kantor")
        .with_cookies_from(&screen)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn someone_who_stops_sending_shows_as_offline(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (_, code) = Room::create("Kantor").await?.unwrap();
    let token = join(&app, &code, "Budi").await;
    let browser = enter(&app, &token).await;
    app.freeze_time();
    app.put("/api/rooms/kantor/presence")
        .token(&token)
        .json(json!({ "state": "online" }))
        .await
        .assert_no_content();

    for (seconds, state) in [(89, "online"), (2, "offline")] {
        app.travel(seconds.seconds());
        app.get("/rooms/kantor")
            .with_cookies_from(&browser)
            .await
            .assert_inertia()
            .equals("members.0.presence.state", state);
    }

    Ok(())
}

#[laravel::test(app = public_app)]
async fn rooms_are_managed_from_the_console(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    app.command("rooms:create 'Kantor Pusat'")
        .await
        .assert_successful()
        .assert_output_contains("kairos join https://rooms.example.com kantor-pusat-");
    app.command("rooms:create 'kantor pusat'").await.assert_failed();
    app.command("rooms:list")
        .await
        .assert_output_contains("kantor-pusat  Kantor Pusat");
    app.command("rooms:screen kantor-pusat")
        .await
        .assert_output_contains("https://rooms.example.com/rooms/kantor-pusat/enter/");

    app.command("rooms:delete kantor-pusat --yes").await.assert_successful();
    assert!(Room::find("kantor-pusat").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_list_names_only_rooms_the_browser_may_open(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (_, code) = Room::create("Kantor").await?.unwrap();
    Room::create("Rahasia").await?.unwrap();
    let token = join(&app, &code, "Budi").await;
    let browser = enter(&app, &token).await;
    app.put("/api/rooms/kantor/presence")
        .token(&token)
        .json(json!({ "state": "online" }))
        .await
        .assert_no_content();

    app.get("/rooms")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Rooms/Index")
        .equals("rooms", json!([]));
    let listed = json!([{ "slug": "kantor", "name": "Kantor", "online": 1, "total": 1 }]);
    app.get("/rooms")
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("rooms", listed);

    app.delete("/api/rooms/kantor/member")
        .token(&token)
        .await
        .assert_no_content();
    app.get("/rooms")
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("rooms", json!([]));

    Ok(())
}
