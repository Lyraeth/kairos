# Kairos

A small public page that shows what you are doing right now: coding, working with Claude or Codex, or listening to music. A pixel mascot keeps you company.

<p align="center"><img src="docs/screenshot.png" width="560" alt="A Kairos page with a pixel fox, showing the current project, Claude activity, music, and focused app"></p>

You host it yourself. An agent on your computer reads what is going on and sends it to your own server, and only the current status is kept, never a history.

- File names, window titles, and prompts are never sent.
- A project shows as private until you allow its name.
- Claude limits, tokens used, time online, and the viewer count are hidden until you switch them on.
- The page, the commands, and the settings page are in English and Indonesian.

## Get started

| You want to | Do this |
| --- | --- |
| Have your own page | [Install it on Linux](#install) |
| Join a friend's room | [Join from Windows](#join-a-room-from-windows), or [from Linux](docs/rooms.md#linux) |
| Host a room for others | [Set up a room server](docs/rooms.md#host-a-room) |

## Install

You need Linux with systemd, Rust 1.99 or newer, and Node.js 22.18+, 24.11+, or 26+ with npm 10 or newer. Ubuntu packages an older npm, and `deploy/install.sh` tells you how to get a newer one. The server and agent run on the same computer.

```shell
git clone https://github.com/Lyraeth/kairos.git
cd kairos
cargo install --path agent
kairos init         # asks for your name and mascot
deploy/install.sh   # asks for the page's address, then builds and starts the server
kairos start        # runs the agent now and at every login
```

Your page is now at <http://localhost:8001>. Apps and project names stay private until you allow them: run `kairos web` to change every setting in your browser, and `kairos preview` to see exactly what is being sent.

Next, if you like:

- [Put it on the internet](docs/server.md#put-it-on-the-internet), then [add it to your phone](docs/server.md#add-it-to-a-phone) or [a badge to your GitHub README](docs/server.md#badge).
- Show more with the integrations below.
- Get new versions with `kairos update`.

### Show more

All of these are optional, and whatever is missing just doesn't show.

| To show | Set up |
| --- | --- |
| Claude Code | `kairos claude install` ([details](docs/integrations.md#claude-code)) |
| Codex | `kairos codex install`, then trust the hooks with `/hooks` in Codex ([details](docs/integrations.md#codex)) |
| Music | Install `playerctl` |
| AFK when idle | Works on GNOME |
| Focused app, and the mascot in the top bar | [GNOME extension](docs/integrations.md#gnome), for GNOME 50 |
| Project and language | [VS Code extension](docs/integrations.md#vs-code) |

## Join a room from Windows

A [room](docs/rooms.md) shows what several people are doing on one page, which only its members can open.

<p align="center"><img src="docs/room.png" width="800" alt="A Kairos room with three members, showing the app, project, Claude activity, and music of each"></p>

To join one you need only the agent, on Windows 10 or 11. Run these in PowerShell, in this order.

**1. Install the agent**

```powershell
irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex
```

**2. Join the room**, with the line you were given. It asks for your name and mascot the first time.

```powershell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
```

**3. Start the agent**, now and at every login. It needs a room to send to, so join one first.

```powershell
kairos start
```

**4. Open the room.** This prints a link that signs in one browser, once, within 2 minutes. Run it again for another browser or profile.

```powershell
kairos room open
```

See [more about Windows](docs/rooms.md#windows), including how to remove it.

## Commands

The ones you will use most:

| Command | Does |
| --- | --- |
| `kairos web` | Change every setting in your browser |
| `kairos status` | Show whether everything is up, and every setting |
| `kairos status "having coffee" --for 30m` | Set a status message |
| `kairos pause` / `kairos resume` | Appear offline, or start sharing again |
| `kairos dashboard` | Watch your stats live in the terminal |
| `kairos update` | Get the newest version |

[See all commands](docs/commands.md).

`kairos dashboard` shows your limits and the rest of your stats, only to you:

<p align="center"><img src="docs/dashboard.png" width="800" alt="The Kairos dashboard in a terminal, with Claude's limits, a chart of the 5-hour window, and what is going on now and today"></p>

## Development

The development server needs no database. Set `KAIROS_TOKEN` in `.env` to the token in `~/.config/kairos/config.toml`.

```shell
cp .env.example .env
npm ci
cargo run -- key:generate
npm run dev
```

It runs on port 8000, next to the installed one on 8001, and shows sample pages at `/preview/claude`. The agent sends to one server at a time: change `server` in its `config.toml`, then run `kairos stop` and `kairos start`.

Run the tests with `cargo test`, both here and in `agent/`, and `npm test` for the page.

A release is made by pushing a tag such as `v0.2.0`. GitHub then builds the Windows agent and publishes it with the installer.

## License

Kairos is open source under the [MIT license](LICENSE.md). It is built with [Laravel for Rust](https://laravel.com/rust/docs).
