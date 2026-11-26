#!/usr/bin/env bash
# Sum token usage from an `opencode run --format json` log.
#
# Usage: token_budget.sh <jsonl> [--max N] [--json|--short]
# Exit: 0 under budget, 1 over budget or bad input, 2 usage.
set -euo pipefail

log=${1:-}
[ -n "$log" ] && shift || true
[ -f "$log" ] || {
	echo "usage: token_budget.sh <jsonl> [--max N] [--json|--short]" >&2
	exit 2
}

max=0
mode=human
while [ $# -gt 0 ]; do
	case "$1" in
	--max)
		max=${2:-0}
		shift 2
		;;
	--json)
		mode=json
		shift
		;;
	--short)
		mode=short
		shift
		;;
	*)
		echo "unknown argument: $1" >&2
		exit 2
		;;
	esac
done

stats=$(jq -s '
	[ .[] | select(.type == "step_finish") | .part.tokens // empty
	  | {
	      input: (.input // 0),
	      output: (.output // 0),
	      reasoning: (.reasoning // 0),
	      cache_read: (.cache.read // 0),
	      cache_write: (.cache.write // 0)
	    }
	] as $steps
	| ($steps | map(.input + .output + .reasoning + .cache_read + .cache_write) | add // 0) as $total
	| {
	    total: $total,
	    steps: ($steps | length),
	    input: ($steps | map(.input) | add // 0),
	    output: ($steps | map(.output) | add // 0),
	    reasoning: ($steps | map(.reasoning) | add // 0),
	    cache_read: ($steps | map(.cache_read) | add // 0),
	    cache_write: ($steps | map(.cache_write) | add // 0)
	  }
' "$log")

total=$(jq -r '.total' <<<"$stats")

case "$mode" in
json)
	echo "$stats"
	;;
short)
	printf 'tokens=%s steps=%s cache_read=%s\n' \
		"$total" "$(jq -r '.steps' <<<"$stats")" "$(jq -r '.cache_read' <<<"$stats")"
	;;
human)
	printf 'total %s  (input %s, output %s, reasoning %s, cache read %s, cache write %s) across %s steps\n' \
		"$total" \
		"$(jq -r '.input' <<<"$stats")" \
		"$(jq -r '.output' <<<"$stats")" \
		"$(jq -r '.reasoning' <<<"$stats")" \
		"$(jq -r '.cache_read' <<<"$stats")" \
		"$(jq -r '.cache_write' <<<"$stats")" \
		"$(jq -r '.steps' <<<"$stats")"
	;;
esac

if [ "$max" -gt 0 ] && [ "$total" -gt "$max" ]; then
	echo "over budget: $total > $max" >&2
	exit 1
fi
