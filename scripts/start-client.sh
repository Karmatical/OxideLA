#!/usr/bin/env bash
# Flight uses profile permissions and in-game bindings; --fly is removed.
# Optimized Linux launch; client arguments (including --frame-log) pass through.
set -euo pipefail
project_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$project_root"
exec cargo run --release --locked -p oxide-client -- "$@"
