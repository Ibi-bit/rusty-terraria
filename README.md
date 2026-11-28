# rusty-terraria

Private, agent-driven port of Terraria **1.4.6.1** from C# to Rust, checked tick by tick against the original game.

> **Private. Do not publish.** The Rust port is a derivative work of Terraria. No Terraria source, assets, or recorded dumps belong in this repository. Every user generates the oracle locally from their own Steam copy. See [PLAN.md](PLAN.md).

## Status

| Stage | State |
|---|---|
| 1. Acquire source | Done locally: server decompiled with ILSpy 11.2 (`~/terraria-oracle/src/TerrariaServer1461`) |
| 2. Determinism harness | Headless oracle with recorded input; repeated runs produce byte-identical dumps |
| 3. Dump format | v1 frozen; v2 adds frames, slope, half-brick, in-active and liquid type. The Rust codec reads both |
| 4. Recordings | Worldgen for seed oracle-1, player movement, mining, placement, NPC AI and projectiles; all repeat byte-identically |
| 5. Rust port | RNG, IDs, data tables, 104/107 worldgen passes, player movement, 89 NPC AI styles, 82 projectile AI styles, local textures, controllable debug runtime |

The installed game is 1.4.6.1. tModLoader's setup is pinned to 1.4.4.9 and refuses it, so the oracle is produced by decompiling `TerrariaServer.exe` directly with ILSpy. Details in [docs/ORACLE.md](docs/ORACLE.md).

CI is configured for Linux, Windows, and macOS. GitHub Actions is currently blocked by an account billing/spending-limit failure, so the local `cargo test --workspace` and shell checks are the active gate.

## Foundation progress

<!-- progress:start -->
| Stage | Progress |
|---|---|
| Acquire source | `██████████` 1/1 |
| Determinism harness | `██████████` 6/6 |
| Dump format frozen | `██████████` 1/1 |
| Recordings | `█████░░░░░` 4/8 |
| UnifiedRandom | `██████████` 1/1 |
| ID tables | `██████████` 1/1 |
| Tile grid | `██████████` 1/1 |
| Entity tables | `██████████` 1/1 |
| Player fall | `██████████` 1/1 |
| Projectile physics | `██████████` 1/1 |
| Projectile collision | `██████████` 1/1 |
| Rust port | `██████░░░░` 4/7 |

**Overall `███████████████░░░░░` 76% (23/30 tasks)**
<!-- progress:end -->

These 24 tasks are the **foundation**, not the full game. 100% here means a deterministic oracle, frozen dumps, recordings, and a first-pass Rust core — not every item, NPC, AI style, boss, or UI screen.

Updated from [progress.tsv](progress.tsv): `scripts/progress.sh --write`, checked with `--check`.

## Agent token usage

Model traffic for this port, from the local OpenCode database. It includes main agents, subagents, and every worktree sharing this project.

<!-- tokens:start -->
| Category | Tokens | Share |
|---|---:|---:|
| Input | 68,571,302 | 1.9% |
| Output | 6,483,049 | 0.2% |
| Reasoning | 8,668,354 | 0.2% |
| Cache read | 3,473,590,372 | 97.6% |
| Cache write | 9,262 | 0.0% |
| **Total** | **3,557,322,339** | **100%** |

| Metric | Value |
|---|---:|
| Uncached tokens | 83,722,705 (2.4%) |
| Cache hit rate | 98.1% |
| Active generation | 38h 14m |
| Output rate | 47.0 tok/s |
| Generated rate | 110.0 tok/s |
| Sessions / subagents / steps | 322 / 6 / 28,213 |
| DCP saved (project / all time) | 6,298,451 / 66,209,809 |
| Recorded cost | $0.00 |

As of 2026-11-28 05:32 UTC.
<!-- tokens:end -->

Updated from the local OpenCode DB and DCP state: `scripts/token-stats.py --write`, checked with `--check`. The pre-commit hook refreshes both blocks.

## Viewer / runtime

`terraria-view` opens a TRTL world snapshot with a controllable player and a
60 Hz fixed-step loop. It is a debug runtime, not a game client: NPCs, items,
lighting and save/load are still missing.

Textures are optional and generated from your own install. The extractor
downloads `xnbcli`, converts `Content/Images/*.xnb`, and writes a local
ID-to-texture manifest under `assets/`:

```bash
./scripts/extract-assets.sh
```

`assets/` is gitignored and never committed. The viewer reads
`assets/images/Tiles_<id>.png` and `Wall_<id>.png`, picks the most opaque frame
of each sheet, and falls back to the palette for missing textures. The manifest
`assets/asset-map.tsv` covers every extracted PNG: tile, wall, NPC, item,
projectile, and all other UI/background sheets. `assets/asset-missing.tsv`
lists the 64 IDs that have no texture in 1.4.6.1.

```bash
cargo run -p terraria-view --release -- /tmp/wg30-a.trtl
```

Or use the helper, which picks the newest known `/tmp/wgNN-a.trtl` when no path
is given:

```bash
./scripts/view-world.sh /tmp/wg30-a.trtl
```

`A`/`D` or arrows move, `Space`/`W` jumps, left-click mines with pick power 40,
right-click places dirt, the wheel zooms, `R` respawns, and `Esc` quits. The
camera follows the player. Mining takes three hits on dirt, matching the pick.

For a static map render:

```bash
cargo run -p terraria-view --release -- /tmp/wg30-a.trtl --ppm /tmp/world.ppm
```

Generate the snapshot from your own install with the oracle:

```bash
cd /tmp/sv
TERRARIA_DIR=~/.local/share/Steam/steamapps/common/Terraria \
  mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns \
  -seed oracle-1 -worldgen-seed oracle-1 -worldgen-stop 29 \
  -tiles /tmp/wg29-a.trtl
```

## Quickstart

```bash
./scripts/acquire-oracle.sh          # decompile your own install into ~/terraria-oracle
./scripts/fanout.sh tasks/map-core.tsv  # run mapping workers in parallel worktrees
./scripts/agents-tui.py              # live dashboard of running agents (click to inspect)
```

Requires `git`, `gh`, `cargo`, and OpenCode 2.4.2 or newer. The model is pinned in [versions.lock](versions.lock). The dashboard and token stats need Python 3 (standard library only).

## Layout

```
patches/            C# patches applied to the decompiled oracle (harness only)
scripts/            acquisition, fan-out, guards
tasks/              task lists consumed by scripts/fanout.sh
.opencode/agents/   mapper, harness, recorder, porter, triage, reviewer (V2 config)
docs/               oracle notes, harness plan, dump format
crates/             Rust port and harness (CI-tested on Linux, Windows, macOS)
```

`oracle/`, `dumps/`, `reports/`, `logs/`, and `worktrees/` are ignored and must never be committed.
