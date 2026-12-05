# Hand-off: Claude Code

This is the continuation brief for the Terraria C# → Rust port. Read this
first, then `PLAN.md`, `docs/PORTING_PLAYBOOK.md`, `docs/WORLDGEN.md` and
`docs/HARNESS.md`.

The repository is private and derivative. It must never contain decompiled
Terraria source, game assets, or recorded oracle dumps. Those live only in
`~/terraria-oracle`, `/tmp/sv-rng`, `/tmp/patchcheck-objects` and `/tmp`.

## Current state (2026-12)

- Main is clean and pushed. Run `git log --oneline -1`.
- Worldgen: **104 of 107 passes** oracle-verified.
  - Missing: Dungeon (32), SettleLiquidsPart2 (98), FinalCleanup (105).
  - LihzahrdAltar (101) is a no-op for this seed and is unported.
  - Repro/blocker notes are in `repros/worldgen-dungeon.md`,
    `repros/worldgen-settle2.md`, `repros/worldgen-final-cleanup.md`.
- NPC AI: 89 styles, all styles with `lifeMax >= 100` covered.
- Projectile AI: 82 styles, each with a 101-tick oracle replay.
- Runtime: viewer loads local textures, player movement/mining/placement and
  one Blue Slime NPC. Lighting, liquids, item use, inventory, UI, save/load,
  audio and full rendering are still absent.
- `ORACLE_TILES=/tmp/oracle-tiles.bin cargo test -q --workspace` must pass
  before any merge.

Do not touch these user work-in-progress files:
`.githooks/pre-commit`, `.opencode/plugins/`, `scripts/token-stats.py`.

## Orchestrator

Use **one Claude Code session, started in the repository root, on Sonnet**:

```sh
cd /home/leonp/rusty-terraria
claude --model sonnet
```

That session is the orchestrator. It owns the queue, creates worktrees, runs
recorded tests, calls `scripts/land.sh`, and decides when to escalate. Do not
run two orchestrators and do not make a free OpenCode worker the orchestrator.

The orchestrator should keep its own edits small: dispatch work, review diffs,
resolve merges. It can run one Opus investigator subagent for a hard blocker,
several Sonnet porters in parallel worktrees, and Haiku for docs. If the
orchestrator itself is spending most of its time on a hard parity problem,
restart that session with `claude --model opus` for the duration of the
investigation, then return to Sonnet.

## Claude Code model routing

Use Claude Code aliases, not hard-coded version strings, so the current model
is picked up automatically:

| Work | Model | Why |
|---|---|---|
| Default: porting, debugging, tests, orchestration | `sonnet` | Best balance for normal code changes |
| Hard parity: Dungeon, `TileFrame`, `AddWater`, lighting/liquids, architecture, nasty merge surgery | `opus` | Deep reasoning, worth the cost for blockers |
| Docs, task packs, renames, log triage, mechanical edits | `haiku` | Fast and cheap; no parity judgement |
| Pack-sized AI ports when Claude budget is tight | free OpenCode model below | Zero-cost bulk work |

Start a session with the model explicitly:

```sh
claude --model sonnet   # normal work
claude --model opus     # hard blocker / architecture
claude --model haiku    # docs and mechanical work
```

Switch inside a session with `/model opus`, `/model sonnet` or `/model haiku`.

Escalation rule: start on Sonnet. Move a task to Opus only when a recorded test
fails twice with a cause that is not obvious from the diff, or when the task
touches one of the shared systems listed above. Never let Haiku or a free model
make parity-critical decisions.

For parallel work, use one Opus investigator/triage session and several Sonnet
porters in separate worktrees. Do not run Opus on every branch; that burns the
budget without improving mechanical ports.

If your Claude Code version supports per-subagent models, set the frontmatter
field to the alias (`model: opus`, `model: sonnet`, `model: haiku`, or
`model: inherit`). Otherwise run that subagent as a separate `claude --model ...`
process. Load the model list with `/model` if an alias is unavailable.

## Best free model

Use:

```sh
opencode/deepseek-v4.1-flash-free
```

This was verified against the installed CLI (`FREE_OK`), and it is the
strongest coding model in the free list. Fallbacks, in order:

```sh
opencode/nemotron-3.5-lightning-free
opencode/mimo-v2.6-flash-free
```

Do **not** fall back to a paid `opencode-go/*` model automatically. The paid
Go allowance is a separate budget.

## Run one package task

The free model is only suitable for pack-sized work: one constructor, one
`step_ai_*`, one dispatch and one replay test. Do not give it the Dungeon,
`TileFrame`, `AddWater`, lighting or other shared-system work.

```sh
python3 scripts/task_pack.py projectile 405
git worktree add -q worktrees/free-proj405 -b port/free-proj405
cd worktrees/free-proj405
../../scripts/free-run.sh proj405 "$(cat /tmp/task-packs/projectile-405/prompt.md)

Commit on port/free-proj405. Do not push."

ORACLE_TILES=/tmp/oracle-tiles.bin cargo test -q --test projectile_style70
cd ../..
scripts/land.sh port/free-proj405 --env "ORACLE_TILES=/tmp/oracle-tiles.bin"
```

`scripts/free-run.sh` retries on quota/rate-limit errors, sleeping until the
next Go reset from `scripts/next-reset.py`. It exits non-zero on ordinary
failures so the caller can triage.

## Exhaust the free allowance, then resume

Run the queue until the free model refuses. `free-run.sh` does not stop at the
70% paid threshold; that guard applies only to paid models.

Manual loop shape:

```sh
for name in proj405 proj526 docs-worldgen-67-106; do
  # create the worktree and prompt as above
  scripts/free-run.sh "$name" "$prompt" || exit 1
  scripts/land.sh "port/free-$name" --env "ORACLE_TILES=/tmp/oracle-tiles.bin" || exit 1
done
```

When the model returns a quota error, `free-run.sh` reads the next reset:

```sh
python3 scripts/next-reset.py
python3 scripts/usage_guard.py --json
```

The free-model quota may not appear in the Go meter. If `next-reset.py` has no
future time, `free-run.sh` sleeps one hour and retries. Keep the process alive
under `setsid`/`nohup` so it resumes after the reset without a human.

### Will it restart?

- `scripts/free-run.sh`: **yes**, while that process stays alive. On a quota
  error it reads the next reset, sleeps, and retries the same task.
- Claude Code orchestrator: **no**. Once the session ends or the Claude budget
  is exhausted, nothing relaunches it. Run it under `tmux`/`systemd` and start
  a fresh `claude --model sonnet` after `scripts/next-reset.py` says usage is
  back. Do not loop an interactive session blindly; that would reopen it every
  time you quit.

The free-model wrapper is the only piece that self-resumes. If you need the
whole pipeline unattended, supervise the orchestrator separately.

## Next queue

1. Projectile style 70, type 405 (drift, active at tick 100).
   `python3 scripts/task_pack.py projectile 405`
2. Projectile style 98, type 526 (left, active at tick 100).
   `python3 scripts/task_pack.py projectile 526`
3. Documentation only: add worldgen snapshot rows 67–106 to
   `docs/WORLDGEN.md`, using the hashes from the `/tmp/wg*-v2-a.log` files.
   Use the free model, one file.
4. Any further projectile style from `/tmp/proj-more3.tsv` that stays active at
   tick 100. Pack first, one worktree per task.

Hard tasks for Claude Opus or a human, not the free tier:

- Dungeon: shared `PlaceTile`/`TileObjectData`/`WorldUtils.Gen` and dungeon
  layout providers.
- SettleLiquidsPart2: `Liquid.AddWater` transient `KillTile` flow and exact
  liquid state ordering.
- FinalCleanup: a complete `WorldGen.TileFrame` port before the pass can match.

## Merge rules

- One worktree and branch per task.
- The worker commits; the supervisor runs the recorded test and `land.sh`.
- A branch is done only when its oracle replay passes.
- Land serially; `land.sh` leaves a conflicting branch in place for review.
- Never merge a branch whose test skipped because its snapshot was missing.
  Check that `/tmp/wg*-v2-a.trtl` / `/tmp/proj*-a` exists and the test ran.

## Useful commands

```sh
# usage and reset
python3 scripts/usage_guard.py --json
python3 scripts/next-reset.py

# oracle tests
ORACLE_TILES=/tmp/oracle-tiles.bin cargo test -q --workspace
ORACLE_WORLDGEN=/tmp/wg106-v2-a.trtl \
ORACLE_WORLDGEN_BASE=/tmp/wg105-v2-a.trtl \
ORACLE_WORLDGEN_RNG=/tmp/wg105-a.rng \
ORACLE_WORLDGEN_SEED=1144809147 cargo test -q --test worldgen_final_cleanup

# viewer
./scripts/view-world.sh /tmp/wg29-a.trtl
```
