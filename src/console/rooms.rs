use laravel::console::{Console, command};

use crate::rooms::Room;

/// Create a room and show how to join it.
#[command("rooms:create")]
pub async fn create(
    /// What the room is called.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some((room, code)) = Room::create(&name).await? else {
        console.error("There is already a room with that name.");
        return Ok(1);
    };

    console.success(format!("Room `{}` created.", room.slug));
    show_invite(&code, console);

    Ok(0)
}

/// List the rooms.
#[command("rooms:list")]
pub async fn list(console: &mut Console) -> laravel::Result<()> {
    for room in Room::all().await? {
        console.line(format!("{}  {}", room.slug, room.name));
    }

    Ok(())
}

/// Replace a room's invite code. The old one stops working, and members stay.
#[command("rooms:invite")]
pub async fn invite(room: String, console: &mut Console) -> laravel::Result<u8> {
    let Some(mut room) = find(&room, console).await? else {
        return Ok(1);
    };
    show_invite(&room.renew_invite().await?, console);

    Ok(0)
}

/// Make a link that shows the room on a shared screen, replacing the old one.
#[command("rooms:screen")]
pub async fn screen(
    room: String,
    /// Only remove the link, which also closes the screens that use it.
    #[arg(long)]
    off: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut room) = find(&room, console).await? else {
        return Ok(1);
    };

    if off {
        room.remove_screen().await?;
        console.success("The screen link no longer works.");
        return Ok(0);
    }

    let key = room.renew_screen().await?;
    console.info("Open this on the screen. Anyone with the link can see the room:");
    console.line(format!("{}/rooms/{}/enter/{key}", address(), room.slug));

    Ok(0)
}

/// List who is in a room.
#[command("rooms:members")]
pub async fn members(room: String, console: &mut Console) -> laravel::Result<u8> {
    let Some(room) = find(&room, console).await? else {
        return Ok(1);
    };
    for member in room.members().await? {
        console.line(format!("{}  {}", member.id, member.profile.name));
    }

    Ok(0)
}

/// Remove someone from a room. Replace the invite code too if they still know it.
#[command("rooms:remove")]
pub async fn remove(
    room: String,
    /// Their ID in `rooms:members`.
    member: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(room) = find(&room, console).await? else {
        return Ok(1);
    };
    if !room.has_member(&member).await? {
        console.error("Nobody in the room has that ID.");
        return Ok(1);
    }

    room.remove(&member).await?;
    console.success("Removed.");

    Ok(0)
}

/// Delete a room and everyone's access to it.
#[command("rooms:delete")]
pub async fn delete(
    room: String,
    /// Delete it without asking.
    #[arg(short, long)]
    yes: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(room) = find(&room, console).await? else {
        return Ok(1);
    };
    if !yes && !console.confirm(format!("Delete `{}`?", room.slug)).await? {
        return Ok(1);
    }

    room.delete().await?;
    console.success("Deleted.");

    Ok(0)
}

async fn find(slug: &str, console: &mut Console) -> laravel::Result<Option<Room>> {
    let room = Room::find(slug).await?;
    if room.is_none() {
        console.error("There is no such room, check `rooms:list`.");
    }

    Ok(room)
}

fn show_invite(code: &str, console: &mut Console) {
    console.info("Share this with people who may join. The code is not shown again:");
    console.line(format!("kairos join {} {code}", address()));
}

fn address() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}
