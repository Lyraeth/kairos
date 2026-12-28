# Commands

[← Back to the README](../README.md)

Running `kairos init` again changes only the name and mascot. The server keeps both, so they stay on the page while the agent is offline.

## Everyday

| Command | Does |
| --- | --- |
| `kairos start` / `kairos stop` | Run the agent in the background, or stop it and its autostart |
| `kairos run` | Run the agent in this terminal instead |
| `kairos pause` / `kairos resume` | Appear offline and share nothing but the name and mascot, or start sharing again |
| `kairos status` | Show whether the agent and server are up, and every setting. It also tells you how much Claude's 5-hour limit rose in the last hour and when it would run out at that pace, which is never sent |
| `kairos status "having coffee" --for 30m` | Set a status message; `kairos status --clear` removes it |
| `kairos preview` | Print exactly what is being sent; `--room` prints what rooms get |
| `kairos web` | Change every setting on a page only this computer can open, until Ctrl+C |
| `kairos dashboard` | Watch your limits, a chart of the 5-hour window, and the rest of your stats live in the terminal, with `p` to pause and `q` to quit |
| `kairos update` | Get the newest version, and build and install it; `--yes` skips the question |

## Your page

| Command | Does |
| --- | --- |
| `kairos name "budi"` | Change the name on the page |
| `kairos mascot fox` | Change the mascot: `cat`, `fox`, `duck`, `owl`, `chicken`, `cow`, `goat`, `deer`, `monkey`, or `capybara` |
| `kairos seasons off` / `kairos seasons on` | Stop or let the mascot wear a hat on 20–26 December and 31 December–2 January |
| `kairos language id` | Change the language of the commands and settings page: `en`, the default, or `id`. Visitors choose their own on the page |
| `kairos music off` / `kairos music on` | Hide or show music |
| `kairos limits on` / `kairos limits off` | Show or hide Claude's 5-hour and weekly limits on the page, and how much the 5-hour one rose since your last prompt; hidden at first |
| `kairos today on` / `kairos today off` | Show or hide how long you have been online today; hidden at first, and earlier days are never kept |
| `kairos tokens on` / `kairos tokens off` | Show or hide how many tokens Claude Code used today, added up from its transcripts on this computer; hidden at first |
| `kairos viewers on` / `kairos viewers off` | Show or hide how many people are watching the page, counting every open tab; hidden at first, and `kairos status` always tells you |

## Projects and apps

| Command | Does |
| --- | --- |
| `kairos project add` / `remove` / `list` | Choose which project folders may be named; every other one shows as private |
| `kairos project rooms on` / `off` | Name those projects in [rooms](rooms.md) too, or only on your own page; off at first |
| `kairos app auto on` / `off` | Show every focused app and recognise editors, or only the allowed ones |
| `kairos app hide` / `unhide` | Never show an app, given its name |
| `kairos app add` / `remove` / `list` | Choose which apps may be shown; `--editor` also counts one as coding |

## Rooms

| Command | Does |
| --- | --- |
| `kairos join <server> <code>` / `kairos leave <room>` | Join a [room](rooms.md) with its invite code, or leave it |
| `kairos room open` / `kairos room list` | Get a link that opens a room in your browser, or list the rooms you joined |

## Claude Code and Codex

| Command | Does |
| --- | --- |
| `kairos claude install` / `uninstall` | Add or remove the Claude Code hooks, after showing the changes; `--yes` skips the question |
| `kairos codex install` / `uninstall` | The same for the Codex hooks |
