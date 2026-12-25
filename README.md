# Kairos

A small public page that shows what you are doing right now: coding, working with Claude or Codex, or listening to music. A pixel mascot keeps you company.

<p align="center"><img src="docs/screenshot.png" width="560" alt="A Kairos page with a pixel fox, showing the current project, Claude activity, music, and focused app"></p>

You host it yourself. An agent on your computer reads what is going on and sends it to your own server, and only the current status is kept, never a history.

- File names, window titles, and prompts are never sent.
- A project shows as private until you allow its name.
- Claude limits, tokens used, time online, and the viewer count are hidden until you switch them on.
- The page, the commands, and the settings page are in English and Indonesian.

## Requirements

Kairos runs on Linux with systemd, and the server and agent run on the same computer. On Windows only the agent runs, to [share with rooms](#windows). To build it you need Rust 1.99 or newer and Node.js 22.18+, 24.11+, or 26+, with npm 10 or newer. Ubuntu packages an older npm, and `deploy/install.sh` tells you how to get a newer one.

The rest is optional, and whatever is missing just doesn't show:

| For | You need |
| --- | --- |
| Music | `playerctl` |
| Away when idle | GNOME |
| Focused app, and the mascot in the top bar | GNOME 50 and the extension below |
| Project and language | VS Code and the extension below |

## Install

```shell
git clone https://github.com/Lyraeth/kairos.git
cd kairos
cargo install --path agent
kairos init         # asks for a name and mascot, and creates ~/.config/kairos/config.toml with a random token
deploy/install.sh   # asks for the page's public address, then builds and starts the server
kairos start        # runs the agent now and at every login
```

Open <http://localhost:8001> to see your page, and run `kairos preview` to see exactly what is being sent. Apps and project names stay private until you allow them with `kairos app` and `kairos project`.

To skip the question about the address, run `KAIROS_URL=https://status.example.com deploy/install.sh`. To change it later, edit `APP_URL` in `~/.local/share/kairos-server/.env` and run `systemctl --user restart kairos-server`.

The server starts at login. To start it at boot instead, run `loginctl enable-linger`.

### Put it on the internet

The server listens only on `127.0.0.1:8001`. A [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/) makes it public without opening a port: point your hostname, the same one as in `APP_URL`, to `http://localhost:8001`.

Any other reverse proxy works too, but it must pass on the original `Host` header (`proxy_set_header Host $host;` in nginx). The server uses it to hide the owner's part of `/api` from the internet. It must also say whether the visitor uses HTTPS (`proxy_set_header X-Forwarded-Proto $scheme;`) and send live updates right away (`proxy_buffering off;`).

### Add it to a phone

Open the page in Chrome on Android and choose **Add to Home screen** in its menu, or in Safari on an iPhone, choose **Share** and then **Add to Home Screen**. It opens like an app, with your name and mascot, and still needs the internet. Phones can keep the old icon for a while after you change the mascot.

### Update

```shell
kairos update
```

It lists what is new, asks first, then pulls, builds, and installs the server and agent, and restarts the agent if it was running. It stops without touching anything when the repository has uncommitted changes or is not on `main`. If you moved the repository, add `--folder` with its new place once.

Your settings are kept, and pages that are already open reload by themselves when the page has changed. Read the server's log with `journalctl --user -u kairos-server`.

## Commands

Running `kairos init` again changes only the name and mascot. The server keeps both, so they stay on the page while the agent is offline.

| Command | Does |
| --- | --- |
| `kairos start` / `kairos stop` | Run the agent in the background, or stop it and its autostart |
| `kairos run` | Run the agent in this terminal instead |
| `kairos name "budi"` | Change the name on the page |
| `kairos mascot fox` | Change the mascot: `cat`, `fox`, `duck`, `owl`, `chicken`, `cow`, `goat`, `deer`, `monkey`, or `capybara` |
| `kairos seasons off` / `kairos seasons on` | Stop or let the mascot wear a hat on 20–26 December and 31 December–2 January |
| `kairos language id` | Change the language of the commands and settings page: `en`, the default, or `id`. Visitors choose their own on the page |
| `kairos pause` / `kairos resume` | Appear offline and share nothing but the name and mascot, or start sharing again |
| `kairos music off` / `kairos music on` | Hide or show music |
| `kairos limits on` / `kairos limits off` | Show or hide Claude's 5-hour and weekly limits on the page, and how much the 5-hour one rose since your last prompt; hidden at first |
| `kairos today on` / `kairos today off` | Show or hide how long you have been online today; hidden at first, and earlier days are never kept |
| `kairos tokens on` / `kairos tokens off` | Show or hide how many tokens Claude Code used today, added up from its transcripts on this computer; hidden at first |
| `kairos viewers on` / `kairos viewers off` | Show or hide how many people are watching the page, counting every open tab; hidden at first, and `kairos status` always tells you |
| `kairos status` | Show whether the agent and server are up, and every setting. It also tells you how much Claude's 5-hour limit rose in the last hour and when it would run out at that pace, which is never sent |
| `kairos status "having coffee" --for 30m` | Set a status message; `kairos status --clear` removes it |
| `kairos project add` / `remove` / `list` | Choose which project folders may be named; every other one shows as private |
| `kairos app auto on` / `off` | Show every focused app and recognise editors, or only the allowed ones |
| `kairos app hide` / `unhide` | Never show an app, given its name |
| `kairos app add` / `remove` / `list` | Choose which apps may be shown; `--editor` also counts one as coding |
| `kairos join <server> <code>` / `kairos leave <room>` | Join a [room](#rooms) with its invite code, or leave it |
| `kairos room open` / `kairos room list` | Get a link that opens a room in your browser, or list the rooms you joined |
| `kairos claude install` / `uninstall` | Add or remove the Claude Code hooks, after showing the changes; `--yes` skips the question |
| `kairos codex install` / `uninstall` | The same for the Codex hooks |
| `kairos update` | Get the newest version, and build and install it; `--yes` skips the question |
| `kairos web` | Change every setting on a page only this computer can open, until Ctrl+C |
| `kairos dashboard` | Watch your limits, a chart of the 5-hour window, and the rest of your stats live in the terminal, with `p` to pause and `q` to quit |
| `kairos preview` | Print exactly what is being sent; `--room` prints what rooms get |

## Rooms

A room shows what several people are doing on one page, which only its members can open. Any Kairos server can host rooms, next to the owner's own page. A server only for rooms needs no agent: clone the repository there and run `deploy/install.sh`, then [put it on the internet](#put-it-on-the-internet) and run `loginctl enable-linger` so it keeps running after you log out.

Create a room on the server:

```shell
cd ~/.local/share/kairos-server
./kairos-server rooms:create "Office"
```

It prints the command to share, with the invite code. Everyone who wants in runs it on their own computer, and the running agent starts sending within seconds. They need no page or server of their own:

```shell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
kairos room open   # a link that signs your browser in
```

The browser remembers the rooms it opened and lists them at `/rooms`, which is also the front page of a server that only hosts rooms.

Members see what your page shows, except project names, Claude's limits and tokens, and your time online. `kairos preview --room` prints exactly that, `kairos pause` hides you in rooms too, and `kairos leave office` takes you out. The server saves the members' names and mascots, but never what they do.

| Command on the server | Does |
| --- | --- |
| `rooms:list` / `rooms:members office` | List the rooms, or who is in one |
| `rooms:invite office` | Replace the invite code; members stay |
| `rooms:screen office` | Make a link that shows the room on a TV or other shared screen, replacing the old one; `--off` only removes it |
| `rooms:remove office <id>` | Remove someone; replace the invite code too if they still know it |
| `rooms:delete office` | Delete the room |

### Windows

The agent also runs on Windows 10 and 11, without a server. Install it in PowerShell, which needs no administrator:

```powershell
irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex
kairos join https://rooms.example.com office-k7f3m9q2xw4t
kairos start
```

It reads the focused app, how long you have been idle, and what plays from Windows itself, so it needs no extension. Apps stay private until you allow them, or show them all with `kairos app auto on`. `kairos start` runs it without a window, now and at every login, and `kairos stop` ends that. `kairos update` installs the newest release.

To remove it, run `kairos leave` for each room and `kairos stop`, then delete `%LOCALAPPDATA%\Programs\Kairos` and `%APPDATA%\kairos`.

A release is made by pushing a tag such as `v0.2.0`. GitHub then builds the Windows agent and publishes it with the installer.

## Badge

Show your status in a GitHub README with the badge your server draws at `/badge.svg`:

```markdown
[![What I am up to](https://status.example.com/badge.svg)](https://status.example.com)
```

It says things like "coding" or "listening to music", but never names a project, song, or app, or shows your status message, because GitHub keeps a copy of images. For the same reason it can run a few minutes behind. Add `?lang=id` for Indonesian. While your computer is off, the image can't load.

## Claude Code

To show Claude Code activity, run:

```shell
kairos claude install
```

It shows what it will add to `~/.claude/settings.json`, asks first, and keeps a backup next to the file. Your other hooks and settings stay as they are, and `kairos claude uninstall` removes only what it added. The hooks keep only the session's folder, state, and times on this computer, never prompts or file names.

It also records Claude's 5-hour and weekly limits through the status line, keeping only the percentages, the reset times, and when the 5-hour one rose. Those times stay on this computer, and the next window replaces them. The rise since your last prompt covers your whole account, so other sessions and claude.ai count too. If you already have a status line, it is left alone, so add this to the start of its `command` yourself:

```shell
input=$(cat); printf '%s' "$input" | kairos limits record; # the rest of your status line
```

## Codex

To show Codex activity, run:

```shell
kairos codex install
```

It adds hooks to `~/.codex/hooks.json` with the same care, and `kairos codex uninstall` removes them. Codex skips new hooks until you trust them, so open Codex afterwards, run `/hooks`, and trust the ones from kairos. Do it again if Codex asks after they change.

The limits and tokens on the page are still only Claude's. When several sessions are active, the page shows one of them, and one that is working goes before one that waits.

## Extensions

The GNOME extension tells kairos which app is focused. It also puts your mascot in the top bar: click it to see what your page shows and how many people are watching, open the page, or pause sharing. Install it, then log out and back in:

```shell
gnome-extensions pack gnome-extension --extra-source=panel.js --out-dir /tmp --force
gnome-extensions install --force /tmp/kairos@lyraeth.shell-extension.zip
gnome-extensions enable kairos@lyraeth   # after logging back in
```

`kairos update` leaves the extension alone, so run the first two commands again after an update that changes it.

To show the project and language open in VS Code, install the extension in `vscode-extension/`. It never sends file names.

```shell
(cd vscode-extension && npx @vscode/vsce package --out /tmp/kairos.vsix)
code --install-extension /tmp/kairos.vsix
```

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

## License

Kairos is open source under the [MIT license](LICENSE.md). It is built with [Laravel for Rust](https://laravel.com/rust/docs).
