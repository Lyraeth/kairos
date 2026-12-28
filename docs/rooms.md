# Rooms

[← Back to the README](../README.md)

A room shows what several people are doing on one page, which only its members can open.

## Host a room

Any Kairos server can host rooms, next to the owner's own page. A server only for rooms needs no agent: clone the repository there and run `deploy/install.sh`, then [put it on the internet](server.md#put-it-on-the-internet) and run `loginctl enable-linger` so it keeps running after you log out.

Create a room on the server:

```shell
cd ~/.local/share/kairos-server
./kairos-server rooms:create "Office"
```

It prints the command to share, with the invite code.

## Join a room

Everyone who wants in runs it on their own computer, and the running agent starts sending within seconds. They need no page or server of their own:

```shell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
kairos room open   # a link that signs your browser in
```

The browser remembers the rooms it opened and lists them at `/rooms`, which is also the front page of a server that only hosts rooms.

Members see what your page shows, except Claude's limits and tokens, and your time online. Project names stay private too, until you run `kairos project rooms on` to show the ones you allowed. `kairos preview --room` prints exactly that, `kairos pause` hides you in rooms too, and `kairos leave office` takes you out. The server saves the members' names and mascots, but never what they do.

## Manage rooms

Run these on the server, in the same folder, such as `./kairos-server rooms:list`.

| Command | Does |
| --- | --- |
| `rooms:list` / `rooms:members office` | List the rooms, or who is in one |
| `rooms:invite office` | Replace the invite code; members stay |
| `rooms:screen office` | Make a link that shows the room on a TV or other shared screen, replacing the old one; `--off` only removes it |
| `rooms:remove office <id>` | Remove someone; replace the invite code too if they still know it |
| `rooms:delete office` | Delete the room |

## Linux

Without a page of your own, you need only the agent, and Rust 1.99 or newer to build it:

```shell
git clone https://github.com/Lyraeth/kairos.git
cd kairos
cargo install --path agent
kairos join https://rooms.example.com office-k7f3m9q2xw4t
kairos start
```

## Windows

The agent also runs on Windows 10 and 11, without a server. Install it in PowerShell, which needs no administrator:

```powershell
irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex
kairos join https://rooms.example.com office-k7f3m9q2xw4t
kairos start
```

It reads the focused app, how long you have been idle, and what plays from Windows itself, so it needs no extension. Apps stay private until you allow them, or show them all with `kairos app auto on`. `kairos start` runs it without a window, now and at every login, and `kairos stop` ends that. `kairos update` installs the newest release.

To remove it, run `kairos leave` for each room and `kairos stop`, then delete `%LOCALAPPDATA%\Programs\Kairos` and `%APPDATA%\kairos`.
