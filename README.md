# rusty-terraria

Private, agent-driven port of Terraria **1.4.6.1** from C# to Rust, checked tick by tick against the original game.

> **Private. Do not publish.** The Rust port is a derivative work of Terraria. No Terraria source, assets, or recorded dumps belong in this repository. Every user generates the oracle locally from their own Steam copy. See [PLAN.md](PLAN.md).

## Status

| Stage | State |
|---|---|
| 1. Acquire source | Done locally: server decompiled with ILSpy 11.2 (`~/terraria-oracle/src/TerrariaServer1461`) |
| 2. Determinism harness | Headless oracle with recorded input; repeated runs produce byte-identical dumps |
| 3. Dump format | v1 frozen; Rust codec and `dump-inspect` in `crates/dump` |
| 4. Recordings | Worldgen, walk/jump, Blue Slime AI, wooden arrow; all repeat byte-identically |
| 5. Rust port | RNG, ID tables, tile grid, arrow physics, dump codec; CI on Linux/Windows/macOS |

The installed game is 1.4.6.1. tModLoader's setup is pinned to 1.4.4.9 and refuses it, so the oracle is produced by decompiling `TerrariaServer.exe` directly with ILSpy. Details in [docs/ORACLE.md](docs/ORACLE.md).

CI builds and tests the Rust workspace and the shell tooling on Linux, Windows, and macOS on every push.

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
| Input | 11,779,911 | 2.6% |
| Output | 1,062,841 | 0.2% |
| Reasoning | 1,505,776 | 0.3% |
| Cache read | 432,612,736 | 96.8% |
| Cache write | 9,262 | 0.0% |
| **Total** | **446,970,526** | **100%** |

| Metric | Value |
|---|---:|
| Uncached tokens | 14,348,528 (3.2%) |
| Cache hit rate | 97.3% |
| Active generation | 7h 52m |
| Output rate | 37.4 tok/s |
| Generated rate | 90.5 tok/s |
| Sessions / subagents / steps | 57 / 6 / 4,148 |
| DCP saved (project / all time) | 1,012,826 / 60,924,184 |
| Recorded cost | $0.00 |

As of 2026-11-26 17:17 UTC.
<!-- tokens:end -->

Updated from the local OpenCode DB and DCP state: `scripts/token-stats.py --write`, checked with `--check`. The pre-commit hook refreshes both blocks.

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
