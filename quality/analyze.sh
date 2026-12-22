#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(realpath -m "${QUALITY_WORK:-$here/work}")
tool=(cargo run --release --quiet --manifest-path "$here/tool/Cargo.toml" --)

if [ $# -gt 0 ]; then
    "${tool[@]}" analyze --suite "$here" --work "$work" "$@"
fi
"${tool[@]}" index --suite "$here"
