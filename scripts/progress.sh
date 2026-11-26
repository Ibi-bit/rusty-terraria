#!/usr/bin/env bash
# Render progress.tsv into the README block between the progress markers.
#   scripts/progress.sh          print the block
#   scripts/progress.sh --write  rewrite README.md
#   scripts/progress.sh --check  fail if README.md is stale
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
data="$root/progress.tsv"
readme="$root/README.md"
start='<!-- progress:start -->'
end='<!-- progress:end -->'

bar() {
	local done=$1 total=$2 width=${3:-10} filled i
	[ "$total" -gt 0 ] || total=1
	filled=$(((done * width + total / 2) / total))
	[ "$filled" -le "$width" ] || filled=$width
	for ((i = 0; i < filled; i++)); do printf '█'; done
	for ((i = filled; i < width; i++)); do printf '░'; done
}

render() {
	local done total label td=0 tt=0
	echo '| Stage | Progress |'
	echo '|---|---|'
	while IFS=$'\t' read -r done total label; do
		[[ "$done" =~ ^[0-9]+$ ]] || continue
		printf '| %s | `%s` %s/%s |\n' "$label" "$(bar "$done" "$total")" "$done" "$total"
		td=$((td + done))
		tt=$((tt + total))
	done <"$data"
	echo
	printf '**Overall `%s` %d%% (%d/%d tasks)**\n' "$(bar "$td" "$tt" 20)" \
		$((td * 100 / tt)) "$td" "$tt"
}

block=$(render)

case "${1:-}" in
--write)
	awk -v block="$block" -v start="$start" -v end="$end" '
		$0 == start { print; print block; skip = 1; next }
		$0 == end { skip = 0 }
		!skip { print }
	' "$readme" >"$readme.tmp"
	mv "$readme.tmp" "$readme"
	;;
--check)
	current=$(awk -v start="$start" -v end="$end" '
		$0 == start { inside = 1; next }
		$0 == end { inside = 0 }
		inside
	' "$readme")
	[ "$current" = "$block" ] || {
		echo "progress block is stale; run scripts/progress.sh --write" >&2
		exit 1
	}
	;;
*)
	printf '%s\n%s\n%s\n' "$start" "$block" "$end"
	;;
esac
