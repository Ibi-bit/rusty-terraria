# worldgen Dungeon: the placement stack is still not the pass

Retried after `ac32329` (`port(placement): add door, chest, platform and chair
placement`). That stack can now write a closed door, a 2x2 chest, a platform
and a 1x2 chair with v2 frames, but the Dungeon pass still cannot be replayed.
The blocker is no longer the four object types; it is the dungeon subsystem
itself plus the general `TileObjectData`/framing path.

Recordings used:

| role | path | hash |
|---|---|---|
| base (after Slush) | `/tmp/wg32v2-a.trtl` | `883e13cc1a289e44` |
| target (after Dungeon) | `/tmp/wg33v2-a.trtl` | `21c93a41c3b0e4c0` |

Seed `1144809147`, 4200x1200. The target differs from the base in 139,215
tiles in the box `(377..1085, 138..948)`, so this is the full dungeon, not a
small entrance-only edit. New active types include 41 (brick, 85,513 cells),
481 (cracked brick, 7,268), 48 (spike, 2,112), 19 (platform, 586), 91 (window,
369), 240/241/242 (dungeon furniture, 462), 10 (door, 102), 21 (chest, 68),
15 (chair, 38), plus walls and liquids. `placement.rs` only handles types
10/15/19/21 and only writes their object frames.

## Where the pass stops

The Dungeon pass is not a tile loop; it is an orchestration layer:

```
Dungeon pass (WorldGen.cs:14827)
  DungeonCrawler.SetupDungeonData
  DungeonCrawler.SetupDungeonDataVariables
  DungeonCrawler.MakeDungeon
    LegacyDungeonLayoutProvider.ProvideLayout   (99 lines)
      LegacyDungeonRoom.GenerateRoom            (309 lines)
      LegacyDungeonHall.GenerateHall            (881 lines)
    DomeDungeonEntrance.GenerateEntrance        (565 lines)
    DungeonGlobalEarlyDualDungeonFeatures       (662 lines)
    DungeonGlobalSpikes                         (247 lines)
    DungeonGlobalDoors                          (366 lines)
    DungeonGlobalWallVariants                   (128 lines)
    DungeonGlobalPlatforms                      (220 lines)
    DungeonGlobalBiomeChests                    (181 lines)
    DungeonGlobalBookshelves                    (209 lines)
    DungeonGlobalBasicChests                     (35 lines)
    DungeonGlobalLights                         (212 lines)
    DungeonGlobalTraps                          (156 lines)
    DungeonGlobalGroundFurniture                (875 lines)
    DungeonGlobalPaintings                      (457 lines)
    DungeonGlobalBanners                        (106 lines)
    DungeonGlobalLateDualDungeonFeatures        (197 lines)
```

None of those files exist under `crates/terraria/src`; `grep -ri dungeon
crates/terraria/src` finds only IDs and unrelated pass comments. The first
tile write is not `PlaceTile` at all: `LegacyDungeonRoom.LegacyRoom`
(`Terraria.GameContent.Generation.Dungeon.Rooms/LegacyDungeonRoom.cs:226`)
calls `DungeonUtils.ChangeTileType` / `ChangeWallType` directly, and the
entrance and global features then use `WorldUtils.Gen`, `TileRunner`,
`AddBuriedChest`, `placeTrap` and `PlaceObject`.

The setup path also has RNG that the existing Dunes pass deliberately throws
away (`crates/terraria/src/worldgen/dunes.rs:18-22`: "The dungeon's own values
do not affect tiles"). That comment was true only until this pass was ported.
For this seed those draws select the Blue style (`brickTileType 41`,
`brickWallType 7`, cracked `481`) and the Dome entrance, and their values are
needed by every room, hall and feature.

## Next smallest missing helper

If the work continues as a stack, the next self-contained unit is not a
`PlaceObject` variant. It is `DungeonUtils::ChangeTileType` /
`ChangeWallType` (16 lines together) in
`Terraria.GameContent.Generation.Dungeon/DungeonUtils.cs:1613`, together with
the `DungeonBounds` / `DungeonData` state that `LegacyDungeonRoom.LegacyRoom`
needs. After that the smallest missing *shared* helper is `WorldUtils.Gen`
with `Shapes.Circle` and `Actions.SetTile`/`SetWall`, which the Dome entrance
uses at `DomeDungeonEntrance.cs:103,284,285,296,299,304`. Porting any one of
these alone is a stub: it cannot be reached until `SetupDungeonDataVariables`,
`LegacyDungeonLayoutProvider`, `LegacyDungeonRoom` and `LegacyDungeonHall`
exist, and those in turn need the general `TileObjectData`/`TileFrameImportant`
tables for the furniture above.

## Smallest failing input

* seed `1144809147`, `4200x1200`
* base `/tmp/wg32v2-a.trtl` (`883e13cc1a289e44`)
* expected `/tmp/wg33v2-a.trtl` (`21c93a41c3b0e4c0`)
* no Rust `dungeon::apply_pass` exists. A pass-only replay that calls the
  current `placement::place_tile` stack cannot even reach the first room:
  there is no `DungeonData`, no layout, and the tile diff is 139,215 cells.

No module/test wiring was added. A `dungeon` module that cannot produce the
layout, walls, liquids and framing would be a partial branch, which the task
rules treat as worse than no branch.
