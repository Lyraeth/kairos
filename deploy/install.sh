#!/usr/bin/env bash
# Builds the server and runs it as a systemd user service. Run it again to deploy a new version.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

app="$HOME/.local/share/kairos-server"
units="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
agent_config="${XDG_CONFIG_HOME:-$HOME/.config}/kairos/config.toml"

cargo build --release --locked &
cargo_build=$!
npm run build
wait "$cargo_build"

mkdir -p "$app/public" "$app/resources" "$app/storage/app" "$app/storage/logs" "$app/storage/framework" "$units"

if [[ ! -e "$app/.env" ]]; then
    token=$(sed -n 's/^token *= *"\(.*\)"$/\1/p' "$agent_config")
    [[ -n "$token" ]] || { echo "Token agent tidak ditemukan, jalankan \`kairos init\` dulu." >&2; exit 1; }
    key=$(target/release/kairos key:generate --show | grep -o 'base64:[A-Za-z0-9+/=]*')

    # Sessions live in cookies, so the page doesn't need a database to start.
    (umask 077 && cat > "$app/.env.new" <<ENV
APP_NAME=Kairos
APP_ENV=production
APP_DEBUG=false
APP_KEY=$key
APP_URL=https://status.lyraeth.my.id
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
fi

# Everything in public/ except `hot`, which would point the page at the Vite dev server.
rm -rf "$app/public.new" "$app/views.new"
mkdir "$app/public.new"
cp -r public/build public/favicon.{ico,svg} public/robots.txt "$app/public.new/"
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
        echo "Server jalan di http://127.0.0.1:$port, dan otomatis jalan tiap laptop nyala."
        exit 0
    fi
    sleep 0.2
done

echo "Server tidak mau jalan, cek \`journalctl --user -u kairos-server\`." >&2
exit 1
