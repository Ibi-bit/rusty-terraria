# worldgen Dungeon: the pass is an orchestration layer over the WorldGen tile stack

TRTL v2 removes the earlier snapshot blocker: `/tmp/wg32v2-a.trtl`
(`883e13cc1a289e44`) and `/tmp/wg33v2-a.trtl` (`21c93a41c3b0e4c0`) carry
`frameX`, `frameY`, `slope`, `halfBrick`, `inActive` and `liquidType`, and the
Dungeon `GenVars` remain derivable from the seed (Blue style, Dome entrance,
`dungeonLocation = 728`). Nothing in the recording is missing now.

The blocker is composition. The 104 `Dungeon*` files do not place the dungeon
tiles; they orchestrate the legacy runtime helpers in `WorldGen.cs`. A
pass-only replay has to reproduce every call, including frame data, so the
task expands from one pass module to the shared tile-mutation and framing
stack:

* `WorldGen.PlaceTile` (`WorldGen.cs:59939-60911`, ~970 lines) is called 52
  times by the dungeon files. It branches on `Collision.EmptyTile`,
  `Main.tileSolid`, `Main.tileMoss`, `TileID.Sets.*`, liquids and
  `TileObjectData` before writing frames.
* `PlaceObject`/`Place4x2`/`Place3x2`/`Place1x2Top`/`PlaceChand`/`PlacePot`/
  `PlaceSmallPile`/`AddBuriedChest`/`placeTrap`/`TileRunner` are all in
  `WorldGen.cs`; e.g. `AddBuriedChest` (`36293`) consumes loot RNG,
  `placeTrap` (`8870`) reads `Tile.lava()`, and `TileRunner` (`77820`) carves
  with its own RNG.
* Those helpers call `TileFrameImportant` (`86473-87689`, ~1.2k lines) and
  `TileObjectData`, the data-driven multi-tile framing tables. v2 compares
  frames, so this is not optional.
* The executed Dome entrance is itself built with the `WorldUtils` shape/action
  framework, not direct writes: `DomeDungeonEntrance.cs:103,284,285,296,299,304`
  call `WorldUtils.Gen` with `Shapes.Circle`/`Shapes.Slime` and
  `Actions.Clear`/`SetTile`/`SetWall`/`SetTilePaint`/`SetWallPaint`/
  `UpdateBounds` plus `Modifiers.*`. That framework lives in
  `Terraria.WorldBuilding` and is shared by many passes; it is not ported.
* The default style/entrance data also pulls on `ItemID.Sets`
  `DerivedPlacementDetails` and `Utils.Lerp/WrappedLerp`.

This is a separate, shared port (collision + placement + framing + the
WorldBuilding shape/action engine), not the Dungeon module: it touches core
`WorldGen` used by every later pass, which the task rules put out of scope
("port only the module named"). The dungeon subsystem itself is ~19,000 C#
lines across 104 files (plus the WorldGen and WorldBuilding helpers), far
beyond one pass.

## Smallest failing input

* seed `1144809147`, `4200x1200`
* base `/tmp/wg32v2-a.trtl` (`883e13cc1a289e44`)
* expected `/tmp/wg33v2-a.trtl` (`21c93a41c3b0e4c0`)
* first unported call in the executed path: after the layout, entrance and
  `CalculatePlatformsAndDoors`, `DungeonGlobalDoors` reaches
  `WorldGen.PlaceTile(num16, num17, 10, mute: true, forced: false, -1, style)`
  (`Features/DungeonGlobalDoors.cs:218`). Replaying it needs
  `PlaceObject`/`TileObjectData`/`TileFrameImportant` to produce the door's
  `frameX`/`frameY`; the base snapshot has no door there to copy. The same
  applies to every chest, bookshelf, light, trap and furniture call after it.

## Suggested split

1. Port the shared `WorldGen` tile stack: `PlaceTile`, `PlaceObject`,
   `TileObjectData`, `TileFrameImportant`, `SquareTileFrame`, `AddBuriedChest`,
   `placeTrap`, `TileRunner`, and the `ItemID.Sets.DerivedPlacementDetails`
   table.
2. Then port `DungeonCrawler`/`DungeonUtils`/`LegacyDungeonRoom`/
   `LegacyDungeonHall`/`LegacyEntranceDungeonHall`/`DomeDungeonEntrance` and
   the 14 global features for style 0.
3. Replay only Dungeon on the v2 base and compare all ten fields.

No module/chain wiring was added: a `dungeon::apply_pass` that cannot place
doors/chests/furniture would be a partial branch, and the rules treat that as
worse than no branch.
