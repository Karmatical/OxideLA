#!/usr/bin/env bash
set -euo pipefail
if [[ $# -ne 1 ]]; then
  echo 'Usage: scripts/start-test-server.sh /absolute/path/to/beta-1.7.3-server.jar' >&2
  exit 2
fi
server_jar=$(realpath -- "$1")
project_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
server_dir="$project_root/.local/vanilla-test"
mkdir -p -- "$server_dir"
if [[ ! -f "$server_dir/server.properties" ]]; then
  cat > "$server_dir/server.properties" <<'CONFIG'
server-ip=127.0.0.1
server-port=25566
online-mode=false
level-name=world
level-seed=173
allow-flight=true
view-distance=3
spawn-monsters=false
spawn-animals=false
CONFIG
  printf 'oxide_parity\n' > "$server_dir/ops.txt"
fi
cd -- "$server_dir"
exec java -Xms256M -Xmx1024M -jar "$server_jar" nogui
