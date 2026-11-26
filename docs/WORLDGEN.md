# Worldgen snapshots

Worldgen is ported pass by pass. The oracle can stop after any pass and export
the tile grid, so a worker never needs to port all 109 passes at once.

## Generate a snapshot

```sh
cd /tmp/sv
TERRARIA_DIR=~/.local/share/Steam/steamapps/common/Terraria \
  mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns \
  -worldgen-seed oracle-1 -worldgen-stop 1 -tiles /tmp/wg1.trtl
```

`-worldgen-seed` is required. Without it the oracle generates a random world
even though `-seed` is fixed. `CRC32("oracle-1") = 1144809147` drives
`WorldGen.Reset` and the per-pass RNG.

`-worldgen-stop N` runs the first N passes and prints the pass name and tile
hash. `-tiles` writes the 4200x1200 TRTL grid. Snapshots are deterministic:

| Pass | Name | Tile hash |
|---:|---|---|
| 1 | Terrain | `010b21acf3031089` |
| 2 | Dunes | `719e835f6b2fcb7f` |
| 3 | Ocean Sand | `8a0633546aa6a86f` |
| 4 | Sand Patches | `f2b15cb6de88d509` |
| 5 | Tunnels | `78def6ec572a20b4` (`/tmp/wg5-a.trtl`) |
| 6 | Mount Caves | `a09116923193360b` |
| 7 | Dirt Wall Backgrounds | `c9254a46c23b360b` |
| 8 | Rocks In Dirt | `0776cc77033710bd` |
| 9 | Dirt In Rocks | `134c1a620e2c8735` |
| 10 | Clay | `6ee03d7820ff4989` |
| 11 | Small Holes | `0e2a1abcf2e68a08` |
| 12 | Dirt Layer Caves | `2d4659adcfd9f6cc` |
| 13 | Rock Layer Caves | `b175c8dbe2218ab7` |
| 14 | Surface Caves | `9ddf58e9e47e8f6f` |
| 15 | Wavy Caves (no-op for this seed) | `9ddf58e9e47e8f6f` |
| 16 | Ice Biome | `3bb40fb3ac5542eb` |
| 17 | Grass | `365bbf9c5245230b` |
| 18 | Jungle | `10b35eafe15b30b5` |
| 19 | Mud Caves To Jungle Grass | `84925bdd5ec3f2c3` |

Desert Biome (20, `a27fb0f05c001287`) is recorded but unported.

A snapshot is raw tiles only: `WorldGen.Finish` has not run, so spawn point,
chests and metadata are not meaningful. Compare tiles, not saved worlds.

Every worldgen integration test reads the same `ORACLE_WORLDGEN` variable, so
run them one at a time with the matching snapshot. Setting it to `wg4.trtl`
for the whole workspace makes the earlier passes compare against the wrong
file and fail.

## Porting a pass

1. Generate the snapshot for pass N and the previous one for pass N-1.
2. Port only pass N-1's output plus pass N into `crates/terraria/src/worldgen/`.
3. Add a test gated on `ORACLE_WORLDGEN=/tmp/wgN.trtl` that hashes the Rust
   grid and compares it with the dump hash.
4. Commit the pass; later passes build on it.

Passes share `Main.rand` and `GenVars`; the generator reseeds per pass, so the
RNG cursor must be part of the pass state, not a global afterthought.
