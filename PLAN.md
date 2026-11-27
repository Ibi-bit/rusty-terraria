# Plan

Private, agent-driven port of Terraria from C# to Rust, verified tick by tick against the original game.

## Goals

- Port vanilla Terraria to Rust with behaviour matching the original
- Build and test on Linux, Windows, and macOS
- Have coding agents (OpenCode + DeepSeek V4.1 Flash 1017) do the porting
- Never distribute Terraria code or assets

## Copyright

The repository contains only:

- Patch files applied on top of decompiled source
- Setup and orchestration scripts
- The determinism harness, dump hooks and recording scripts
- Rust test harness code

It never contains:

- Decompiled Terraria source
- Terraria assets (textures, sounds, fonts)
- Recorded reference dumps generated from the game

Each user generates the source from their own Steam copy, following the tModLoader model.

The Rust port is likely a derivative work of Terraria's code even though it contains no original bytes. Requiring users to own the game does not change that. The port stays private unless Re-Logic gives written permission. Publishing the toolkit alone (patches, harness, orchestrator) is the safer public option.

## Stage 1: Acquire Source

1. Install Terraria via Steam (app ID 105600)
2. Locate the install (`scripts/lib.sh:terraria_dir`)
3. Decompile it with ILSpy
4. Record the exact build and decompiler version in `versions.lock`

The plan originally used tModLoader's setup stages. That is no longer possible for this build: tModLoader 1.4.4 hardcodes Terraria 1.4.4.9, the 1.4.5 branch targets 1.4.5.x, and no 1.4.6 branch exists. The decompile is therefore direct, and its output is raw. See [ORACLE.md](docs/ORACLE.md).

Pinned:

| Input | Value |
|---|---|
| Terraria | 1.4.6.1 (Steam app 105600) |
| ILSpy | 11.2.0.10050 |
| tModLoader reference | `86edf91` (not used for setup) |
| OpenCode | 2.4.2 |
| Worker model | `opencode-go/deepseek-v4.1-flash` |

The decompiled output lives in `~/terraria-oracle`, outside the repo. Updates to the game or the decompiler happen in their own commit, never mixed with porting work.

## Stage 2: Determinism Harness

The C# game becomes a reference oracle. Our patches go on top of the decompiled source, in the same diff format.

Required patches:

- All RNG routed through a single seeded source
- Fixed simulation timestep, no wall-clock reads
- Headless mode: simulation only, no window, audio or rendering
- Input read from recorded files instead of devices
- Per-tick state dump hooks

Verification: running the same input file twice must produce identical dumps.

These patches touch the same hot files (mostly `Main`), so one agent applies them sequentially. First job is making the raw decompile build on Linux; that build change is itself the first harness patch.

## Stage 3: State Dump Format

Defined once and frozen before any tests are written against it.

Per tick:

- Player position, velocity and state
- NPC array
- Projectile array
- Hash of the tile array
- Liquid levels

Also defined up front:

- Field order and encoding
- Hashing scheme
- Float tolerance

### Float divergence

C# and Rust can disagree on float operations (`MathF` vs `f32` intrinsics, fused multiply-add). The Rust side:

- Disables FMA
- Matches operation order exactly
- Compares within a small tolerance

## Stage 4: Recordings

A library of input scripts, each run through the C# oracle to produce reference dumps:

- Worldgen across a fixed set of seeds
- Walking, jumping, falling
- Mining and placing
- Combat
- Per NPC `aiStyle` and projectile `aiStyle`
- Bosses

## Stage 5: Port Order

Bottom-up, cheapest to verify first:

1. Data tables (item, NPC, tile stats), verified by diffing dumps from both sides
2. `UnifiedRandom`, bit-exact
3. WorldGen, verified by tile hashes per seed
4. Tile collision and player physics, verified per tick
5. NPC and projectile AI, one `aiStyle` at a time
6. Lighting and liquids
7. Rendering, input and audio (macroquad or wgpu), loading `.xnb` assets from the user's install

Global static state maps to one `World` struct passed by `&mut`. This is decided before porting starts.

## Agent orchestration

### Tooling

- Harness: OpenCode 2.4.2
- Model: `opencode-go/deepseek-v4.1-flash`
- Workers run as separate `opencode run` processes, not in-session subagents
- Every worker that writes files gets its own git worktree (`scripts/fanout.sh`)
- Read-only workers may share the main checkout

### Model routing

| Model | Use |
|---|---|
| `opencode-go/deepseek-v4.1-flash` | Parity-critical ports, harness/physics, merge conflicts |
| `opencode-go/glm-5.3-flash` | Docs, simple AI/projectile first passes |
| `opencode-go/hy4-flash-free` | Mechanical docs edits only; free tier, no sensitive code |

GLM gets a code task only when **all** of these are true:

1. The task names an existing, already-ported AI/projectile function to copy.
2. It adds no fields to `Npc`, `ProjectileBody`, `World`, `TileGrid`, or `GenVars`.
3. It changes no shared helper signature or shared collision/RNG code.
4. It touches one source file and one test file.
5. A deterministic oracle dump already exists for the scenario.

Anything else goes to 1017. Bosses, multi-part entities, new subsystems, merge
resolution and parity debugging never go to GLM. HY4 never writes code.

Observed on the first 15 cheap-model code tasks: GLM merged about half on the
first pass; the failures were partial branches (Sand Shark: test but no
implementation; Wall Creeper: dispatch but no method; Herpling/Mushroom: no
code) and cost a 1017 resume plus merge surgery. The checklist exists to keep
the cheap wins without those retries.

Recorded cases gate every tier: a cheaper model's branch merges only when all
of its oracle tests pass. After every worker, check `git show --stat` to confirm
it stayed inside the task's files.

### Token discipline

The dominant cost is workers re-reading 60k–96k-line C# files. Build a pack
before launching a port:

```sh
scripts/task_pack.py npc 692
scripts/task_pack.py projectile 76
```

The pack holds the exact `SetDefaults`/AI slice, one Rust exemplar, a replay
test template, decoded dump summary and anchors. Workers read the pack, not the
oracle. Land branches with `scripts/land.sh <branch>` (targeted test → merge →
push → cleanup, one line of output) and audit usage with
`scripts/token_budget.sh <log> --max N`. Full rules and model thresholds are in
[docs/PORTING_PLAYBOOK.md](docs/PORTING_PLAYBOOK.md).

`fanout.sh` checks the OpenCode Go meter before a wave and refuses to start at
`USAGE_STOP_PCT` (default 35). Run the same check by hand with
`python3 scripts/usage_guard.py --stop 35`; it exits 0 below the threshold, 1 at
or above it, and 3 when the meter is unavailable.

Change prompts, `PLAN.md` and agent configs between waves, not during one: a
prefix change invalidates the provider cache for every new worker.

`opencode run` flags used:

| Flag | Purpose |
|---|---|
| `--agent <name>` | Agent config (prompt + permissions) |
| `-m provider/model` | Model pinned in `versions.lock` |
| `--auto` | Approve permissions not explicitly denied |
| `--format json` | Machine-readable log, including usage when reported |
| `-s <id>` | Resume a failed worker |
| `-w` | Ad-hoc worktree, used only outside `fanout.sh` |

### Agent roles

| Role | Access | Steps | Count |
|---|---|---|---|
| mapper | Read oracle, write `reports/` | 45 | One per major class |
| harness | Write patches/scripts | 120 | One, sequential |
| recorder | Write recordings/dumps | 100 | Many |
| porter | Write Rust | 120 | Many, one per module |
| triage | Read-only, write `repros/` | 40 | One |
| reviewer | Read-only | 30 | One |

`steps` is the per-task budget: OpenCode has no token flag, so each agent caps model steps and `fanout.sh` caps wall time (`WORKER_TIMEOUT`, default one hour). Usage is kept in `logs/<task>.jsonl`. A failed worker is resumed with `-s <id>` at most once, with a triage repro; otherwise the task is rewritten smaller.

### What runs in parallel

| Phase | Mode |
|---|---|
| Codebase mapping | Parallel, up to 8 |
| Determinism patches | Serial |
| Dump format | Serial, then frozen |
| Recordings and diff tests | Parallel |
| Port spine (RNG, data, WorldGen, physics) | Mostly serial |
| AI styles, item behaviours | Parallel |

### Task lists

`scripts/fanout.sh tasks/<list>.tsv`:

```
name <TAB> agent <TAB> test command <TAB> prompt
```

Each task gets `worktrees/<name>` on branch `task/<name>`. A task is green only when the worker exits zero, the test command passes, and it produced commits. Green branches merge with `--no-ff`; conflicts abort the merge and keep the branch for triage. `PUSH=1` pushes after merging.

### Merge rules

- A task is done only when every recorded case for it matches
- Green branches merge, red branches are discarded
- Failing workers get resumed with `-s <id>` and the triage agent's repro

### Commit format

```
area: imperative summary

why it changed, one or two lines
```

Examples: `docs: record why tModLoader cannot decompile 1.4.6.1`, `harness: seed UnifiedRandom from the dump header`.

## Status and next actions

1. Source acquired locally; mapping tasks in `tasks/map-core.tsv`.
2. Merge mapping reports into `docs/HARNESS_PLAN.md`.
3. Harness agent makes the decompile build on Linux and adds the determinism patches.
4. Freeze dump format v1, then write `crates/dump-diff`.
