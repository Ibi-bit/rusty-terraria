# WorldGen

Source: `~/terraria-oracle/src/Terraria1461/Terraria/WorldGen.cs` (1.4.6.1; at least 88,245 lines). Related files: `Terraria.WorldBuilding/WorldGenerator.cs`, `Terraria.WorldBuilding/GenVars.cs`, `Terraria.GameContent.Biomes/TerrainPass.cs`, `Terraria.GameContent.Biomes/JunglePass.cs`, `Terraria.ID/GenPassNameID.cs`, `Terraria.IO/WorldFileData.cs`, `Terraria.Utilities/UnifiedRandom.cs`.

## 1. Purpose and owned simulation state

`WorldGen` is a static utility class that does four jobs:

1. Drives world creation: `GenerateWorld` (line 11097), `AddPasses` (11536), `Reset` (11135), `clearWorld` (6877), `Finish` (22717).
2. Implements almost every legacy generation pass as a `WorldGenLegacyMethod` callback registered through `AddGenerationPass` (10082, 10087, 10092).
3. Owns the generation RNG alias `genRand => Main.rand` (4349) and the pass list through `_generator` (4271).
4. Mutates live world tiles at runtime: grass/infection spread, tree growth, plant growth, pots, statues, traps, housing checks, tile framing, chest placement, and falling objects.

State directly or indirectly owned by this class:

- **Tile world**: `Main.tile[x,y]` plus `Main.tileSolid`, `tileFrameImportant`, `tileMoss`, `wallDungeon`, `Main.chest`, `Main.npc`, `Main.item`, `Main.player`. These are not fields of `WorldGen`; they are globals it reads and writes.
- **World geometry**: `Main.maxTilesX/Y`, `Main.worldSurface`, `Main.rockLayer`, `Main.UnderworldLayer`; `GenVars.worldSurfaceLow/High`, `rockLayerLow/High`, `lavaLine`, `waterLine`, `remix*Layer*`.
- **Seed and world identity**: `Main.ActiveWorldFileData.Seed` / `SeedText`, `WorldGenParam_Evil`, `crimson`, `generatingRandomEvil`, all secret-seed flags.
- **Biome and structure anchors**: `GenVars.leftBeachEnd`, `rightBeachStart`, `jungleOriginX`, `snowOriginLeft/Right`, `dungeonGenVars`, `shimmerPosition`, `UndergroundDesert*`, `structures`, `landmassData`, `PyrX/PyrY`, `JChestX/Y`, `skyLake`, `floatingIslandHouse*`.
- **Counters and progression**: `tileCounts`, `totalEvil/Blood/Good/Solid`, `totalEvil2/...`, `tEvil/tBlood/tGood`, `totalX/totalD`, `shadowOrbCount`, `altarCount`, `spawnEye`, `spawnHardBoss`, `spawnMeteor`, `meteorShowerCount`, `AllowedToSpreadInfections`.
- **Generation control**: `_generator`, `Manifest`, `generatingWorld`, `isGeneratingOrLoadingWorld`, `generatingWorldOnThisThread`, `placingTraps`, `_transformingWorld`.
- **Runtime vegetation and housing scratch**: `grassSpread`, `heartPos/heartCount`, `treeShakeX/Y/numTreeShakes`, `roomTiles`, `_roomCheckStack`, `LastFoundHouse`, `roomCheckFailureReason`, `TownManager`.

It does not own player movement, NPC AI, projectile AI, or lighting.

## 2. Static and instance fields carrying simulation state

There are **169 `static ...;` field declarations** in `WorldGen.cs` (including nested classes), plus many `GenVars` statics. Only `SecretSeed._enabled` is a true instance field (`bool`, line 417); `WorldGen` itself is all-static.

“World” below means it must live in the single shared `World`/worldgen context. “Config” means startup/world metadata. “Transient” means pass-local or host-only and must not become durable `World` state.

### 2.1 Secret seeds and world options

| Symbol | Type | Lines | Port role |
|---|---|---|---|
| `SecretSeed.AllSecretSeeds` | `List<SecretSeed>` | 327 | Config |
| 39 `SecretSeed` registrations (`paintEverythingGray` ... `manySpiderCaves`) | `SecretSeed` | 329–403 | Config |
| `SecretSeed.activeSecretSeedCount` | `int` | 415 | Config/World |
| `SecretSeed._enabled` | `bool` | 417 | Config/World |
| `SecretSeed.paintEverythingGray...manySpiderCaves` | `SecretSeed` | 329–403 | Config |
| `SecretSeed.Variations.*` flags | `bool` | 45–305 | Config; derived from active seed count |
| `Skyblock.noAltars`, `noDungeon`, `noTemple`, `noHellstone`, `noFossils`, `noLifeCrystals`, `noHellforge`, `lowTiles` | `bool` | 3018–3032 | Config/pass-local |
| `Skyblock.hasTile` | `bool[TileID.Count]` | 3034 | Pass-local |
| `Skyblock.hasWall` | `bool[WallID.Count]` | 3036 | Pass-local |
| `Skyblock.currentActiveTiles` | `int` | 3038 | Pass-local |
| `Skyblock.denyAllGeneration`, `denySomeGeneration` | `bool` | 3084, 3086 | Config |
| `Skyblock.spawnSolidifier`, `spawnShimmerPool` | `bool` | 3052, 3068 | Config |

### 2.2 Ore tiers and static data tables

| Symbol | Type | Lines | Port role |
|---|---|---|---|
| `SavedOreTiers.Copper`, `Iron`, `Silver`, `Gold`, `Cobalt`, `Mythril`, `Adamantite` | `int` | 3221–3235 | World |
| `WorldGen.GoodPrefixIdsFor*` | `int[]` | 3732–3740 | Static data |
| `GrowTreeSettings.GemTree_*`, `VanityTree_*`, `Tree_Ash` | `GrowTreeSettings` | 3751–3850 | Static data |

### 2.3 Top-level world and generation state

| Symbol | Type | Lines | Port role |
|---|---|---|---|
| `TownManager` | `TownRoomManager` | 4024 | World/runtime |
| `Manifest` | `WorldManifest` | 4026 | Debug metadata; not simulation |
| `tileReframeCount` | `int` | 4028 | Transient |
| `treeBG1..treeBG4` | `int` | 4030–4036 | World metadata (visual) |
| `corruptBG`, `jungleBG`, `snowBG`, `hallowBG`, `crimsonBG`, `desertBG`, `oceanBG`, `mushroomBG`, `underworldBG` | `int` | 4038–4054 | World metadata (visual) |
| `oceanDistance`, `beachDistance`, `shimmerSafetyDistance` | `readonly int` | 4056–4060 | Constants |
| `crimson` | `bool` | 4062 | World |
| `generatingRandomEvil` | `bool` | 4064 | Config/transient |
| `tileCounts` | `int[TileID.Count]` | 4066 | World/runtime cache |
| `totalEvil`, `totalBlood`, `totalGood`, `totalSolid` | `int` | 4068–4074 | World/runtime cache |
| `totalEvil2`, `totalBlood2`, `totalGood2`, `totalSolid2` | `int` | 4076–4082 | World/runtime cache |
| `tEvil`, `tBlood`, `tGood` | `byte` | 4084–4088 | World |
| `totalX`, `totalD` | `int` | 4090–4092 | World/runtime cache |
| `_transformingWorld` | `int` | 4094 | Host/transient |
| `spawnEye`, `spawnHardBoss`, `spawnMeteor` | `bool`/`int` | 4096–4112 | World |
| `shadowOrbSmashed` | `bool` | 4102 | World |
| `shadowOrbCount`, `altarCount` | `int` | 4104–4106 | World |
| `builtHouseWithNoFurniture`, `builtHouseWithNoLight` | `bool` | 4108–4110 | World |
| `loadFailed`, `worldCleared`, `worldBackup`, `loadBackup` | `bool` | 4114–4120 | Host |
| `lastMaxTilesX`, `lastMaxTilesY` | `int` | 4122–4124 | Transient/load |
| `mergeUp`, `mergeDown`, `mergeLeft`, `mergeRight`, `stopDrops` | `bool` | 4126–4134 | Transient |
| `AllowedToSpreadInfections` | `bool` | 4136 | World/runtime |
| `statusText` | `string` | 4138 | Presentation |
| `destroyObject` | `bool` | 4140 | Transient |
| `npcSpawnDelay`, `npcSpawnPeriod`, `prioritizedTownNPCType`, `homelessSpawnTimeout` | `int` | 4142–4148 | World/runtime |
| `CountedTiles` | `Dictionary<Point,bool>` | 4156 | Pass-local |
| `lavaCount`, `iceCount`, `sandCount`, `rockCount`, `shroomCount` | `int` | 4158–4166 | World census scratch |
| `maxRoomTiles`, `maxRoomTilesForQuery`, `maxRoomSize` | `int` | 4168–4172 | Constants |
| `roomTiles` | `BitSet2D` | 4174 | Pass-local |
| `numRoomTiles`, `roomX1/X2/Y1/Y2` | `int` | 4176–4184 | Pass-local |
| `canSpawn`, `houseTile` | `bool`/`bool[TileID.Count]` | 4186–4188 | Pass-local |
| `bestX`, `bestY`, `hiScore` | `int` | 4190–4194 | Pass-local |
| `roomTorch`, `roomDoor`, `roomChair`, `roomTable`, `roomOccupied`, `roomEvil`, `roomHasStandingSpace`, `roomHasStinkbug`, `roomHasEchoStinkbug` | `bool` | 4196–4212 | Pass-local |
| `WorldGenParam_Evil` | `int` | 4214 | WorldConfig |
| `cactusWaterWidth`, `cactusWaterHeight`, `cactusWaterLimit` | `readonly int` | 4216–4220 | Constants |
| `mysticLogsEvent` | `MysticLogFairiesEvent` | 4222 | World/runtime |
| `LastFoundHouse` | `Point` | 4224 | Pass-local |
| `currentlyTryingToUseAlternateHousingSpot` | `bool` | 4226 | Pass-local |
| `sharedRoomX` | `int` | 4228 | Pass-local |
| `_roomCheckStack` | `Stack<Point>` | 4230 | Pass-local |
| `roomCheckFailureReason` | `TownNPCRoomCheckFailureReason` | 4232 | Pass-local |
| `meteorShowerCount` | `int` | 4234 | World |
| `generatingWorld` | `bool` | 4250 | Host/transient |
| `generatingWorldOnThisThread` | `[ThreadStatic] bool` | 4253 | Host/transient |
| `trapDiag` | `int[4,2]` | 4255 | Pass-local |
| `gem` | `bool[6]` | 4257 | Pass-local |
| `mossType` | `int[3]` | 4259 | Pass-local |
| `neonMossType` | `ushort` | 4261 | Pass-local |
| `tileCounterNum`, `tileCounterMax` | `int`/`int` | 4263–4265 | Pass-local |
| `tileCounterX`, `tileCounterY` | `int[20]` | 4267–4269 | Pass-local |
| `_generator` | `WorldGenerator` | 4271 | Transient |
| `SmallConsecutivesFound`, `SmallConsecutivesEliminated` | `int` | 4273–4275 | Pass-local |
| `remixWorldGen`, `everythingWorldGen`, `noTrapsWorldGen`, `drunkWorldGen`, `getGoodWorldGen`, `tenthAnniversaryWorldGen`, `dontStarveWorldGen`, `notTheBees`, `skyblockWorldGen`, `drunkWorldGenText`, `placingTraps` | `bool` | 4277–4297 | WorldConfig |
| `tileSolidBackup` | `bool[]` | 4299 | Transient backup |
| `_coatingColors` | `List<Color>` | 4303 | Pass-local/presentation |
| `catTailDistance` | `int` | 4305 | Constant |
| `TreeTops` | `TreeTopsInfo` | 4307 | World/presentation |
| `BackgroundsCache` | `BackgroundChangeFlashInfo` | 4309 | Presentation |
| `maxTreeShakes`, `numTreeShakes` | `int` | 4311–4313 | Runtime scratch |
| `treeShakeX`, `treeShakeY` | `int[500]` | 4315–4317 | Runtime scratch |
| `fossilBreak` | `bool` | 4319 | Pass-local |
| `ExploitDestroyQueue` | `Queue<Point>` | 4321 | Runtime |
| `hardModeWorldUpdates`, `growGrassUnderground`, `_isRainingBoulders` | `bool` | 4323–4327 | World/runtime |
| `_SpawnThunderStorm_SafeSpots` | `List<Rectangle>` | 4329 | Runtime scratch |
| `grassSpread` | `int` | 4333 | Pass-local/runtime |
| `heartPos` | `Point[100]` | 4335 | Pass-local |
| `heartCount` | `int` | 4337 | Pass-local |
| `bitStrip` | `Vertical64BitStrips` | 4343 | Pass-local |
| `_preventInfiniteRopeFraming` | `bool` | 4345 | Transient |
| `genRand` | `UnifiedRandom` property | 4349 | RNG alias; transient |
| `oceanLevel` | `double` property | 4351 | Derived |

### 2.4 `GenVars` state (same World context)

`GenVars` is a separate static class (`Terraria.WorldBuilding/GenVars.cs`) but is effectively the second half of worldgen state. Important members:

- `configuration` (`WorldGenConfiguration`), `structures` (`StructureMap`), `landmassData` (`List<LandmassData>`).
- Ore tiers: `copper`, `iron`, `silver`, `gold`, `copperBar`, `ironBar`, `silverBar`, `goldBar`.
- Geometry: `worldSurfaceLow/worldSurface/worldSurfaceHigh`, `rockLayerLow/rockLayer/rockLayerHigh`, `lavaLine`, `waterLine`, `snowTop/Bottom`, `snowOriginLeft/Right`, `leftBeachEnd`, `rightBeachStart`, `beach*`, `oceanWater*`, `evilBiome*`, `lakesBeachAvoidance`, `surfaceCavesBeachAvoidance*`.
- Biome/dungeon: `jungleOriginX`, `jungleMinX/MaxX`, `JungleX`, `jungleHut`, `dungeonGenVars`, `CurrentDungeon`, `dungeonBeachPadding`, `DualDungeon_AllowTrapGenerationInDungeon`.
- Structures: `PyrX/PyrY`, `numPyr`, `JChestX/Y`, `numJChests`, `skyLake`, `floatingIslandHouseX/Y/Style`, `mCaveX/Y`, `tunnelX`, `orePatchX`, `LakeX`, `larvaX/Y`, `shimmerPosition`.
- Flags: `worldSpawnHasBeenRandomized`, `notTheBeesAndForTheWorthyNoCelebration`, `noTrapsAndForTheWorthyNoCelebration`, `flipInfections`, `generatedShadowKey`, `generatedRamRune`, `gennedLivingMahoganyWands`.

`World` must own these. `configuration`/`structures` may be generation-lifetime only, but the resulting tile/biome state is durable.

## 3. RNG calls, order, and determinism

### 3.1 The important mechanism: per-pass reseeding

- `WorldGenerator.RunPass` sets `Main.rand = new UnifiedRandom(_seed)` at `WorldGenerator.cs:499` before every pass.
- `_seed` is the `int` passed to `new WorldGenerator(Main.ActiveWorldFileData.Seed, ...)` at `WorldGen.cs:11108`; field at `WorldGenerator.cs:388`.
- After the pass it records `RandNext = WorldGen.genRand.Next()` at `WorldGenerator.cs:515`.
- Therefore **RNG order across passes does not affect tile output**. Each pass starts a fresh stream from the same seed.
- **RNG order within one pass matters exactly**, because every draw advances the same `UnifiedRandom`.
- The pre-pass `WorldGen.Reset` runs on the same `Main.rand` stream before any pass and sets shared globals used by all passes. **That pre-pass order matters across passes**, but only through the values it leaves behind.

RNG type counts in `WorldGen.cs` (direct textual calls):

- `genRand.Next(...)`: at least **2,000** sites (grep cap reached; exact total unknown).
- `Main.rand.Next(...)`: **206** sites.
- `genRand.NextDouble()`: **61** sites.
- `genRand.NextFloat()`: **3** sites (7724, 22824, 33437).
- `NextBool`, `NextBytes`, `NextSeed`: **0**.
- `NextFromList`/`NextFromRectangle` helpers route through `Next` and therefore consume one or two `InternalSample()` calls.

`UnifiedRandom` (`Terraria.Utilities/UnifiedRandom.cs`) is a clone of .NET `Random`:

- `Next()` returns one `InternalSample()`.
- `Next(max)` returns `(int)(Sample() * max)`.
- `Next(min,max)` returns `(int)(Sample() * (max-min)) + min`.
- `NextDouble()` returns `Sample()`, with `Sample() = InternalSample() * 4.656612875245797E-10`.
- `NextFloat()` in `Utils.cs:1225` is `(float)NextDouble()`.
- Default constructor uses `Environment.TickCount` (`UnifiedRandom.cs:19`).

### 3.2 Ordered `WorldGen.Reset` RNG draws (pre-pass, order-sensitive)

`Reset` seeds `Main.rand = new UnifiedRandom(seed)` at `WorldGen.cs:11170`, then consumes it in this order:

1. `genRand.Next(5)` → `GenVars.jungleHut` (11193).
2. `genRand.Next(2)` → `GenVars.crimsonLeft` (11242).
3. `genRand.Next(list.Count)` five times → shuffle `hellChestItem` list (11278–11285). `list.Count` starts at 5, then 4, 3, 2, 1.
4. `genRand.Next(86400*2, 86400*3)` → `Main.slimeRainTime` (11287).
5. `genRand.Next(8640,86400)` → `Main.cloudBGActive` (11292).
6. `genRand.Next(2)` → copper tier (11301).
7. `genRand.Next(2)` → iron tier (11307, conditional on `!dontStarveWorldGen || drunkWorldGen`).
8. `genRand.Next(2)` → silver tier (11313).
9. `genRand.Next(2)` → gold tier (11319, conditional).
10. `genRand.Next(2)` → `crimson` (11332).
11. `genRand.Next(int.MaxValue)` → `Main.ActiveWorldFileData.WorldId` (11364).
12. `RandomizeTreeStyle()` (11365): tree positions/styles, `genRand.Next` per tree.
13. `RandomizeCaveBackgrounds()` (11366): cave back positions/styles, `genRand.Next` per style.
14. `RandomizeBackgrounds(genRand)` (11367): tree/corrupt/snow/hallow/crimson/desert/ocean/mushroom backgrounds.
15. `RandomizeMoonState(genRand)` (11368): `genRand.Next(9)`.
16. `genRand.Next(2)` → dungeon side (11371).
17. `genRand.Next(20,35)` or `Next(minValue,maxValue)` → jungle origin (11376–11402).
18. `genRand.Next(Main.maxTilesX)` then rejection loops → snow origin center (11405–11423).
19. `genRand.Next(50,90)` and `genRand.Next(20,40)` four times → snow width (11428–11446).
20. `genRand.Next(beachWidth)` → `GenVars.leftBeachEnd` (11447).
21. `genRand.Next(beachWidth)` → `GenVars.rightBeachStart` (11460).
22. `genRand.Next(...)` → `GenVars.CurrentDungeonGenVars.dungeonLocation` (11475 or 11479).
23. If dual dungeons: repeat 22 for dungeon 1 (11489/11493).

`RandomizeWeather` at 7718 also consumes `genRand.Next(10,200)`, `genRand.NextFloat()`, `genRand.Next(2)`; it is called from `Reset` at 11255.

### 3.3 Per-pass RNG order

Every pass is a separate stream. The ordered generation stages and their first direct `genRand` site are listed in the stage table below. Within a pass the order is source order; the first direct call is enough to anchor a port fixture. `TerrainPass` RNG is in `TerrainPass.cs`, not `WorldGen.cs`: first draws are `Next(90,110)` at line 63, `Next(90,110)` at 65, then feature selection `Next(0,5)` at 97, length `Next(5,40)` at 98, plateau width `Next(5,30)` at 101, center feature `Next(3)` at 107, surface offset helper calls at 115/296–398, rock-layer wobble `Next(0,3)`/`Next(-2,3)` at 149/151, water line `Next(-100,20)` at 214, lava line `Next(50,80)` at 215.

`Main.rand` is also called directly at 206 sites, sometimes mixed with `genRand` in the same pass (for example `WorldGen.cs:6443` and `6468`). Since `genRand` is the same object, those draws are part of the same per-pass order.

`genRand.NextFromList` sites: 1342, 2827, 9718, 17364, 17367, 20636, 20700, 60124, 60159, 60162, 60166.

### 3.4 Global generation stage table (109 `AddGenerationPass` sites)

Line numbers are the `AddGenerationPass` call sites. All callbacks after `AddPasses` are added unconditionally unless marked; most guard their body on `Skyblock.denyAllGeneration` / secret seeds.

| # | Pass (symbol) | Line | Notes |
|---:|---|---:|---|
| 1 | `TerrainPass` | 11538 | always |
| 2 | `JunglePass` | 11543 | inside `if (skyblockWorldGen)` + `if (!Skyblock.denyAllGeneration)`; effectively dead because `denyAllGeneration == skyblockWorldGen` |
| 3 | `GenPassNameID.Skyblock` | 11545 | only inside `if (skyblockWorldGen)` |
| 4 | `GenPassNameID.DunesAndPyramidLocations` | 11551 | Dunes/pyramids |
| 5 | `GenPassNameID.OceanSand` | 11614 | |
| 6 | `GenPassNameID.SandPatches` | 11723 | |
| 7 | `GenPassNameID.Tunnels` | 11754 | |
| 8 | `GenPassNameID.MountainCaves` | 11820 | |
| 9 | `GenPassNameID.DirtWallBackgrounds` | 11894 | |
| 10 | `GenPassNameID.RocksInDirt` | 11933 | |
| 11 | `GenPassNameID.DirtInRocks` | 11963 | |
| 12 | `GenPassNameID.Clay` | 11996 | |
| 13 | `GenPassNameID.SmallHoles` | 12045 | |
| 14 | `GenPassNameID.DirtLayerCaves` | 12105 | |
| 15 | `GenPassNameID.RockLayerCaves` | 12146 | |
| 16 | `GenPassNameID.SurfaceCaves` | 12202 | |
| 17 | `GenPassNameID.WavyCaves` | 12312 | |
| 18 | `GenPassNameID.IceBiome` | 12354 | disabled by dual dungeons |
| 19 | `GenPassNameID.Grass` | 12465 | |
| 20 | `JunglePass` | 12508 | normal path; inside `if (!Skyblock.denyAllGeneration)` |
| 21 | `GenPassNameID.MudCavesToJungleGrass` | 12510 | |
| 22 | `GenPassNameID.DesertBiome` | 12543 | disabled by dual dungeons |
| 23 | `GenPassNameID.GlowingMushroomPatches` | 12592 | |
| 24 | `GenPassNameID.Marble` | 12811 | |
| 25 | `GenPassNameID.Granite` | 12895 | |
| 26 | `GenPassNameID.FloatingIslands` | 12987 | |
| 27 | `GenPassNameID.DirtToMud` | 13183 | |
| 28 | `GenPassNameID.Silt` | 13203 | |
| 29 | `GenPassNameID.OresAndShinies` | 13244 | |
| 30 | `GenPassNameID.Webs` | 13670 | |
| 31 | `GenPassNameID.Underworld` | 13708 | |
| 32 | `GenPassNameID.CorruptionAndCrimson` | 13930 | disabled by dual dungeons |
| 33 | `GenPassNameID.Lakes` | 14624 | |
| 34 | `GenPassNameID.StoneToIceAndSiltPlusMudIntoSlush` | 14767 | |
| 35 | `DitherSnakePass` (`DualDungeonsDitherSnake`) | 14825 | only if `!Skyblock.denyAllGeneration && SecretSeed.dualDungeons.Enabled` |
| 36 | `GenPassNameID.Dungeon` | 14827 | |
| 37 | `GenPassNameID.MountainCaveOpenings` | 14943 | name string `"Mountain Caves"` |
| 38 | `GenPassNameID.BeachesAndOceanCleanup` | 14958 | |
| 39 | `GenPassNameID.Gems` | 15120 | |
| 40 | `GenPassNameID.GravitatingSandCleanup` | 15209 | |
| 41 | `GenPassNameID.OceanCaves` | 15239 | |
| 42 | `GenPassNameID.Shimmer` | 15267 | disabled by dual dungeons |
| 43 | `GenPassNameID.DirtWallCleanup` | 15321 | |
| 44 | `GenPassNameID.Pyramids` | 15437 | |
| 45 | `GenPassNameID.DirtRockWallRunner` | 15547 | |
| 46 | `GenPassNameID.LivingTrees` | 15562 | |
| 47 | `GenPassNameID.LivingTreeWalls` | 15803 | |
| 48 | `GenPassNameID.DemonAndCrimsonAltars` | 15836 | |
| 49 | `GenPassNameID.SurfaceWaterInJungle` | 15898 | |
| 50 | `GenPassNameID.LihzahrdTemple` | 15922 | disabled by dual dungeons |
| 51 | `GenPassNameID.Beehives` | 16016 | disabled by dual dungeons |
| 52 | `GenPassNameID.JungleShrines` | 16070 | disabled by dual dungeons |
| 53 | `GenPassNameID.SettleLiquids` | 16226 | |
| 54 | `GenPassNameID.RemoveSurfaceWaterAboveSand` | 16306 | |
| 55 | `GenPassNameID.Oasis` | 16338 | |
| 56 | `GenPassNameID.ShellPilesMarblePilesAndSpikePits` | 16364 | |
| 57 | `GenPassNameID.SmoothWorld` | 16518 | |
| 58 | `GenPassNameID.Waterfalls` | 16711 | |
| 59 | `GenPassNameID.FragileIceOverIceBiomeWater` | 16770 | |
| 60 | `GenPassNameID.CaveWallVariety` | 16800 | |
| 61 | `GenPassNameID.LifeCrystals` | 16861 | |
| 62 | `GenPassNameID.Statues` | 16961 | |
| 63 | `GenPassNameID.UndergroundHousesAndBuriedChests` | 17080 | |
| 64 | `GenPassNameID.SurfaceChests` | 17240 | |
| 65 | `GenPassNameID.ChestsInJungleShrines` | 17322 | disabled by dual dungeons |
| 66 | `GenPassNameID.UnderwaterChests` | 17357 | |
| 67 | `GenPassNameID.SpiderCaves` | 17469 | |
| 68 | `GenPassNameID.GemCaves` | 17542 | |
| 69 | `GenPassNameID.MossAndMossCaves` | 17587 | |
| 70 | `GenPassNameID.LihzahrdTemplePart2` | 17823 | disabled by dual dungeons |
| 71 | `GenPassNameID.CaveWallsInEnclosedSpaces` | 17833 | |
| 72 | `GenPassNameID.UndergroundJungleTrees` | 17966 | |
| 73 | `GenPassNameID.FloatingIslandHouses` | 17985 | |
| 74 | `GenPassNameID.QuickCleanup` | 18001 | |
| 75 | `GenPassNameID.PotsGraveyardsAndBoulderPiles` | 18122 | |
| 76 | `GenPassNameID.Hellforges` | 18315 | |
| 77 | `GenPassNameID.SpreadingGrassOnSurfaceSunflowersEvilsOnSurfaceAndLavaCleanup` | 18366 | |
| 78 | `GenPassNameID.SurfaceOreAndStone` | 18576 | |
| 79 | `GenPassNameID.FallenLogsAndWaterFeatures` | 18642 | |
| 80 | `GenPassNameID.Traps` | 18786 | |
| 81 | `GenPassNameID.Piles` | 18917 | |
| 82 | `GenPassNameID.SpawnPoint` | 19622 | |
| 83 | `GenPassNameID.SurfaceDirtWallsToGrassWalls` | 19751 | |
| 84 | `GenPassNameID.SpawnStarterNPCs` | 19847 | |
| 85 | `GenPassNameID.SunflowersPart2` | 20060 | |
| 86 | `GenPassNameID.Trees` | 20102 | |
| 87 | `GenPassNameID.AlchemyHerbs` | 20126 | |
| 88 | `GenPassNameID.DyePlants` | 20143 | |
| 89 | `GenPassNameID.WebsInSpiderCavesAndHoneyPlusSpeleothemsInBeehives` | 20157 | |
| 90 | `GenPassNameID.GrassPlantsEvilPlantsAndPumpkinsOnSurface` | 20226 | |
| 91 | `GenPassNameID.GlowingMushroomPlantsUndergroundAndJunglePlants` | 20284 | |
| 92 | `GenPassNameID.JunglePlantsPart2` | 20327 | |
| 93 | `GenPassNameID.Vines` | 20355 | |
| 94 | `GenPassNameID.Flowers` | 20609 | |
| 95 | `GenPassNameID.Mushrooms` | 20761 | |
| 96 | `GenPassNameID.ExposedGemsInIceBiome` | 20859 | |
| 97 | `GenPassNameID.ExposedGemsUnderground` | 20891 | |
| 98 | `GenPassNameID.LongMoss` | 20932 | |
| 99 | `GenPassNameID.DirtWallsIntoMudWallsInJungleAndJungleMinMax` | 20980 | |
| 100 | `GenPassNameID.BeeLarvaInBeehives` | 21035 | disabled by dual dungeons |
| 101 | `GenPassNameID.MicroBiomes` | 21068 | |
| 102 | `GenPassNameID.SettleLiquidsPart2AndNotTheBees` | 21423 | |
| 103 | `GenPassNameID.CactusPalmTreesAndCoral` | 21487 | |
| 104 | `GenPassNameID.TileCleanup` | 21699 | |
| 105 | `GenPassNameID.LihzahrdAltar` | 22130 | disabled by dual dungeons |
| 106 | `GenPassNameID.LilypadsCattailsBambooAndSeaweed` | 22162 | |
| 107 | `GenPassNameID.SpeleothemsAndGemTrees` | 22227 | |
| 108 | `GenPassNameID.BrokenTrapCleanup` | 22314 | |
| 109 | `GenPassNameID.FinalCleanup` | 22335 | |

Counts: **109 total call sites**, **106 normal-path passes** (remove `JunglePass`/`Skyblock` skyblock-only and conditional `DitherSnakePass`), **12 passes disabled for dual dungeons** at `DisablePassesForSpecialSeeds` (22691): `IceBiome`, `DesertBiome`, `Jungle`, `JungleShrines`, `ChestsInJungleShrines`, `Beehives`, `BeeLarvaInBeehives`, `LihzahrdTemple`, `LihzahrdTemplePart2`, `LihzahrdAltar`, `CorruptionAndCrimson`, `Shimmer`.

## 4. Wall-clock, `DateTime`, `Environment.TickCount`, frame-time reads

| Site | Line | Effect |
|---|---:|---|
| `WorldFileData.SetSeedToRandom` | `WorldFileData.cs:404` | `new UnifiedRandom().Next()` → `Environment.TickCount`; new random world seed is wall-clock dependent |
| `UnifiedRandom()` default | `UnifiedRandom.cs:19` | `Environment.TickCount` |
| `Main.checkXMas` | `Main.cs:13345` | `DateTime.Now`; called from `WorldGen.Reset` at 11266 |
| `Main.isHalloweenDateNow` | `Main.cs:13368` | `DateTime.Now`; used by `checkHalloween`/`SetSeedToRandomWithCurrentEvents` |
| `Main.checkHalloween` | `Main.cs:13384` | called from `WorldGen.Reset` at 11267 |
| `WorldFileData.SetSeedToRandomWithCurrentEvents` | `WorldFileData.cs:407` | date-dependent `pumpkinseason|` prefix |
| `WorldGen.initializeHardmode` | `WorldGen.cs:31883` | `new UnifiedRandom((int)DateTime.Now.Ticks)` only if `Main.rand == null` |
| `WorldGen` world-load loop | `WorldGen.cs:6773` | `Thread.Sleep(0)` |
| `WorldGen` traps pass | `WorldGen.cs:18905` | `Thread.Sleep(10)` for drunk-world progress pacing |
| `WorldGenerator.Controller.OnPaused` | `WorldGenerator.cs:119` | `Thread.Sleep(10)` |
| `WorldGenerator.RunPass` | `WorldGenerator.cs:498` | `Stopwatch.StartNew()`; duration only |
| `WorldGenerator.HashWorld` | `WorldGenerator.cs:523`/`549` | `Stopwatch` around hash; not simulation |
| `WorldGenerator` pause timing | `WorldGenerator.cs:141` | `MsSinceLastSnapshot()` uses recorded `DurationMs`, not a clock read |

Frame-time reads: none in `WorldGen.cs`. Rendering frame state is not consulted for generation.

## 5. XNA / FNA / rendering / audio / input dependencies

`WorldGen.cs` imports `Microsoft.Xna.Framework` at line 9.

### Needed by simulation

- `Point`, `Rectangle`, `Vector2`, `Color`, `Point16`, `Vector2D` for coordinates, bounds, geometry, and cavers.
- Math types only; no GPU, texture, or device access is needed by the generation algorithms.
- `Main.RunOnMainThread`, `Main.QueueMainThreadAction` are threading/host, not XNA.

### Presentation only

- `SoundEngine.PlaySound`, `SoundID` (522, 4539–4555, 6539/6549, 6867).
- `ChatHelper.BroadcastChatMessage`, `NetworkText`, `ChatColors` (4936, 5111, 5152, 5314, 5484, 6180, 6489).
- `Language.GetTextValue`, `Lang.gen[...]` progress/status messages.
- `UIWorldGenDebug` through `WorldGenerator` debug commands.
- `Main.Map`/`Main.mapReady`/map loading in `loadWorld`.
- `Main.MenuUI`, `UIWorldLoad` in `CreateNewWorld`.
- `Main.statusText`, `CaptureInterface`, `SoundEngine.StopTrackedSounds` in quit paths.
- `Texture2D`/font assets are not referenced directly in `WorldGen.cs`; only through presentation callers.

### Input

No direct keyboard/mouse/gamepad reads in `WorldGen.cs`. World-creation choice comes from UI callers (`UIWorldCreation`), then `WorldGenParam_Evil`, `Main.GameMode`, and `WorldFileData`.

## 6. External callers and callees

### Callers crossing into `WorldGen`

- `Terraria.IO/WorldFile.cs:705` — `WorldGen.GenerateWorld(Main.AutogenProgress)` for autogenerated worlds.
- `Terraria/WorldFile.cs` load path sets `isGeneratingOrLoadingWorld` and `loadFailed`.
- `Terraria/WorldGen.cs:6537` — `worldGenCallback`; called from `CreateNewWorld`.
- `Terraria/WorldGen.cs:6553` — `CreateNewWorld`; callers at `UIWorldCreation.cs:1001`, `QuickLoad.cs:223`, `Main.cs:5736`, `Main.cs:49453`.
- `Terraria.WorldBuilding/WorldUtils.cs:135` — `DebugRegen`.
- `Terraria.WorldBuilding/WorldGenerator.cs:281` — `TryReset`.
- `Terraria.WorldBuilding/WorldGenSnapshot.cs:378` — `Restore`.
- `Terraria/Main.cs:18346` — `WorldGen.UpdateWorld()` in the main update.
- Runtime mutation callers: `Wiring.cs`, `Player.cs`, `Projectile.cs`, `NPC.cs`, `Liquid.cs`, `Collision.cs`, `DelegateMethods.cs`, `Mount.cs`, `Minecart.cs`, `WorldItem.cs`, `MessageBuffer.cs`.

### Callees crossing out of `WorldGen`

- Generation orchestration: `WorldGenerator`, `PassLegacy`, `GenPass`, `GenerationProgress`, `GameConfiguration`, `WorldGenConfiguration`.
- Pass implementations: `TerrainPass`, `JunglePass`, `DitherSnakePass`, `DungeonCrawler`, `DungeonUtils`, `StructureMap`, `WorldUtils`.
- World/tile: `Main.tile`, `Tile`, `TileID`, `WallID`, `Framing`, `TileObject`, `Chest`, `Sign`, `TileEntity`.
- Entities: `NPC.NewNPC`, `Item.NewItem`, `Projectile.NewProjectile`, `Player`, `Main.npc`, `Main.item`, `Main.chest`.
- Liquids: `Liquid`, `LiquidBuffer`, `Liquid.LiquidCheck`, `Liquid.ReInit`, `Liquid.UpdateLiquid`.
- Runtime/presentation: `SoundEngine`, `ChatHelper`, `Language`, `Main.RunOnMainThread`, `Main.QueueMainThreadAction`, `WorldFile`, `WorldFileData`, `WorldGenSnapshot`, `UnifiedRandom`, `Crc32`.

## 7. Update order within the tick

### Generation tick / pass loop

`WorldGen.GenerateWorld` (11097):

1. Set `generatingWorld`, `isGeneratingOrLoadingWorld`, `generatingWorldOnThisThread`.
2. Load `GenVars.configuration` from `Terraria.GameContent.WorldBuilding.Configuration.json`; run `Hooks.ProcessWorldGenConfig`.
3. Construct `_generator = new WorldGenerator(seed, configuration, progress, controller)`.
4. `clearWorld()` (6877): reset tiles, chests, NPC progression, liquids, map, weather, counters, backups.
5. `Reset()` (11135): seed `Main.rand`, set world options, seed `GenVars`, choose ore tiers/evil/world ID/backgrounds/dungeon/jungle/snow/beaches.
6. `AddPasses()` (11536) in the exact order of the table above.
7. `DisablePassesForSpecialSeeds(_generator._passes)` (11112).
8. `_generator.GenerateWorld()` (11113).
9. `Finish()` (11114).
10. Finally clear flags and restore temporary `Main.tileSolid` state.

`WorldGenerator.GenerateWorld` (`WorldGenerator.cs:421`):

1. `_controller.SetGenerator(this)`.
2. Set total pass weight and `CurrentGenerationProgress`.
3. Loop:
   - abort if `QueuedAbort`;
   - pause if `Paused` (calls `OnPaused`, `Thread.Sleep(10)`);
   - lock `_controlLock`, choose `_passes[PassResults.Count]`;
   - `PassResults.Add(RunPass(_currentPass))`;
   - `_controller.OnPassCompleted()` (hash/snapshot/pause checks).
4. Trace results and clear current controller/progress.

`WorldGenerator.RunPass` (`WorldGenerator.cs:488`):

1. If `!pass.Enabled`, return `GenPassResult { Name, Skipped=true }` with no RNG reset and no draw.
2. Start `Stopwatch`.
3. **Reset `Main.rand = new UnifiedRandom(_seed)`** at line 499.
4. `progress.Start(pass.Weight)`.
5. `pass.Apply(progress, configuration.GetPassConfiguration(pass.Name))`.
6. `progress.End()`.
7. Assert `Liquid.numLiquid == 0 && LiquidBuffer.numLiquidBuffer == 0`.
8. Record `DurationMs` and `RandNext = WorldGen.genRand.Next()` at line 515.

### Runtime `WorldGen.UpdateWorld` (72263)

This is the live-world update, not generation:

1. Return immediately if `isGeneratingOrLoadingWorld`.
2. Set `hardModeWorldUpdates` from `Main.hardMode` or remix/getGood condition; set `AllowedToSpreadInfections` from creative power.
3. `Wiring.UpdateMech()`.
4. `TileEntity.PerformUpdates()`.
5. `UpdateLunarApocalypse()`.
6. If not multiplayer client: increment `totalD`; every 30 ticks `CountTiles(totalX)` and advance `totalX` across world width.
7. Liquid update every other tick (`Liquid.skipCount`), wrapped in `Main.SwapRandom("UpdateLiquid")`.
8. `SpawnStormLightning()`.
9. `GetWorldUpdateRate()`; if zero, return.
10. Decrement `homelessSpawnTimeout`; set `npcSpawnPeriod`; `UpdatePrioritizedTownNPC()`; `CheckForHousesNearAPlayer()`.
11. Surface random updates: `PlantAlch`, rain/liquid placement, `UpdateWorld_OvergroundTile` for `maxTilesX*maxTilesY*3e-5*rate` iterations.
12. Remix branch: underground+overground updates for `maxTilesX*maxTilesY*2.5e-5*rate`; normal branch: underground for `1.5e-5*rate`.
13. `SpawnFallingObjects()`.

## 8. Smallest deterministic worldgen slice, and dumps it needs

### Slice

Port these in order, no other pass:

1. **`UnifiedRandom`** bit-exact (`Terraria.Utilities/UnifiedRandom.cs`): `SetSeed`, `InternalSample`, `Sample`, `Next`, `NextDouble`, `NextFloat` cast.
2. **`WorldFileData.TranslateSeed`** (`WorldFileData.cs:389`): numeric `abs`, `int.MinValue → int.MaxValue`, otherwise `Crc32.Calculate`.
3. **`WorldGen.Reset` prefix through beaches**: enough to populate `leftBeachEnd`, `rightBeachStart`, `WorldGenParam_Evil`, `crimson`, `GenVars` ore tiers, dungeon side/location, jungle/snow origins. For the first test, recorded `leftBeachEnd/rightBeachStart` values may replace this prefix; the prefix can be ported next.
4. **`TerrainPass.ApplyPass`** (`Terraria.GameContent.Biomes/TerrainPass.cs:56`) plus `FillColumn` (246), `GenerateWorldSurfaceOffset` (293), `RetargetSurfaceHistory` (403).
5. **Minimal `World`**: `maxTilesX/Y`, `tile[x,y]` with `active`, `type`, `frameX`, `frameY`, `wall`, `liquid`, `liquidType`; `worldSurface`, `rockLayer`, `UnderworldLayer`; `GenVars.worldSurfaceLow/High`, `rockLayerLow/High`, `lavaLine`, `waterLine`.

This slice is deterministic because it uses only seed-derived reset values and the per-pass RNG. It produces a bare surface/dirt/stone world with no caves, walls, ores, chests, or biomes. That is intentional: it is the first falsifiable slice.

### Dumps needed

Record these per case:

- Header: seed text, numeric seed, world size, `Main.GameMode`, `WorldGenParam_Evil`, all secret-seed flags, `WorldGeneratorVersion`.
- After `WorldGen.Reset` (before any pass): `GenVars.leftBeachEnd`, `rightBeachStart`, `jungleOriginX`, `snowOriginLeft/Right`, `CurrentDungeonGenVars.dungeonSide/location`, `SavedOreTiers.*`, `GenVars.copper/iron/silver/gold`, `crimson`, `Main.ActiveWorldFileData.WorldId`.
- After `TerrainPass`: `Main.worldSurface`, `Main.rockLayer`, `GenVars.worldSurfaceLow/worldSurface/worldSurfaceHigh`, `GenVars.rockLayerLow/rockLayer/rockLayerHigh`, `GenVars.lavaLine`, `GenVars.waterLine`.
- Tiles: exact `active`, `type`, `frameX`, `frameY` for all `x,y`; print a stable per-column hash and a whole-world hash. `TerrainPass` does not write walls/liquid, so those should remain zero.
- RNG: `GenPassResult.RandNext` after the pass (a single `Next()`), plus raw `UnifiedRandom` outputs for seeds 0, 1, -1, 12345, 2147483647 for unit verification.
- Optional oracle debug: `GenPassResult.Name`, `Skipped`, `DurationMs` must not be compared for determinism; only `RandNext` and tile hash.

Verification plan: first compare `UnifiedRandom` outputs; then compare Reset state; then compare `TerrainPass` column hashes; then whole-world hash. Do not compare `DurationMs`, `statusText`, or progress text.

## 9. Risks

- **`GenVars` is hidden global state.** It is not reset per pass and carries inter-pass decisions (`structures`, dungeon location, jungle/snow bounds, shimmer, ore tiers, chest coordinates). It must be in the same `World`/worldgen context, not a static singleton.
- **`WorldGen` statics are mutated by other classes.** 85 assignment sites outside `WorldGen.cs` were found, including `Main.cs` (`WorldGenParam_Evil`, `crimson`, `spawnEye`, `spawnMeteor`, `prioritizedTownNPCType`), `MessageBuffer.cs` (`crimson`, `shadowOrbSmashed`, `tGood/tEvil/tBlood`), `WorldFile.cs` (load/save of most progression flags, `Manifest`, `isGeneratingOrLoadingWorld`), `Player.cs` (`spawnEye`), and snapshot/debug code. The single `World` struct must own these or they will desync.
- **`Main.rand` aliasing.** `genRand => Main.rand`; `WorldGenerator.RunPass` replaces `Main.rand` per pass. If runtime code uses `Main.rand` concurrently, or another class swaps it, generation becomes nondeterministic. Isolate generation RNG and restore runtime RNG after generation.
- **Per-pass reseeding changes the port design.** Do not implement one continuous RNG for the whole world. Each pass starts from the root seed. A missing/extra draw in pass N affects only pass N; a missing draw in `Reset` affects all passes.
- **Wall-clock contamination.** `Main.checkXMas`/`checkHalloween` run in `Reset`; `SetSeedToRandomWithCurrentEvents` prepends `pumpkinseason|` by date; `initializeHardmode` falls back to `DateTime.Now.Ticks`. Explicit seed still passes through date-dependent flags. Freeze the clock or patch these in the harness.
- **Hash implementation.** `WorldGenerator.HashWorld` uses `TileSnapshot.TileStruct.GetHashCode()`, which is `_i0 ^ _i1 ^ _i2` over explicitly laid-out little-endian packed fields, not .NET's default object hash. Port the packing exactly. `FastParallel.For` writes per-column hashes and reduces in index order, so the parallel hash is deterministic, but any port that changes reduction order or field layout will diverge.
- **Float/double order.** `TerrainPass` and cave runners mix `double`, `float`, `Math.Sqrt`, `Math.Pow`, `%`, casts, and `Vector2`; operation order and precision affect surface heights and cave shapes. Disable FMA and compare with tolerance only where the dump format allows.
- **`Main.TileFrameSeed` / GUID randomness.** `Main.TileFrameSeed` is seeded from `Guid.NewGuid().GetHashCode()`. It is runtime visual randomness, but if tile frames enter dumps it is a nondeterminism source. Keep it out of worldgen dumps.
- **Background thread / main thread races.** `CreateNewWorld` uses `Task.Factory.StartNew`; `TransformWorldOnBackgroundThread` uses `Interlocked` and background tasks. Generation assumes a single writer to `Main.tile`; porting with threads without the same locks will race.
- **Platform-specific code.** `Task`, `Thread.Sleep`, `Interlocked`, `File`/`BinaryReader`, `Console`, `ReLogic` threading, and `Microsoft.Xna.Framework` types. The generation math is platform-neutral; the host, debug UI, map, audio, and localization are not.
- **`DisablePassesForSpecialSeeds` seed-dependent enablement.** The manifest must record `Skipped` for every pass; comparing only tile hashes can hide a pass-enablement mismatch.
- **Skyblock guard is redundant/confusing.** `Skyblock.denyAllGeneration => skyblockWorldGen` (3084), while the skyblock-only `JunglePass` is guarded by `!Skyblock.denyAllGeneration` (11541). That branch is effectively unreachable; do not port it as a reachable path.
- **`clearWorld` touches far more than tiles.** It resets NPC progression, creative powers, map, weather, banners, pressure plates, town manager, liquid, and more. A `World` port that only clears tiles will fail the first full-world comparison. Start the minimal slice with a deliberately reduced clear, then grow it.
