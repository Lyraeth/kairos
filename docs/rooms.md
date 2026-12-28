# Rooms

A room shows what several people are doing on one page, which only its members can open.

## Host a room

Any Kairos server can host rooms, next to the owner's own page. A server only for rooms needs no agent: clone the repository there and run `deploy/install.sh`, then [put it on the internet](server.md#put-it-on-the-internet) and run `loginctl enable-linger` so it keeps running after you log out.

Then create a room on the server:

**1. Go to the server's folder**

```shell
cd ~/.local/share/kairos-server
```

**2. Create the room**

```shell
./kairos-server rooms:create "Office"
```

It prints the command to share, with the invite code.

## Join a room

Everyone who wants in does this on their own computer. They need no page or server of their own, only the agent, on [Linux](#linux) or [Windows](#windows).

**1. Join with the line you were given**

```shell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
```

**2. Open the room**

```shell
kairos room open
```

The running agent starts sending within seconds of joining. The first time, `kairos join` asks for your name and mascot. The second command prints a link that signs in one browser, once, within 2 minutes. Run it again for another browser or profile.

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

**4. Join the room, with the line you were given**

```shell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
```

**5. Start the agent, now and at every login**

```shell
kairos start
```

**6. Open the room in your browser**

```shell
kairos room open
```

## Windows

The agent also runs on Windows 10 and 11, without a server. Run these in PowerShell, which needs no administrator.

**1. Install the agent**

```powershell
irm https://github.com/Lyraeth/kairos/releases/latest/download/install.ps1 | iex
```

**2. Join the room, with the line you were given**

```powershell
kairos join https://rooms.example.com office-k7f3m9q2xw4t
```

**3. Start the agent, now and at every login**

It needs a room to send to, so join one first.

```powershell
kairos start
```

**4. Open the room in your browser**

```powershell
kairos room open
```

It reads the focused app, how long you have been idle, and what plays from Windows itself, so it needs no extension. Apps stay private until you allow them, or show them all with `kairos app auto on`. `kairos start` runs it without a window, now and at every login, and `kairos stop` ends that. `kairos update` installs the newest release.

To remove it, run `kairos leave` for each room and `kairos stop`, then delete `%LOCALAPPDATA%\Programs\Kairos` and `%APPDATA%\kairos`.
