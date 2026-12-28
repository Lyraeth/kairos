# Install

Kairos has two parts, and both run on your computer. The agent reads what is going on, and the server shows it on your page.

![A Kairos page with a pixel fox, showing the current project, Claude activity, music, and focused app](./screenshot.png)

## What you need

- Linux with systemd
- Rust 1.99 or newer
- Node.js 22.18+, 24.11+, or 26+
- npm 10 or newer. Ubuntu packages an older one, and `deploy/install.sh` tells you how to get a newer one.

To only join a friend's room, you need less: see [rooms](rooms.md#join-a-room). That also works on Windows.

## Set it up

**1. Get the repository**

```shell
git clone https://github.com/Lyraeth/kairos.git
```

**2. Go into its folder**

```shell
cd kairos
```

**3. Build and install the agent**

```shell
cargo install --path agent
```

**4. Choose your name and mascot**

```shell
kairos init
```

**5. Build and start the server**

```shell
deploy/install.sh
```

It asks for the page's address, and Enter keeps `http://localhost:8001`.

**6. Start the agent, now and at every login**

```shell
kairos start
```

Your page is now at <http://localhost:8001>.

## Choose what it shows

Apps and project names stay private until you allow them. Change every setting in your browser with:

```shell
kairos web
```

To see exactly what is being sent, run `kairos preview`.

These are optional, and whatever is missing just doesn't show:

| To show | Set up |
| --- | --- |
| Claude Code | `kairos claude install` ([details](integrations.md#claude-code)) |
| Codex | `kairos codex install`, then trust the hooks with `/hooks` in Codex ([details](integrations.md#codex)) |
| Music | Install `playerctl` |
| AFK when idle | Works on GNOME |
| Focused app, and the mascot in the top bar | [GNOME extension](integrations.md#gnome), for GNOME 50 |
| Project and language | [VS Code extension](integrations.md#vs-code) |

## What next

- [Put the page on the internet](server.md#put-it-on-the-internet)
- [Add it to your phone](server.md#add-it-to-a-phone), or [a badge to your GitHub README](server.md#badge)
- Get new versions with [`kairos update`](server.md#update)
