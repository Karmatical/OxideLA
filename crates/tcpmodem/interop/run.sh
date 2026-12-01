#!/usr/bin/env bash
# Runs the Rust peer (examples/interop_peer.rs) against the Java TCPModem library
# (JavaPeer.java), in both listen/connect roles, ROUNDS times each.
#
#   TCPMODEM_CLASSES=/path/to/TCPModem/build/classes/java/main crates/tcpmodem/interop/run.sh
#
# Needs `javac` (any version that supports --release 8) and `java` on PATH.
set -euo pipefail

classes=${TCPMODEM_CLASSES:?set TCPMODEM_CLASSES to the Java TCPModem classes directory or jar}
rounds=${ROUNDS:-5}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

javac --release 8 -cp "$classes" -d "$work" "$here/JavaPeer.java"
cargo build --quiet --manifest-path "$root/Cargo.toml" -p tcpmodem --example interop_peer
rust_peer="$root/target/debug/examples/interop_peer"
java_peer=(java -cp "$work:$classes" JavaPeer)

run_pair() { # listener-kind connector-kind
    local port=$((20000 + RANDOM % 20000))
    local listener_cmd connector_cmd
    if [[ $1 == rust ]]; then listener_cmd=("$rust_peer"); else listener_cmd=("${java_peer[@]}"); fi
    if [[ $2 == rust ]]; then connector_cmd=("$rust_peer"); else connector_cmd=("${java_peer[@]}"); fi
    "${listener_cmd[@]}" listen "$port" >"$work/listener.log" 2>&1 &
    local listener_pid=$!
    for _ in $(seq 1 200); do
        grep -q LISTENING "$work/listener.log" 2>/dev/null && break
        sleep 0.05
    done
    local status=0
    timeout 60 "${connector_cmd[@]}" connect "$port" >"$work/connector.log" 2>&1 || status=$?
    wait "$listener_pid" || status=$?
    echo "  $1 listens, $2 connects:"
    sed 's/^/    listener: /' "$work/listener.log" | grep -v LISTENING || true
    sed 's/^/    connector: /' "$work/connector.log"
    return "$status"
}

for round in $(seq 1 "$rounds"); do
    echo "round $round"
    run_pair java rust
    run_pair rust java
done
echo "interop OK"
