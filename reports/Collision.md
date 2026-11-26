# Collision.cs — port map

Source: `~/terraria-oracle/src/Terraria1461/Terraria/Collision.cs`, 4,629 lines.
Class `Terraria.Collision` is `public` but has **no instance fields and no
constructor** — every member is `static`. 68 public static methods, 5 private
helpers, 3 nested types.

## 1. Purpose and simulation states it owns

`Collision` is the tile/collision kernel. It answers four kinds of question:

1. **Entity vs tile grid** for movement: `TileCollision` (2299), `SlopeCollision`
   (1796), `noSlopeCollision` (2038), `AdvancedTileCollision` (4453),
   `WaterCollision` (2793), `StepDown` (3577), `StepUp` (3641),
   `WalkDownSlope` (1691), `TileCollisionInStepsOf16` (2462).
2. **Point/AABB/line geometry**, mostly without tiles: `CheckAABBvAABBCollision`
   (186), `CheckAABBvLineCollision` (227, 275), `CheckAABBvLineCollision2`
   (265), `CheckLinevLine` (69), `IsWorldPointSolid` (1437), `InTileBounds`
   (3792), `GetTileRotation` (3801).
3. **Raster queries** over the tile array: `SolidCollision` (2713/2748),
   `SolidTiles` (3468/3508), `SolidFullTiles` (3553), `CanHit` (388),
   `CanHitWithCheck` (492), `CanHitLine` (590), `HitLine` (782),
   `WetCollision` (1575), `LavaCollision` (1657), `DrownCollision` (1385),
   `HurtTiles` (3128), `GetWaterLine` (1501), `LaserScan` (4599).
4. **Tile side effects / triggers**: `HitTiles` (3076), `HitTilesInACircle`
   (3029), `SwitchTiles` (3240), `StickyTiles` (3375), conveyor-belt movement
   (3934, 4215, 4351).

Simulation state it *owns*: **none durable**. It owns nine `public static`
result flags written by the most recent call and read by the caller in the same
tick (§2), plus two reusable scratch `List`s. The authoritative state it reads
lives in `Main` (tile grid + data tables + entity arrays).

Because it mutates process-global flags and scratch lists, the class is
single-threaded and non-reentrant by construction. Any Rust design that calls
two of these in parallel from one world breaks C# behaviour.

## 2. Static and instance fields carrying simulation state

Instance: none.

| Symbol | Type | Line | Written by | Read by | World? |
|---|---|---|---|---|---|
| `stair` | `bool` | 45 | `SlopeCollision` (1953, 1988, 1957, 1992) | Player 23868, NPC 93975 | no — per-call out-flag |
| `stairFall` | `bool` | 47 | `SlopeCollision` (1948, 1972, 1983) | Player 23860, NPC 93967 | no — per-call out-flag |
| `honey` | `bool` | 49 | `WetCollision` (1577 reset, 1621, 1643) | Player 27923, WorldItem 883, Projectile 16812, NPC 94347 | no — per-call out-flag |
| `shimmer` | `bool` | 51 | `WetCollision` (1578 reset, 1625, 1645) | Player 29118, WorldItem 887, Projectile 10958/16816, NPC 94351 | no — per-call out-flag |
| `sloping` | `bool` | 53 | `SlopeCollision` 1803 only | **nothing** | dead — drop |
| `landMine` | `bool` | 55 | never | never | dead — drop |
| `up` | `bool` | 57 | `TileCollision` 2301/2448, `noSlopeCollision` 2040/2126, `AdvancedTileCollision` 4455/4585; reset 2301/2040/4455 | Player 23716/23752/28463, NPC 93876/94070 | no — per-call out-flag |
| `down` | `bool` | 59 | `TileCollision` 2302/2390, `noSlopeCollision` 2041/2082, `AdvancedTileCollision` 4456/4527 | Player 28471 | no — per-call out-flag |
| `Epsilon` | `float` | 61 | initialiser only, `MathF.E` = 2.7182817 | `CheckLinevLine`, `DistFromSeg`, `PointOnLine` | no — treat as `const` |
| `bottomFluff` | `const int` | 63 | — | **unused** (literal `40` is written everywhere) | drop |
| `contacts` | `List<TileContact>` | 65 | `BuildTileContacts` clears/fills (2144…); `ApplyConveyorBeltMovementToVelocity` 3937 | same | scratch — per-World buffer, not shared |
| `_cacheForConveyorBelts` | `List<Point>` | 67 | `StepConveyorBelt` 4238 | same | scratch — per-World buffer, not shared |

Nested types: `TileContactSide` (11–19, 6 values), `TileContact` (21–34, fields
`Side`, `Overlap`, `X`, `Y`, `Slope`, `Type`), `HurtTile` (36–43, `type`, `x`,
`y`).

**World struct inputs** (all in `Main.cs`): `tile` `Tile[,]` (1715), `tileSolid`
`bool[]` (1507), `tileSolidTop` `bool[]` (1505), `wallHouse` `bool[]` (1477),
`maxTilesX`/`maxTilesY` (1095/1097), `bottomWorld` (3588 use), `player` (1835),
`npc` (1725), `rand` (1392), `netMode` (2072), `myPlayer` (1833),
`getGoodWorld` (335), `dontStarveWorld` (339).

Recommendation: the eight live per-call flags become a returned
`CollisionResult { up, down, stair, stairFall, honey, shimmer }` — **not**
`World` fields. Only the tile grid, the four lookup tables, world dimensions and
the entity arrays belong in `World`. `contacts` / `_cacheForConveyorBelts`
belong in `World` only as pre-allocated scratch, or as `&mut` locals.

## 3. RNG calls

Exactly two textual `rand` sites, both in `StickyTiles`:

| Line | Call | Live? | Condition |
|---|---|---|---|
| 3414 | `Main.rand.Next(30)` | **yes** | tile type `51`, entity box overlaps the tile, `abs(Velocity.X)+abs(Velocity.Y) > 0.7`; on `== 0` emits `Dust.NewDust(..., 30)` |
| 3438 | `Main.rand.Next(30)` | **no — unreachable** | sits inside the `else` branch that line 3423 already restricted to `type == 229`, then tests `type == 51` again |

No `NextFloat`, `NextDouble`, `NextBytes`, or `UnifiedRandom` members appear.

Draw-order impact: **yes, globally**. `Main.rand` is one shared stream, and a
draw at 3414 is conditional on tile type and velocity magnitude. A port that
(a) reaches `StickyTiles` at a different point in the tick, (b) calls it for a
different set of entities, or (c) consumes the second (dead) draw, shifts every
later RNG value in the run. `StickyTiles` is called from `Player.cs:23099` only
(`Vector2 vector2 = Collision.StickyTiles(position - vector, velocity, width,
height)`).

Also non-RNG but order-relevant: `Dust.NewDust` at 3416/3440 mutates the dust
array and itself may consume RNG inside `Dust.NewDust` — that consumption is in
another class, but the branch here decides whether it happens.

## 4. Wall-clock / `DateTime` / `Environment.TickCount` / frame time

**None.** The class is time-free: no `DateTime`, `Environment`, `Stopwatch`,
`gameTime`, `Main.deltaTime` or frame counters.

Closest thing: `StepUp`/`StepDown`/`SlopeCollision` take and return `gfxOffY`
or a `stepSpeed` that are visual smoothing values. They still feed the
position/velocity result (`StepDown` 3636, `StepUp` 3751/3777), so they are
simulation inputs and must be ported even though their names say "gfx".

## 5. XNA/FNA/rendering/audio/input dependencies

**Needed by simulation**

- `Microsoft.Xna.Framework` (only `using` at line 3): `Vector2`, `Vector3`
  (via `Vector4` construction), `Vector4`, `Point`, `Rectangle`. Arithmetic,
  `Vector2.Length`, `Vector2.Normalize` (4334), `Vector2.UnitX/UnitY`,
  `Vector2.Zero`, `Vector2.RotatedBy` (extension in `Utils.cs:1744`, uses
  `Math.Cos`/`Math.Sin` cast to `float`).
- Float math: `Math.Sqrt` (double, `DistFromSeg` 128/133), `Math.Abs`,
  `Math.Min/Max`, `Math.Sign`, `Math.Atan2` (310, cast to float),
  `Math.Floor` (3581), `Math.Ceiling` (3557/3558), `MathF.PI` (3824/3825),
  `MathF.E` (61).

**Presentation only:** none in this file. The class contains no textures,
`SpriteBatch`, `SoundEffect`, keyboard/mouse or HUD access. Its "presentation"
work is indirect and still state-mutating: `Dust.NewDust` (3416, 3440),
`Wiring.HitSwitch` + `NetMessage.SendData` (`SwitchTiles` 3316–3367),
`WorldGen.KillTile` (`HitTiles` 3069, `HitTilesInACircle` 3116).

`Entity`/`WorldItem` bounds (`position`, `width`, `height`, `Size`, `Bottom`,
`Right`, `Hitbox`, `TopLeft`…) are simulation inputs.

## 6. External callers and callees across major classes

Call-site counts measured by grep on `*.cs`:

- `Collision.TileCollision` — **33 sites / 7 files**: Player 23776;
  NPC 94008, 94021, 94044; Projectile 17610, 17614, 17619, 17623, 17631,
  17645, 17659, 17728, 17756, 17865, 27536, 39082, 41728, 51216; Gore 1017,
  1068, 1213, 1243, 1300, 1330; Mount 3507, 4582, 4615; WorldItem 1063, 1076;
  Utils 627, 632, 637, 640.
- `Collision.SlopeCollision` — **13 sites / 7 files**: Player 23859; NPC 93966,
  93989; Projectile 17672, 17761, 17821, 17868, 20489; Gore 1110, 1244; Mount
  3577; WorldItem 1079; Utils 571.
- `Collision.StepUp` / `StepDown` — Player 23702, 23708, 23713, 28251, 28257,
  28262.
- `Collision.WetCollision` / `LavaCollision` / `honey` / `shimmer` — Player
  27922, 27865, 27923, 27924, 29118, 42847; Projectile 10957, 10958, 16812,
  16816; NPC 94347, 94351; WorldItem 877, 882, 883, 887; Dust 250, 1915, 2025;
  Rain 120; MessageBuffer 1540; Item 41929; Utils 622.
- `SolidCollision`/`SolidTiles` — WorldGen 5065, 5273, 5439, 5825, 63785,
  72485…; NPC 1472, 5947, 19024, 19684…; Wiring 2343, 2398, 2466; Player many
  (19814, 22849, 24436, 26358, 33723, 42500, 42847, 45982, 52763, …); Utils
  543, 572, 622; Rain 120; Dust several; Mount 6249, 6698.
- `HurtTiles`/`AnyHurtingTiles` — Player 29195; Utils 622.
- `HitTiles` — Projectile 18065…20123 (18+ sites).
- `SwitchTiles` — Player 28485 (objType 5), NPC 91743 (2), Projectile 17100
  (3), 17805 (4), 19883 (4).
- `GetTileRotation` — Mount 3843. `AimingLaserScan` — Player 50222, 57574.
  `GetWaterLine` — Player 23634, NPC 23673, 23803. `ExpandVertically` —
  StrayMethods 53, 71, 89, 122, 127; Main 33306.
  `ApplyConveyorBeltMovementToVelocity` — WorldItem 876. `StepConveyorBelt` —
  Player 23744, 28440. `EmptyTile` — WorldGen 32172, 51995, 52037, 52288,
  59970; DelegateMethods 581.
- `CanHit`/`CanHitLine`/`CanHitWithCheck` — Player (20532, 20692, 20730,
  20767, 33740, 42853, 42918, 42939, 48115, …), NPC (5577, 19684, 21587,
  22096, 22918, …), Mount 4976/5286, Main 47128.

**Callees from Collision into other major classes**

- `Main`: tile grid + tables (section 2).
- `Tile` accessors: `active` 591, `inActive` 608, `nactive` 242, `slope` 710,
  `halfBrick` 676, `blockType` 204, `leftSlope` 312, `rightSlope` 322,
  `topSlope` 292, `bottomSlope` 302, `liquid` field, `lava` 347, `honey` 364,
  `shimmer` 381, `frameX`/`frameY`/`wall`/`type` fields.
- `WorldGen.InWorld` (WorldGen.cs:9640), `WorldGen.SolidTile3` (71226),
  `WorldGen.PlatformProperTopFrame` (70914, used by `SolidCollision` 2771),
  `WorldGen.KillTile` (3069, 3116, 3363).
- `Framing.GetTileSafely` (Framing.cs:426, used by `GetWaterLineIterate` 1557).
- `Utils`: `Clamp<T>` (Utils.cs:223), `FloatIntersect` (998),
  `RectangleLineCollision` (2004), `RotatedBy` (1744), `Swap` (216),
  `SafeNormalize` (1928 via caller `AimingLaserScan` 4627),
  `ToTileCoordinates` (1891, `IsWorldPointSolid` 1439).
- `TileID.Sets`: `Platforms`, `ForAdvancedCollision.ClosedDoors`,
  `Suffocate`, `TouchDamageBleeding`, `TouchDamageImmediate`, `TouchDamageHot`,
  `IgnoredByNpcStepUp`, `ConveyorDirection`.
- `Dust.NewDust`, `Wiring.HitSwitch`, `NetMessage.SendData`, `Entity`,
  `WorldItem`, `Player` (`fireWalk` in `CanTileHurt` 3233), `NPCAimedTarget`
  (`Terraria.DataStructures/NPCAimedTarget.cs:6`).

## 7. Update order within the tick

`Collision` has no tick of its own; it is a library. Two orders matter:

**a) Per-call side-effect order**

- `TileCollision` / `noSlopeCollision` / `AdvancedTileCollision`: reset
  `up=false; down=false;` at entry (2301–2302 / 2040–2041 / 4455–4456), then a
  single row-major scan `for x { for y { … } }`, then return. Any internal call
  by a caller afterwards that resets them destroys the values.
- `SlopeCollision`: reset `stair=false; stairFall=false;` (1798–1799) and
  `sloping=false` (1803), scan tiles, compute `vector2`/`vector3`, then call
  `TileCollision(position, velocity, Width, Height)` at 2003 with **default**
  `gravDir=1, fallThrough=false`. That call resets `up`/`down`, so after
  `SlopeCollision` the `up`/`down` flags describe the slope-adjusted sweep, not
  the original one.
- `WetCollision`: reset `honey=false; shimmer=false;` (1577–1578), scan, return
  on first hit — so which liquid "wins" depends on scan order.
- `GetWaterLine`: allocates missing `Tile`s at `(X,Y-2..Y+1)` (1508–1523).

**b) The caller order that matters for physics** (observed in `Player.cs`):
`WalkDownSlope` 23595 → `GetWaterLine` 23634 → `StepDown` 23702 →
`StepUp` 23708/23713 → `WaterCollision` 23723 → `StepConveyorBelt` 23744 →
`TileCollision` 23776 → `SlopeCollision` 23859 (with `stairFall` from the
same call). `SlopeCollision` also calls `TileCollision` internally at 2003, so
`TileCollision` runs twice per slope pass.

## 8. Smallest slice to port and verify first

Stage the port so each step has an independent dump diff:

1. **Pure geometry (no world):** `CheckAABBvAABBCollision` (186–193). One
   function, four `Vector2` inputs, strict `<`/`>` chain. Verify with generated
   vector-pair fixtures only; no oracle dump needed.
2. **Read-only tile raster:** `SolidCollision(Vector2,int,int)` (2713–2746) and
   `SolidTiles(int,int,int,int)` (3468–3501). These exercise the tile window,
   clamping to `[0,maxTilesX-1]` / `[0,maxTilesY-40]`, `halfBrick` offset and
   `tileSolid && !tileSolidTop`.
3. **Core movement:** `TileCollision` (2299–2460), then
   `SlopeCollision` (1796–2036), then `TileCollisionInStepsOf16` (2462–2493)
   and `TryChangingSizeFromBottomCenter` (2495–2545).
4. **Liquids:** `WetCollision` (1575–1655), `LavaCollision`, `DrownCollision`,
   `GetWaterLine`.
5. Conveyors and hurt tiles last (`ApplyConveyorBeltMovementToVelocity` needs
   `WorldItem` and the `TileContact` pipeline).

**Dumps needed** (oracle recorder convention: `~/terraria-oracle/dumps/<case>/`,
manifest in `recordings/<case>.md`; format is *not yet frozen* — PLAN Stage 3
says "Not started", so treat this as the requirement list):

- Per case: call name + variant, `Position`, `Velocity`, `Width`, `Height`,
  all flags (`fallThrough`, `fall2`, `gravDir`, `ignoreDoors`,
  `ignoreAetheriumPlatforms`, `hoik`, `fall`, `includeSlopes`, `lavaWalk`).
- Output: returned `Vector2`/`Vector4` (hex-float so the diff can be exact) and
  `up`, `down`, `stair`, `stairFall`, `honey`, `shimmer`.
- Tile window: at least `[minX-3 .. maxX+3] × [minY-3 .. maxY+3]` expanded
  around the input AABB, with per-tile `active`, `inActive`, `type`, `slope`,
  `halfBrick`, `frameX`, `frameY`, `liquid`, `wall`.
- `maxTilesX`, `maxTilesY`, `bottomWorld`.
- The `tileSolid`, `tileSolidTop` and `wallHouse` tables (or a hash + full
  table dump once), because `Type` alone does not determine solidity after
  `Main` initialisation.
- For `HitLine`/`CanHitLine`, dump the whole traversed corridor or a
  full-tile-array hash; the path is data-dependent.
- Two identical runs byte-identical (recorder rule).

Cases: flat floor, half-brick step, all four slopes, platform
(`tileSolidTop` + `frameY==0`), actuated tile (`inActive`), door tile,
`gravDir=±1`, negative coordinates near the world edge, zero velocity, and the
1-pixel wall-adjacent positions that exercise the `0.1f`/`0.01f` bisectors.

## 9. Risks

**Hidden global state and reentrancy**

- The eight result flags are process-global. A Rust port that returns them
  structurally avoids a whole class of bugs; a port that keeps them must forbid
  nested calls. Evidence: `SlopeCollision` → `TileCollision` (2003) resets
  `up`/`down`; `TileCollisionInStepsOf16` calls `SlopeCollision` then
  `TileCollision` in a loop (2474–2489); `StepConveyorBelt` calls
  `TileCollision` three times (4335, 4339, 4345).
- `contacts` and `_cacheForConveyorBelts` are static mutable lists (65, 67).
  They are not reentrant: `ApplyConveyorBeltMovementToVelocity` leaves
  `contacts` populated for the caller. Any parallel entity pass must own one
  buffer per worker/world.
- `WetCollision` sets `honey`/`shimmer` and returns; a caller that reads them
  after any other collision call gets stale values.

**World mutation from "read-only" queries**

- `GetWaterLine` 1508–1523, `GetWaterLineIterate` 1562–1565, `WalkDownSlope`
  1716–1719, `TileCollision` 2408–2411 / 2428–2431, `AdvancedTileCollision`
  4545–4548 / 4565–4568 and `StepDown` 3597–3604 assign `new Tile()` into
  `Main.tile` when a slot is null. In Rust, `World` must allow this (or the
  harness must guarantee a fully populated grid so the branch is dead).
- `StepConveyorBelt` temporarily mutates the entity: for `Player` it does
  `height -= 5; position.Y += 5f` before the scan and restores after
  (4225–4226, 4319–4320). An early `return`? There is none between the two, but
  an exception would leave the player shifted.
- `ApplyConveyorBeltMovementToVelocity` writes `item.position`, `item.Right`,
  `item.Bottom` directly (4100, 4117, 4134, 4149, 4203).

**Dead / unreachable code to delete deliberately, not accidentally**

- `sloping` (53) is assigned once (1803) and never read.
- `landMine` (55) is never read or written.
- `bottomFluff` (63) is never used; the literal `40` is repeated ~40 times.
- `StickyTiles` 3438 RNG path is unreachable (see §3).
- `canHit`'s `catch` returns false and `HitLine` sets `col` to the start point
  on exception — error paths become real behaviour on out-of-range data.
- `EmptyTile` scans `k < 255` over `Main.player[256]` (1368), so player slot 255
  is ignored.
- `Utils.RectangleLineCollision` (Utils.cs:2019–2025) checks `array[0]` on
  every loop iteration instead of `array[i]`. `CheckAABBvLineCollision2`
  inherits that bug; replicate it for byte-identical dumps.
- `DistFromSeg` (122) ignores its `radius` argument and never writes `u`.

**Float-order sensitivity (must be replicated exactly)**

- Tile window uses truncating casts, not floor:
  `(int)(Position.X / 16f) - 1`, `(int)((Position.X + (float)Width) / 16f) + 2`
  (2307–2310 and every sibling). Clamp afterwards to `[0,maxTilesX-1]` and
  `[0,maxTilesY-40]`.
- Overlap tests are written as `vector2.X + (float)Width > vector4.X`, i.e.
  add-then-compare, never `Width > vector4.X - vector2.X`. Same for Y.
- Half-brick: `vector4.Y += 8f` while `num7 -= 8` is **int** arithmetic
  (2350–2354).
- Down result: `vector4.Y - (vector3.Y + (float)Height) + ((gravDir == -1) ? -0.01f : 0f)`
  (2401).
- Up result: `vector4.Y + (float)num7 - vector3.Y + ((gravDir == 1) ? 0.01f : 0f)`
  (2451).
- Side result: `vector4.X - (vector3.X + (float)Width)` (2418) and
  `vector4.X + 16f - vector3.X` (2438).
- Slope pass-through: `vector3.Y + (float)Height - Math.Abs(Velocity.X) <= vector4.Y + (float)num7`
  (2375/2379) — the `Math.Abs(Velocity.X)` term is float and must not be
  recomputed from an int.
- `SlopeCollision` per-slope offset: slope 1/3 → `Position.X - vector4.X`;
  slope 2/4 → `vector4.X + 16f - (Position.X + (float)Width)` (1887–1891,
  1929–1933); then `Position.Y <= vector4.Y + 16f - num4`, `num7 = vector4.Y -
  (vector.Y + (float)Height) + num4`, `vector2.Y = Position.Y + num7`,
  and the `vector3.Y < 0.0101f` clamp to `0.0101f` (1902/1917).
- Post-slope X nudge: `num9 = velocity.Y - vector5.Y; vector2.X = Position.X - num9`
  / `+ num9` (2006–2015, 2022–2031).
- Liquid height: `num6 = 256 - tile.liquid` is int→float, then `/= 32f`, then
  `* 2f`; `num5 -= (int)(num6 * 2f)` (1423–1426, 1613–1616, 1677–1680).
  `WaterCollision` instead uses integer `liquid / 32 * 2 + 2` (2813).
- `GetWaterLine`: `waterLineHeight = Y * 16; waterLineHeight -= tile.liquid / 16`
  — integer division before the float subtraction (1530–1543).
- `SolidFullTiles` uses `(int)Math.Ceiling((pos.X + size.X) / 16f)` (3557–3558).
- Conveyor: integer `num3 * Overlap` accumulated into a float, thresholds
  `±8f`, `±4f`; velocity easing `velocity.Y + zero.Y * 6f / 60f` (4161, 4165,
  4169, 4173).
- `TileCollisionInStepsOf16` accumulates `num2 += 16f` in a float loop and
  compares `Vector2` with `!=` **bitwise** (2475, 2481, 2487). `IsClearSpotTest`
  and `FindCollisionTile` compare `Vector4`/`Vector2` parts with `!=` too
  (2552, 2576, 2618). Any epsilon-based comparison in Rust will diverge.

**Platform-specific / type-specific**

- `MathF.E` (61) is `2.7182817f`; the `-Epsilon < x && x < Epsilon` test in
  `CheckLinevLine` (98, 111) therefore treats a ±2.7 band as "collinear" —
  counter-intuitive, but required.
- `RotatedBy` (Utils.cs:1744) computes `Math.Cos`/`Math.Sin` in **double** then
  narrows to `float`; `DistFromSeg` keeps `double` throughout and only compares
  against `(double)Epsilon`. Do not "simplify" these to `f32`.
- `(int)float` truncation vs `(int)vec.X >> 4` in `ToTileCoordinates` differ for
  `-16 < x < 0`. `IsWorldPointSolid` and conveyor code use the latter;
  movement code uses the former. Keep both.
- `Math.Sign` returns `int`; `num14`/`num15` steering in `HitLine` /
  `CanHitLine` depends on it returning `0` for `0.0f` (664–665, 829–830).
- C# `bool & bool` (non-short-circuit) is used, e.g. 2083, 2391, 2768, 2771,
  3713, 3731, 3765. With side-effect-free operands this is semantically `&`,
  but keep the evaluation order when translating.
- `Main.tile` is indexed `[x, y]` (`Tile[,]`), not `[y, x]`.
