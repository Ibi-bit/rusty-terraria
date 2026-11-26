#!/usr/bin/env bash
# Test a port branch in its worktree, merge it, push, and remove the worktree.
#
# Usage: land.sh <branch> [--dry-run] [--no-push] [--env "K=V ..."]
# Exit: 0 landed, 1 test/merge failure (branch kept), 2 usage.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
root=$(repo_root)
cd "$root"

branch=${1:-}
[ -n "$branch" ] || {
	echo "usage: land.sh <branch> [--dry-run] [--no-push] [--env \"K=V ...\"]" >&2
	exit 2
}
shift

dry_run=0
push=1
allow_no_tests=0
extra_env="ORACLE_TILES=/tmp/oracle-tiles.bin"
while [ $# -gt 0 ]; do
	case "$1" in
	--dry-run) dry_run=1 ;;
	--no-push) push=0 ;;
	--allow-no-tests) allow_no_tests=1 ;;
	--env)
		extra_env=${2:-}
		shift
		;;
	*)
		echo "unknown argument: $1" >&2
		exit 2
		;;
	esac
	shift
done

[ "$branch" != "main" ] || die "refusing to land main"
git show-ref --quiet "refs/heads/$branch" || die "no branch $branch"
if [ -f .git/MERGE_HEAD ]; then
	die "main has an unfinished merge"
fi

wt=$(git worktree list --porcelain | awk -v b="refs/heads/$branch" '
	/^worktree / { path = substr($0, 10) }
	/^branch / && $2 == b { print path; exit }
')
[ -n "$wt" ] || die "no worktree for $branch (create one before landing)"

tests=()
while IFS= read -r test; do
	tests+=("$test")
done < <(git diff --name-only "main...$branch" |
	sed -n 's|^crates/terraria/tests/\(.*\)\.rs$|\1|p' | sort -u)

if [ "$dry_run" = "1" ]; then
	echo "land: branch=$branch worktree=$wt tests=${tests[*]:-none} env=$extra_env push=$push"
	exit 0
fi

if [ ${#tests[@]} -gt 0 ]; then
	for test in "${tests[@]}"; do
		echo "land: test $test"
		if ! (cd "$wt" && env $extra_env cargo test -q --test "$test" 2>&1 | tail -8); then
			echo "land: RED $branch ($test); left in place" >&2
			exit 1
		fi
	done
else
	[ "$allow_no_tests" = "1" ] ||
		die "$branch has no integration test; use --allow-no-tests for docs-only branches"
	echo "land: no integration tests on $branch"
fi

if ! git merge --quiet --no-ff "$branch" -m "merge: $branch"; then
	git merge --abort || true
	echo "land: CONFLICT $branch; left in place" >&2
	exit 1
fi

if [ "$push" = "1" ]; then
	git push -q origin main
fi

git worktree remove --force "$wt"
git branch -D "$branch" >/dev/null
echo "land: merged $branch ($(git rev-parse --short HEAD))"
