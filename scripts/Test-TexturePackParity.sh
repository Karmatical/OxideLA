#!/usr/bin/env sh
set -eu
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ -n "${JAVA_HOME:-}" ]; then
    python3 "$script_dir/trace-texture-pack-parity.py" --jdk "$JAVA_HOME/bin" --check
else
    python3 "$script_dir/trace-texture-pack-parity.py" --check
fi
printf '%s\n' 'Texture-pack metadata, discovery, resource fallback, selection and cache identity match the executed Beta Java classes.'
