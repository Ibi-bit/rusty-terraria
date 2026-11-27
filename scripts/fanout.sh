#!/usr/bin/env bash
# Run one task list in isolated git worktrees, then merge the green ones.
#
# Task file: tab-separated, one task per line, comments start with #:
#   name <TAB> agent <TAB> test command <TAB> prompt
#
# Env:
#   MAX_JOBS         parallel workers (default 8)
#   WORKER_TIMEOUT   seconds per worker (default 3600)
#   PUSH=1           push main after merging
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
root=$(repo_root)
cd "$root"
source "$root/versions.lock"

[ "${BASH_VERSINFO[0]:-0}" -ge 4 ] ||
	die "fanout needs bash 4+ for 'wait -n' (macOS: brew install bash)"

if [ "${USAGE_GUARD:-1}" = "1" ]; then
	python3 "$root/scripts/usage_guard.py" --stop "${USAGE_STOP_PCT:-35}" ||
		die "OpenCode Go monthly usage is at the ${USAGE_STOP_PCT:-35}% stop threshold"
fi

tasks=${1:?usage: fanout.sh <task-file>}
[ -f "$tasks" ] || die "no such task file: $tasks"
max_jobs=${MAX_JOBS:-8}
timeout_s=${WORKER_TIMEOUT:-3600}

command -v opencode >/dev/null || die "opencode not found"
git rev-parse --git-dir >/dev/null 2>&1 || die "not a git repository"
[ -z "$(git status --porcelain)" ] || die "working tree is dirty; commit first"

mkdir -p logs worktrees
green=()
pids=()

run_task() {
	local name=$1 agent=$2 test=$3 prompt=$4
	local wt="$root/worktrees/$name"
	local log="$root/logs/$name.jsonl"
	local branch="task/$name"

	rm -f "$root/logs/$name.green"

	if git show-ref --quiet "refs/heads/$branch"; then
		echo "skip $name: branch $branch exists" >&2
		return 1
	fi

	git worktree add --quiet "$wt" -b "$branch" || return 1

	(
		cd "$wt"
		timeout "$timeout_s" opencode run --agent "$agent" -m "$WORKER_MODEL" \
			--auto --format json "$prompt" >"$log" 2>&1
	)

	local rc=$?
	if [ "$rc" -ne 0 ]; then
		echo "worker $name failed (exit $rc)" >&2
		return 1
	fi

	if [ -f "$log" ]; then
		bash "$root/scripts/token_budget.sh" "$log" --short \
			>>"$root/logs/$name.usage" 2>/dev/null || true
		if [ "${TOKEN_MAX:-0}" -gt 0 ] &&
			! bash "$root/scripts/token_budget.sh" "$log" --max "$TOKEN_MAX" >/dev/null 2>&1; then
			echo "$name over token budget $TOKEN_MAX" >&2
			return 1
		fi
	fi

	if [ -n "$test" ] && [ "$test" != "true" ]; then
		if ! (cd "$wt" && bash -lc "$test") >"$root/logs/$name.test.log" 2>&1; then
			echo "tests failed for $name" >&2
			return 1
		fi
	fi

	if [ -n "$(git -C "$wt" status --porcelain)" ]; then
		git -C "$wt" add -A
		git -C "$wt" commit --quiet -m "task($name): $agent output"
	fi

	[ -n "$(git -C "$wt" log --oneline "main..$branch")" ] || {
		echo "$name produced no commits" >&2
		return 1
	}

	touch "$root/logs/$name.green"
}

while IFS=$'\t' read -r name agent test prompt; do
	[[ "$name" =~ ^#|^$ ]] && continue
	[ -n "$prompt" ] || die "task $name has no prompt"
	while [ "$(jobs -rp | wc -l)" -ge "$max_jobs" ]; do
		wait -n || true
	done
	run_task "$name" "$agent" "$test" "$prompt" &
	pids+=($!)
done <"$tasks"

failed=0
for pid in "${pids[@]}"; do
	wait "$pid" || failed=1
done

# Merge serially; a conflict is a red task, not a broken main.
for wt in "$root"/worktrees/*/; do
	[ -d "$wt" ] || continue
	name=$(basename "$wt")
	branch="task/$name"
	[ -f "$root/logs/$name.green" ] || {
		echo "RED $name; branch kept for triage" >&2
		failed=1
		continue
	}
	[ -n "$(git -C "$wt" log --oneline "main..$branch" 2>/dev/null)" ] || continue
	if git merge --quiet --no-ff "$branch" -m "merge: $name"; then
		green+=("$name")
		git worktree remove --force "$wt"
	else
		git merge --abort
		echo "CONFLICT merging $name; branch kept for triage" >&2
		failed=1
	fi
done

echo "merged: ${green[*]:-none}"
if [ "${PUSH:-0}" = "1" ] && [ ${#green[@]} -gt 0 ]; then
	git push origin main
fi

exit "$failed"
