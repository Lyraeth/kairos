<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Contributing

We welcome bug reports and feature ideas as [issues](https://github.com/laravel/rust/issues). This repository doesn't accept pull requests from outside contributors. Instead, once the Laravel team approves an issue, an agent makes the change and opens the pull request. To learn what makes a good issue and what happens after you open one, check out the [contribution guide](CONTRIBUTING.md).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).

## Production server

```shell
deploy/install.sh   # run it again to deploy a new version
```

This builds the server, copies it to `~/.local/share/kairos-server`, and runs it as the `kairos-server` systemd user service on `127.0.0.1:8001`. Its settings are in the `.env` there, separate from the development `.env`. It answers on the `APP_URL` domain, `localhost`, and `127.0.0.1`, but `/api` only on the last two, so the Cloudflare Tunnel never exposes it. The page needs no database, and the development server can keep running on port 8000.

The agent sends to one server at a time: set `server` in `~/.config/kairos/config.toml`, then restart it with `kairos stop` and `kairos start`. Read the server's log with `journalctl --user -u kairos-server`. The service starts at boot only if lingering is on (`loginctl enable-linger`); otherwise it starts at login.

## Desktop agent

The agent in `agent/` reads what this computer is doing and sends it to the public page.

```shell
cargo install --path agent
kairos init     # asks for a name and mascot, and creates ~/.config/kairos/config.toml with a random token
```

Running `kairos init` again changes only the name and mascot. The server keeps both in `storage/app/private/profile.json`, so they stay on the page while the agent is offline.

Set `KAIROS_TOKEN` in the server's `.env` to the same token, then start the agent with `kairos start`. It runs in the background and starts again at every login.

| Command | Does |
| --- | --- |
| `kairos start` / `kairos stop` | Run the agent in the background, or stop it and its autostart |
| `kairos run` | Run the agent in this terminal instead |
| `kairos name "lyraeth"` | Change the name on the page |
| `kairos mascot fox` | Change the mascot: `cat`, `fox`, `duck`, `owl`, `chicken`, `cow`, `goat`, `deer`, or `monkey` |
| `kairos pause` / `kairos resume` | Appear offline and share nothing but the name and mascot, or start sharing again |
| `kairos music off` / `kairos music on` | Hide or show music |
| `kairos limits on` / `kairos limits off` | Show or hide Claude's 5-hour and weekly limits on the page; hidden at first |
| `kairos today on` / `kairos today off` | Show or hide how long you have been online today; hidden at first, and earlier days are never kept |
| `kairos tokens on` / `kairos tokens off` | Show or hide how many tokens Claude Code used today, added up from its transcripts on this computer; hidden at first |
| `kairos viewers on` / `kairos viewers off` | Show or hide how many people are watching the page, counting every open tab; hidden at first, and `kairos status` always tells you |
| `kairos status` | Show whether the agent and server are up, and every setting |
| `kairos status "lagi ngopi" --for 30m` | Set a status message; `kairos status --clear` removes it |
| `kairos project add` / `remove` / `list` | Choose which project folders may be named; every other one shows as private |
| `kairos app auto on` / `off` | Show every focused app and recognise editors, or only the allowed ones |
| `kairos app hide` / `unhide` | Never show an app, given its name |
| `kairos app add` / `remove` / `list` | Choose which apps may be shown; `--editor` also counts one as coding |
| `kairos web` | Change every setting on a page only this computer can open, until Ctrl+C |
| `kairos preview` | Print exactly what is being sent |

To show Claude Code activity, run `kairos hook` from the `UserPromptSubmit`, `PostToolUse`, `PostToolUseFailure`, `PermissionRequest`, `Stop`, `StopFailure`, `Interrupt`, and `SessionEnd` hooks in `~/.claude/settings.json`. It keeps only the session's folder, state, and times on this computer, never prompts or file names.

To record Claude's 5-hour and weekly limits, pass the status line's input to `kairos limits record` at the start of the `statusLine` command in `~/.claude/settings.json`. It prints nothing, and keeps only the percentages and reset times:

```shell
input=$(cat); printf '%s' "$input" | kairos limits record; # the rest of your status line
```

To show the focused app, install the GNOME extension, then log out and back in:

```shell
gnome-extensions pack gnome-extension --out-dir /tmp --force
gnome-extensions install --force /tmp/kairos@lyraeth.shell-extension.zip
gnome-extensions enable kairos@lyraeth   # after logging back in
```

To show the project and language open in VS Code, install the extension in `vscode-extension/`. It never sends file names.

```shell
(cd vscode-extension && npx @vscode/vsce package --out /tmp/kairos.vsix)
code --install-extension /tmp/kairos.vsix
```
