# NPC — mapping report (Terraria 1.4.6.1)

Source: `~/terraria-oracle/src/Terraria1461/Terraria/NPC.cs` (~96.6k lines), plus `Entity.cs`, `Dust.cs`, `Main.cs`.

## 1. Purpose and owned simulation states

`NPC` is the per-entity monster/critter/town-NPC class. It owns:

- Kinematics (`position`, `velocity`, `oldPosition`, `oldVelocity`, `direction`, `directionY`, `width`, `height`, `rotation`, `spriteDirection`) inherited from `Entity` (`Entity.cs:8-34`).
- AI state: `type`, `aiStyle`, `ai[4]`, `localAI[4]`, `aiAction`, `target`, `oldTarget`, `realLife`, `netID`, `generation`.
- Combat state: `life`, `lifeMax`, `defLifeMax`, `damage`, `defDamage`, `defense`, `defDefense`, `takenDamageMultiplier`, `knockBackResist`, `immune[256]`, `justHit`, `dontTakeDamage`, `immortal`, `boss`, `friendly`, `townNPC`.
- Buff/DOT state: `buffType[20]`, `buffTime[20]`, `buffImmune[BuffID.Count]`, and ~40 named booleans/counters (`poisoned`, `onFire`, `venom`, `bleeding`, `daybreak`, `celled`, `shimmering`, `lifeRegen`, `lifeRegenCount`, `electricEelCounter`, …) at `6221-6297`.
- Collision/environment flags: `noGravity`, `noTileCollide`, `wet`/`lavaWet`/`honeyWet`/`shimmerWet`, `wetCount`, `collideX`, `collideY`, `stairFall`, `waterMovementSpeed=0.5f`, `honeyMovementSpeed=0.25f`, `shimmerMovementSpeed=0.375f`, `lavaMovementSpeed=0.5f`.
- Spawn/despawn and town state: `timeLeft` (init `activeTime=750`), `homeless`, `homeTileX/Y`, `housingCategory`, `despawnEncouraged`, `npcSlots`, `SpawnedFromStatue`, `releaseOwner`, `catchItem`, `netOffset`, `offSetDelayTime`.
- Presentation-carried state that the dump still sees: `frameCounter` (double), `frame` (Rectangle), `oldPos[]`, `oldRot[]`, `gfxOffY`, `alpha`, `color`, `scale`, `nameOver`, `altTexture`, `townNpcVariationIndex`.

## 2. Fields and the single `World` struct

Per-NPC instance fields belong in `World.npcs: Vec<Npc>` (or `[Npc; 200]`), not flat in `World`.

Static fields that **must** move into `World` (mutable):

- Progression flags: `downedBoss1/2/3`, `downedQueenBee`, `downedSlimeKing`, `downedGoblins`, `downedFrost`, `downedPirates`, `downedClown`, `downedPlantBoss`, `downedGolemBoss`, `downedMartians`, `downedFishron`, `downedHalloween*`, `downedChristmas*`, `downedAncientCultist`, `downedMoonlord`, `downedTower*`, `downedEmpressOfLight`, `downedQueenSlime`, `downedDeerclops`, `downedMechBossAny/1/2/3` (`6359-6441`).
- Lunar/tower: `ShieldStrengthTower*`, `LunarShieldPowerNormal/Max`, `TowerActive*`, `LunarApocalypseIsUp`, `MoonLordCountdown`, `MoonLordFightingDistance`, `MaxMoonLordCountdown` (`6043-6047`, `6413-6433`).
- Town/unlocks: `savedTaxCollector`, `savedGoblin`, `savedWizard`, `savedMech`, `savedAngler`, `savedStylist`, `savedBartender`, `savedGolfer`, `boughtCat/Dog/Bunny`, `unlocked*Spawn` (~30 flags), `combatBookWasUsed`, `combatBookVolumeTwoWasUsed`, `peddlersSatchelWasUsed`, `ShimmeredTownNPCs[]` (`6299-6357`, `6085`).
- Event/boss indices: `golemBoss`, `plantBoss`, `crimsonBoss`, `deerclopsBoss`, `mechQueen`, `brainOfGravity` (`6045`, `6139-6145`, `6603-6605`).
- Invasion: `totalInvasionPoints`, `waveKills`, `waveNumber` (`6063-6067`).
- Spawn bookkeeping: `npcsFoundForCheckActive[]`, `lazyNPCOwnedProjectileSearchArray[]`, `spawnSlotProtected[]`, `cavernMonsterType[2,3]`, `kingSlimePointCache*[50]`, `_nearbyBooks[20]`, `pendingDamages`, `_currentStrikePendingDamage` (`6443-6447`, `6599-6615`, `6173`, `6648`).
- Misc: `taxCollector`, `freeCake`, `travelNPC`, `empressRageMode`, `PreventJojaColaDialog`, `RerollDryadText`, `fireFlyChance`/`fireFlyFriendly`/`fireFlyMultiple`, `butterflyChance`, `stinkBugChance`, `goldCritterChance`, `offSetDelayTime`, `ladyBug*`, `EoCKilledToday`, `WoFKilledToday`, `RevengeManager` (`6097-6131`, `6301-6360`, `6601-6662`, `6451`).
- **`gravity` is a private static float** (`6113`) reused per NPC and recomputed each tick in `UpdateNPC_UpdateGravity` (`92134-92212`); it must be a per-tick local or a `World` scratch field, not a shared mutable static.
- `safeRangeX`/`safeRangeY` are static and **written** by `SpawnNPC.GetSpawnArea` (`936-937`); `activeRangeX/Y`, `townRangeX/Y`, `activeTime`, `defaultSpawnRate`, `defaultMaxSpawns` are effectively constants (`6179-6199`).
- `RevengeManager` is a separate `CoinLossRevengeSystem` object owned by world state.
- Read-only tables (`NPCID.Sets`, `MoonLordAttacksArray`, `_deerclopsAttack*Frames`) can stay static lookup data.

## 3. RNG calls

There is no NPC-local RNG. Everything is `Main.rand` (a `UnifiedRandom`) and, in a few places, `WorldGen.genRand`.

Counts in `NPC.cs` by method (exact where a number is given):

- `Main.rand.NextFloat`: **189** sites (first `21495`, last `92592`). Many are dust/gore-only.
- `Main.rand.NextDouble`: **46** sites (`35840` … `85362`), mostly dust/gore.
- `Main.rand.NextFloatDirection`: **15** sites (`31845` … `82980`).
- `Main.rand.NextVector2Circular/Square/Edge/FromRectangle`: **54** sites.
- `Vector2.RotatedByRandom`: **44** sites (this itself draws from `Main.rand`).
- `Main.rand.Next(...)` integer: **>400**; grep hit its 400-row cap at line `4060` while still inside spawn selection, so the true count is much higher (spawn code `1-6018` alone is the majority).
- `Main.rand.NextBool` / `NextBytes`: **0**.
- `WorldGen.genRand`: 4 sites, all in `setFireFlyChance` (`94641`, `94647`, `94663`, `94672`).
- `Utils.SelectRandom(Main.rand, …)` / `RollLuck(...)` are used heavily in spawn (`1303-2620`).

Draw-order findings that matter:

- **Per-subsystem streams:** `Main.SwapRandom(key)` (`Main.cs:3339-3350`) gives each subsystem its own `UnifiedRandom`, seeded `_sessionRngSeed ^ key.GetHashCode()`. Per tick: `"UpdatePlayers"` `17992`, `"SpawnNPCs"` `17997`, `"UpdateNPCs"` `18005`, `"UpdateGores"` `18009`, `"UpdateProjectiles"` `18013`, `"UpdateDust"` `18021`. `NPC.SpawnNPC()` is additionally nested in `"SpawnNPC"` (`Main.cs:18125`). NPC AI draws are therefore isolated from player/projectile/dust streams, but **ordering within the NPC array and within one `UpdateNPC` is simulation-causal**.
- `Dust.NewDust` (`Dust.cs:75-103`) early-returns without consuming RNG when `Main.netMode == 2`, `Main.gamePaused`, worldgen, or the dust is off-screen. The same AI therefore draws differently on server vs client and by camera position. This is a first-order determinism hazard: NPC AI is not RNG-stable across netMode/screen.
- RNG is gated by `Main.netMode != 1` in many AI blocks (e.g. style 20 at `24708`), so client vs server produces different sequences.
- Styles with **no NPC.cs-level RNG** among the cheap ones: 21, 42, 50, 56, 63, 72, 104 (but `Dust.NewDust` inside them still draws on client).
- Style 89 RNG: `Main.rand.Next(10,21)` twice (`38788`, `38791`), `Next(-10,120)` (`38803`), `Next(20,40)` (`38805`), `Next(-20,20)` (`38806`).
- `CheckActive` / despawn (`78850`), `NPCLoot` (`79784`), `HitEffect` (`82647`) all draw from the current stream.

## 4. Wall-clock / DateTime / TickCount / frame time

- `DateTime.Now.Ticks`: exactly **one** call in `NPC.cs`, line `94639`, in `setFireFlyChance`: if `Main.rand == null`, seed it from wall clock. Only reached if RNG was never initialised.
- No `Environment.TickCount`, `Stopwatch`, `GameTime`, or `Main.gameTime` reads in `NPC.cs`.
- Indirect: `Main._sessionRngSeed = (int)DateTime.Now.Ticks` (`Main.cs:1397`) seeds every `SwapRandom` stream, so all NPC RNG is wall-clock-seeded unless the harness overrides it.
- Deterministic clock use: `Main.GameUpdateCount` (`91762`), `Main.time/dayTime` (`371`, `93535`, etc.), `Main.timeForVisualEffects` (`61839`, `93491`). These are tick/world time, not wall clock.
- `Main.mouseTextColor` in style 21 (`24815`) is a UI pulse (client-real-time) used only for light colour.

## 5. XNA / FNA dependencies

Needed by simulation:

- `Microsoft.Xna.Framework.Vector2` (`position`, `velocity`, `Normalize`, `Distance`, `RotatedBy`, `RotatedByRandom`, `Clamp`, `Transform`), `Point` (tile coords, `AI_FindNearbyBook`), `Rectangle` (`Hitbox`, `frame`, `targetRect`, `Intersects`, `Modified`, `Union`).
- `MathHelper.Clamp` / `MathHelper.Lerp` (`39818`, `40635`).
- `Color` in `Lighting.AddLight`/`Lighting.GetColor` and `Main.hslToRgb` — lighting is part of the dumped world state.
- `Matrix.CreateRotationZ` in gore velocity (`84794`, `84834`).

Presentation only:

- `Microsoft.Xna.Framework.Graphics.SpriteEffects` in `GetBossHeadSpriteEffects` (`7668-7677`).
- `ReLogic.Content.TextureAssets.Npc[type]` and `Main.instance.LoadNPC(type)` in `SetFrameSize` (`67525-67533`) and `FindFrame` (`67548-78322`); frame height comes from texture dimensions.
- `LegacySoundStyle HitSound/DeathSound` (`6489-6491`) — asset references assigned throughout `SetDefaults`; port as IDs.
- `Terraria.Audio.SoundEngine.PlaySound` (critter/idle/boss sounds, e.g. `93505-93608`).
- `Terraria.Graphics.CameraModifiers.PunchCameraModifier` + `Main.instance.CameraModifiers.Add` (`44747-45014`).
- `ParticleOrchestrator`, `CombatText`, `ChatHelper`, `Achievements`, `BestiaryTracker`, `CreativePowerManager` — side channels, not entity physics.

## 6. External callers and callees

Callers:

- `Main.UpdateWorld_NPCs` → `npc[k].UpdateNPC(k)` for `k < Main.maxNPCs` (`Main.cs:18186-18204`, inside `SwapRandom("UpdateNPCs")`).
- `Main.UpdateWorld_SpawnNPCs` → `NPC.SpawnNPC()` (`Main.cs:18127`, nested `SwapRandom("SpawnNPC")`).
- `Main` → `NPC.SpawnOnPlayer`, `NPC.NewNPC`, `portraitDummy.FindFrame()` (`Main.cs:66788-67579`, `41416`, `41459`).
- `Player.cs` → `npc.AddBuff(...)`, `NPC.SpawnOnPlayer(...)`, `NPC.NewNPC(...)`.
- `Projectile.cs` → `npc.AddBuff(...)`, `NPC.NewNPC(...)`.
- `Wiring.cs` → `NPC.NewNPC(...)` (statues, `2345-2468`); `WorldItem.cs` → `NPC.SpawnWOF`; `WorldGen.cs` → `NPC.NewNPC` (`1537`, `2200`); `MessageBuffer.cs` → `SetDefaults`, `SpawnOnPlayer`, `NewNPC`.
- `Main.CheckBossIndexes` (`Main.cs:18397`) mutates `golemBoss`/`plantBoss`/`crimsonBoss`/`deerclopsBoss`.

Callees into other major classes:

- `Player` (targeting, `Main.player[target]` reads, interactions).
- `Projectile.NewProjectile` / `GetSpawnSource_ForProjectile` (many AI styles).
- `Collision`: `CanHit`, `WetCollision`, `SolidTiles`, `SwitchTiles`, `StepConveyorBelt`, `WalkDownSlope`; entry point `UpdateCollision` (`93805-93863`).
- `WorldGen`: `SolidTile`, `InWorld`, `IsTileLoaded`, `TownManager.GetHouseholdStatus`; plus `WorldGen.genRand`.
- `Lighting`: `AddLight`, `GetColor`.
- `Dust`, `Gore`, `SoundEngine`, `CombatText`, `ParticleOrchestrator`.
- `NetMessage.SendData` (23, 28, 56, 60).
- `Item.NewItem` / `ItemDropRules`, `TileEntity.TryGetAt`.
- `NPCID.Sets`, `BuffID`, `SoundID`, `Utils`, `UnifiedRandom`, `Language`, `ChatHelper`, `BirthdayParty`, `DD2Event`, `CreativePowerManager`, `Terraria.Testing.DebugOptions`.

## 7. Update order within the tick

World tick (`Main.DoUpdateInWorld_Inner`, `17992-18036`): **Players → SpawnNPCs → NPCs → Gores → Projectiles → Items → Dust**. NPC AI therefore sees post-player positions and pre-projectile state each tick.

`NPC.UpdateNPC(i)` (`91538-91756`) order:

1. `whoAmI=i`; early return if inactive.
2. net-offset smoothing (`91545-91577`).
3. `UpdateAltTexture()`; `type==368` sets `travelNPC`.
4. `UpdateNPC_CastLights()`, `UpdateNPC_TeleportVisuals()`, `UpdateNPC_CritterSounds()` (all before AI; teleport/critter paths draw RNG).
5. `lookForHomeTimeout--`, `TrySyncingUniqueTownNPCData`.
6. water/town death check; unsynced-tile skip.
7. buff flag reset, buff set, soul-drain, expired buffs, DOTs, VFX, blood-moon transforms.
8. `UpdateNPC_UpdateGravity(out maxFallSpeed)` (recomputes static `gravity`).
9. `life<=0` → deactivate, network, return.
10. snapshot `oldTarget`/`oldDirection`/`oldDirectionY`, `gfxOffY` easing.
11. `TryPortalJumping()`, `IdleSounds()`, **`AI()`**, `SubAI_HandleTemporaryCatchableNPCPlayerInvulnerability()`.
12. `extraValue` dust roll (`91678`).
13. decrement `immune[0..255]`.
14. tile-loaded gravity kill, `velocity.Y += gravity`, clamp, tiny-X zeroing.
15. friendly damage/`CheckLifeRegen`/`GetHurtByOtherNPCs`.
16. `UpdateCollision()` (or free movement if `noTileCollide`).
17. `Collision.SwitchTiles` trap check.
18. `CheckDialogue()`, `FindFrame()`, `UpdateNPC_UpdateTrails()`, `UpdateNetworkCode(i)`, **`CheckActive()`**, clear `netUpdate`/`justHit`.

`AI()` (`19870-41597`) is a **linear if/else-if chain of 128 styles (0-127)**, not a switch or table. Style 0 is `if (aiStyle==0){…return;}`; 1-20 are independent `if`s (most `return`); 21-127 are `else if`. Delegate styles: 5, 6, 7, 15, 26, 37, 45, 47, 65, 69, 77, 78, 79, 81, 84, 107-127; all others inline. `aiStyle` is assigned per type in `SetDefaults` (`8466-17903`, e.g. type 72→21 `9759`, 195→42 `11536`, 261/265→50 `12408`/`12467`, 288→56 `12782`, 352→63 `13515`, 384→72 `13928`, 478→89 `15660`, 547→104 `16029`).

## 8. Smallest port-verifiable slice and dumps

Recommended order:

1. **`aiStyle 104`** (`41171-41174`, `active=false`): proves dispatch, slot lifecycle, `active` handling. Type 547.
2. **`aiStyle 72`** (`35443-35464`, type 384): attach/follow, `Main.npc` read, `Lighting.AddLight`; no RNG.
3. **`aiStyle 63`** (`34329-34376`, type 352): pure homing, no RNG, no projectile; needs `TargetClosest` + `Main.player` geometry.
4. **`aiStyle 50`** (`31923-31988`, types 261/265): gravity/chase, `EncourageDespawn`, `HitEffect`, `checkDead`.
5. **`aiStyle 21`** (`24766-24817`, type 72): bounce `direction/directionY`, `Lighting.AddLight`, `Main.mouseTextColor`.
6. **`aiStyle 56`** (`33031-33052`, type 288): homing, `Dust.NewDust`.
7. **`aiStyle 89`** (`38769-38811`, type 478): first RNG-using style; `Transform`; validates RNG draw order.
8. **`aiStyle 42`** (`30386-30416`, type 195): `Collision.CanHit` + `Transform(196)`.

Minimum dependencies: `Entity` fields, `Npc` instance fields, `World.npcs` array + `maxNPCs=200`, `UpdateNPC` skeleton (gravity, buff reset, collision, `CheckActive`), `TargetClosest`, `FindFrame` reduced to a no-op/`frame.Y=0`, `Collision.MoveNormal`, `Lighting.AddLight`, and the `"UpdateNPCs"` RNG stream.

Dumps needed per tick: `npc[i]{active,type,aiStyle,position,velocity,direction,directionY,ai[],localAI[],life,frameCounter,frame,netOffset,gfxOffY}`; world `Main.rand` state; `Main.GameUpdateCount`, `Main.netMode`, `Main.dayTime/time`, `Main.mouseTextColor`; tile hash around the NPC; player position/velocity. For dust parity also dump `Main.dust` count/positions and `Main.screenPosition`.

## 9. Risks

- **`gravity` static scratch** (`6113`, written `91699`, recomputed `92137-92208`): shared across NPCs; port as per-tick local.
- **`safeRangeX/Y` are mutated** by `SpawnNPC.GetSpawnArea` (`936-937`) and read by spawn code — must be `World` fields, not constants.
- **RNG stream identity**: `_sessionRngSeed ^ key.GetHashCode()` (`Main.cs:3347`) — .NET string hashing is process-randomised on Core, so the port must define a fixed hash and a fixed session seed, or recordings will not replay.
- **`netMode` changes RNG**: `Dust.NewDust` is a no-op on `netMode==2`; many `Main.rand` calls sit inside `Main.netMode != 1`. Fix netMode and camera before comparing.
- **`FindFrame` early return** at `67556` skips `position -= netOffset` (`78322`), leaving `position` shifted on client before textures load; port must handle this explicitly.
- **Float-order sensitivity**: dozens of `velocity = (velocity * k + target) / (k+1)` and `Math.Atan2`/`Normalize` chains; `/` vs `*` and `MathF` differences will drift. Disable FMA and match order.
- **Static strike state**: `_currentStrikePendingDamage` and `pendingDamages` (`6648`, `6173`) are global; reentrancy is asserted (`82196-82199`).
- **Static caches** `kingSlimePointCache`, `_nearbyBooks` (`6611-6615`) are AI-visible shared state across slots.
- **Presentation RNG feeds simulation**: dust/sound draws and `style 92`'s `HitSound` roll consume the same stream as AI decisions.
- **`Main.rand == null` seeding** from `DateTime.Now` (`94639`) and `_sessionRngSeed` (`Main.cs:1397`) are the only wall-clock leaks, but they make the whole NPC stream non-reproducible unless patched.
