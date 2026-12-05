#!/usr/bin/env bash
# Run one OpenCode task on the best free model.
#
# Usage: scripts/free-run.sh NAME PROMPT
#
# On a quota/rate-limit error it sleeps until the next Go reset and retries.
# Ordinary failures exit 1 so the caller can triage the branch.
set -euo pipefail

name=${1:?usage: free-run.sh NAME PROMPT}
prompt=${2:?usage: free-run.sh NAME PROMPT}

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
model=${FREE_MODEL:-opencode/deepseek-v4.1-flash-free}
agent=${FREE_AGENT:-porter}
max_retries=${FREE_MAX_RETRIES:-0}
log="$root/logs/free-$name.jsonl"
mkdir -p "$root/logs"

attempt=0
while :; do
	attempt=$((attempt + 1))
	printf 'free-run: %s attempt %d model %s\n' "$name" "$attempt" "$model" >&2
	if opencode run --agent "$agent" -m "$model" --auto --format json "$prompt" >"$log" 2>&1; then
		printf 'free-run: %s done\n' "$name" >&2
		exit 0
	fi

	if ! grep -qiE 'rate.?limit|quota|usage limit|429|too many requests|insufficient|limit reached|capacity' "$log"; then
		printf 'free-run: %s failed; see %s\n' "$name" "$log" >&2
		exit 1
	fi

	reset=$("$root/scripts/next-reset.py" 2>/dev/null || true)
	if [[ -n "$reset" ]]; then
		target=$(date -d "$reset" +%s 2>/dev/null || echo 0)
		now=$(date +%s)
		wait=$((target - now + 60))
		((wait < 60)) && wait=60
		printf 'free-run: %s quota exhausted, sleeping until %s (%ds)\n' "$name" "$reset" "$wait" >&2
	else
		wait=3600
		printf 'free-run: %s quota exhausted, no reset known; sleeping 1h\n' "$name" >&2
	fi
	sleep "$wait"

	if ((max_retries > 0 && attempt >= max_retries)); then
		printf 'free-run: %s hit FREE_MAX_RETRIES=%d\n' "$name" "$max_retries" >&2
		exit 1
	fi
done
