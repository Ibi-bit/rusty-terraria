# Worldgen snapshots

Worldgen is ported pass by pass. The oracle can stop after any pass and export
the tile grid, so a worker never needs to port all 107 passes at once.

## Generate a snapshot

```sh
cd /tmp/sv
TERRARIA_DIR=~/.local/share/Steam/steamapps/common/Terraria \
  mono bin/Debug/net40/TerrariaServer.exe -oracle -nogns \
  -seed oracle-1 -worldgen-seed oracle-1 \
  -worldgen-stop 1 -tiles /tmp/wg1.trtl -rng-out /tmp/wg1.rng
```

`-rng-out` writes the `WorldGen.genRand` state after the stop point:
`inext` on the first line, then the 56 `SeedArray` ints. Use it to replay
passes that depend on the RNG cursor.

The harness script does the same without spelling out the flags:

```sh
./scripts/run-oracle.sh /tmp/wg1 --worldgen-stop=1
# /tmp/wg1/tiles.trtl and /tmp/wg1/rng.txt
```

`-worldgen-seed` is required. Without it the oracle generates a random world
even though `-seed` is fixed. Pass `-seed oracle-1` as well; it seeds the
in-memory RNG that some passes use before the per-pass reseed. `CRC32("oracle-1")
= 1144809147` drives `WorldGen.Reset` and the per-pass RNG.

`-worldgen-stop N` runs the first N passes and prints the pass name and tile
hash. `-tiles` writes the 4200x1200 TRTL grid. TRTL v2 records carry the full
tile state: `frameX`, `frameY`, `slope`, `halfBrick`, `inActive` and
`liquidType`. The Rust loader still reads v1 snapshots, but passes that branch
on frames or liquid type (the Dungeon) need a v2 base. Snapshots are
deterministic:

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
| 20 | Glowing Mushroom Patches | `6285df724adb99dd` |
| 21 | Marble | `8b675a55e598b102` |
| 22 | Granite | `bae908379c46a6fe` |
| 23 | Floating Islands | `7aa1c00168113cc9` |
| 24 | Dirt To Mud | `164c46c1cadbb347` |
| 25 | Silt | `50223e6f50beb6d7` |
| 26 | Ores And Shinies | `215074197d5bb719` |
| 27 | Webs | `29541d5d8700f570` |
| 28 | Underworld | `5a5c156eb035b8a5` |
| 29 | Corruption And Crimson | `3e655b77c737fd46` |
| 30 | Lakes | `36f712924ac362ec` |
| 31 | Stone To Ice | `883e13cc1a289e44` |
| 32 | Dual Dungeons Dither Snake (skipped for oracle-1) | — |
| 33 | Dungeon | `21c93a41c3b0e4c0` |
| 34 | Mountain Cave Openings | `54a1dae8fa7ceb97` |
| 35 | Beaches And Ocean Cleanup | `692151fa763fd63e` |
| 36 | Gems | `2c1defd71688aaea` |
| 37 | Gravitating Sand Cleanup | `64d0b82ff5d9697c` |
| 38 | Ocean Caves | `39552c99c20f7544` |
| 39 | Shimmer | `1d787d1e7f9ba9dd` |
| 40 | Dirt Wall Cleanup | `57dcf5a9900fa9dd` |
| 41 | Pyramids (no-op for oracle-1) | `57dcf5a9900fa9dd` |
| 42 | Dirt Rock Wall Runner | `10e44b3a6573a9dd` |
| 43 | Living Trees | `25bdf3b9759a5615` |
| 44 | Living Tree Walls | `13a3016dc4e45615` |
| 45 | Demon And Crimson Altars | `4581ed46a17637b1` |
| 46 | Surface Water In Jungle | `d5e3f3801b7637b1` |
| 47 | Lihzahrd Temple | `82189889def193fa` |
| 48 | Beehives | `66f2fd337371efa5` |
| 49 | Jungle Shrines | `73347fc97235a46f` |
| 50 | Settle Liquids | `fd95021654e5bbd4` |
| 51 | Remove Surface Water Above Sand | `2105f63852e5bbd4` |
| 52 | Oasis | `78f65bbc38b55e1a` |
| 53 | Shell Piles Marble Piles And Spike Pits | `b3f9384830888598` |
| 54 | Smooth World | `31c2cfbead53fc09` |
| 55 | Waterfalls | `31c2cfbead53fc09` (v2 frames differ) |
| 56 | Fragile Ice Over Ice Biome Water | `836482592999ac42` |
| 57 | Cave Wall Variety | `14f1ea48d4e3ac42` |
| 58 | Life Crystals | `61c53704434c8f60` |
| 59 | Statues | `5366bb83845835ff` |
| 60 | Underground Houses And Buried Chests | `b6809c149fd86e86` |
| 61 | Surface Chests | `7817537a7ad97ec0` |
| 62 | Chests In Jungle Shrines | `c0b2552776a02448` |
| 63 | Water Chests | `652f468b8fd98a02` |
| 64 | Spider Caves | `7694d4ace9766480` |
| 65 | Gem Caves | `781318170d807c26` |
| 66 | Moss And Moss Caves | `d9eecc4d4fe469fe` |

Rows 63-66 use v2 snapshots; row 55 has the same legacy hash as row 54 but different v2 frames.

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
