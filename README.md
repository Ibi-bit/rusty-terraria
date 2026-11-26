# rusty-terraria

Private, agent-driven port of Terraria **1.4.6.1** from C# to Rust, checked tick by tick against the original game.

> **Private. Do not publish.** The Rust port is a derivative work of Terraria. No Terraria source, assets, or recorded dumps belong in this repository. Every user generates the oracle locally from their own Steam copy. See [PLAN.md](PLAN.md).

## Status

| Stage | State |
|---|---|
| 1. Acquire source | Done locally: decompiled with ILSpy 11.2 (`~/terraria-oracle/src/Terraria1461`) |
| 2. Determinism harness | Not started |
| 3. Dump format | Not started |
| 4. Recordings | Not started |
| 5. Rust port | Started: `UnifiedRandom` matches C# vectors; CI builds on Linux/Windows/macOS |

The installed game is 1.4.6.1. tModLoader's setup is pinned to 1.4.4.9 and refuses it, so the oracle is produced by decompiling `Terraria.exe` directly with ILSpy. Details in [docs/ORACLE.md](docs/ORACLE.md).

CI builds and tests the Rust workspace and the shell tooling on Linux, Windows, and macOS on every push.

## Foundation progress

<!-- progress:start -->
| Stage | Progress |
|---|---|
| Acquire source | `██████████` 1/1 |
| Determinism harness | `░░░░░░░░░░` 0/6 |
| Dump format frozen | `░░░░░░░░░░` 0/1 |
| Recordings | `░░░░░░░░░░` 0/8 |
| UnifiedRandom | `██████████` 1/1 |
| Rust port | `░░░░░░░░░░` 0/7 |

**Overall `██░░░░░░░░░░░░░░░░░░` 8% (2/24 tasks)**
<!-- progress:end -->

These 24 tasks are the **foundation**, not the full game. 100% here means a deterministic oracle, frozen dumps, recordings, and a first-pass Rust core — not every item, NPC, AI style, boss, or UI screen.

Updated from [progress.tsv](progress.tsv): `scripts/progress.sh --write`, checked with `--check`.

## Quickstart

```bash
./scripts/acquire-oracle.sh          # decompile your own install into ~/terraria-oracle
./scripts/fanout.sh tasks/map-core.tsv  # run mapping workers in parallel worktrees
./scripts/agents-tui.py              # live dashboard of running agents (click to inspect)
```

Requires `git`, `gh`, `cargo`, and OpenCode 2.4.2 or newer. The model is pinned in [versions.lock](versions.lock). The dashboard needs Python 3 (standard library only).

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
