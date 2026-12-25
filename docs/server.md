# Running the server

[← Back to the README](../README.md)

## Address and startup

To skip the question about the address, run `KAIROS_URL=https://status.example.com deploy/install.sh`. To change it later, edit `APP_URL` in `~/.local/share/kairos-server/.env` and run `systemctl --user restart kairos-server`.

The server starts at login. To start it at boot instead, run `loginctl enable-linger`.

## Put it on the internet

The server listens only on `127.0.0.1:8001`. A [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/) makes it public without opening a port: point your hostname, the same one as in `APP_URL`, to `http://localhost:8001`.

Any other reverse proxy works too, but it must pass on the original `Host` header (`proxy_set_header Host $host;` in nginx). The server uses it to hide the owner's part of `/api` from the internet. It must also say whether the visitor uses HTTPS (`proxy_set_header X-Forwarded-Proto $scheme;`) and send live updates right away (`proxy_buffering off;`).

## Add it to a phone

Open the page in Chrome on Android and choose **Add to Home screen** in its menu, or in Safari on an iPhone, choose **Share** and then **Add to Home Screen**. It opens like an app, with your name and mascot, and still needs the internet. Phones can keep the old icon for a while after you change the mascot.

## Update

```shell
kairos update
```

It lists what is new, asks first, then pulls, builds, and installs the server and agent, and restarts the agent if it was running. It stops without touching anything when the repository has uncommitted changes or is not on `main`. If you moved the repository, add `--folder` with its new place once.

Your settings are kept, and pages that are already open reload by themselves when the page has changed. Read the server's log with `journalctl --user -u kairos-server`.

## Badge

Show your status in a GitHub README with the badge your server draws at `/badge.svg`:

```markdown
[![What I am up to](https://status.example.com/badge.svg)](https://status.example.com)
```

It says things like "coding" or "listening to music", but never names a project, song, or app, or shows your status message, because GitHub keeps a copy of images. For the same reason it can run a few minutes behind. Add `?lang=id` for Indonesian. While your computer is off, the image can't load.
