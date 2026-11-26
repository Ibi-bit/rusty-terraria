# Main.cs — port map

Source: `~/terraria-oracle/src/Terraria1461/Terraria/Main.cs` (1.4.6.1, ILSpy).
`public class Main : Game` at line 87; 68,000+ lines. This is the global hub: it owns
the world arrays, the clock/weather/invasion state machines, the RNG registry, and the
per-tick dispatch. Player/NPC/projectile/worldgen behaviour lives in those classes.

Convention: "World" means the single Rust `World` struct required by PLAN.md. A field
marked World must move there; ✘ means it must not (init table, asset, UI, or transient).

Line numbers are from the 1.4.6.1 decompile and will drift if the file is regenerated.

---

## 1. Purpose and simulation states it owns

`Main` is both the XNA `Game` entry point and Terraria's global namespace. The parts that
matter to a deterministic port:

1. **World identity and shape** — world pixel bounds, tile dimensions, surface/rock
   elevations, spawn and dungeon points.
2. **Entity storage** — fixed-size arrays for players, NPCs, projectiles, world items,
   dust, gore, combat text, chests, signs, rain, stars. Simulation is index-order loops
   over these arrays, so array sizes and iteration bounds are part of behaviour.
3. **World clock** — `time`, `dayTime`, `dayRate`, `moonPhase`, day/night transitions,
   sundial/moondial cooldowns, fast-forward flags.
4. **Weather and events** — rain, slime rain, wind, clouds, blood/pumpkin/snow moon,
   eclipse, meteor spawn and meteor shower, invasions, travelling/homeless NPC spawn rolls.
5. **RNG routing** — a global `rand` plus a per-subsystem RNG registry (`_rngs`) keyed by
   string, swapped around each simulation subsystem. This is the existing determinism
   seam and the most important thing to reproduce.
6. **Tick orchestration** — fixed-step accumulator, pause gates, sub-tick order, and the
   `dayRate` multiplier that repeats weather work and scales clock/event rolls.
7. **Net role** — `netMode`, `myPlayer`, `ServerSideCharacter` decide which systems run.

It does **not** own: tile collision rules (`Collision`), tile/wall property tables
(initialised once in `Initialize_TileAndNPCData*`), lighting (`Lighting`), boss AI (`NPC`),
item use (`Player`/`Item`), or world generation (`WorldGen`).

The game itself already declares which fields it considers gameplay state in
`Main.AddGameplaySnapshotComponents()` (line 6468) via `StateSnapshot.Gameplay.Add*`
(6468–6586). That list is the best available specification of "simulation state" and should
be the seed for the `World` struct: `_gameUpdateCount`, `_rngs`, `checkForSpawns`,
`windSpeedCurrent`, `weatherCounter`, `windCounter`, `extremeWindCounter`, `pumpkinMoon`,
`snowMoon`, `eclipseLight`, `slimeRain`, `slimeRainKillCount`, `oldMaxRaining`,
`cloudBGActive`, `ladyBugRainBoost`, `coinRain`, `slimeWarningTime`, the `invasion*`
display fields, `sittingManager`, `sleepingManager`, `BestiaryTracker`.

---

## 2. Static and instance fields that carry simulation state

`Main` has several hundred `public static` declarations (lines 233–2300 are almost all
fields). The tables below are the ones that carry per-world mutable state or feed
simulation. Everything not listed is UI, assets, settings, diagnostics, or audio.

### 2.1 World geometry and identity → World

| Field | Type | Line | Notes |
|---|---|---|---|
| `leftWorld` | `float` | 1087 | 0 |
| `rightWorld` | `float` | 1089 | default 134400 |
| `topWorld` | `float` | 1091 | 0 |
| `bottomWorld` | `float` | 1093 | default 38400 |
| `maxTilesX` | `int` | 1095 | default 8401; shortened by `WorldGen.SetWorldSize` |
| `maxTilesY` | `int` | 1097 | default 2401 |
| `maxSectionsX` | `int` | 1103 | `maxTilesX / 200` |
| `maxSectionsY` | `int` | 1105 | `maxTilesY / 150` |
| `worldSurface` | `double` | 1267 | tile row |
| `rockLayer` | `double` | 1269 | tile row |
| `spawnTileX` | `int` | 1841 | |
| `spawnTileY` | `int` | 1843 | |
| `dungeonX` | `int` | 1215 | |
| `dungeonY` | `int` | 1217 | |
| `ActiveWorldFileData` | `WorldFileData` | 1992 | seed, WorldId, GameMode, path |
| `worldName` | `string` | 1257 | |
| `worldID` | `int` (property) | 2911 | delegates to `ActiveWorldFileData.WorldId` |

`Main.tile` is allocated **once** at static-init size from the default large world:
`new Tile[maxTilesX, maxTilesY]` = 8401 × 2401 (line 1715). `WorldGen.SetWorldSize`
(WorldGen.cs 6518) only lowers `maxTilesX/Y`; no `Main.tile = new ...` exists in the
source tree. The Rust `World` should therefore keep a fixed max-sized tile buffer and
separate active dimensions, or reallocate explicitly and prove equivalence.

### 2.2 Tile/wall storage and lookup tables

| Field | Type | Line | World? |
|---|---|---|---|
| `tile` | `Tile[,]` | 1715 | World |
| `wallFrame` | `byte[WallID.Count]` | 1701 | World (frame counters) |
| `wallFrameCounter` | `byte[WallID.Count]` | 1703 | World |
| `tileLighted` | `bool[TileID.Count]` | 1465 | ✘ init table |
| `tileMergeDirt` | `bool[TileID.Count]` | 1467 | ✘ |
| `tileCut` | `bool[TileID.Count]` | 1469 | ✘ |
| `tileBlockLight` | `bool[TileID.Count]` | 1497 | ✘ table, but **mutated per tick** at 66956/66960 |
| `tileSolid` | `bool[TileID.Count]` | 1507 | ✘ table, but **mutated per tick** at 17991/18037 |
| `tileNoAttach` | `bool[TileID.Count]` | 1523 | ✘ |
| `tileFrameImportant` | `bool[TileID.Count]` | 1531 | ✘ |
| `wallLight` | `bool[WallID.Count]` | 1481 | ✘ |

The lookup tables are initialised in `Initialize_TileAndNPCData1/2` (8677, 7044) and are
process-global. `tileSolid[379]` and `tileBlockLight[718]` are toggled inside the tick, so
they are effectively extra world state and must not be shared across multiple `World`
instances in one Rust process.

### 2.3 Entity arrays (all World)

| Field | Type | Line | Capacity / loop bound |
|---|---|---|---|
| `player` | `Player[256]` | 1835 | loop `< 255` |
| `npc` | `NPC[]` | 1725 | `maxNPCs + 1`, loop `< maxNPCs` |
| `projectile` | `Projectile[1001]` | 1731 | loop `< 1000` |
| `item` | `WorldItem[401]` | 1721 | loop `< 400` |
| `dust` | `Dust[6001]` | 1717 | update handles 6000 |
| `gore` | `Gore[601]` | 1727 | loop `< 600` |
| `rain` | `Rain[maxRain + 1]` | 1729 | `maxRain = 750` (1149) |
| `star` | `Star[400]` | 1719 | `numStars` (1351) |
| `combatText` | `CombatText[100]` | 1733 | |
| `chest` | `Chest[8000]` | 1735 | |
| `sign` | `Sign[32000]` | 1737 | |
| `itemFrame` / `itemFrameCounter` | `int[401]` | 1739/1741 | World |
| `timeItemSlotCannotBeReusedFor` | `int[401]` | 1723 | World |
| `numStars` | `int` | 1351 | World |
| `maxNPCs` | `readonly int` | 1133 | init constant, not World |

Array padding is deliberate: one spare element at the end (and index 0 unused for some
types). Preserve exact lengths and loop bounds; shortening an array changes null/active
behaviour when the game writes the sentinel slot.

### 2.4 Clock → World

| Field | Type | Line |
|---|---|---|
| `time` | `double` | 1279 (init 13500.0) |
| `dayTime` | `bool` | 1277 (init true) |
| `dayRate` | `int` | 755 |
| `desiredWorldTilesUpdateRate` | `int` | 757 |
| `moonPhase` | `int` | 1283 |
| `moonType` | `int` | 1433 |
| `timeForVisualEffects` | `double` | 1281 |
| `sundialCooldown` | `int` | 2272 |
| `moondialCooldown` | `int` | 2276 |
| `fastForwardTimeToDawn` | `bool` | 2270 |
| `fastForwardTimeToDusk` | `bool` | 2274 |
| `GlobalTimerPaused` | `bool` | 420 |
| `GlobalTimeWrappedHourly` | `float` | 418 (presentation) |
| `EverLastingTicker` | `ulong` | 422 |
| `_gameUpdateCount` | `uint` | 941 |
| `GameUpdateCount` | `uint` (property) | 2897 |
| `_sessionRngSeed` | `readonly int` | 1397 (wall clock) |

Day length is 54000 ticks, night 32400 (`dayLength` 1273, `nightLength` 1275).

### 2.5 Weather and sky events → World

| Field | Type | Line |
|---|---|---|
| `raining` | `bool` | 1305 |
| `rainTime` | `int` | 1303 |
| `maxRaining` | `float` | 1299 |
| `oldMaxRaining` | `float` | 1301 |
| `cloudAlpha` | `float` | 1297 |
| `cloudBGActive` | `float` | 633 |
| `cloudBGAlpha` | `float` | 631 |
| `coinRain` | `int` | 1307 |
| `slimeRain` | `bool` | 1161 |
| `slimeRainTime` | `double` | 1159 |
| `slimeRainKillCount` | `int` | 1163 |
| `slimeWarningTime` | `int` | 1151 |
| `ladyBugRainBoost` | `int` | 2658 |
| `numClouds` | `int` | 1359 |
| `numCloudsTemp` | `int` | 1361 |
| `windSpeedCurrent` | `float` | 1363 |
| `windSpeedTarget` | `float` | 1365 |
| `windCounter` | `int` | 1367 |
| `extremeWindCounter` | `int` | 1369 |
| `weatherCounter` | `int` | 1357 |
| `bloodMoon` | `bool` | 1291 |
| `pumpkinMoon` | `bool` | 1293 |
| `snowMoon` | `bool` | 1295 |
| `eclipse` | `bool` | 1309 |
| `eclipseLight` | `float` | 1311 |
| `checkForSpawns` | `int` | 1313 |
| `atmo` | `float` | 2616 (sky, visual) |
| `lightning` | `float` | 2600 |
| `thunderDelay` | `int` | 2606 (private) |

`IsItRaining` (2711) is `cloudAlpha > 0`; `IsRainingForever` (3179) is
`rainTime >= 5184000`. Both are derived, not state.

### 2.6 Invasion → World

`invasionType` 2016, `invasionX` 2018 (`double`), `invasionSize` 2020,
`invasionDelay` 2022, `invasionWarn` 2024, `invasionSizeStart` 2026,
`invasionProgressNearInvasion` 2028, `invasionProgressMode` 2030,
`invasionProgressIcon` 2032, `invasionProgress` 2034, `invasionProgressMax` 2036,
`invasionProgressWave` 2038, `invasionProgressDisplayLeft` 2040,
`invasionProgressAlpha` 2042 (`float`).

### 2.7 Progression and seed flags → World

`hardMode` 1013, `afterPartyOfDoom` 1011, and the seed booleans: `drunkWorld` 333,
`getGoodWorld` 335, `tenthAnniversaryWorld` 337, `dontStarveWorld` 339,
`notTheBeesWorld` 341, `remixWorld` 343, `noTrapsWorld` 345, `zenithWorld` 347,
`skyblockWorld` 349, `vampireSeed` 351, `infectedSeed` 353, `teamBasedSpawnsSeed` 355,
`dualDungeonsSeed` 357, `moreLightningSeed` 359, `noLightningSeed` 361,
`noSpidersSeed` 363. `expertMode`/`masterMode` are derived properties (2812/2814) from
`Difficulty` (2816) over `ActiveWorldFileData.GameMode` plus the Journey slider override
`_gameModeDifficultyOverride` (365, set in `UpdateCreativeGameModeOverride` 17527).

### 2.8 RNG and tick counters → World

| Field | Type | Line | World? |
|---|---|---|---|
| `rand` | `UnifiedRandom` | 1392 | World (but `[ThreadStatic]`) |
| `_rngs` | `Dictionary<string,UnifiedRandom>` | 1395 | World (`[ThreadStatic]`) |
| `_sessionRngSeed` | `readonly int` | 1397 | World (must be injected) |
| `UnpausedUpdateSeed` | `ulong` | 2848 | World |
| `TileFrameSeed` | `ulong` | 426 | World (Guid today) |
| `_drawRand` | `UnifiedRandom` | 1936 | presentation; exact use **unknown** |
| `CurrentFrameFlags.*` | int/bool | 89–103 | World (derived per tick) |

### 2.9 Net and player identity → World

`netMode` 2072, `myPlayer` 1833, `ServerSideCharacter` 410, `dedServ` 1223,
`LocalPlayer` (property) 2952, `clientPlayer` 2060, `PendingPlayer` 1988,
`maxNetPlayers` 1115.

### 2.10 Instance fields carrying simulation state

`Main` is a singleton (`instance` 301). `Main` instance fields are mostly UI. A few are
touched by simulation:
`waterfallManager` (406), `sittingManager`/`sleepingManager` (created 6711/6712),
`_gameUpdateCount` is static, `mouseNPCIndex`/`mouseNPCType` (835/837) are input-derived
selection state used by world interaction, and `_pendingCharacterSelect` (400) is UI.
Mark `waterfallManager`, `sittingManager`, `sleepingManager` World; the rest presentation.

---

## 3. RNG calls

### 3.1 Mechanism

- `Main.rand` (1392) is `[ThreadStatic]`. Created from `DateTime.Now.Ticks` if null
  (Main 6704/5419, and lazily in Dust 83, Gore 1376, Netplay 325/685, Item 502/41858,
  Player 55791, WorldGen 31883).
- `Main._rngs` (1395) is `[ThreadStatic] Dictionary<string, UnifiedRandom>`.
  `Main.SwapRandom(string key)` (3339) creates a stream as
  `new UnifiedRandom(_sessionRngSeed ^ key.GetHashCode())` (3347), swaps it into
  `Main.rand`, and restores on dispose (`RandomSwap` 105–122). Each simulation subsystem
  therefore has an independent stream, seeded once per process.
- `_sessionRngSeed` is `DateTime.Now.Ticks` (1397) — a wall-clock read that the harness
  must replace.
- `ResetWindCounter` (60290) uses a **separate** RNG: `FastRandom.CreateWithRandomSeed()`
  (60292), whose seed is `Guid.NewGuid().GetHashCode()`
  (`Terraria.Utilities/FastRandom.cs` 37–40). Not visible as `Main.rand`.
- `WorldGen` replaces `Main.rand` with the world seed during generation
  (WorldGen 6557) and in `WorldGen` setup (11170).

### 3.2 Simulation-relevant call sites

All of these run with `Main.rand` bound to the named `SwapRandom` stream.

**`UpdateTime` (66616), key `"UpdateTime"` — 8 sites.**
66676 `ChangeRain` roll; 66707 `StartRain`; 66711 `StartRain`; 66715 `StartRain`;
66740 `StartSlimeRain`; 66822 `SpawnTravelNPC`; 66854 `SpawnHomelessNPC`;
66922 deerclops spawn (`rand.Next(4)`). 66707/66711/66715 are an else-if chain.

**`UpdateTime_StartNight` (67009), same key — 7 sites.**
67029 meteor `Next(50)`; 67068 eye `Next(maxValue)`; 67085 mech `Next(10)`;
67099 `Next(2)`; 67101 `Next(3)+1`; 67109 `Next(3)+1` inside a loop of up to 1000
iterations (draw count is unbounded by a fixed constant); 67137 blood moon
`Next(maxValue2)`.

**`UpdateTime_StartDay` (67164), same key — 6 sites.**
67219 eclipse `Next(20)`; 67251 goblins `Next(3)`; 67256 hardmode goblins (`Next(60)` or
`Next(30)`); 67261 pirates (`Next(60)` or `Next(30)`).

**`HandleMeteorFall` (67268), same key — 1 site.** 67296 `Next(3)`.

**`AnglerQuestSwap` (3890), called from StartDay, same key — 1 site.** 3903
`Next(anglerQuestItemNetIDs.Length)`. `anglerQuest` is saved world state.

**`StartRain` (66436) — 18 sites.** 66450 coinRain `Next(75,151)`;
66456 `Next(num3*8, 86400)`; 66457 `Next(3)`; 66459 `Next(0,num3)`;
66461 `Next(4)`; 66463; 66465 `Next(5)`; 66467; 66469 `Next(6)`; 66471;
66473 `Next(7)`; 66475; 66477 `Next(8)`; 66479; 66482 `Next(2)`;
66486 `Next(3)`; 66490 `Next(4)`; 66494 `Next(5)`.
Also `Player.GetPlayerWithHighestLuck().RollLuck(range)` at 66445 consumes a
player-owned RNG — see the Player report; do not double-count it here.

**`ChangeRain` (66506) — 3 sites, 2 draws each.** 66515, 66519, 66523 branch on
`cloudBGActive`/`numClouds`; each evaluates `rand.Next(3)` then one range draw.

**`StartSlimeRain` (66536) — 1 site.** 66561 `Next(32400,54000)`.

### 3.3 Global-`rand` calls that still mutate saved state

These run **outside** any `SwapRandom` (from `DoUpdate`), so they share the process-global
`rand` and interleave with presentation draws.

**`updateCloudLayer` (13401) — 4 sites.** 13420, 13422, 13442, 13444, 13452 (five `Next`
calls across four branches). Writes `cloudBGActive`, which is snapshotted and changes rain
odds.

**`UpdateWeather` (60329) — 40 sites, called `dayRate` times per tick (17461–17464).**
- thunder/lightning: 60341, 60410, 60413, 60421.
- wind: 60475, 60477, 60479, 60481, 60485, 60495, 60497, 60500, 60504, 60507, 60509,
  60513, 60521, 60525, 60529, 60536. Writes `windSpeedTarget`, `windCounter`,
  `extremeWindCounter`.
- clouds: 60550, 60552, 60554, 60556, 60558, 60560, 60562, 60564, 60566, 60568, 60570,
  60572, 60574, 60576, 60590. Writes `numCloudsTemp`/`numClouds`.
- weather counter block: 60610, 60612, 60614, 60618, 60630 (only when
  `weatherCounter <= 0`; resets it to `Next(3600,10800)`).
- `ResetWindCounter` (60290) FastRandom draws at 60293 and 60296.

**`NewLightning` (60300) — 7 sites.** 60304, 60306, 60308, 60310, 60314,
60317, 60318. Visual lightning state only; no saved field except `thunderDelay`
(not snapshotted).

**`snowing` (13255) — 6+ per emitted dust particle**, loop bounded by `cloudAlpha`
(13280): 13288, 13292, 13293, 13298, 13300, 13302, 13304, 13308. Presentation
(`dust`), but consumes global `rand`.

**`AnimateTiles_CritterCages` (13742)** — many `Next(30,900)` / `Next(3)` / `Next(7)` per
cage per tick (13753 onward). Presentation; consumes global `rand`.

**Other global draws:** 17492 and 17493 (shooting star, deep underground), 6636
(`SetTitle`, boulder logo), 11134/11135/11137 (`PostContentLoadInitialize`: `moonType`,
`windSpeedCurrent`, `numClouds`), 6708 (`lo`), 5422 (console title).

### 3.4 Draw-order effect

- Sim systems are isolated *if and only if* the `SwapRandom` keys and per-key seeds are
  reproduced. Within a key, every conditional branch and loop that draws is behaviour.
- Global `rand` order matters across: `updateCloudLayer` → `UpdateWeather` (×`dayRate`) →
  `UnpausedUpdateSeed`/`Ambience`/`snowing`/`Sandstorm` → star draw → `DoUpdateInWorld`.
  Because `dayRate` multiplies `UpdateWeather`, the global stream advances `dayRate` times
  faster while time is accelerated.
- `UnpausedUpdateSeed = Utils.RandomNextSeed(UnpausedUpdateSeed)` (17465) is a
  deterministic PRNG chain, but it is *advanced* per tick; if any consumer keys on it, the
  order of advance matters.
- Presentation draws interleaved earlier in `DoUpdate` (`AnimateTiles` 17383, critter
  cages 13742, backgrounds) shift the global stream even though they touch no saved state.

Exhaustive counts for menu/audio/animation paths are **unknown**; they were not audited
because they cannot enter the dump. There are hundreds of `rand.` occurrences in the file
overall.

---

## 4. Wall-clock, DateTime, Environment.TickCount, frame-time reads

| Line | Call | Impact |
|---|---|---|
| 1397 | `DateTime.Now.Ticks` → `_sessionRngSeed` | **Simulation**: seeds every `SwapRandom` stream. Must be injected/patched. |
| 6704 | `new UnifiedRandom((int)DateTime.Now.Ticks)` | **Simulation** before harness patch: global `rand` seed. |
| 5419 | `rand = new UnifiedRandom()` | Time-seeded by default ctor. |
| 4699 | `new UnifiedRandom((int)DateTime.Now.Ticks).Next(3)` | Title music style; presentation. |
| 13347 | `DateTime.Now` in `checkXMas` | Sets `xMas`, which gates seasonal content/drops. **Date is simulation input** on Dec 15–31. |
| 13370 | `DateTime.Now` in `isHalloweenDateNow` | Sets `halloween`, feeds `checkHalloween` at 13384. **Simulation input** Oct 10–Nov 1. |
| 57254, 57475 | `DateTime.Now - lastDeathTime` | Chat/UI death timer; presentation. |
| 424, 17064 | `GameTime gameTimeCache` | Tick timestamp storage. |
| 17239–17263 | `UpdateTimeAccumulator`, `gameTime.ElapsedGameTime`, `TARGET_FRAME_TIME` | Fixed-step accumulator. The port must drive one logical tick per `TARGET_FRAME_TIME`, not wall time. |
| 741, 17153–17226 | `fpsTimer.ElapsedMilliseconds` | Auto graphics quality / FPS. Presentation, but `gfxQuality` changes `maxDustToDraw`, `Liquid.cycles`, `Liquid.curMaxLiquid`, `LegacyLighting.RenderPhases` (17300–17345) — those are **simulation-adjacent** and must become fixed. |
| 979, 19983/19995 | `saveTime.ElapsedMilliseconds` | Autosave interval. Not sim. |
| 5942–6001 | `Stopwatch` + `Thread.Sleep` | Dedicated-server loop pacing. Replace with fixed loop. |
| 63325 | `Stopwatch.GetTimestamp()` | Draw timestamp. |
| 63533 | `draw` stopwatch | Map draw budget. |
| 17145, 63650 | `ThreadUtilities.HighPrecisionSleep` | Debug options. |

`Environment.TickCount` does **not** appear in `Main.cs` (grep of the file). It may be
used by other classes; not audited here.

---

## 5. XNA/FNA/rendering/audio/input dependencies

`using` block: `Microsoft.Xna.Framework` (19), `.Graphics` (20), `.Input` (21),
`ReLogic.*` (24–31), `SDL3` (32), `System.Windows.Forms` (17), `System.Drawing` (6).

### Needed by simulation (or by dump layout)

| Dependency | Why |
|---|---|
| `Microsoft.Xna.Framework.Vector2` | Position/velocity in `Player`, `NPC`, `Projectile`, `Item`, `Dust`, `Gore`; `screenPosition`, `MouseWorld` (2861). |
| `Point` | `MaxWorldViewSize` (763), cursor/tile conversions. |
| `Rectangle` | Hitboxes, `GetAreaToLight`, effect rects. |
| `Color` | `tileColor` (1265), `teamColor` (1271), `MouseBorderColor` (279). Keep as packed RGBA; no renderer needed. |
| `GameTime` | Only as the fixed-step carrier; replace with tick counter. |
| `Utils`, `UnifiedRandom`, `FastRandom` | RNG and clamp/lerp helpers used by sim. |

### Presentation only

`GraphicsDeviceManager` (963), `SpriteBatch` (965), `SpriteDrawBuffer` (967),
`TileBatch` (969), `RenderTarget2D` (`skyTarget` 865, `screenTarget` 867), `Effect` /
`Asset<Effect>` (430–436), `Texture2D`, `SamplerState` (973), `RasterizerState` (567),
`BasicDebugDrawer` (971), `ReLogic.Graphics`, `ReLogic.Content`, `ReLogic.Peripherals.RGB`,
`SoundEngine`/`IAudioSystem` (1451), `KeyboardState`/`oldKeyState` (981/983),
`MouseState` via `PlayerInput`, `SDL3`, `System.Windows.Forms`, all P/Invoke (`User32`,
`kernel32` 3322–3332), `Process`/`ProcessPriorityClass` (5221), registry, file dialogs.
`mouseX`/`mouseY` (605/607), `lastMouseX/Y` (609/611), `mouseLeft/Right` (619/621) are
input state that *does* feed world interaction; in the port they come from the recorded
input script, not from XNA.

Rendering that mutates state must be quarantined:
`LiquidRenderer.Instance.Update` (17276) writes liquid draw data;
`Lighting.LightTiles` (60365/60371) is called from `UpdateWeather` (weather lightning) and
writes the light map; `Filters.Scene` / `Overlays.Scene` (17274/17275) are pure visual.

---

## 6. External callers and callees crossing major classes

`Main` is referenced by essentially every class (1,560 `.cs` files). The important edges:

### 6.1 Writers into `Main` statics from other classes

| Class / line | Writes |
|---|---|
| `MessageBuffer.cs` 504–515 | `time`, `dayTime`, `bloodMoon`, `moonPhase`, `maxTilesX/Y`, `spawnTileX/Y`, `worldSurface`, `rockLayer` on world-info packet |
| `MessageBuffer.cs` 558–565 | `maxRaining`, `raining`, `hardMode` |
| `MessageBuffer.cs` 704, 1345–1346, 2882–2885 | `windSpeedCurrent`, `dayTime`/`time`, `bloodMoon`/`moonPhase` |
| `WorldGen.cs` 6497–6535 | world bounds/`maxTilesX/Y` (`setWorldSize`, `SetWorldSize`) |
| `WorldGen.cs` 6557, 11170 | `Main.rand = new UnifiedRandom(seed)` |
| `WorldGen.cs` 1868/1894/6964–6992/7721 | `raining`, `hardMode`, `maxRaining`, `checkForSpawns`, `windSpeedCurrent` |
| `WorldGen.cs` 72297 | wraps `Liquid.UpdateLiquid()` in `SwapRandom("UpdateLiquid")` |
| `Player.cs` 44445–44448 | `bloodMoon`, `moonPhase` (shell phone / debug) |
| `Netplay.cs` 323/683/749, `Cloud.cs` 43 | lazy `Main.rand`, `windSpeedCurrent = windSpeedTarget` |
| `Dust.cs` 81–83, `Gore.cs` 1374, `Item.cs` 500/41856, `Player.cs` 55789 | lazy `Main.rand` construction |
| `NetMessage.cs` 284 | `maxRaining` |

### 6.2 Callees from the tick

| Callee | Line |
|---|---|
| `Player.Update` | 18078 |
| `NPC.RevengeManager.Update` | 17996 |
| `NPC.SpawnNPC` | 18127 |
| `NPC.UpdateNPC` | 18190 |
| `Gore.Update` | 18220 |
| `Projectile.Update` | 18245 |
| `WorldItem.UpdateItem` | 18269 |
| `Dust.UpdateDust` | 18293 |
| `CombatText.UpdateCombatText`, `PopupText.UpdateItemText` | 18315–18316 |
| `PressurePlateHelper.Update` | 18003 |
| `LeashedEntity.UpdateEntities` | 18027 |
| `WorldGen.UpdateWorld` | 18346 |
| `UpdateInvasion` (local) | 18347 |
| `Chest.UpdateChestFrames` | 18048 |
| `LiquidRenderer.Instance.Update` | 17276 |
| `Lighting.LightTiles` | 60365, 60371 |
| `Netplay.UpdateInMainThread` | 17128 |
| `SkyManager.Instance.Update` | 17372 |
| `Filters.Scene.Update`, `Overlays.Scene.Update` | 17274–17275 |
| `Rain.MakeRain` | 17455 |
| `Sandstorm.EmitDust` | 17480 |
| `Star.UpdateStars`, `Cloud.UpdateClouds` | 17486–17487 |
| `AmbienceServer.Update` | 17449 |
| `RecordReplay.RecordOrReplayInput` | 17967 |
| `Liquid.UpdateLiquid` (via `WorldGen.UpdateWorld`) | WorldGen 72299 |

### 6.3 Readers of the main state families

- `Main.time` / `Main.dayTime`: `Utils.cs` 772–776 (day/night light), `Star.cs` 245–249,
  `Chest.cs` 1418–1427, `SceneState.cs` 116–118, `WorldItem.cs` 656, `Main` draw code.
- `Main.tile` / `Main.maxTilesX/Y`: `NetMessage.cs` (many), `Wiring.cs` 261,
  `Gore.cs` 267–277, `Framing.cs` 328–436, `Minecart.cs` 631, `Mount.cs` 3221,
  `WorldGen`, `Collision`, `Lighting`, `Player`, `NPC`, `Projectile`.
- `Main.netMode`: `NetMessage`, `Wiring`, `Dust`, `Animation`, `Player`, `NPC`,
  `WorldGen` — the universal branch. Single-player port can fix `netMode = 0`.
- Entity arrays: their owning classes and all collision/AI code.
- `Main.rand`: every class that spawns dust/gore/items; the lazy-init sites are listed in
  6.1.

---

## 7. Update order within the tick

`Update` (17007) → `DoUpdate` (17061) → `DoUpdateInWorld` (17964) →
`DoUpdateInWorld_Inner` (17982).

### 7.1 `DoUpdate` (per frame, before simulation)

1. 17065 splash early return.
2. 17076 `GlobalTimeWrappedHourly` (skipped when `GlobalTimerPaused`).
3. 17080 `UpdateCreativeGameModeOverride`; 17081 `UpdateWorldPreparationState`.
4. 17087 `DelayedProcesses`.
5. 17128 `Netplay.UpdateInMainThread`; 17142 `UpdateSettingUnlocks`;
   17147 `NPC.UpdateProtectedSpawnSlots`.
6. 17178 autosave (`DoUpdate_AutoSave`).
7. 17272 `UpdateUIStates`; 17274 `Filters.Scene.Update`; 17275 `Overlays.Scene.Update`;
   17276 `LiquidRenderer.Instance.Update`; 17277 `UpdateAudio`.
8. 17285 backgrounds; 17286 `Animation.UpdateAll`; 17300–17345 `gfxQuality`-driven
   dust/liquid/lighting budgets; 17383 `AnimateTiles`; 17384 item icons.
9. 17391 input; 17392 chat; 17395 `timeForVisualEffects`; 17410 `EverLastingTicker++`.
10. 17418 `UpdateWindyDayState` (music flags only).
11. 17453 `Rain.MakeRain`; 17459 `updateCloudLayer`; 17461–17464
    `UpdateWeather` repeated `dayRate` times.
12. 17465 `UnpausedUpdateSeed = Utils.RandomNextSeed(...)`; 17466 `Ambience`;
    17471 `snowing`; 17480 `Sandstorm.EmitDust`; 17486–17487 `Star`/`Cloud`.
13. 17509 `PortalHelper.UpdatePortalPoints`; 17511 gate
    `ShouldUpdateEntities() && WorldUpdateStepper.ShouldUpdateWorld()`; 17513
    `DoUpdateInWorld`.

Pause gate: 17427 `CanPauseGame()` runs `DoUpdate_WhilePaused` and returns before step 11.
`CanPauseGame` (17548) is true only in single-player for menus/inventory/signs.
`ShouldUpdateEntities` (17955) requires `WorldPreparationState.Ready` and not
`WorldGen.generatingWorld`.

### 7.2 `DoUpdateInWorld_Inner` (simulation sub-tick, 17982)

Every stage is wrapped in `using (SwapRandom("<key>"))`:

1. 17987 `"UpdateParticleSystems_World"` → `UpdateParticleSystems_World` (17989).
2. 17991 `tileSolid[379] = false`.
3. 17992 `"UpdatePlayers"` → `UpdateWorld_Players` (18062): up to 255 `player[i].Update(i)`,
   per-player `try/catch`; computes `CurrentFrameFlags.ActivePlayersCount` /
   `SleepingPlayersCount` (18096/18097); section checks 18100–18101.
4. 17996 `NPC.RevengeManager.Update()` (outside a `using`).
5. 17997 `"SpawnNPCs"` → `NPC.SpawnNPC` (18127).
6. 18001 `"UpdatePressurePlates"` → `PressurePlateHelper.Update`.
7. 18005 `"UpdateNPCs"` → `UpdateWorld_NPCs` (18136): `NearbyActiveNPCs` reset,
   `CheckBossIndexes`, `NPC.UpdateFoundActiveNPCs`, `BestiaryTracker`, then
   255 `npc[k].UpdateNPC(k)` (18190), `CurrentFrameFlags.AnyActiveBossNPC`.
8. 18009 `"UpdateGores"` → 600 `gore[i].Update()` (18216).
9. 18013 `"UpdateProjectiles"` → 1000 `projectile[i].Update(i)` (18245) with
   `ProjectileUpdateLoopIndex`.
10. 18017 `"UpdateItems"` → 400 `item[i].UpdateItem(i)` (18269).
11. 18021 `"UpdateDust"` → `Dust.UpdateDust()` (18293).
12. 18025 `"UpdateLeashedEntities"` → `LeashedEntity.UpdateEntities`.
13. 18029 `"UpdateFloatingText"` → `CombatText`/`PopupText` (18315–18316).
14. 18033 `"UpdateTime"` → `UpdateWorld_Time` → `UpdateTime` (66616). This is where the
    clock, moon phase, events, weather decisions, and event RNG live.
15. 18037 `tileSolid[379] = true`.
16. 18040 `"UpdateWorldGen"` → `WorldGen.UpdateWorld` (18346) then `UpdateInvasion`
    (18347). `WorldGen.UpdateWorld` calls `Liquid.UpdateLiquid` under its own
    `"UpdateLiquid"` key (WorldGen 72297).
17. 18044 `"UpdateServerOrClient"` → `UpdateServer` (66332) or `UpdateClient` (66293).
18. 18048 `Chest.UpdateChestFrames`; 18049 `_ambientWindSys.Update`; 18050
    `TilesRenderer.Update`; 18051 `WallsRenderer.Update`; 18052 `UpdateCameraPan`;
    18053 `UpdateCameraLerp`; 18054 `SceneState.Update`; 18057 `Ping.Update` (client).

### 7.3 Time update internals (`UpdateTime`, 66616)

- 66619–66626 Lantern Night clamps clouds.
- 66627–66630 `ladyBugRainBoost -= dayRate`.
- 66640–66746 slime rain countdown, rain countdown/`ChangeRain` rolls, rain start rolls,
  slime rain start rolls.
- 66747–66753 send weather if `maxRaining` changed.
- 66755 `UpdateTimeRate()` — **recomputes `dayRate`** from Creative powers, sleep, and
  `IsFastForwardingTime` (6439–6466). Weather above used the *old* `dayRate`; the clock
  advance below uses the *new* one.
- 66757 `time += dayRate`. `CultistRitual`, `BirthdayParty`, `LanternNight`, `Sandstorm`,
  `DD2Event`, `CreditsRollEvent`, `WorldGen.mysticLogsEvent`, `PylonSystem` advance
  (66758–66765).
- 66783–66799 Moon Lord countdown, tax collection.
- 66802–66859 slime warning, travelling merchant and homeless NPC spawn rolls.
- 66860–66941 night: eclipse clear, eye/mech boss spawns, deerclops, `UpdateTime_StartDay`
  when `time > 32400`, `HandleMeteorFall`.
- 66942–66953 day: clear night events, `UpdateTime_StartNight` when `time > 54000`,
  `UpdateTime_SpawnTownNPCs`.
- 66954–66961 toggles `tileBlockLight[718]` for day/night.

`UpdateTime_StartNight` (67009) and `UpdateTime_StartDay` (67164) reset `time` to 0,
flip `dayTime`, increment/wrap `moonPhase` (67197–67201), and roll the event table.
`UpdateTime_SpawnTownNPCs` (67341) runs every `7200 / WorldGen.GetWorldUpdateRate()` ticks
and is gated on `netMode != 1`.

---

## 8. Smallest slice that can be ported and verified first

Do **not** start with `DoUpdate` or the entity loops. Start with the **world clock**
because it has no entity or tile dependency for its core path and its entire state is
scalar.

### Proposed slice: `world::clock` (fields + `UpdateTimeRate` + time advance + moon cycle)

Port, in this order:

1. `World` fields: `time`, `dayTime`, `dayRate`, `desiredWorldTilesUpdateRate`,
   `moonPhase`, `GlobalTimerPaused`, `fastForwardTimeToDawn/Dusk`,
   `sundialCooldown`, `moondialCooldown`, `_gameUpdateCount`.
2. `UpdateTimeRate` (6439–6466), with Creative powers stubbed to "disabled"
   (`targetTimeRate` fixed, freeze off) and `CurrentFrameFlags` counts supplied by the
   caller.
3. The unconditional part of `UpdateTime`: 66756–66759 (`time += dayRate`, event
   updaters stubbed to no-ops), 66936–66953 (day/night gate), and the unconditional
   parts of `UpdateTime_StartNight`/`StartDay`: `time = 0`, `dayTime` flip,
   `moonPhase++`/wrap, `sundialCooldown`/`moondialCooldown` decrement.
4. Only then add event rolls **one gate at a time**, with player/NPC predicates supplied
   as recorded inputs: meteor (67029), blood moon (67137), eclipse (67219), invasions
   (67251–67261), eye/mech (67068/67085).

RNG: use one `UnifiedRandom` under the key `"UpdateTime"`, seeded from the dump header,
not from `_sessionRngSeed`. Verify draws against the oracle per transition.

### Dumps required

Per tick, a compact `world.header` record (extend the v1 dump header from PLAN.md):

- `tick`, `GameUpdateCount`, `UnpausedUpdateSeed`
- `time` (double bit pattern), `dayTime`, `dayRate`, `desiredWorldTilesUpdateRate`
- `moonPhase`, `moonType`, `bloodMoon`, `pumpkinMoon`, `snowMoon`, `eclipse`,
  `eclipseLight`
- `raining`, `maxRaining`, `oldMaxRaining`, `rainTime`, `cloudAlpha`, `cloudBGActive`,
  `coinRain`
- `slimeRain`, `slimeRainTime`, `slimeRainKillCount`, `slimeWarningTime`,
  `ladyBugRainBoost`
- `windSpeedCurrent`, `windSpeedTarget`, `windCounter`, `extremeWindCounter`,
  `weatherCounter`, `numClouds`, `numCloudsTemp`
- `checkForSpawns`, `hardMode`, `invasionType/X/Size/Delay/Warn/Progress*`
- RNG cursor: stream seed + call count for `"UpdateTime"`, `"UpdateWeather"` (if
  separated), and the global stream

For the clock-only slice, tile hash, player/NPC/projectile arrays and liquid levels are
**not** needed; add the tile hash and entity arrays when the slice expands to weather,
`WorldGen.UpdateWorld`, or spawn events. Recordings: stand still in a fresh world for at
least 3 full day/night cycles at fixed `dayRate = 1`, plus one accelerated run
(`dayRate > 1`) to catch the `dayRate`-multiplied `UpdateWeather` draws. Run each twice and
diff to confirm the oracle itself is deterministic after the RNG patch.

---

## 9. Risks

1. **`SwapRandom` seeding is not reproducible.** `_sessionRngSeed` is
   `DateTime.Now.Ticks` (1397), and stream seeds mix in `key.GetHashCode()` (3347).
   String hash codes differ across .NET runtimes/processes (randomised hashing), so even
   a fixed session seed does not give fixed per-key streams on modern .NET. The harness
   must patch both, and Rust must use a stable hash for keys or, better, explicit enum
   keys.
2. **Hidden `FastRandom` in `ResetWindCounter` (60290).** Seeded from
   `Guid.NewGuid()` (`FastRandom.cs` 37–40), it writes `windCounter` and
   `extremeWindCounter`, both snapshotted. This is invisible to a `Main.rand`-only
   determinism patch. Same `CreateWithRandomSeed()` pattern exists in `Star.cs` 88,
   `LightMap.cs` 13, `LegacyLighting.cs` 198, `TileLightScanner.cs` 13.
3. **More `Guid` seeds.** `TileFrameSeed` (426) and `UnpausedUpdateSeed` (6591) are
   `Guid.NewGuid()` hashes. `TileFrameSeed` feeds tile framing; frame values are part of
   tile state and can affect rendering and frame-gated behaviour. Inject both.
4. **Global `rand` shared with presentation, and `dayRate` multiplies draws.** Weather
   (`UpdateWeather`, 40 sites, called `dayRate` times) and cloud/wind code run outside
   `SwapRandom`; animation, snow, stars, and menu code interleave. Any RNG consolidation
   must preserve the exact call sequence or `cloudBGActive`/wind counters diverge.
5. **Mutated shared lookup tables.** `tileSolid[379]` is toggled false/true around the
   entity update (17991/18037), and `tileBlockLight[718]` is toggled with day/night
   (66956/66960). They are process-global statics, not per-`World`. In Rust they must be
   `World` fields or reset deterministically; two `World` instances in one process must
   not share them.
6. **`[ThreadStatic] rand` and `_rngs`.** Liquid, lighting, and any worker thread see a
   different `rand` (null on a fresh thread, then lazily seeded from `DateTime` in
   `Dust`/`Gore`/`Item`/`Player`/`Netplay`/`WorldGen`). The port must make RNG
   thread-localisation explicit and deterministic, or single-thread the simulation.
7. **Float/double order.** `time` is `double` and `dayRate` an `int`; `time += dayRate` is
   exact, but weather uses `float` accumulators (`windSpeedCurrent += num7` at
   60434/60442, `maxRaining` scaling at 60411–60412, `cloudBGActive` at 13414–13436).
   Preserve operation order, do not fuse multiply-add, and compare doubles bit-exactly
   and floats within the agreed tolerance. `UpdateTimeAccumulator` (17239–17253) is
   `double` and must be fixed-step.
8. **`gfxQuality` leaks into simulation-adjacent budgets.** Auto quality (17196–17235)
   changes `maxDustToDraw`, `Liquid.cycles`, `Liquid.curMaxLiquid`, and
   `LegacyLighting.RenderPhases` (17300–17345). In a headless port these must be pinned,
   or dump diffs will depend on frame rate.
9. **Date-based seasonal state.** `checkXMas`/`isHalloweenDateNow` read `DateTime.Now`
   (13347/13370) and set `xMas`/`halloween`, which change drop/spawn behaviour. The dump
   must include a fixed simulated date, or these must be forced off/on per recording.
10. **Error swallowing.** Every entity loop catches exceptions and either resets the
    entity (`npc[k] = new NPC()` 18202, `projectile[i] = new Projectile()` 18253, etc.)
    or silently continues when `ignoreErrors` is true (17629 default). A Rust port that
    propagates would diverge; one that swallows would hide bugs. Decide explicitly and
    record it as a harness/port policy.
11. **Array sizes and sentinel slots.** `player[256]` looped to 255, `npc[maxNPCs+1]`
    looped to `maxNPCs`, `projectile[1001]` looped to 1000, `item[401]` to 400,
    `dust[6001]` to 6000, `gore[601]` to 600, `combatText[100]` to 100. Off-by-one in
    Rust changes `active`/null handling at the last index. Also `Main.tile` is 8401×2401
    while active worlds are 8400×2400 or smaller; `maxTilesX/Y` shrink but the buffer does
    not.
12. **Platform code in the same class.** `System.Windows.Forms`, `SDL3`, P/Invoke
    (`User32`, `kernel32` 3322–3332), registry, `Process.PriorityClass` (5221), file and
    cloud paths. None of this may compile into the Rust core; keep it behind a
    presentation/shell crate.
13. **Network overwrites.** `MessageBuffer` overwrites clock, weather, world bounds and
    hardmode from packets. If the port supports multiplayer, these are additional writers
    to the same `World` fields; `netMode` branching must be part of the `World` design even
    if v1 is single-player.
14. **Unknowns.** Exact use of `_drawRand` (1936) is unknown. Exact RNG counts in
    `UpdateAudio`, menu code, tile animation beyond the cage loop, and background code are
    unknown and were not audited. `WorldUpdateStepper.ShouldUpdateWorld` lives outside
    `Main.cs`; its accumulator semantics were not read.
