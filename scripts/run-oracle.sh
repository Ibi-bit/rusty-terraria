#!/usr/bin/env bash
# Run the headless oracle and write one dump per tick.
# Usage: scripts/run-oracle.sh [dump-dir] [input.csv|scenario] [ticks]
#   scenario: --place-tile N | --place-tile=N | --place | --mine | --npc[=N]
#             | --projectile[=N] | --projground
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
oracle=$(oracle_root)
source "$root/versions.lock"

exe="$oracle/src/TerrariaServer$TERRARIA_VERSION/bin/Debug/net40/TerrariaServer.exe"
[ -f "$exe" ] || die "missing oracle; run scripts/build-oracle.sh"
command -v mono >/dev/null 2>&1 || die "mono not found"

dumps="${1:-$oracle/dumps/smoke}"
input="${2:-}"
ticks="${3:-100}"
if [ "$input" = "--place-tile" ]; then
	[ -n "${3:-}" ] || die "--place-tile needs a tile id"
	input="--place-tile=$3"
	ticks="${4:-100}"
fi
mkdir -p "$dumps"
rm -f "$dumps"/tick-*.bin

(
	cd "$(dirname "$exe")"
	args=(-nogns -oracle -ticks "$ticks")
	if [ "$input" = "--npc" ]; then
		args+=(-npc)
	elif [[ "$input" == --npc=* ]]; then
		args+=(-npc -npc-type "${input#--npc=}")
	elif [ "$input" = "--projectile" ]; then
		args+=(-projectile)
	elif [[ "$input" == --projectile=* ]]; then
		args+=(-projectile -projectile-type "${input#--projectile=}")
	elif [ "$input" = "--projground" ]; then
		args+=(-projground)
	elif [ "$input" = "--mine" ]; then
		args+=(-mine)
	elif [[ "$input" == --place-tile=* ]]; then
		args+=(-place -place-tile "${input#--place-tile=}")
	elif [ "$input" = "--place" ]; then
		args+=(-place)
	elif [ -n "$input" ]; then
		case "$input" in
		/*) args+=(-player -input "$input") ;;
		*) args+=(-player -input "$PWD/$input") ;;
		esac
	fi
	ORACLE_DUMP_DIR="$dumps" mono TerrariaServer.exe "${args[@]}"
)

count=$(find "$dumps" -name 'tick-*.bin' | wc -l)
[ "$count" -gt 0 ] || die "oracle wrote no dumps"
echo "wrote $count dumps to $dumps"
