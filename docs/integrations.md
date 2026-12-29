# Claude Code, Codex, and extensions

Run the commands for the two extensions from the kairos repository.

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

Your page and rooms show a row for each active session, even when several use the same tool. Working sessions appear first in blue. Yellow means the tool is asking for permission. Gray means the session is idle after a response or interruption. A question in a chat response also appears as idle because kairos doesn't read the message.

Each row shows how long the session has been in that state. A session disappears when it ends or after 15 minutes without an update while working, 10 minutes otherwise.

### Codex limits

Kairos reads the latest 5-hour and weekly usage from local Codex session logs under `$CODEX_HOME/sessions` (usually `~/.codex/sessions`). Each window appears once across all sessions and disappears at reset until Codex reports again. The chart and token counts still cover Claude only.

The terminal dashboard shows available limits even when they are private. The same `kairos limits on` setting shares both tools’ percentages and reset times on your page, including if you turned it on before this update. Rooms never receive them. Bars turn yellow at 70% and red at 90%.

## GNOME

The GNOME extension tells kairos which app is focused. It also puts your mascot in the top bar: click it to see what your page shows and how many people are watching, open the page, or pause sharing.

**1. Pack the extension**

```shell
gnome-extensions pack gnome-extension --extra-source=panel.js --out-dir /tmp --force
```

**2. Install it**

```shell
gnome-extensions install --force /tmp/kairos@lyraeth.shell-extension.zip
```

**3. Log out and back in, then switch it on**

```shell
gnome-extensions enable kairos@lyraeth
```

`kairos update` leaves the extension alone, so run the first two commands again after an update that changes it.

## VS Code

To show the project and language open in VS Code, install the extension in `vscode-extension/`. It never sends file names.

**1. Pack the extension**

```shell
(cd vscode-extension && npx @vscode/vsce package --out /tmp/kairos.vsix)
```

**2. Install it**

```shell
code --install-extension /tmp/kairos.vsix
```
