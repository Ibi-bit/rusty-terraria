# Porting Playbook

The cheapest worker is the one that reads the least. Every task should arrive
with its C# slice, one Rust exemplar, a test template, and a dump summary.

## 1. Build the pack

```sh
scripts/task_pack.py npc 692
scripts/task_pack.py projectile 76
```

This writes `/tmp/task-packs/<kind>-<id>/`:

| File | Purpose |
|---|---|
| `prompt.md` | ready-to-send task, facts, commands, stop condition |
| `oracle-slice.cs` | only the `SetDefaults` block and AI block |
| `exemplar.rs` | one covered Rust AI of the same shape |
| `test-template.rs` | replay test to adapt |
| `dump.txt` | decoded last tick: position, velocity, life, ai |
| `meta.txt` | type, aiStyle, life, dimensions, names |
| `anchors.txt` | line numbers for dispatch and insertion points |

Workers must not open `NPC.cs`, `Projectile.cs`, or the whole `npc.rs`. If they
need a helper, they use `rg -n` and read only that function.

If the pack is wrong, fix the pack, not the prompt. Pack bugs are cheap; worker
source-reading is not.

## 2. Choose the model

| Work | Model |
|---|---|
| New AI, shared helper change, new struct fields, parity bug | `deepseek-v4.1-flash` |
| Copy an existing AI with no new fields, one source file, one test | `glm-5.3-flash` |
| One-line docs/table edit | `hy4-flash-free` |
| IDs, tables, patches, merges, progress | script, no model |

GLM checklist: one file copied, no new fields, no shared helper change, one
source + one test file, deterministic dump. If any is false, use 1017.

## 3. NPC recipe

Current `npc.rs` layout, in order:

1. module doc list of covered NPCs
2. constructors (`pub fn <name>(position: Vec2) -> Self`)
3. `impl Npc` field defaults / `from_stats`
4. `update()` with `match self.ai_style`
5. AI functions before the `/// \`NPC.Center\`.` anchor
6. unit tests at the end

Steps:

1. Constructor uses `Self::from_stats(NPCID::<CONST>, position)`.
2. Set only fields the C# `SetDefaults` changes and the AI reads.
3. Add dispatch arm sorted by style.
4. Port the AI block exactly. Do not reassociate float math.
5. Add `tests/npc_<name>.rs`.
6. Run only that test:

```sh
ORACLE_TILES=/tmp/oracle-tiles.bin cargo test -q --test npc_<name>
```

7. Commit `port(npc): add <Name> (type N, aiStyle S)`.
8. Stop. No docs, no refactors, no extra tests.

Bosses may spawn minions or segments. Compare every active record, not only the
spawned index.

## 4. Projectile recipe

1. Constructor near the other projectile constructors.
2. Dispatch in the AI-style block; keep shared post-AI tile collision and
   lifetime in one place.
3. Add fields only when the C# uses them.
4. Test against the dump; compare position, velocity, life, active.
5. Commit and stop.

## 5. Worldgen pass recipe

1. Record twice with **both** seeds:

```sh
mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns -seed oracle-1 \
  -worldgen-seed oracle-1 -worldgen-stop N -tiles /tmp/wgN-a.trtl
```

2. Confirm the two files are sha256-identical.
3. Add a test gated on `ORACLE_WORLDGEN=/tmp/wgN-a.trtl`.
4. Run only that test; each pass test needs its own snapshot.
5. Commit `port(worldgen): add <Pass> pass (index N)`.

Never run the whole workspace with one `ORACLE_WORLDGEN` set; earlier passes
need their own snapshots.

## 6. Merge rules

- `npc.rs` conflicts are additive blocks: docs list, constructor, dispatch,
  AI function, test tail.
- Keep both sides; add the missing `}` at the seam.
- Dispatch arms must stay sorted.
- If a branch predates a refactor (shared `transform`, `can_hit` signature),
  abort the merge and transplant only the complete new blocks.
- Use `git show port/<branch>:path` and brace matching; do not concatenate
  half-functions.

## 7. Land with a script

```sh
scripts/land.sh port/npc-orca
scripts/land.sh port/worldgen-clay --env "ORACLE_WORLDGEN=/tmp/wg10-a.trtl"
```

`land.sh` runs the branch's integration tests in its worktree, merges, pushes,
removes the worktree and prints one line. A red test or conflict leaves the
branch in place. Docs-only branches need `--allow-no-tests`.

The orchestrator should read that one line, not the test log.

## 8. Token budget

```sh
scripts/token_budget.sh logs/npc-orca.jsonl
scripts/token_budget.sh logs/npc-orca.jsonl --max 3000000
```

The total includes cache reads, which is the real context cost. Compare tasks
of the same kind; a hard AI may legitimately use 3–5x a simple one.

Targets:

- first attempt under 2x the median for that task type
- stop and triage above 3x
- a failed branch resumed once is cheaper than a fresh worker; resume twice
  only with a narrower task

## 9. Reporting

Workers report at most four lines:

```text
commit=abc1234 test=npc_orca 1/1 files=2 mismatch=none
```

No analysis, no diff, no plan. The log has the detail if it is needed.

## 10. Subagents

Use a read-only `explore` agent for a one-off inventory that would read more
than ~30k tokens in the orchestrator. Use `reviewer` once per wave and
`triage` only for red branches. Do not spawn subagents inside porters; that
multiplies setup cost and duplicates source reads.

## 11. Cache discipline

Change `PLAN.md`, `.opencode/agents/*`, and the playbook between waves, not
during one. A prompt-prefix change invalidates the provider cache for every new
worker in that wave.
