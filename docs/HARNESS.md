# Determinism harness

The oracle is the decompiled 1.4.6.1 **dedicated server**, patched until it builds, runs headless, and writes one state dump per tick. The same 100-tick run twice must produce byte-identical files.

Status: **working**. Two independent runs produced 101 identical dumps and the same worldgen tile hash `5dfb25862532e26a`.

## Build

```bash
./scripts/acquire-oracle.sh      # decompile TerrariaServer.exe into ~/terraria-oracle
./scripts/build-oracle.sh        # apply patches/0001-server-headless-oracle.patch and build
```

`build-oracle.sh` passes the install as the `TerrariaDir` MSBuild property. Nothing host-specific is stored in the project. The build produces:

```
~/terraria-oracle/src/TerrariaServer1461/bin/Debug/net40/TerrariaServer.exe
```

The patch is against a pristine ILSpy 11.2 `-lv CSharp7_3 --no-dead-code` decompile of `TerrariaServer.exe`. Output of the two commands is verified by CI's shell checks, not by rebuilding the oracle (the source is not in the repo).

## What the patch fixes

The raw decompile had 300 compiler errors after references were restored. They were decompiler artifacts, not game logic:

| Error | Fix |
|---|---|
| `ref` where the BCL has `out` | rewritten at the reported argument |
| nested types emitted unqualified (`ItemPair`, `APIDispatchDelegate`, `DispatchDelegate`, `DrawCharacter`, `Platform`) | qualified with their real owners |
| explicit operator calls (`Vector2D.op_Implicit`) | cast expressions |
| bad `bool`/`int`/enum conversions | explicit casts or corrected enum values |
| protected member access via a base cast | `base.` calls |
| missing `MathF` on net40 | shim with `(float)Math.X` |
| `Vector2D` extension receiver | corrected cast placement |
| `JObject` null checks emitted as `(int)value == 0` | `value == null` |
| server `Main` does not derive XNA `Game` | cast through `object` in the unused graphics branch |

Steam, audio, and rendering code still compiles but is not exercised headlessly. The missing native `GNS_Wrapper` library is bypassed by the game's own `-nogns` flag.

## Oracle entry point

`-oracle`; `-worldgen-stop N` generates only the first N worldgen passes and `-tiles` exports the tile grid replaces the interactive server:

1. Initializes `Main` as a dedicated server with `showSplash = false`.
2. Seeds every RNG that was seeded from `Guid`, `DateTime`, or the clock.
3. Generates a 4200x1200 world from the fixed seed `oracle-1`.
4. Starts the server state without sockets.
5. Writes tick 0, then runs 100 ticks of `Main.Update` and writes each tick.

`-player` switches to the player-physics loop: one god-mode player at the spawn point, stepping `Player.Update(0)` once per tick. Without `-input` it walks left; with `-input` it applies the CSV frame for each tick.

`-rng-out <path>` writes `WorldGen.genRand` after the `-worldgen-stop`
point: `inext` on the first line, then the 56 `SeedArray` ints, one
decimal value per line. It is a text sidecar for replaying RNG-heavy
worldgen passes and does not change the tile hash or dumps.

The snapshot and RNG sidecar can be produced together:

```bash
./scripts/run-oracle.sh /tmp/wg76 --worldgen-stop=76
# /tmp/wg76/tiles.trtl and /tmp/wg76/rng.txt
```

The direct command, checked against the pinned snapshot `wg76-v2-a.trtl`
(sha256 `7d191a75...`):

```bash
cd /tmp/sv-rng
TERRARIA_DIR=... mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns \
  -seed oracle-1 -worldgen-seed oracle-1 -worldgen-stop 76 \
  -tiles /tmp/rngcheck.trtl -rng-out /tmp/wg76.rng
```

Run it twice; the two `.rng` files must be byte-identical.


`-place` runs the placement loop. `-place-tile <id>` selects the tile type
(default `0`, dirt) and is passed straight to `WorldGen.PlaceTile`; the
player stands three tiles left of the target and the target is dug every
tick. Non-zero types use a wider target search: flat solid ground, clear
space for the object above it, and a 2-wide footprint for the chest. A door
also gets a dirt ceiling at `ground - 4`, because the vanilla placement path
requires solid tiles above and below. The chosen coordinates are printed as
`oracle: place tile=<id> target=<x>,<y> ground=<y>`.

Place mode writes `tiles-initial.trtl` (before the tick loop) and
`tiles-placed.trtl` (after it) in TRTL v2 next to the per-tick dumps. The v2
records carry the full tile state, including `frameX`/`frameY`/`slope`/
`halfBrick`/`inActive`/`liquidType`; those fields are not part of the per-tick
`tile_hash`. Recorded object cases:

```bash
./scripts/run-oracle.sh /tmp/place-10-a --place-tile 10 21   # door
./scripts/run-oracle.sh /tmp/place-21-a --place-tile 21 21   # chest
./scripts/run-oracle.sh /tmp/place-19-a --place-tile 19 21   # platform
./scripts/run-oracle.sh /tmp/place-15-a --place-tile 15 21   # chair
```

Each dump is a self-contained v1 file under `$ORACLE_DUMP_DIR`:

```
ORACLE_DUMP_DIR=/tmp/dumps ./scripts/run-oracle.sh /tmp/dumps
```

The format is frozen in [DUMP_FORMAT.md](DUMP_FORMAT.md) and implemented by `crates/dump`. `dump-inspect` verifies a file:

```bash
cargo run -p terraria-dump --bin dump-inspect -- /tmp/dumps/tick-000000.bin
```

## Determinism check

```bash
./scripts/run-oracle.sh /tmp/dumps-a
./scripts/run-oracle.sh /tmp/dumps-b
diff -rq /tmp/dumps-a /tmp/dumps-b
```

Expected: no output. The tile hash is printed before the tick loop and must also match.

The object-placement recordings use the same check with a 21-tick run. Repeat
the first command with `/tmp/place-<id>-b`, then `diff -rq` the two directories;
the TRTL v2 snapshots must also be identical:

```bash
./scripts/run-oracle.sh /tmp/place-10-a --place-tile 10 21
./scripts/run-oracle.sh /tmp/place-10-b --place-tile 10 21
diff -rq /tmp/place-10-a /tmp/place-10-b
```

## Remaining work

- More input scenarios: jump heights, slopes, platforms, liquids, and item use.
- Only Blue Slime (NPC type 1) and wooden arrows have been recorded so far; add per-AI-style scenarios next.
- Per-phase RNG state is not yet in the per-tick dump header; only the restored global `Main.rand` is. Worldgen passes get a separate `-rng-out` sidecar. Add the `_rngs` streams before AI tests depend on them.
- Wall-clock reads still exist in presentation code. Dumps are stable over 100 ticks, but longer runs and time-of-day paths need verification.
- The `netMode`/`gameMode` fields are writer invariants only; they are not validated by the decoder.
- The tile grid port is verified against the oracle hash `410a759db4d151e4`; its fixture is local and never committed.
- The wooden-arrow port matches all 100 recorded ticks; tile collision is still stubbed for it.

## Host platforms

Source acquisition and the harness scripts work on Linux, macOS, and Windows (Git Bash or WSL). `scripts/lib.sh` finds the Steam root per OS, parses `libraryfolders.vdf` and `appmanifest_105600.acf`, and resolves the macOS app bundle.

The C# build uses `net40` reference assemblies under the .NET SDK on every host. The oracle itself has only been run under Mono on Linux so far.

The Rust workspace builds and tests on all three hosts; `.github/workflows/ci.yml` runs the matrix on every push.

## Known risks

- ILSpy artifacts can hide runtime bugs (the `JObject` null check only failed during worldgen). Any new decompile version needs the full 100-tick check.
- `string.GetHashCode` is process-randomised on modern .NET. Mono's net40 hashing is stable across the verified runs, but the port must use its own fixed hash for `SwapRandom` keys.
- The patch is pinned to the decompiler version and the exact 1.4.6.1 assembly. Rebuild the oracle after any game or ILSpy update.
