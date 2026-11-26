#!/usr/bin/env bash
# Open a TRTL snapshot in the debug map viewer.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
world=${1:-}
if [ -z "$world" ]; then
	for candidate in /tmp/wg29-a.trtl /tmp/wg28-a.trtl /tmp/wg27-a.trtl /tmp/wg26-a.trtl; do
		[ -f "$candidate" ] && world=$candidate && break
	done
fi
[ -n "$world" ] || {
	echo "usage: $0 <world.trtl> [viewer args]" >&2
	exit 2
}
shift
cd "$root"
exec cargo run -q -p terraria-view --release -- "$world" "$@"
