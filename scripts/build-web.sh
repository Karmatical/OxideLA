#!/usr/bin/env bash
# Builds the browser version into target/web (DocOps docs/WEB.md) and, with --serve [port], serves it
# on http://127.0.0.1:<port>/ (8080 by default). Needs the wasm32-unknown-unknown target and
# wasm-bindgen-cli at the wasm-bindgen version in Cargo.lock. No game files are part of the build.
set -euo pipefail
project_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$project_root"
bindgen=$(tr -d '\r' < Cargo.lock | awk '/^name = "wasm-bindgen"$/ { getline; gsub(/version = |"/, ""); print; exit }')
if ! command -v wasm-bindgen > /dev/null; then
    echo "wasm-bindgen is missing. Install it with: cargo install wasm-bindgen-cli --version $bindgen --locked" >&2
    exit 1
fi
installed=$(wasm-bindgen --version | sed 's/^wasm-bindgen *//')
if [ "$installed" != "$bindgen" ]; then
    echo "wasm-bindgen $installed does not match Cargo.lock's $bindgen. Run: cargo install wasm-bindgen-cli --version $bindgen --locked" >&2
    exit 1
fi
cargo build --release --locked -p oxide-client --target wasm32-unknown-unknown
mkdir -p target/web/pkg
wasm-bindgen --target web --no-typescript --out-name oxide --out-dir target/web/pkg \
    target/wasm32-unknown-unknown/release/oxide-client.wasm
cp web/index.html target/web/index.html
echo "Built $project_root/target/web"
if [ "${1:-}" = "--serve" ]; then
    port=${2:-8080}
    echo "Serving http://127.0.0.1:$port/ (Ctrl+C stops)"
    exec python3 -m http.server "$port" --bind 127.0.0.1 --directory target/web
fi
