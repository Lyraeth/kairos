#!/usr/bin/env bash
# Builds the server and runs it as a systemd user service. Run it again to deploy a new version.
# The first run asks for the page's public address, or takes it from KAIROS_URL.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

app="$HOME/.local/share/kairos-server"
units="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
agent_config="${XDG_CONFIG_HOME:-$HOME/.config}/kairos/config.toml"

npm_version=$(npm --version)
if (( ${npm_version%%.*} < 10 )); then
    cat >&2 <<TEXT
npm $npm_version is too old to read this repository's package-lock.json. Install npm 10 for yourself, outside the repository:

    cd ~ && npm install -g --prefix ~/.local npm@10
    export PATH="\$HOME/.local/bin:\$PATH"

Add the second line to your shell's startup file too, then run this again.
TEXT
    exit 1
fi

# Ask everything before the long build.
if [[ ! -e "$app/.env" ]]; then
    token=$(sed -n 's/^token *= *"\(.*\)"$/\1/p' "$agent_config" 2>/dev/null || true)
    # Without an agent on this computer, the server can still host rooms.
    [[ -n "$token" ]] || echo "No agent is set up here, so this server only hosts rooms. For a page of your own, stop now and run \`kairos init\` first."

    url="${KAIROS_URL:-}"
    if [[ -z "$url" && -t 0 ]]; then
        read -rp "The server's public address, such as https://status.example.com [http://localhost:8001]: " url
    fi
    url="${url:-http://localhost:8001}"
    url="${url%/}"
    [[ "$url" =~ ^https?://[A-Za-z0-9.-]+(:[0-9]+)?$ ]] || {
        echo "Invalid address: $url. Write it in full with https://, without a path." >&2
        exit 1
    }
fi

[[ -d node_modules ]] || npm ci

cargo build --release --locked &
cargo_build=$!
npm run build
wait "$cargo_build"

mkdir -p "$app/public" "$app/resources" "$app/storage/app" "$app/storage/logs" "$app/storage/framework" "$units"

if [[ ! -e "$app/.env" ]]; then
    key=$(target/release/kairos key:generate --show | grep -o 'base64:[A-Za-z0-9+/=]*')

    # Sessions live in cookies, so the page doesn't need a database to start.
    (umask 077 && cat > "$app/.env.new" <<ENV
APP_NAME=Kairos
APP_ENV=production
APP_DEBUG=false
APP_KEY=$key
APP_URL=$url
SERVER_HOST=127.0.0.1
SERVER_PORT=8001
LOG_CHANNEL=stderr
LOG_LEVEL=info
SESSION_DRIVER=cookie
CACHE_STORE=memory
INERTIA_SSR=false
KAIROS_TOKEN=$token
ENV
    )
    mv "$app/.env.new" "$app/.env"

    # `kairos init` points the agent at the development server.
    if [[ -n "$token" ]]; then
        sed -i 's|^server = "http://127.0.0.1:8000"$|server = "http://127.0.0.1:8001"|' "$agent_config"
    fi
fi

# Everything in public/ except `hot`, which would point the page at the Vite dev server.
rm -rf "$app/public.new" "$app/views.new"
mkdir "$app/public.new"
cp -r public/build public/previews public/icons public/favicon.{ico,svg} public/robots.txt "$app/public.new/"
cp -r resources/views "$app/views.new"
install -m 755 target/release/kairos "$app/kairos-server.new"

rm -rf "$app/public" "$app/resources/views"
mv "$app/public.new" "$app/public"
mv "$app/views.new" "$app/resources/views"
mv "$app/kairos-server.new" "$app/kairos-server"

install -m 644 deploy/kairos-server.service "$units/kairos-server.service"
systemctl --user daemon-reload
systemctl --user enable kairos-server.service
systemctl --user restart kairos-server.service

port=$(sed -n 's/^SERVER_PORT=//p' "$app/.env")
for _ in {1..50}; do
    if curl -fsS -o /dev/null "http://127.0.0.1:$port/up" 2>/dev/null; then
        # Tells `kairos update` which version is installed.
        git rev-parse HEAD > "$app/commit" 2>/dev/null || true
        echo "The server runs at http://127.0.0.1:$port, and starts at every login."
        exit 0
    fi
    sleep 0.2
done

echo "The server did not start, check \`journalctl --user -u kairos-server\`." >&2
exit 1
