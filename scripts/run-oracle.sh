#!/usr/bin/env bash
# Run the headless oracle and write one dump per tick.
# Usage: scripts/run-oracle.sh [dump-dir]
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
oracle=$(oracle_root)
source "$root/versions.lock"

exe="$oracle/src/TerrariaServer$TERRARIA_VERSION/bin/Debug/net40/TerrariaServer.exe"
[ -f "$exe" ] || die "missing oracle; run scripts/build-oracle.sh"
command -v mono >/dev/null 2>&1 || die "mono not found"

dumps="${1:-$oracle/dumps/smoke}"
mkdir -p "$dumps"
rm -f "$dumps"/tick-*.bin

(
	cd "$(dirname "$exe")"
	ORACLE_DUMP_DIR="$dumps" mono TerrariaServer.exe -nogns -oracle
)

count=$(find "$dumps" -name 'tick-*.bin' | wc -l)
[ "$count" -gt 0 ] || die "oracle wrote no dumps"
echo "wrote $count dumps to $dumps"
