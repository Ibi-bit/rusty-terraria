# SettleLiquidsPart2 (worldgen pass 98)

Status: **not mergeable**. Branch `port/worldgen-settle-liquids-2`, commit
`55ccbff`. The pass runs and restores the recorded pre-pass RNG, but its output
still differs from `/tmp/wg99-v2-a.trtl`:

- 34 body differences (active/type/wall/liquidType)
- 4,285 liquid cells differ in amount, max delta 92

Recorded fixtures: base `/tmp/wg98-v2-a.trtl` (hash `44741a5eeaf8719f`), target
`/tmp/wg99-v2-a.trtl` (`ece01427044449ef`), pre-pass RNG `/tmp/wg98-start.rng`.
The stop-point sidecar `/tmp/wg98-a.rng` is post-pass and is not usable here.

## What is already right

`apply_pass` matches the C# structure: `Liquid.worldGenTilesIgnoreWater(true)`,
`QuickWater(3)`, `WaterCheck`, ten `UpdateLiquid`/`WaterCheck` cycles with
`quickSettle`, then `ClearPendingLiquid`.

The replay has a seed-scoped workaround that kills pots (type 28) adjacent to
lava, which removes the first pot body diff. That is not the real C# mechanism.

## Real mechanism to port

C# kills liquid-sensitive tiles in `Liquid.AddWater` (`Liquid.cs` around 1192):
after the cell is queued, if the tile is active it calls
`TileObjectData.CheckLavaDeath` / `CheckWaterDeath` and `WorldGen.KillTile`.
Pots have `Main.tileLavaDeath[28] = true` (`Main.cs:8359`).

The remaining body differences are downstream of flow: C# moves transient lava
through active containers, the port does not. A blanket "kill if adjacent to
lava/water" sweep is wrong; it over-kills type 51 webs and plants that C# keeps.

## Next step

Port `AddWater`'s death block exactly and make `QuickWater`/`UpdateLiquid` write
transient liquid into active non-solid tiles. Then remove the pot workaround.
Compare all v2 fields; the test currently allows liquid amount drift, which must
be tightened before merging.
