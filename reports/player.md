# Player.cs

Source: `~/terraria-oracle/src/Terraria1461/Terraria/Player.cs`, 57,846 lines.
`public class Player : Entity, IFixLoadedData` at line 45. `Player.Update(int)` is
lines 24529-28522 (~3,993 lines).

The oracle tree already carries harness patches (`Terraria.Testing`,
`DebugOptions`, `DebugVisualizer`, `Main.SwapRandom`), so line numbers are for the
patched oracle, not vanilla 1.4.6.1.

## 1. Purpose and the simulation states it owns

`Player` owns one player's input interpretation, movement, tile/liquid/NPC
collision response, buffs/equipment effects, item-use state, inventory side
effects, life/mana/breath, and net sync. `Update(int i)` is the whole per-player
tick and the only place player physics advances.

States owned:

- **Kinematics**: `position`, `velocity`, `oldPosition`, `oldVelocity`,
  `oldDirection`, `direction`, `width`, `height` (inherited from `Entity`).
- **Medium contact**: `wet`, `lavaWet`, `honeyWet`, `shimmerWet`, `wetCount`
  (`Entity`); `breath`, `breathMax`, `breathCD`, `lavaTime`, `lavaMax`, `lavaCD`.
- **Ground/air modifiers**: `gravity`, `maxFallSpeed`, `maxRunSpeed`,
  `runAcceleration`, `runSlowdown`, `accRunSpeed`, `jump`, `jumpHeight`,
  `jumpSpeed`, `gravDir`, `forcedGravity`, `wingTime`, `wingTimeMax`,
  `rocketTime`, dash fields, `stairFall`, `sliding`, `slideDir`, `pulley`,
  `onTrack`, `trackBoost`, `fullRotation`.
- **Life cycle**: `dead`, `deadTime`, `respawnTimer`, `ghost`, `statLife`,
  `statMana`, buff arrays.
- **Interaction state**: `control*`/`release*` bits, `itemAnimation`, `itemTime`,
  `selectedItemState`, `reuseDelay`, `attackCD`, static `tileTargetX/Y`.

## 2. Static and instance fields that carry simulation state, with types

Marked **World** = must live in the single `World` struct (per-player state lives
in `World.players: Vec<Player>`, not Rust globals).

### Base `Entity` (Terraria/Entity.cs)

| Field | Type | Line | World |
|---|---|---|---|
| `whoAmI` | `int` | 8 | yes (player index) |
| `position` | `Vector2` | 10 | yes |
| `velocity` | `Vector2` | 12 | yes |
| `oldPosition` | `Vector2` | 14 | yes |
| `oldVelocity` | `Vector2` | 16 | yes |
| `oldDirection` | `int` | 18 | yes |
| `direction` | `int` | 20 | yes |
| `width` | `int` | 22 | yes |
| `height` | `int` | 24 | yes |
| `wet` | `bool` | 26 | yes |
| `shimmerWet` | `bool` | 28 | yes |
| `honeyWet` | `bool` | 30 | yes |
| `wetCount` | `byte` | 32 | yes |
| `lavaWet` | `bool` | 34 | yes |

### Movement / collision fields (Player.cs)

| Field | Type | Line | World |
|---|---|---|---|
| `gravity` | `float` | 2500 | yes |
| `maxFallSpeed` | `float` | 2502 | yes |
| `maxRunSpeed` | `float` | 2504 | yes |
| `runAcceleration` | `float` | 2506 | yes |
| `runSlowdown` | `float` | 2508 | yes |
| `accRunSpeed` | `float` | 1044 | yes |
| `jump` | `int` | 1646 | yes |
| `autoJump`, `justJumped` | `bool` | 2704, 2706 | yes |
| `jumpSpeedBoost` | `float` | 2708 | yes |
| `extraFall` | `int` | 2710 | yes |
| `gravDir` | `float` | 1940 | yes |
| `forcedGravity` | `int` | 2844 | yes |
| `gravControl`, `gravControl2` | `bool` | 2846, 2848 | yes |
| `fallStart`, `fallStart2` | `int` | 2866, 2868 | yes |
| `stepSpeed` | `float` | 1604 | yes |
| `gfxOffY` | `float` | 1602 | yes (written by `StepDown`/`StepUp`) |
| `netOffset` | `Vector2` | 1606 | yes |
| `instantMovementAccumulatedThisFrame` | `Vector2` | 2558 | yes |
| `movementAbilitiesCache` | `PlayerMovementAccsCache` | 3088 | yes |
| `wetSlime` | `byte` | 1640 | yes |
| `breath`, `breathMax`, `breathCD` | `int` | 1506, 1504, 1502 | yes |
| `lavaTime`, `lavaMax`, `lavaCD` | `int` | 1512, 1510, 1508 | yes |
| `ignoreWater` | `bool` | 1514 | yes |
| `sticky`, `slippy`, `slippy2`, `powerrun`, `runningOnSand` | `bool` | 1104-1112 | yes |
| `iceSkate` / `spikedBoots` | `bool` / `int` | 1074, 1078 | yes |
| `waterWalk`, `waterWalk2` | `bool` | 2840, 2842 | yes |
| `sliding`, `slideDir`, `stairFall`, `sloping` | `bool`/`int` | 1068, 1070, 982, 1004 | yes |
| `pulley`, `pulleyDir`, `pulleyFrame`, `pulleyFrameCounter` | `bool`/`byte`/`int`/`float` | 1058, 1056, 1060, 1062 | yes |
| `ropeCount` | `int` | 1024 | yes |
| `carpet`, `canCarpet`, `carpetTime`, `carpetFrame`, `carpetFrameCounter` | `bool`/`int`/`float` | 1076, 1084, 1086, 1080, 1082 | yes |
| `grappling[20]`, `grapCount` | `int[]`, `int` | 2724, 2726 | yes |
| `GoingDownWithGrapple` | `bool` | 794 | yes |
| `wings`, `wingsLogic`, `hasWings`, `wingTime`, `wingTimeMax`, `wingFrame`, `wingFrameCounter` | `int`/`bool`/`float` | 1316-1326, 1314 | yes |
| `rocketTime`, `rocketTimeMax`, `rocketDelay`, `rocketDelay2`, `rocketSoundDelay`, `rocketRelease`, `rocketFrame`, `rocketBoots`, `vanityRocketBoots`, `canRocket` | `int`/`bool` | 2728-2746 | yes |
| `dashType`, `dash`, `dashTime`, `timeSinceLastDashStarted`, `dashDelay`, `eocDash`, `eocHit` | `int` | 1030-1042 | yes |
| `solarDashing`, `solarDashConsumedFlare` | `bool` | 904, 906 | yes |
| `mount` | `Mount` | 2110 | yes (opaque per-player object) |
| `onTrack`, `cartRampTime`, `cartFlip`, `trackBoost`, `lastBoost`, `fullRotation`, `fullRotationOrigin` | `bool`/`int`/`float`/`Vector2` | 2100-2108, 1594, 1596 | yes |
| Cloud/Sandstorm/Blizzard/Fart/Sail/Unicorn/Santank/WallOfFleshGoat/Basilisk `hasJumpOption_*`, `canJumpAgain_*`, `isPerformingJump_*`; `isPerformingJump_DownDash`, `downDashTime` | `bool`/`int` | 2644-2702 | yes |
| `dead`, `deadTime`, `respawnTimer`, `ghost` | `bool`/`int` | 1614, 1616, 1620, 1334 | yes |

### Statics that are simulation state or globally shared

| Field | Type | Line | Note |
|---|---|---|---|
| `tileRangeX`, `tileRangeY` | `static int` | 2480, 2482 | mutated by smart cursor; **World** |
| `tileTargetX`, `tileTargetY` | `static int` | 2488, 2490 | shared cursor target; **World** |
| `originalRunSpeed` | `static float` 3f | 2492 | effectively const; World/config |
| `defaultGravity` | `static float` 0.4f | 2494 | const |
| `jumpHeight` | `static int` 15 | 2496 | const |
| `jumpSpeed` | `static float` 5.01f | 2498 | const |
| `defaultItemGrabRange` | `static int` 42 | 2524 | World |
| `itemGrabSpeed`, `itemGrabSpeedMax` | `static float` 0.45f / 4f | 2526, 2528 | const |
| `deadForGood` | `static bool` | 1612 | **World** |
| `lastPound` | `static bool` | 3156 | **World** |
| `BlockInteractionWithProjectiles` | `static int` 3 | 3008 | World |
| `FlexibleWandRandomSeed`, `FlexibleWandCycleOffset`, `FlexibleWandLastPosition` | `static int`,`int`,`Point` | 3148-3152 | **World** (RNG-adjacent) |
| `GetItemLogger` | `static PlayerGetItemLogger` | 3146 | instrumentation |
| `manaSickTime`, `taxRate`, `AFKTimeNeededForAutoKiting`, `nameLen`, `musicNotes`, `crystalLeafDamage`, `crystalLeafKB`, `PaladinsShieldRange` | statics | 958, 818, 980, 1422, 3166, 824, 826, 830 | tuning constants |
| `SmartBlocksEnabled`, `SmartAxeAfterPickaxe`, `SmartCursorHoldCanReleaseMidUse`, `StackToChestsPreferredMode`, `CraftFromNearbyChests`, `HoverControl`, `PanControl_*`, `CraftingGridControl`, `DashControl`, `ShowLoadoutShareHint` | statics | 327-368 | settings, World/config |
| `ENCRYPTION_KEY` | `static byte[]` | 782 | save/load only |
| `_localMinionRespawner`, `_smartInteractSys` | static object | 2994, 3034 | **World** (shared, mutable) |
| `_hallucinationCandidates`, `_oldestProjCheckList`, `_minionCountBuffer`, `_pickAmmo_foundAmmo` | `static List<...>` | 3026, 3170, 3174, 3176 | **World** (shared scratch) |
| `_torchAttackPosX/Y[400]`, `_tentacleSpikesMax5`, `_bloodButchererMax5` | `static int[]`/`Point[]` | 3064-3066, 3160-3162 | **World** |
| `AmmoSlotOrder_*` | `static readonly int[]` | 3178-3183 | const |
| `_visualCloneDummyData`, `_visualCloneStream/Writer/Reader`, `IOLock` | statics | 3214-3220, 3185 | clone/save only |

## 3. Every RNG call

All draws here are `Main.rand.*` (`UnifiedRandom`). Under the harness,
`Player.Update` runs inside `using (SwapRandom("UpdatePlayers"))`
(`Main.cs:17992-17995`). `Main.SwapRandom` (`Main.cs:3339-3349`) installs
`_rngs["UpdatePlayers"] = new UnifiedRandom(_sessionRngSeed ^ "UpdatePlayers".GetHashCode())`.
The player phase therefore has its **own RNG stream**, isolated from the NPC,
item, and dust phases. Draw order within the player phase still matters: any
conditional draw shifts every later draw for the same player and every later
player in `UpdateWorld_Players`.

Exact total call sites: **unknown**. The available grep tool caps at 1000
matches and `Main.rand` is used throughout the 57k-line file. Every
`Main.rand.Next*`, `NextFloat`, `NextVector2*`, `RotatedByRandom`,
`Utils.SelectRandom(Main.rand, ...)` is one draw.

Simulation-affecting sites:

| Line | Method | Draw | Order-sensitive |
|---|---|---|---|
| 23497 | `CheckCrackedBrickBreak` | `Main.rand.Next(2, 12)` vs `abs(velocity.X)` | **yes**; one of 2 unconditional draws per local tick |
| 23501 | `CheckCrackedBrickBreak` | `Main.rand.Next(2, 12)` vs `velocity.Y` | **yes**; decides `WorldGen.KillTile` |
| 23115 | `StickyMovement` | `Main.rand.Next(20,100)` or `(80,300)` | **yes**; cobweb/tile 51 break |
| 27773 | `Update` minecart ram | `Main.rand.Next(1,101) <= crit` | **yes**; crit |
| 21245 | `DashMovement` (EOC) | `Main.rand.Next(100) < meleeCrit` | **yes** |
| 21313 | `DashMovement` (solar) | `Main.rand.Next(100) < meleeCrit` | **yes** |
| 31681 | `Update_NPCCollision` | `Main.DamageVar(dmg, -luck)` | **yes**; damage roll |
| 5886 | `QuickBuff` | `Main.rand.Next(3)` | yes; buff type |
| 6497-6694 | `StatusToNPC`, `StatusToPlayerPvP` | `Next(5..20)`, `Next(2/3/4/...)` | yes; debuff duration |
| 6941-6970 | `OnHit` | `Next(2)`, `Next(4)*10`, `Next(screenHeight)` | yes for projectile/afterimage state |
| 18289-18347 | `RollLuck*`, `GetClosestRollLuck*` | luck rolls | yes |
| 7842-7857 | prefix/reforge roll | `Next(-20..20)`, gated `Next(5/10/15/20)` | yes; item stat |
| 7018-8300 | present/boss bag/crate/fishing loot | many `Next` | yes; item outcomes |
| 14136 | `SpawnHallucination` | dust/hallucination | mostly visual |
| 159 | `RabbitOrderFrameHelper.Update` | `Next(1,4)`, `Next(180,3600)` | cosmetic pet frame |

Visual-only but stream-consuming: 24817+ mana-heat dust, 26056/26066
vortex-stealth dust, 26162/26166 chlorophyte spore, 27226-27523 wing dust by
wing id, 19988-20073 minecart wheel sparks, 23974-24160 `MakeFloorDust`,
27984/28078 splash dust, 28000+ splash sounds, 23199-23249 honey dust, on-hit
afterimages, `UpdatePets`, most `Dust.NewDust` paths.

There is no `new Random(...)` in `Player.Update`. The only seeding read is
`Main.rand = new UnifiedRandom((int)DateTime.Now.Ticks)` in `LoadPlayer`
(55791), and only when `Main.rand == null`.

## 4. Wall-clock, DateTime, Environment.TickCount, frame-time reads

- `DateTime lastDeathTime` (834), written `DateTime.Now` at 39226.
- `DateTime dpsStart/dpsEnd/dpsLastHit` (2606-2610); `DateTime.Now` at 13159
  and 54938-54969 (damage-meter UI).
- `long lastTimePlayerWasSaved` (1630); `DateTime.UtcNow.ToBinary()` at 55632
  and 56494. **56494-56495 computes a respawn-timer value from wall-clock
  elapsed time since last save**; inject this as a dump field.
- `File.GetLastWriteTimeUtc(playerPath).ToBinary()` at 55822 (load fallback).
- `Main.rand = new UnifiedRandom((int)DateTime.Now.Ticks)` at 55791 (load
  fallback).
- `Main.GameUpdateCount` read only in debug text at 4398, 4424, 4435.
- `Main.time` / `Main.dayTime` are simulation clock, not wall clock: 25872,
  33039, 42622-42630, 44403-44470, 52922-52934.
- No `Environment.TickCount`, no `Stopwatch`, no `GameTime`/`Main.frameRate`
  read in `Player.cs`.

## 5. XNA/FNA/rendering/audio/input dependencies

`using Microsoft.Xna.Framework` at line 8. No `Texture2D`, `SpriteBatch`, or
`GraphicsDevice` in this file.

**Needed by simulation**

- `Vector2`, `Vector4` (`SlopeCollision`/`WalkDownSlope` results), `Rectangle`
  (`Hitbox`, `Intersects`, `Inflate`), `Point` (`TouchedTiles`, tile targets).
- `MathHelper.Clamp`/`Lerp` in movement and mount hover (e.g. 26649, 26925,
  27135, 27333).
- `Color` only as data for dust/hair/visual fields; not physics.
- Terraria math helpers: `Utils.Clamp`, `Utils.Remap`, `Utils.SelectRandom`,
  `RotatedBy`, `RotatedByRandom`, `SafeNormalize`, `NextVector2*`.

**Presentation only**

- `SoundEngine.PlaySound`, `SoundID.*`.
- `Dust.NewDust*`, `Dust.*`, `Main.dust`.
- `ParticleOrchestrator.*`.
- `GameShaders.Armor.GetSecondaryShader`.
- `Lighting.AddLight`.
- `PlayerInput.Triggers.*`, `PlayerInput.UsingGamepad`,
  `PlayerInput.UsingGamepadUI`, `PlayerInput.GrappleAndInteractAreShared`,
  `PlayerInput.NavigatorUnCachePosition`, `PlayerInput.InBuildingMode`.
- `Main.mouseX/Y`, `Main.mouseLeft/Right/Release`, `Main.mouseItem`,
  `Main.screenPosition`, `Main.screenHeight`, `Main.screenWidth`,
  `Main.mapFullscreen*`, `Main.mapStyle`, `Main.cameraX`.
- `DebugVisualizer`, `DebugOptions`, `Terraria.Testing`.
- `AchievementsHelper.*`, `Main.NewText` debug.
- `SmartCursorHelper`, `SmartInteractLookup`, `TileObject.objectPreview` (UI
  target selection; mutates static `tileTargetX/Y`).

`Main.cameraX` is written inside pulley physics (26421, 26526, 26540, 26558,
26575, 26589, 26648) and clamped at 26649, but only for `i == Main.myPlayer`;
visual camera state is entangled with simulation ordering.

## 6. External callers and callees that cross into other major classes

**Callers**

- `Main.UpdateWorld_Players()` at `Main.cs:18062-18114` loops
  `player[i].Update(i)` for active players 0-254 (call at 18078), inside
  `SwapRandom("UpdatePlayers")` (`Main.cs:17992`). After the loop, local-player
  godmode clamp at 18104-18112.
- Construction/load: `Player.LoadPlayer` (55782), `SerializedClone` (55847),
  `Deserialize`, `EnterWorld` (307), `PlayerConnect`/`PlayerDisconnect`
  (296/301).
- `Main.cs:39263` `player.PlayerFrame()`; `Main.cs:45728` dresser dummy;
  `Main.cs:53209` pending player.
- `Main.cs:17644` `LocalPlayer.UpdateNearbyCraftingTiles()`; `Main.cs:64195`
  `LocalPlayer.UpdateSceneMetrics()`.
- `MessageBuffer.cs:3971` `Player.Hurt`; `3990` `Player.KillMe` (network).
- `Projectile.cs:14670,14872,15061,50419`; `Mount.cs:3107` `Hurt`.
- `Projectile.cs:53679` `UpdateBlacklistedTilesForGrappling()`.

**Callees**

- `Collision`: `TileCollision` (23776, wrapper 23768), `WalkDownSlope` (23595),
  `SlopeCollision` (23859), `StepDown` (23702, 28251), `StepUp` (23708, 28257),
  `StepConveyorBelt` (23744, 28440), `WaterCollision` (23723), `WetCollision`
  (27922), `LavaCollision` (27865), `DrownCollision` (23364), `StickyTiles`
  (23099), `IsClearSpotTest`/`FindCollisionTile` (57819-57825),
  `SolidCollision`, `SwitchTiles` (28485), `GetWaterLine` (23634), `HurtTile`
  (27804).
- `WorldGen`: `InWorld` (24683), `IsRope` (26394, 26409, 26449, 26497, 26505),
  `KillTile` (23118, 23553, 23579), `SolidTile` (23551),
  `SolidTileAllowBottomSlope` (23510).
- `NPC`: `GetMeleeCollisionData` (31651), `CanHit`, `Main.npc`,
  `NPC.brainOfGravity` (26476), banner buff (31682).
- `Item`: `ItemCheckWrapped` (28498), `HeldItem`, `inventory`,
  `Item.potionDelay`/`restorationDelay`/`eggnogDelay`/`mushroomDelay`
  (25859-25866).
- `Projectile`: `NewProjectile` in dash (21330), `Main.projectile`, caches
  (12260).
- `Mount`/`Minecart`: `mount.UpdateEffects` (25839), `CanFly`/`Flight`/`Hover`
  (27144-27150), `Minecart.TrackCollision` (28315), `TrackRotation` (28325).
- `PressurePlateHelper.UpdatePlayerPosition` (28487).
- `Lighting.AddLight` (24674-24676, 24753-24761).
- `NetMessage.SendData` (25934, 25981, 26025, 28449, 23537, 23582).
- `BuffID`/`AddBuff`/`DelBuff`/`ClearBuff` (5258, 5446, 5467).
- `PlayerInput`, `SoundEngine`, `Dust`, `ParticleOrchestrator`, `GameShaders`,
  `AchievementsHelper`, `SceneMetrics`, `DD2Event`, `TileObject`, `Sign`,
  `Chest`, `SmartCursorHelper`.

## 7. Update order within the tick

`Player.Update(i)` at 24529. Condensed order:

1. Local helpers: `LockOnHelper.Update` 24533, `DontStarveDarknessDamageDealer.Update`
   24537, `LockGamepadTileInteractions` 24541.
2. Reset constants: `maxFallSpeed=10`, `gravity=defaultGravity`, `jumpHeight=15`,
   `jumpSpeed=5.01`, `maxRunSpeed=originalRunSpeed`, `runAcceleration=0.08`,
   `runSlowdown=0.2`, `accRunSpeed=maxRunSpeed` (24543-24550);
   `maxFallSpeed += 0.01f` 24616.
3. Medium overrides: down-dash water, shimmer, honey, merman, trident, water,
   vortex (24561-24615).
4. Timers/decrements: emote, ghostDmg, lifeSteal; `ResizeHitbox` 24669.
5. Out-of-range check for remote players 24679-24716: if outside
   `WorldGen.InWorld(...,4)` or null tiles, `UpdateBuffs(i)`, `PlayerFrame()`,
   return.
6. Local-only: `Update_SnappingStone`/`HarpyCharm`/`AmmoCycler`/`SnakeBand`/
   `SentryBackpack`/`TimerCrit` 24742-24747.
7. `TagEffectStack.Update` 24769, `IntentionGuesser.Update` 24770,
   `UpdateHairDyeDust` 24771, `UpdateMiscCounter` 24772.
8. `UpdateSocialShadow` 24869, `UpdateTeleportVisuals` 24870,
   **`whoAmI = i` 24871**.
9. Local: `PurgeDD2EnergyCrystals`, `TryPortalJumping`, `doorHelper.Update`
   24874-24882.
10. `UpdateBiomes` 24915, `UpdateMinionTarget` 24916 (local).
11. Ghost return 24922-24926; dead return `UpdateDead` + `ResetProjectileCaches`
    + `UpdateProjectileCaches` 24927-24933.
12. `TrySpawningFaelings` 24934; input copy
    `PlayerInput.Triggers.Current.CopyInto(this)` 24948; input sanity/confused/
    cartFlip 25174-25195; double-tap/hold timers 25200-25252.
13. `UpdateImmunity` 25637; timer decrements 25638-25653; `ResetEffects` 25672;
    `UpdateDyes` 25673; creative godmode 25674.
14. `UpdateProjectileCaches` 25746; `UpdateBuffs` 25747; `UpdatePet`/
    `UpdatePetLight` 25754-25755; merman/werewolf 25758-25788.
15. `UpdateEquips` 25814; `UpdateSunScorch` 25815; `DoUnbreakableWallScan`
    25816; `UpdatePermanentBoosters` 25825; `UpdateLuck` 25826;
    `shimmerUnstuckHelper.Update` 25827; portable stool 25828.
16. `UpdateArmorLights` 25865; `UpdateArmorSets` 25866; achievement checks
    25868-25885.
17. `UpdateLifeRegen` 26161; chlorophyte spore 26162; `UpdateManaRegen` 26179;
    `moveSpeed`/`runAcceleration`/`maxRunSpeed` scaling 26188-26194;
    `UpdateJumpHeight` 26195; buff immunity purge 26196-26202; armor/weapon
    debuffs 26203-26218.
18. Mount cache copy/paste 26221-26228; double-jump refresh 26229-26283;
    carpet flags 26284-26299; `ropeCount--` 26300.
19. `FindPulley` 26306; `UpdatePettingAnimal` 26308; `sitting.UpdateSitting`
    26309; `sleeping.UpdateState` 26310; `eyeHelper.Update` 26311.
20. Pulley branch 26312-26677 (rope snap, vertical physics, `DashMovement`
    26675, `UpdateControlHolds` 26676).
21. Else if not grappling 26678-27581: speed modifiers 26680-26807; mount speed
    26808-26872; **`HorizontalMovement` 26873**; gravity direction 26874-26922;
    `UpdateControlHolds` 26927; **`JumpMovement` 26929**; **`DashMovement`
    26942**; `WallClimbMovement`/`WallslideMovement` 26943-26950;
    **`CarpetMovement` 26951**; `DoubleJumpVisuals` 26952; wings/rocket/hover/
    gravity 26957-27579.
22. Wing hover damping 27586-27611; `GrabItems` 27614; `LookForTileInteractions`
    27616.
23. `tongued` pull 27617-27666; local `WOFTongue`, grapple, sign/chest
    27667-27731; minecart NPC ram + crit 27732-27800;
    **`Update_NPCCollision` 27801**; hurt tile 27804; `TryToShimmerUnstuck`
    27810.
24. Release flags/left-right timers 27812-27846.
25. **`GrappleMovement` 27847; `StickyMovement` 27848; `CheckDrowning` 27849.**
26. Lava collision 27850-27921; water/honey/shimmer detection 27922-28194;
    snow debuff 28195; `gfxOffY` stepping 28199-28230.
27. Local: `CheckIceBreak`/`CheckCrackedBrickBreak` 28231-28238.
28. `SlopeDownMovement` 28241; `Collision.StepDown`/`StepUp` 28249-28263.
29. **`oldPosition = position; oldDirection = direction` 28265-28266**;
    minecart `TrackCollision` 28290-28371.
30. **Position integration**: `tongued` 28385, `shimmering` 28390,
    `WetCollision` 28396-28404, `DryCollision` 28408-28430.
31. **`UpdateTouchingTiles` 28432**; `TryBouncingBlocks` 28433;
    `TryLandingOnDetonator` 28434; `SlopingCollision` 28437;
    `StepConveyorBelt` 28440.
32. Floor flags `FloorVisuals` 28481; `Collision.SwitchTiles` 28485;
    `PressurePlateHelper.UpdatePlayerPosition` 28487; `BordersMovement` 28488.
33. `ItemCheckWrapped(i)` 28498; `PlayerFrame()` 28499;
    `DoDeadCellsBeheadedParticles` 28500; stat clamps 28505-28512;
    `grappling[0]=-1; grapCount=0` 28513-28514; `UpdateReleaseUseTile` 28515;
    `UpdateAdvancedShadows` 28516.

Key ordering facts: **item use (`ItemCheckWrapped`) happens after movement and
collision**, and `whoAmI` is assigned mid-function at 24871.

## 8. Smallest slice that can be ported and verified first, and the dumps it needs

**Slice P0 — dry horizontal locomotion and tile collision for one player.**

Implement `Player::update` as a skeleton with all non-P0 branches stubbed out
(no buffs/equips, liquids, NPCs, items, mounts/wings/grapple/pulley/dash).
Exercise only:

- gravity selection defaults 24543-24550;
- `HorizontalMovement` 19884 (only the `controlLeft`/`controlRight` branches
  19960-20120);
- `JumpMovement` 20676;
- `DryCollision` 23671 -> `TileCollision` 23768 -> `Collision.TileCollision`;
- `SlopeDownMovement` 23589, `Collision.StepDown`/`StepUp`, `SlopingCollision`
  23853;
- `UpdateTouchingTiles` 57814;
- flags at 28463-28478 (`Collision.up/down` => `velocity.Y = ±0.01`,
  `jump = 0`).

**Dumps needed** — per tick, per player:

```
tick: u64
input: {left,right,up,down,jump,useItem,useTile,throw,hook,smart,mount,dash}
position: (f32,f32)
velocity: (f32,f32)
oldPosition: (f32,f32)
direction: i32
gravity,maxFallSpeed,maxRunSpeed,runAcceleration,runSlowdown,accRunSpeed: f32
jump: i32
wet,lavaWet,honeyWet,shimmerWet,wetCount: bool/bool/bool/bool/u8
fallStart,stepSpeed: i32,f32
stairFall,sliding,slideDir,pulley,onTrack: bool/bool/i32/bool/bool
mountActive: bool
rngDrawsThisTick: u32   // must equal 2 for local CheckCrackedBrickBreak in P0.5
```

Plus a static world slice: tile `active`, `type`, `slope`, `halfBlock`,
`actuated`, `liquid`, `liquidType`, and `Main.tileSolid`/`tileSolidTop` tables
for `player ± 32` tiles. Header: oracle build (`1.4.6.1`), dump format version,
`_sessionRngSeed`, recording id.

Recording cases: (a) idle 120 ticks, (b) walk right 120 ticks from rest,
(c) walk left, (d) single jump on flat ground, (e) walk into a 1-tile step,
(f) 2-tile step blocked, (g) 45-degree slope up, (h) fall 20 tiles onto flat
ground. Compare `position`/`velocity` at 1e-4, all flags exact.

**P1** add `CheckCrackedBrickBreak`/`CheckIceBreak` and verify the two RNG draws
and `WorldGen.KillTile` effect. **P2** add water/lava/honey (`WetCollision`,
`CheckDrowning`). **P3** add NPC collision (`Update_NPCCollision`). Do not start
with the full `Update` body.

## 9. Risks

1. **`whoAmI` is assigned at 24871**, but guards at 24679 compare
   `whoAmI != Main.myPlayer` before that. Carry the loop index explicitly; do
   not rely on the struct field.
2. **Phase-scoped RNG.** `Main.rand` is swapped per phase (`Main.cs:3339`,
   `17992`). A single Rust RNG will diverge. Reproduce per-phase streams seeded
   from `session_seed ^ key_hash`, or record stream position per phase.
3. **`CheckCrackedBrickBreak` draws twice every local tick** (23497, 23501)
   even when nothing happens. Easy to miss; shifts every later player draw.
4. **Static scratch lists and cursor statics** (`tileTargetX/Y`,
   `_hallucinationCandidates`, `_minionCountBuffer`, `_oldestProjCheckList`,
   `_pickAmmo_foundAmmo`, `_torchAttackPos*`, `_smartInteractSys`,
   `_localMinionRespawner`) are shared across all players and ticks. In Rust
   they must be `World` fields; thread-locals break replay.
5. **Float order.** In-place sequences: `velocity.X -= runSlowdown;
   velocity.X -= runAcceleration` (19966-19968), `maxFallSpeed += 0.01f`
   (24616), `gravity *= num6` (24868), `velocity.Y *= 0.7f` then `-= 0.2f`
   (26551-26559), `velocity.Y -= 0.1f * gravDir` (27110). FMA off, `f32`
   everywhere, same order. `Main.worldSurface` is `double` and mixed with
   `float` at 24848, 28913.
6. **Player mutates the world.** `CheckIceBreak` (23579),
   `CheckCrackedBrickBreak` (23553), `StickyMovement` (23118) call
   `WorldGen.KillTile`; tile hash and network sends must reflect that.
7. **`gfxOffY`/`stepSpeed` are visual but written by `Collision.StepDown/StepUp`
   and read back**, so they participate in the collision call signature; keep
   them even if unrendered.
8. **Wall-clock in respawn logic** at 56494-56495. Replace with a dump-supplied
   `seconds_since_save`, or respawn timing diverges.
9. **Save/load crypto and file mtime** (`RijndaelManaged` 55797,
   `File.GetLastWriteTimeUtc` 55822, `DateTime.Now.Ticks` 55791) must never run
   in the headless sim; load from dump metadata.
10. **Presentation leaking into simulation order**: `Main.cameraX` writes in the
    pulley branch; `Main.screenHeight` in `OnHit` dust (6965); `Dust` calls that
    consume RNG. Stub them but preserve RNG draw counts where the original
    draws.
11. **`PlayerInput`/`Main.mouse*`** drive control bits and cursor targets;
    `SmartCursorHelper` writes static `tileTargetX/Y`. Inject recorded control
    bits and tile targets.
12. **Settings statics** (327-368) alter behaviour (`SmartBlocksEnabled`,
    `CraftFromNearbyChests`); pin them in the dump header.
