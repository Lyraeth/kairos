# Kairos

A small public page that shows what you are doing right now: coding, working with Claude or Codex, or listening to music. A pixel mascot keeps you company.

<p align="center"><img src="docs/screenshot.png" width="560" alt="A Kairos page with a pixel fox, showing the current project, Claude activity, music, and focused app"></p>

You host it yourself. An agent on your computer reads what is going on and sends it to your own server, and only the current status is kept, never a history. [More about privacy](https://lyraeth.github.io/kairos/privacy).

- File names, window titles, and prompts are never sent.
- A project shows as private until you allow its name.
- Claude and Codex limits, tokens used, time online, and the viewer count are hidden until you switch them on.
- The page, the commands, and the settings page are in English and Indonesian.

**[Read the documentation](https://lyraeth.github.io/kairos/)** · [Baca dalam bahasa Indonesia](https://lyraeth.github.io/kairos/id/)

## Get started

| You want to | Do this |
| --- | --- |
| Have your own page | [Install it on Linux](https://lyraeth.github.io/kairos/install) |
| Join a friend's room | [Join from Windows](https://lyraeth.github.io/kairos/rooms#windows), or [from Linux](https://lyraeth.github.io/kairos/rooms#linux) |
| Host a room for others | [Set up a room server](https://lyraeth.github.io/kairos/rooms#host-a-room) |

Your own page needs Linux with systemd, Rust, and Node.js. To join a room you need only the agent, which also runs on Windows 10 and 11.

A page can also show [Claude Code, Codex, and your editor](https://lyraeth.github.io/kairos/integrations), go [on the internet](https://lyraeth.github.io/kairos/server#put-it-on-the-internet), and give you [a badge for your GitHub README](https://lyraeth.github.io/kairos/server#badge).

## Rooms

A [room](https://lyraeth.github.io/kairos/rooms) shows what several people are doing on one page, which only its members can open.

<p align="center"><img src="docs/room.png" width="800" alt="A Kairos room with three members, showing the app, project, Claude activity, and music of each"></p>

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

[See all commands](https://lyraeth.github.io/kairos/commands).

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

The documentation is in `docs/`, and `npm ci` and `npm run dev` there show it as you write. It is published when a change reaches `main`.

Run the tests with `cargo test`, both here and in `agent/`, and `npm test` for the page.

A release is made by pushing a tag such as `v0.2.0`. GitHub then builds the Windows agent and publishes it with the installer.

## License

Kairos is open source under the [MIT license](LICENSE.md). It is built with [Laravel for Rust](https://laravel.com/rust/docs).
