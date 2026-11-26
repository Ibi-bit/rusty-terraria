# Lighting — port mapping

Oracle source (read-only):

| File | Lines |
|---|---|
| `Terraria/Lighting.cs` | 596 |
| `Terraria.Graphics.Light/LightingEngine.cs` | 287 |
| `Terraria.Graphics.Light/LightMap.cs` | 271 |
| `Terraria.Graphics.Light/TileLightScanner.cs` | 3339 |
| `Terraria.Graphics.Light/LegacyLighting.cs` | 1517 |
| `Terraria.Graphics.Light/ILightingEngine.cs` | 16 |
| `Terraria.Graphics.Light/LightMaskMode.cs` / `LightMode.cs` / `TileLightScannerOptions.cs` | 10 / 9 / 6 |

Request references `Terraria/Graphics/Light`; the actual folder is `Terraria.Graphics.Light`.

## 1. Purpose and simulation states it owns

`Lighting` is the public facade. It owns a static mode switch (`LightMode.Color` uses the new `LightingEngine`; `White`/`Retro`/`Trippy` use `LegacyLighting`) and exposes the tile-light grid to every other class as `GetColor`, `Brightness`, `GetSubLight`, `GetColor9Slice`, `GetColor4Slice`, `GetCornerColors`.

A lighting "tile" is a per-16×16-pixel-cell `Vector3` RGB value plus a `LightMaskMode`. The map is derived from tiles, walls, liquids, paint, the sky colour, player sight debuffs and per-frame point lights, then propagated/blurred.

Simulation state it owns (persists across ticks):

- Engine phase `_state` (`MinimapUpdate`, `ExportMetrics`, `Scan`, `Blur`) and `Main.renderCount`, which the engine writes and the renderer reads.
- `_activeLightMap` + `_activeProcessedArea` (what `GetColor` reads between updates) and `_workingLightMap` + `_workingProcessedArea` (partially built next frame).
- `_perFrameLights`, `_oldPerFrameLights`, `_perFrameLightSwapUpdateCount` — point lights accumulated from `AddLight` during update, aged out after 8 `Main.GameUpdateCount` ticks.
- `LightMap._colors`, `LightMap._mask`, decay coefficients, `NonVisiblePadding`, `Width`/`Height`.
- RNG seeds: `TileLightScanner._random`, `LightMap._random`, `LegacyLighting._swipeRandom` (the last is `static`).
- `Lighting.GlobalBrightness` (recomputed at the start of every `LightTiles` from `Main.player[Main.myPlayer].blind`).
- `_drawInvisibleWalls` (scanner option copied from `Main.ShouldShowInvisibleBlocksAndWalls()`).

Why it is simulation-relevant despite living in drawing code: gameplay reads the grid. Examples found: `Player.cs:30941` gates wing-particle RNG on `Main.rgbToHsl(Lighting.GetColor(...)).Z`; `Projectile.cs:50398-50400` increments `localAI[1]` based on light at projectile/player; `LockOnHelper.cs:346` rejects targets with `Lighting.GetSubLight(...).Length()/3f < 0.03f`; `NPC.cs:93615` (gold-critter sparkle) reads `Lighting.GetColor`. The light values feed RNG branches, so they must match the oracle bit-for-bit enough to pick identical branches.

The new engine updates during **draw**, not update, and may take 4 `LightTiles` calls to converge. This is the main architectural oddity to reproduce.

## 2. Fields carrying simulation state

### `Terraria.Lighting` (all static)

| Symbol | Type | Notes / World |
|---|---|---|
| `_mode` | `LightMode` (private static) | Global setting. World config. |
| `_activeEngine` | `ILightingEngine` (private static) | Derived from `_mode`; no storage needed in Rust, but keep mode. |
| `NewEngine` | `LightingEngine` (`static readonly`) | Singleton in C#; must become `World.lighting.engine` (no process statics). |
| `LegacyEngine` | `LegacyLighting` (`static readonly`) | Requires `Main.Camera` at construction; `World.lighting.legacy`. |
| `GlobalBrightness` | `float` (static auto-property) | Read by every `GetColor*`/`Brightness`; store in World, recompute in `LightTiles`. |
| `OffScreenTiles` | `int` (static, `[Old]`) | Global mutable config; written by `Mode` setter and `LegacyLighting.ProcessArea`. World (legacy config). |
| `DEFAULT_GLOBAL_BRIGHTNESS` / `BLIND_GLOBAL_BRIGHTNESS` | `const float` 1.2 / 1.0 | compile-time constants. |

### `LightingEngine` (instance, one live instance)

| Symbol | Type |
|---|---|
| `_perFrameLightSwapUpdateCount` | `uint` |
| `_perFrameLights`, `_oldPerFrameLights` | `List<PerFrameLight>` where `PerFrameLight` = `(Point Position, Vector3 Color)` |
| `_tileScanner` | `TileLightScanner` |
| `_activeLightMap`, `_workingLightMap` | `LightMap` |
| `_activeProcessedArea`, `_workingProcessedArea` | `Rectangle` (tile coords) |
| `_state` | private enum `EngineState` (`MinimapUpdate, ExportMetrics, Scan, Blur, Max`) |
| constants `AREA_PADDING`=28, `NON_VISIBLE_PADDING`=18 | `const int` |

All of the above must live in `World` (or in a `Lighting` sub-struct reachable from `World`). The two `LightMap`s and the scanner seed are per-world state, not globals.

### `LightMap` (two per engine, plus one in `LegacyLighting`)

| Symbol | Type |
|---|---|
| `_colors` | `Vector3[]` (default `203*203 = 41209`) |
| `_mask` | `LightMaskMode[]` (byte enum: `None, Solid, Water, Honey, CrackedBricks`) |
| `_random` | `FastRandom` (struct; per-map seed) |
| `NonVisiblePadding`, `Width`, `Height` | `int` (Width/Height private set) |
| `LightDecayThroughAir`, `LightDecayThroughSolid`, `LightDecayThroughCrackedBrick` | `float` |
| `LightDecayThroughWater`, `LightDecayThroughHoney` | `Vector3` |

All World.

### `TileLightScanner`

`_random : FastRandom` and `_drawInvisibleWalls : bool`. Both World (scanner is an instance inside the engine).

### `LegacyLighting`

Largest state block; only needed if porting `White`/`Retro`/`Trippy`.

- `public static int RenderPhases = 4` — **static config**, mutated by `Main.cs:17320-17336` (qHD/quality → 8/7/6/5/4). If global config, World/config.
- `private static FastRandom _swipeRandom` — **static RNG** initialised at line 198. World.
- Instance: `_rgb`, `_offScreenTiles2`, `_skyColor`, `_oldSkyColor`, requested/expanded rect ints, `_states[][]`, `_axisFlipStates[][]`, `_swipe`, `_threadSwipes[]`, `_scrX/_scrY`, `_minX/_maxX/_minY/_maxY`, `_tempLights : Dictionary<Point16, ColorTriplet>`, `_negLight/_negLight2/_negLight3`, `_wetLightR/G/B`, `_honeyLightR/G/B`, `_blueWave`, `_blueDir`, `RectArea`s, `_tileScanner`, `readonly Camera _camera`, `_lastCameraPosition : Vector2?`, `_lightMap`. All World except `_camera`, which is a view input.
- Nested `LightingState` fields: `R,R2,G,G2,B,B2 : float`, `CrackedLight,StopLight,WetLight,HoneyLight : bool`.

### Not simulation state

`TimeLogger.*` statics, `CaptureManager.Instance.IsCapturing`, `Main.Map`/`Main.updateMap` (minimap side-effect), `StateSnapshot` hooks. These should be stubbed/no-op in a headless port or modelled as explicit inputs.

## 3. RNG calls

`FastRandom` (`Terraria.Utilities/FastRandom.cs`) is an LCG:
`NextSeed(s) = (s * 25214903917 + 11) & 0xFFFFFFFFFFFF`, `NextBits(n) = (newSeed >> (48-n)) & ...`.
`WithModifier` **does not advance** the source: it returns `new FastRandom(NextSeed(modifier) ^ Seed)`. Consequence: per-coordinate lights are independent of worker scheduling. `NextSeed()` mutates.

**Critical:** `FastRandom.CreateWithRandomSeed()` (FastRandom.cs:37-40) seeds from `Guid.NewGuid().GetHashCode()` — nondeterministic per process. `UnifiedRandom`'s default ctor uses `Environment.TickCount`. The Rust port must supply explicit seeds; oracle dumps are only reproducible if the harness patches these.

### `LightMap.cs` — 3 RNG call sites

| Line | Call | Effect |
|---|---|---|
| 13 | `FastRandom.CreateWithRandomSeed()` | map construction; seed entropy, no draw order. |
| 90 | `_random.NextSeed()` | after both blur passes; changes next frame's water jitter. Simulation-visible across frames. |
| 223 | `_random.WithModifier((ulong)i).Next(98, 100)` | per `Water`/`Honey` cell per pass; `i` is the linear index `x*Height+y`; produces 98 or 99 / 100. Order-independent. |

### `TileLightScanner.cs` — 21 RNG call sites

| Line | Call | Context |
|---|---|---|
| 13 | `CreateWithRandomSeed()` | scanner ctor. |
| 60 | `_random.NextSeed()` | `Update()`, once per scan. Simulation-visible across scans. |
| 93 | `_random.WithModifier(x, y)` | per-tile derived `localRandom`; no advance / order-independent. |
| 234 | `localRandom.Next(0, 50)` | wall 137. |
| 715 | `localRandom.Next(0, 50)` | tile 327. |
| 865-867 | `NextFloat()` ×3 | tile 718, night only. |
| 874 | `NextFloat()` | tile 717. |
| 1034, 1077, 1176 | `Next(28, 42)` | tiles 405, 215, 592. |
| 2502 | `Next(95, 106)` | tile-specific. |
| 2926, 2948 | `Next(28, 42)` | tiles around 2914/2946. |
| 2991, 2998 | `Next(-5, 6)` | tiles 31/696 / 26/695 branches. |
| 3067 | `Next(28, 42)` | tile 3044-3058 branch. |
| 3114-3116 | `Next(970, 1031)` ×3 | RGB jitter. |
| **3187** | **`Main.rand.NextFloat()`** | **shared global RNG**, `ApplySurfaceLight`, only when `Main.liquidAlpha[13] > 0` (shimmer). **Order-dependent and thread-scheduling-dependent** inside `FastParallel.For`. |

All `localRandom` uses are per-tile derived, so the 18 local call sites are deterministic under any parallel partition.

### `LegacyLighting.cs` — 8 RNG call sites

| Line | Call |
|---|---|
| 198 | `static FastRandom _swipeRandom = CreateWithRandomSeed()` |
| 1093 | `_swipeRandom.NextSeed()` once per `DoColors` pass |
| 1150 | `_swipeRandom.WithModifier((ulong)(i*1000+j))` (Mode 0) |
| 1164 | `fastRandom.Next(98,100)` (R channel, water/honey branch) |
| 1195 | `fastRandom.Next(97,100)` (G) |
| 1226 | `fastRandom.Next(97,100)` (B) |
| 1306 | `WithModifier((ulong)(i*1000+j))` (Mode 1) |
| 1307 | `fastRandom.Next(98,100)` |

Modes 2 (`Retro`/subtractive) and 3 (`Trippy`) have no RNG. Legacy sweep order is fixed within a line (max propagation), so per-index RNG is deterministic; only the shared-static seed and the number of passes matter.

### Draw-order sensitivity summary

- Deterministic regardless of thread partition: `LightMap` blur (each cell/line owns disjoint cells; RNG derived from index) and `TileLightScanner.ExportTo` except line 3187.
- Nondeterministic: `TileLightScanner.cs:3187` (`Main.rand` shared, called in parallel).
- Frame-count sensitive: `NextSeed()` calls advance global RNG once per scan / once per `Blur()` / once per legacy pass. Any change in how many times `LightTiles` is called per tick changes future light jitter.

## 4. Wall-clock / time reads

- `TimeLogger.Start()` → `new StartTimestamp { ticks = Stopwatch.GetTimestamp() }` (`TimeLogger.cs:697-703`); `ElapsedTicks` reads `Stopwatch.GetTimestamp()` again (line 171). Called at `Lighting.cs:102`, `LightingEngine.cs:81`, `LegacyLighting.cs:653`, `LegacyLighting.cs:1031`. Used only for `TimeLogger.Lighting`, `LightingByPass`, `LightingInit`. **Metrics only**; must be stubbed to avoid nondeterminism/telemetry but does not change light values.
- No `DateTime`, `Environment.TickCount`, `GameTime`, or frame-time reads in `Lighting.cs` or `Terraria.Graphics.Light/*`.
- Tick-driven clocks that **do** affect light values and must be deterministic World fields:
  - `Main.GameUpdateCount` (per-frame light ageing) — `LightingEngine.cs:53,214,231,236`.
  - `Main.GlobalTimeWrappedHourly` — animated tile light (tile 719 at `TileLightScanner.cs:780`, tile 620 at 915) and hell light `Math.Sin(...*2f)` at 3266.
  - `Main.timeForVisualEffects` — `TileLightScanner.cs:2970`.
  - `Main.time`, `Main.dayTime`, `Main.raining` — `TileLightScanner.cs:3044-3050`.
  - `Main.mouseTextColor` — flicker used by many torches/walls (`TileLightScanner.cs:119,137-138,233,714,873,1035,1078,1177,2927,2949,2978-2979,3016,3068`). It is advanced by Main's tick (not wall clock) but must be in World.
  - `Main.renderCount` — phase/progress coupling written by the engine; see §7.
- `Main.DiscoR/G/B`, `Main.demonTorch`, `Main.shimmerDarken`, `Main.liquidAlpha[13]`, `Main.tileColor`, `Main.waterStyle`, `Main.worldSurface`, `Main.UnderworldLayer`, `Main.sundialCooldown`, `Main.moondialCooldown`, `Main.cageFrames`, `Main.jellyfishCageMode` are all simulation/tick-driven World inputs.
- `CaptureManager.Instance.IsCapturing` is external wall-state (screenshot mode) that alters light-list lifetime; treat as an input flag, not a clock.

## 5. XNA / FNA / rendering / audio / input dependencies

### Needed by simulation (as plain math types, not XNA)

- `Microsoft.Xna.Framework.Vector2`, `Vector3`, `Vector4`, `Point`, `Rectangle`, `Color`, `MathHelper`. Used for coordinates, colour math, rectangle containment/inflate/intersect, `Color.ToVector3`, `Vector3.Lerp/Min/Max`, `MathHelper.Clamp/Lerp`.
- `Terraria.Graphics.VertexColors` (`GetCornerColors` out param) — four packed colours; pure data.
- `Camera.UnscaledPosition/UnscaledSize/ScaledPosition/ScaledSize` (`Main.Camera`) — geometry input; in World/view state.
- No `GraphicsDevice`, `SpriteBatch`, `Texture2D`, `RasterizerState`, `SoundEngine`, or input reads appear in these files. Animation phases come from World counters, not `GameTime`.

### Presentation only

- `TimeLogger` (`Stopwatch`) — profiling.
- `Terraria.Map` / `Main.Map.UpdateLighting` / `Main.updateMap` / `MapHelper.sceneArea` — minimap light export. Affects the map, not gameplay.
- `CaptureManager` — screenshot capture gating.
- `Terraria.Testing.StateSnapshot` hooks (`AddGameplaySnapshotComponents`) — debug save/load.
- `Color.PackedValue` packing and `GetColor*Slice` helpers — sprite tinting.
- `LegacyLighting` as a whole is a visual mode, but it still produces gameplay-readable `Vector3` values, so its math must be ported if those modes are supported.

`Main.ShouldShowInvisibleBlocksAndWalls()` (uses `Main.SceneMetrics.PerspectivePlayer.CanSeeInvisibleBlocks`, Main.cs:59612) is a player-state read, not a graphics read.

## 6. External callers and callees

### Callers of `Lighting`

- `Main.Draw` / draw pipeline:
  - `Main.cs:63808` — once per frame before world drawing: `Lighting.LightTiles(Main.GetAreaToLight())`.
  - `Main.cs:63507-63508` — twice when `Main.renderNow` (with `renderCount = 99`).
  - `Main.cs:60365-60366`, `60371-60372` — twice per tick during lightning/thunder.
  - `Main.cs:58294` — 4× in map/capture rendering after `Lighting.Initialize()`.
- `Main.GetAreaToLight()` (`Main.cs:65603-65617`) — uses `Camera.ScaledPosition/ScaledSize` for the new engine and `Unscaled*` for legacy; floor/`±1`/`+2` rectangle.
- Lifecycle: `Lighting.Initialize()` (`Main.cs:6829`, `58290`), `Lighting.Clear()` (`Main.cs:6727`, `WorldMap.cs:179`), `Lighting.NextLightMode()` (`Main.cs:18720`), `Lighting.Mode` config load/save (`Main.cs:4328,4582,4587,4910`).
- Consumers:
  - Drawing: `Main.cs` many `GetColor` sites (NPC/projectile/gore/dust/item/wall/water rendering), `Dust.cs` ~120 `AddLight` sites, `WorldItem.cs` ~60, `PlayerDrawLayers.cs`, `DyeInitializer.cs`, `CaptureCamera.cs`, `ScreenObstruction.cs`, `TileDrawing.cs`, `WallDrawing.cs`.
  - Gameplay: `Player.cs:30941`, `Projectile.cs:50398-50399`, `NPC.cs:93615`, `LockOnHelper.cs:346`, `Main.cs:23330` (`Lighting.Brightness` in NPC draw), `Main.cs:22900`, `Main.cs:29712-29724/29885` (projectile `AddLight`), `Projectile.cs:35610,35624` (reads `Lighting.NotRetro`), `Dust.cs`, `ArmorSetBonuses.cs`.
  - `LiquidRenderer`, `PortalHelper`, `TorchID` are callees used to compute light.

### Callees of the lighting classes

`LightingEngine` → `TileLightScanner`, `LightMap`, `Main.UpdateSceneMetrics`, `Main.SceneMetrics.PerspectivePlayer`, `Main.SceneState.airLightDecay/solidLightDecay`, `Main.waterStyle`, `Main.ShouldShowInvisibleBlocksAndWalls`, `Main.mapEnabled/mapDelay/mapTime`, `Main.Map.UpdateLighting`, `MapHelper.sceneArea`, `CaptureManager`, `TimeLogger`, `StateSnapshot`, `Utils.Swap`, `FastParallel.For`, `Main.GameUpdateCount`.

`TileLightScanner` → `Main.tile`, `Main.tileLighted/tileBlockLight/tileNoSunLight/wallLight`, `Main.tileColor`, `Main.worldSurface`, `Main.UnderworldLayer`, `Main.mouseTextColor`, `Main.Disco*`, `Main.demonTorch`, `Main.GlobalTimeWrappedHourly`, `Main.timeForVisualEffects`, `Main.dayTime/time/raining`, `Main.liquidAlpha`, `Main.shimmerDarken`, `Main.cageFrames/jellyfishCageMode`, `Main.sundialCooldown/moondialCooldown`, `Main.hslToRgb`, `Main.rand`, `Main.myPlayer`; `TileID.Sets.CrackedBricks/AllowLightInWater`, `TorchID.TorchColor`, `PortalHelper.GetPortalColor`, `LiquidRenderer.GetShimmerBaseColor`, `WorldGen.InWorld/paintColor/SolidTile3`, `FastParallel.For`.

`LightMap` → `FastParallel.For`, `FastRandom`, `Utils`.

`LegacyLighting` → `Main.Camera`, `Main.player`, `Main.npc`, `Main.wofNPCIndex`, `Main.demonTorch`, `Main.tileColor`, `Main.renderCount`, `Main.map*`, `Main.tile`, `Main.Map`, `Lighting.OffScreenTiles`, `TileLightScanner`, `LightMap`, `CaptureManager`, `FastParallel.For`, `DebugOptions`, `TimeLogger`, `Utils.Clamp`.

## 7. Update order within the tick

### Where it runs

Lighting is updated from the **draw** path. `Main.DoDraw` calls `Lighting.LightTiles(GetAreaToLight())` once per draw frame (`Main.cs:63808`), plus extra calls when `renderNow` (2×) or lightning is active (2× per tick). Capture calls `Initialize()` then 4× `LightTiles(area)` (`Main.cs:58290-58295`).

`Lighting.LightTiles(area)`:

1. `TimeLogger.Start()`
2. `Main.render = true`
3. `UpdateGlobalBrightness()` → 1.2, or 1.0 if `Main.player[Main.myPlayer].blind`
4. `_activeEngine.ProcessArea(area)`
5. `TimeLogger.Lighting.AddTime(...)`

### `LightingEngine.ProcessArea` — four-phase state machine (one phase per call)

`_state` cycles `(state+1) % 4`. Each call sets `Main.renderCount`:

1. **`MinimapUpdate` (0)**: if `Main.mapDelay > 0` decrement it; else `ExportToMiniMap()` (`FastParallel.For` over x, writes `Main.Map.UpdateLighting`, `Main.updateMap`). Sets `Main.renderCount = 3`.
2. **`ExportMetrics` (1)**: `Main.UpdateSceneMetrics()` → scans `Main.SceneMetrics`/`SceneState` over `GetAreaToLight()+28`; sets `Main.renderCount = 0`.
3. **`Scan` (2)**: `area.Inflate(28,28)`; set `_workingProcessedArea`; `_workingLightMap.SetSize(area.Width, area.Height)`; `NonVisiblePadding = 18`; `_tileScanner.Update()` (advances seed); `_tileScanner.ExportTo(area, _workingLightMap, { DrawInvisibleWalls = Main.ShouldShowInvisibleBlocksAndWalls() })`. Sets `Main.renderCount = 1`.
4. **`Blur` (3)**: `UpdateLightDecay()`; `ApplyPerFrameLights()`; `_workingLightMap.Blur()`; `Present()` (swap active/working map and area). Sets `Main.renderCount = 2`.

So a full light update needs 4 `LightTiles` calls, but `Main` only calls it once per normal draw frame. The grid legitimately lags tile/entity changes by up to 4 frames; gameplay reads may see the stale grid. A headless deterministic port should run the four phases in this exact order once per simulation tick (or replicate the draw-call cadence), not "all in one go" arbitrarily.

`UpdateLightDecay` sets air 0.91, solid 0.56, honey `(0.75,0.7,0.6)*0.91`, water from `Main.waterStyle` (10 branches at `LightingEngine.cs:152-184`), then multiplies by 1.03 if `PerspectivePlayer.nightVision`, 0.95 if blind, 0.85 if blackout, 0.85 if headcovered, then `*= Main.SceneState.airLightDecay/solidLightDecay`.

`ApplyPerFrameLights`: choose `_oldPerFrameLights` if `Main.GameUpdateCount == _perFrameLightSwapUpdateCount`, else `_perFrameLights`; for each light inside `_workingProcessedArea`, `Vector3.Max` into the working map; if not capturing, swap lists when `GameUpdateCount != swapCount`, clear the new `_perFrameLights`, set swapCount = `GameUpdateCount`. Effect: a point light survives ~2 blur passes / up to 8 updates.

### `TileLightScanner.ExportTo` per tile (parallel over `x`)

1. `IsTileNullOrTouchingNull(x,y)` → mask `None`, colour `Zero`.
2. `GetTileMask(Main.tile[x,y])`:
   - `LightIsBlocked` (active + `Main.tileBlockLight`, respecting `invisibleBlock` and `_drawInvisibleWalls`) and not type 131, not inactive, slope 0 → `CrackedBricks` if `TileID.Sets.CrackedBricks[type]`, else `Solid`.
   - else liquid > 128 and not lava → `Water` or `Honey`.
   - else `None`.
3. `GetTileLight`: base `Zero`; `localRandom = _random.WithModifier(x,y)`; surface if `y <= Main.worldSurface`; hell if `y > Main.UnderworldLayer`; `ApplyWallLight`; if active `ApplyTileLight`; `ApplyLiquidLight`.
4. Write mask and `Vector3` at `(x-area.X, y-area.Y)`.

### `LightMap.Blur`

Two passes. Pass 1 parallel over columns: each column `BlurLine` top→bottom and bottom→top. Pass 2 parallel over rows: each row left→right and right→left. `BlurLine` carries a per-channel running max, re-emits it while above `0.0185`, multiplies by the mask's decay (air/solid/cracked/water/honey; water uses the per-index random 0.98/0.99 or 0.97/0.99), stops propagation when all three channels are below threshold. Then `_random.NextSeed()`.

`Present` swaps `_activeLightMap`↔`_workingLightMap` and `_activeProcessedArea`↔`_workingProcessedArea`.

### `LegacyLighting.ProcessArea` (only for non-Color modes)

`ProcessArea` increments `Main.renderCount`; early passes run `DoColors`; at `renderCount == 2` copies fully processed data; afterwards shifts unprocessed data by camera delta, may update map, adjusts sky colour, and when `renderCount > RenderPhases` runs `PreRenderPhase` (resets `R2/G2/B2` and flags, adds WoF glow, `Main.UpdateSceneMetrics`, scanner export into `_lightMap`, converts to `LightingState`, adds temp lights, clears `_tempLights`) then `DoColors`. `DoColors` runs the 4 sweep passes per call (depending on `renderCount`) via `FastParallel.For` with `_swipeRandom.NextSeed()` after each.

## 8. Smallest port slice + dumps

Recommended first slice (new engine, `LightMode.Color`, single-threaded):

1. `FastRandom` exactly (`NextSeed`, `NextBits`, `Next`, `NextFloat`, `WithModifier(int,int)`, `WithModifier(ulong)`), with an explicit seed.
2. `TileLightScanner.GetTileMask` + `GetTileLight` for a fixed small area, including `ApplySurfaceLight`, `ApplyWallLight`, and the `ApplyTileLight` switch cases that are pure constants (skip animated cases initially).
3. `LightMap.SetSize` + `Blur` (both passes) + `Clear` + indexer.
4. `LightingEngine.ProcessScan` → `ProcessBlur` → `Present` and the 4-phase `ProcessArea` transition, without `MinimapUpdate`/`ExportMetrics` side effects (stub `Main.UpdateSceneMetrics` by injecting a precomputed `SceneMetrics`/`SceneState`).
5. `Lighting.LightTiles`/`GetColor`/`Brightness`/`GetSubLight` wrappers.

Defer: `LegacyLighting` (all modes), animated tile-light cases, minimap export, capture, `TimeLogger`, `StateSnapshot`.

Dumps needed from the oracle (exact schema unknown — coordinate with `recorder`):

- **scan dump**: fixed tile snapshot (tile types/frames/walls/liquids/paint/actuator state), `area`, `DrawInvisibleWalls`, `Main.worldSurface`, `Main.UnderworldLayer`, `Main.tileColor`, `waterStyle`, `shimmerDarken`, `mouseTextColor`, `Disco*`, `demonTorch`, `GlobalTimeWrappedHourly`, `timeForVisualEffects`, `dayTime/time/raining`, `liquidAlpha`, `cageFrames/jellyfishCageMode`, `sundial/moondialCooldown`, scanner seed → expected `LightMaskMode[]` and `Vector3[]`.
- **blur dump**: input colour/mask grids + decay coefficients + `LightMap._random` seed → output grids after 1 and 2 passes, and the post-`Blur` seed.
- **engine dump**: initial engine seed, per-phase input snapshots (area, scene metrics, player debuffs, water style, GameUpdateCount), `AddLight` list, capture flag → `_state`, `renderCount`, active/working areas, active colour/mask grids after each of 4 `LightTiles` calls.
- **colour dump**: final active grid → packed `GetColor(x,y)`, `GetColor(Point)`, `Brightness(x,y)`, `GetSubLight(worldPos)` for a set of sample points (to verify float interpolation order).

Also required: a way to force seeds. Without patching `CreateWithRandomSeed`/`UnifiedRandom` (or injecting seeds), no dump is reproducible. Whether the harness already does this is **unknown**.

## 9. Risks

1. **Guid-seeded RNG (highest).** `FastRandom.CreateWithRandomSeed()` uses `Guid.NewGuid().GetHashCode()`; `UnifiedRandom` uses `Environment.TickCount`. All light jitter (water/honey/cracked, torch flicker) differs per run. The oracle harness must patch or the port must take seeds from dumps. Exact patching policy is unknown.
2. **Shared global RNG in parallel code.** `TileLightScanner.cs:3187` calls `Main.rand.NextFloat()` inside `FastParallel.For`. Output depends on worker scheduling; shimmer-surface light will not match reliably even on the oracle. Must serialise, pre-draw per tile, or accept divergence.
3. **FastParallel ordering.** Scan and blur write disjoint cells, so they are partition-independent today. Any port that shares scratch buffers or RNG state across workers breaks parity. Rust should default to serial execution for verification, then parallelise only proven-disjoint work.
4. **Float order.** `Vector3` math order matters: `GlobalBrightness*(X+Y+Z)/3f` (`Brightness`), `(num4+num5+num6)/3f`, `Vector3.Lerp` chain in `GetSubLight`, `Vector3.Max` per component, and the `63.75f` corner-sum scaling. Rust `f32` with the same operation sequence is needed; avoid `mul_add`/reassociation and SIMD reductions. `Color` packing truncates (`(int)`, no negative clamp, only upper clamp at 255).
5. **Static/global state.** `Lighting._mode`, `_activeEngine`, `OffScreenTiles`, `GlobalBrightness`, `LegacyLighting.RenderPhases`, `LegacyLighting._swipeRandom`, `Main.renderCount`, `Main.renderNow` are mutated by config/UI/other classes. In Rust put them in `World`/config; never process-global, or worlds/saves will cross-contaminate.
6. **Draw-cadence coupling.** Lighting advances one phase per draw call; gameplay reads a grid that can be 0-3 phases stale (plus 28-tile padding). Changing call count/frequency changes both light values and RNG advancement. Capture `Main.renderCount` semantics exactly.
7. **`AddLight` gating asymmetry.** `AddLight(int,int,float,float,float)` drops calls when `Main.gamePaused || Main.netMode == 2`; the torch-ID overload `AddLight(int,int,int,float)` at `Lighting.cs:149-153` calls the engine directly and bypasses that gate. Port both behaviours.
8. **`LightMap.SetSize` reuses buffers.** It reallocates only when `width*height > _colors.Length`; shrinking leaves old data, and `Width/Height` change the index stride. This produces frame-to-frame bleed; replicate or explicitly document divergence.
9. **Edge-of-world reads.** `TileLightScanner` indexes `Main.tile[x±1, y±1]` without bounds checks; relies on `WorldGen.InWorld` + area padding. Port must mirror null/edge handling (e.g. `IsTileNullOrTouchingNull`).
10. **`SceneMetrics.PerspectivePlayer` nullability.** `UpdateLightDecay` dereferences `Main.SceneMetrics.PerspectivePlayer`; headless must ensure metrics were scanned (phase 1) before blur (phase 3), or inject a dummy. Note `Main.UpdateSceneMetrics` returns early while capturing, so the perspective player can be stale.
11. **Legacy mode quirks.** `RenderPhases` is a mutable static configured from graphics quality (`Main.cs:17320-17336`); `_states` jagged-array sizes derive from `Camera.UnscaledSize`; `DoColors` has hand-replicated four sweep implementations with subtly different `flag`/short-circuit logic (Mode 3 differs from Mode 0 in B-channel handling). Porting legacy from spec is error-prone; add dumps or skip.
12. **Line 173 bitwise bools.** `if (flag & flag3 & flag2)` uses non-short-circuit `&`; no side effects so semantics match `&&`, but a naive translation is fine. Similar `&` in `Main.cs:63685` is outside this class.
13. **`Main.GameUpdateCount` unsigned wrap.** `Main.GameUpdateCount - _perFrameLightSwapUpdateCount <= 8` is unsigned arithmetic; wrap after ~4.29B ticks would behave oddly. Rust should use wrapping-sub or `u32` explicitly.
14. **Platform-specific code.** None in these files (no `Platform`, `OperatingSystem`, SIMD intrinsics). The only platform variance is thread scheduling (`FastParallel.For`) and `Guid`/`TickCount` seeding.

---

*Skipped / not checked:* `ReLogic.Threading.FastParallel` and `ReLogic` camera internals are precompiled in this tree (no source), so partition granularity/worker-affinity behaviour is unknown; `Main.UpdateSceneMetrics`/`SceneState` internals were only read at call boundaries; no oracle dumps were inspected. Main risk: if the harness does not patch `CreateWithRandomSeed` and `UnifiedRandom`, none of the lighting jitter is reproducible.
