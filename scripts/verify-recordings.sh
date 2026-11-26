#!/usr/bin/env bash
# Run every oracle scenario twice and prove the dumps are identical.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/oracle-verify.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

run_pair() {
	local name=$1 input=$2
	local a="$tmp/$name-a" b="$tmp/$name-b"
	"$root/scripts/run-oracle.sh" "$a" "$input" 100 >/dev/null
	"$root/scripts/run-oracle.sh" "$b" "$input" 100 >/dev/null
	if ! diff -rq "$a" "$b" >/dev/null; then
		echo "FAIL $name: dumps differ"
		diff -rq "$a" "$b" | head -5
		return 1
	fi
	echo "ok $name ($(find "$a" -name 'tick-*.bin' | wc -l) dumps)"
}

run_pair worldgen ""
run_pair fall "$root/recordings/fall.csv"
run_pair player "$root/recordings/walk-left.csv"
run_pair npc "--npc"
run_pair npc-demon-eye "--npc=2"
run_pair npc-zombie "--npc=3"
run_pair npc-cursed-skull "--npc=34"
run_pair npc-cave-bat "--npc=49"
run_pair npc-eye "--npc=4"
run_pair npc-devourer "--npc=6"
run_pair projectile "--projectile"
run_pair proj3 "--projectile=3"
run_pair projground "--projground"
run_pair mine "--mine"
