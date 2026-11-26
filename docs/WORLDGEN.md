# Worldgen snapshots

Worldgen is ported pass by pass. The oracle can stop after any pass and export
the tile grid, so a worker never needs to port all 109 passes at once.

## Generate a snapshot

```sh
cd /tmp/sv
TERRARIA_DIR=~/.local/share/Steam/steamapps/common/Terraria \
  mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns -seed oracle-1 \
  -worldgen-stop 1 -tiles /tmp/wg1.trtl
```

`-worldgen-stop N` runs the first N passes and prints the pass name and tile
hash. `-tiles` writes the 4200x1200 TRTL grid. Snapshots are deterministic:

| Pass | Name | Tile hash |
|---:|---|---|
| 1 | Terrain | `f0e3bf8efdd49545` |
| 2 | Dunes | `89772e27d01a16e2` |
| 3 | Ocean Sand | `a8e5dd3645d9f009` |

A snapshot is raw tiles only: `WorldGen.Finish` has not run, so spawn point,
chests and metadata are not meaningful. Compare tiles, not saved worlds.

## Porting a pass

1. Generate the snapshot for pass N and the previous one for pass N-1.
2. Port only pass N-1's output plus pass N into `crates/terraria/src/worldgen/`.
3. Add a test gated on `ORACLE_WORLDGEN=/tmp/wgN.trtl` that hashes the Rust
   grid and compares it with the dump hash.
4. Commit the pass; later passes build on it.

Passes share `Main.rand` and `GenVars`; the generator reseeds per pass, so the
RNG cursor must be part of the pass state, not a global afterthought.
