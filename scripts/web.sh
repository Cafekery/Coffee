#!/bin/sh
# Build the Coffee showcase with stable Rust (rustup target add wasm32-unknown-unknown).
#   scripts/web.sh build          # static site in target/web
#   scripts/web.sh serve [port]   # build, then serve locally with Python 3
set -eu

usage() {
    echo 'Usage: scripts/web.sh [build | serve [port]] (default: build, port: 8080)' >&2
    exit 2
}

action=${1-build}
case "$action" in
    build) [ "$#" -le 1 ] || usage ;;
    serve)
        [ "$#" -le 2 ] || usage
        port=${2-8080}
        case "$port" in ''|*[!0-9]*|??????*) usage ;; esac
        [ "$port" -ge 1 ] && [ "$port" -le 65535 ] || usage
        command -v python3 >/dev/null || {
            echo 'Install Python 3 to serve the showcase, or run scripts/web.sh build.' >&2
            exit 1
        }
        ;;
    *) usage ;;
esac

CDPATH= cd "$(dirname "$0")/.."
target=wasm32-unknown-unknown
build=target/coffee-web-cargo
command -v cargo >/dev/null || {
    echo "Install Rust from https://rustup.rs, then run: rustup target add $target" >&2
    exit 1
}
cargo build --release --locked -p showcase --lib --target "$target" --target-dir "$build"

stage=target/web.$$
mkdir "$stage"
trap 'rm -rf "$stage"' EXIT
trap 'exit 1' HUP INT TERM
cp "$build/$target/release/showcase.wasm" "$stage/app.wasm"
cp web/index.html web/*.js "$stage/"
rm -rf target/web
mv "$stage" target/web
echo 'Built target/web/'

if [ "$action" = serve ]; then
    echo "Serving http://127.0.0.1:$port/"
    exec python3 -m http.server "$port" --bind 127.0.0.1 --directory target/web
fi
