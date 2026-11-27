# FinalCleanup (worldgen pass 105)

Status: **unported**. Branch `port/worldgen-final-cleanup` has no code.
Base `/tmp/wg105-v2-a.trtl` (hash `57a9240b1b1e5a42` after the pass), RNG sidecar
`/tmp/wg105-a.rng` is post-pass, so this pass also needs a pre-pass RNG capture
from `/tmp/sv-rng` before a pass-only test is meaningful.

## Scope in `WorldGen.cs` (starting at line 22414)

For seed `oracle-1` the secret-seed flags are false, so the executed path is:

1. `Main.tileSolid[484] = false`.
2. `FillWallHolesInArea(0, 0, maxTilesX, worldSurface)`; this walks each column,
   finds gaps between walls, and flood-fills wall holes (`FillWallHolesInColumn`
   / `FillWallHolesInSpot`, line 9924).
3. One full-world pass `i, j` with:
   - sand/snow/silt/moss cleanup for types 53/112/234/224/123 over air near the
     surface, pulling a column down up to 10 tiles and ending in 397/398/399/147/1;
   - wall 187/216 liquid becomes lava 255;
   - type 137 slope/half-brick reset;
   - boulders (`TileID.Sets.Boulders`) 2x2 reframing, including type 484 -> 397
     when an altar (26) is above;
   - type 323 in liquid is killed;
   - dungeon walls force liquidType 0, 374 -> 373, type 56 killed;
   - type 314 clears liquid 15 above and 1 below;
   - type 332 copies itself below;
   - surface liquid cleanup between `beachDistance` and `maxTilesX - beachDistance`;
   - paintings get a wall from a neighbor;
   - `TileFrame(i, j)` on every tile.
4. Nine random dirt tiles become type 668 in a 3000-attempt loop over
   `x=50..max-50`, `y=50..max-200`, consuming `genRand` per attempt.

`TileFrame` is the hard part; see `gem_caves.rs` for the generation-time frame
helper and the Speleothems pass for moss frame handling. The pass-only test must
compare every v2 field, not just the legacy hash.
