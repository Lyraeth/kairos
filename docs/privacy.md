# Privacy

Your page is public, so Kairos shares little until you ask it to share more. Run `kairos preview` at any time to see exactly what is being sent, or `kairos preview --room` for what rooms get.

## Never sent

- File names, window titles, and prompts
- The names of projects and apps you haven't allowed
- How fast you are using Claude's limits, shown only in `kairos status` and `kairos dashboard`

## Hidden until you allow it

| What | Show it with |
| --- | --- |
| A project's name | `kairos project add` |
| An app's name | `kairos app add`, or `kairos app auto on` for all of them |
| Claude and Codex limits | `kairos limits on` |
| Tokens used today | `kairos tokens on` |
| Time online today | `kairos today on` |
| How many people are watching | `kairos viewers on` |
| Project names in rooms | `kairos project rooms on` |

To hide an app while the others show, use `kairos app hide`. To hide music, use `kairos music off`.

## What is kept

The server keeps only the current status, never a history, and it runs on your own computer. It saves your name and mascot, so they stay on the page while the agent is offline. A server with [rooms](rooms.md) also saves its members' names and mascots, but never what they do.

## Disappear for a while

```shell
kairos pause
```

You appear offline, in rooms too, and nothing but your name and mascot is shared until you run `kairos resume`.
