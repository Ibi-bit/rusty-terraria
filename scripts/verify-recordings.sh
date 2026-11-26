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
run_pair npc-eater "--npc=6"
run_pair npc-servant "--npc=5"
run_pair npc-merchant "--npc=17"
run_pair npc-fire-imp "--npc=24"
run_pair npc-burning-sphere "--npc=25"
run_pair npc-man-eater "--npc=43"
run_pair npc-goldfish "--npc=55"
run_pair npc-vulture "--npc=61"
run_pair npc-pixie "--npc=75"
run_pair npc-style12 "--npc=36"
run_pair npc-style18 "--npc=63"
run_pair npc-style21 "--npc=72"
run_pair npc-style19 "--npc=69"
run_pair npc-style20 "--npc=70"
run_pair npc-style23 "--npc=83"
run_pair npc-style24 "--npc=74"
run_pair npc-style25 "--npc=85"
run_pair npc-king-slime "--npc=50"
run_pair npc-tortoise "--npc=153"
run_pair npc-unicorn "--npc=86"
run_pair projectile "--projectile"
run_pair proj3 "--projectile=3"
run_pair proj-style3 "--projectile=182"
run_pair proj-style4 "--projectile=7"
run_pair proj-style8 "--projectile=15"
run_pair proj-style11 "--projectile=18"
run_pair proj-style14 "--projectile=50"
run_pair proj-style15 "--projectile=26"
run_pair proj-style17 "--projectile=43"
run_pair proj-style19 "--projectile=49"
run_pair proj-style20 "--projectile=61"
run_pair proj-style25 "--projectile=99"
run_pair proj-style21 "--projectile=76"
run_pair proj-style36 "--projectile=181"
run_pair proj-style40 "--projectile=206"
run_pair proj-style46 "--projectile=250"
run_pair projground "--projground"
run_pair mine "--mine"
run_pair place "--place"
