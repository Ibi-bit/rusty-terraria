# `Terraria.Projectile` — port map

Source: `~/terraria-oracle/src/Terraria1461/Terraria/Projectile.cs` (81,541 lines).
Base class: `Terraria.Entity` (`Terraria/Entity.cs`, lines 6-219).
Version: Terraria 1.4.6.1, raw ILSpy output. Decompiler artefacts (`//IL_...`) appear inside `AI()`, `SetDefaults()`, `Kill_Inner()`.

Biggest members by line span, which set the porting cost:

| Member | Lines | Span |
|---|---|---|
| `SetDefaults(int Type)` | 712-10731 | 10,019 |
| `AI()` | 23347-37420 | 14,073 |
| `HandleMovement(Vector2)` | 17483-19885 | 4,402 |
| `Damage` + helpers | 12392-15084 | 2,692 |
| `Kill_Inner()` | 71782-79008 | 7,226 |
| `AI_001()` (aiStyle 1) | 54928-58795 | 3,868 |

---

## 1. Purpose and simulation states it owns

A `Projectile` is a transient combat/movement entity. There are 1,000 live slots: `Main.projectile` is `new Projectile[1001]` (`Main.cs:1731`), `Main.maxProjectiles = 1000` (`Main.cs:1131`); index `1000` is a dummy/fallback slot (used by `MessageBuffer.cs:3497`). `Main.UpdateWorld_Projectiles` (`Main.cs:18234-18260`) iterates `i = 0..999` and calls `projectile[i].Update(i)`.

The class owns, per instance:

- position/velocity integration and tile/liquid collision response (through `Collision`);
- `aiStyle` state machine (`ai[0..2]`, `localAI[0..2]`, `frame`, `frameCounter`, `rotation`, `alpha`, `direction`);
- lifetime (`timeLeft`, `extraUpdates`, `penetrate`, `maxPenetrate`);
- damage bookkeeping (`damage`, `originalDamage`, `knockBack`, `armorPenetration`, `bonusCritChance`, per-NPC and per-player immunity timers);
- ownership/team (`owner`, `friendly`, `hostile`, `npcProj`, `minion`, `sentry`, `trap`);
- identity/versioning (`key` of `ProjectileKey`, slot generations) and trail history (`oldPos`, `oldRot`, `oldSpriteDirection`).

It does **not** own tiles, liquids, light or dust. It mutates `Main.tile`, `Main.dust`, `Main.gore`, `Lighting`, `Main.player`, `Main.npc`, and the network layer. In the Rust port all projectile instances plus the static registries below belong to the single `World` (as `World.projectiles: [Projectile; 1000]`).

---

## 2. Fields carrying simulation state

### Inherited from `Entity` (all must be per-projectile in `World`)

| Field | Type | Note |
|---|---|---|
| `whoAmI` | `int` | slot index, set in `Update` (16777) and `NewProjectileSetup` (10924) |
| `position`, `velocity` | `Vector2` | core integration state |
| `oldPosition`, `oldVelocity` | `Vector2` | previous tick, used by collision and trailing |
| `oldDirection` | `int` | |
| `direction` | `int` | default 1 |
| `width`, `height` | `int` | hitbox, mutated by `Resize()` (22490) |
| `wet`, `lavaWet`, `honeyWet`, `shimmerWet` | `bool` | liquid flags, set in `Update` (16800-17018) |
| `wetCount` | `byte` | splash-suppression counter |

### Instance fields (`Projectile.cs` 295-527)

| Field | Type | Sim? |
|---|---|---|
| `active` | `bool` | yes; `SetDefaults` sets `active = Type != 0` (798) |
| `ownerHitCheckDistance` | `float` | yes |
| `arrow`, `bobber`, `counterweight`, `sentry`, `hostile`, `reflected`, `friendly`, `minion`, `tileCollide`, `ignoreWater`, `netImportant`, `noDropItem`, `melee`, `ranged`, `magic`, `coldDamage`, `trap`, `npcProj`, `manualDirectionChange`, `correctSlopeCollision`, `decidesManualFallThrough`, `shouldFallThrough`, `hide`, `ownerHitCheck`, `usesOwnerMeleeHitCD`, `usesOwnerLight`, `originatedFromActivableTile`, `noEnchantments`, `noEnchantmentVisuals`, `isAPreviewDummy`, `isAPreviewDisplayDoll`, `stopsDealingDamageAfterPenetrateHits`, `usesLocalNPCImmunity`, `usesIDStaticNPCImmunity`, `appliesImmunityTimeOnSingleHits`, `netUpdate`, `netUpdate2` | `bool` | yes (flags drive damage/collision) |
| `numHits` | `int` | yes |
| `scale` | `float` | yes-ish (hitbox visuals, but also `GetDamageMultiplier`-style math) |
| `rotation` | `float` | yes |
| `type` | `int` | yes; indexes every `ProjectileID.Sets` table |
| `alpha` | `int` | yes (0..255; opacity) |
| `immunityIdentity` | `int` | yes; set to `type` (797), key into `perIDStaticNPCImmunity` |
| `glowMask` | `short` | presentation |
| `owner` | `int` | yes, 255 = none |
| `ai`, `localAI` | `float[maxAI]`, `maxAI = 3` (319) | yes; arrays allocated with current static `maxAI` |
| `gfxOffY`, `stepSpeed` | `float` | mostly visual, but `gfxOffY` used by `CheckSpawnChlorophyteStab` and drawing |
| `aiStyle` | `int` | yes; dispatch key |
| `timeLeft`, `soundDelay` | `int` | yes (soundDelay is a deterministic timer consumed by AI) |
| `damage`, `originalDamage`, `penetrate`, `maxPenetrate`, `armorPenetration`, `bonusCritChance`, `bonusTagDamage`, `bannerIdToRespondTo`, `tagEffectType`, `drawLayer`, `minionSlots`, `minionPos`, `restrikeDelay`, `extraUpdates`, `numUpdates`, `frameCounter`, `frame`, `spriteDirection`, `light` (float), `netSpam` | `int`/`float` | yes, except `drawLayer`/`light` are light/draw inputs |
| `knockBack` | `float` | yes |
| `localNPCImmunity` | `int[Main.maxNPCs]` | yes |
| `playerImmune` | `int[255]` | yes |
| `netSyncSkippedForPlayer` | `bool[255]` | network only |
| `key` | `ProjectileKey` | yes if multiplayer/identity is ported (`Terraria.DataStructures/ProjectileKey.cs`) |
| `oldPos` | `Vector2[10]` then resized to `TrailCacheLength[type]` (736-743) | yes for trails; also snapshot |
| `oldRot`, `oldSpriteDirection` | `float[]`, `int[]` | same resize |
| `MinionSpawnInfo` | `MinionSpawnInfo` | yes for minions |
| `customHitbox` | `object` | used by a few AI styles |
| `miscText` | `string` | presentation |
| `hostileDamageScaling` | `GameDifficultyData.LinearCurve` | difficulty scaling of hostile damage |
| `localNPCHitCooldown`, `idStaticNPCHitCooldown` | `int` | yes |
| `WhipPointsForCollision` | `List<Vector2>` | instance scratch, filled in `UpdateEnchantmentVisuals` |
| `_lightningLastHitChainPos` | `Vector2?` | instance scratch |

### Static fields — must be `World` fields, not process globals

| Field | Type | Why |
|---|---|---|
| `perIDStaticNPCImmunity` | `uint[ProjectileID.Count, InitData.MaxNPCs]` | cross-tick, cross-projectile immunity deadlines (`<= Main.GameUpdateCount`). Explicitly saved by `AddGameplaySnapshotComponents` (669-683). |
| `slotGenerations` | `int[1001]` | identity/versioning; snapshot component |
| `keyToIndex` | `int[256, 1001]` | identity/versioning; snapshot component |
| `maxAI` | `int` (3) | sizes every instance's `ai`/`localAI`; public mutable |
| `kiteSoundPitch` | `float` | written by aiStyle 160 (49366), read for sound |
| `_CompanionCubeScreamCooldown` | `float[255]` | per-player cooldown, survives `ClearAll` |
| `_javelinsMax6/8/10` | `Point[6/8/10]` | reusable scan buffers |
| `_lanceHitboxBounds` | `Rectangle` | mutable static scratch during `Colliding` (15569-15582) |
| `_cachedConditions_solid`, `_cachedConditions_notNull` | `Conditions.IsSolid`, `Conditions.NotNull` | WorldGen conditions reused per call |
| `_snappingStoneSkipTargets`, `_ai164_blacklistedTargets`, `_ai158_blacklistedTargets`, `_ai156_blacklistedTargets` | `List<int>` | reused target blacklists (must be cleared per use) |
| `_rainbowBoulderTargetsAny`, `_rainbowBoulderTargetsFar` | `List<NPC>` | reused scratch |
| `_availableFishTypesToShow` | `List<FishPossibilityEntry>` | fishing UI/state |
| `_context` | `FishingContext` | fishing scratch |
| `_medusaHeadTargetList` | `List<Tuple<int,float>>` | AI 100 scratch |
| `_medusaTargetComparer` | `NPCDistanceByIndexComparator` | comparer |
| `_miningHelperPointsToSkip` | `List<Point>` | AI 204 scratch |

Constants: `SentryLifeTime = 36000`, `ArrowLifeTime = 1200`, `StormLightningLiquidDamageRadius = 500`, `MinimumWindStrengthToFlyKite = 0.2f`.

---

## 3. `aiStyle` dispatch

`AI()` (23347) is **not** a switch. It is a single ascending `if (aiStyle == N) ... else if ...` chain for `N = 1..210`, with no default and no handler for `0` or `>210` (both are no-ops). Each branch either contains an inline body or calls an `AI_NNN_*` helper.

- 210 distinct `aiStyle` values (1-210).
- 149 `AI_*` method declarations; several are utilities, not style bodies (`AI_053_HandleSentryNPCTargeting`, `AI_113_UpdateDrawLayer`, `AI_192_GetJuminoFall`, `AI_164_GetHomeLocation`, `AI_158_GetHomeLocation`, `AI_137_LightningAura_CanHit`, `AI_019_Spears_*`, `AI_172_GetPelletStormsCount`, `AI_156_*` helpers).
- The remaining styles are inline blocks inside `AI()`, e.g. 2 (23361-23880), 4 (23885-24019), 5 (24020-24303), 6 (24304-24436), 8 (24441-24580), 11 (24589-24719), 30 (26989-27098), 36 (27622-27802), 74 (31067-31078), 96 (33554-33581), 98 (33687-33708), 115 (34989-35012), 116 (35013-35035).
- Named style handlers (grep target: `AI_<style>_<name>`): 1 `AI_001` (54928); 3 `AI_003_Boomerang` (39520); 7 `AI_007_GrapplingHooks` (53461); 9 `AI_009_MagicMissiles` (43966); 10 `AI_010` (58796); 15 `AI_015_Flails` (44499); 16 `AI_016_Bombs` (47740); 19 `AI_019_Spears` (46679); 26 `AI_026` (59072); 29 `AI_029_GemStaffs` (38271); 40 `AI_040_LeafBlower` (38641); 47 `AI_047_MagnetSphere` (42094); 53 `AI_053_FrostHydra` (37884); 61 `AI_061_FishingBobber` (54576); 62 `AI_062` (66054); 67 `AI_067_FreakingPirates` (49992); 75 `AI_075` (67155); 99 `AI_099_1_Counterweights` (68418) / `AI_099_2_Yoyos` (68772); 100 `AI_100_Medusa` (45265); 105 `AI_105_SporeSac` (40717); 111 `AI_111_DryadsWard` (41820); 113 `AI_113_TargetSticker` (41238); 120 `AI_120_StardustGuardian` (45430); 121 `AI_121_StardustDragon` (43561); 123 `AI_123_FloatingTurrets` (37667); 130 `AI_130_FlameBurstTower` (69150); 131 `AI_131_FlameBurstShot` (69499); 134 `AI_134_Ballista` (69563); 135 `AI_135_OgreStomp` (69726); 136 `AI_136_BetsyBreath` (69844); 137 `AI_137_LightningAura` (69911); 138 `AI_138_ExplosiveTrap` (70361); 139 `AI_139_ExplosiveTrapExplosion` (70451); 140 `AI_140_MonkStaffT1` (70477); 141 `AI_141_MonkStaffT1Explosion` (70669); 142 `AI_142_MonkStaffT2And3` (70884); 143 `AI_143_MonkStaffT2Ghast` (71039); 144 `AI_144_DD2Pet` (71117); 145 `AI_145_BookStaffStorm` (71405); 146 `AI_146_DD2Victory` (54885); 147 `AI_147_Celeb2Rocket` (53788); 148 `AI_148_StarSpawner` (54005); 149 `AI_149_GolfBall` (20352); 150 `AI_150_GolfClubHelper` (53312); 151 `AI_151_SuperStar` (22261); 152 `AI_152_SuperStarSlash` (22366); 153 `AI_153_ToiletPop` (53092); 154 `AI_154_VoidLens` (53048); 155 `AI_155_MysticSnakeCoil` (52831); 156 `AI_156_BatOfLight` (52403); 157 `AI_157_SharpTears` (52245); 158 `AI_158_BabyBird` (49621); 159 `AI_159_PaperAirplanes` (49558); 160 `AI_160_Kites` (49281); 161 `AI_161_RapierStabs` (48460); 162 `AI_162_TigerPounce` (47537); 163 `AI_163_Chum` (54390); 164 `AI_164_StormTigerGem` (47427); 165 `AI_165_Whip` (48516); 166 `AI_166_Dove` (48387); 167 `AI_167_SparkleGuitar` (47404); 168 `AI_168_FirstFractal` (47367); 169 `AI_169_Smolstars` (46536); 170 `AI_170_FairyGlowstick` (46478); 171 `AI_171_HallowBossRainbowStreak` (46263); 172 `AI_172_HallowBossRainbowPelletStorm` (46385); 173 `AI_173_HallowBossRainbowTrail` (46240); 174 `AI_174_MultisegmentPet` (46154); 175 `AI_175_TitaniumStormShards` (46127); 176 `AI_176_EdgyLightning` (45855); 177 `AI_177_IceWhipSlicer` (45915); 178 `AI_178_FireExplosion` (46075); 179 `AI_179_FairyQueenLance` (45829); 180 `AI_180_FairyQueenSunDance` (45781); 181 `AI_181_FairyQueenRangedItemShot` (43949); 182 `AI_182_FinalFractal` (43878); 183 `AI_183_ZoologistStrike` (43862); 184 `AI_184_BadTorchLuck` (43524); 185 `AI_185_LifeDrain` (43366); 186 `AI_186_PrincessWeapon` (43402); 187 `AI_187_ShadowHand` (43222); 188 `AI_188_LightsBane` (42948); 189 `AI_189_Volcano` (42983); 190 `AI_190_NightsEdge` (42683); 191 `AI_191_TrueNightsEdge` (42341); 192 `AI_192_JuminoAnimation` (42214); 193 `AI_193_Flamethrower` (42024); 194 `AI_194_HorsemanPumpkin` (41980); 195 `AI_195_JimsDrone` (41601); 196 `AI_196_Petal` (41141); 197 `AI_197_CeilingAndHoverTurret` (40982); 198 `AI_198_Flint` (53132); 199 `AI_199_MeteorOre` (40692); 200 `AI_200_BirdDroppings` (40654); 201 `AI_201_ThrownMelee` (40623); 202 `AI_202_TorchGodHelper` (40581); 203 `AI_203_StormLightning` (40308); 204 `AI_204_Digtoise` (39117); 205 `AI_205_RemoteControlCar` (38715); 206 `AI_206_ForbiddenMinion` (38124); 207 `AI_207_SnappingStone` (38115); 208 `AI_208_GlacierFangShot` (37518); 209 `AI_209_ChlorophyteClaymoreBladeSlam` (70689); 210 `AI_210_YoyoShots` (37422).

Cross-cutting dispatch outside `AI()`:

- `ShouldUseWindPhysics()` (22224): returns true for aiStyles `1,2,8,10,14,16,17,21,24,28,29,32,33,34,35,49,72,93,96,106` unless `ProjectileID.Sets.WindPhysicsImmunity[type]` overrides.
- `AutomaticallyChangesDirection()` (17292): flips `direction` for all styles except `3,7,13,15,26,65,67,69,112,114,123,150`.
- `HandleMovement` and `GetCollisionParams` contain large per-`type` and per-`aiStyle` switches (bounce rules at 19720-19874; collision box sizes at 19887-20043).
- `UpdatePosition` (20454) skips integration for aiStyles `4,7(when ai[0]==2),38,84,148,93(ai[0]<0)` and several types (20456).
- `Damage_CanDealDamage()` (12392) is one giant `type`/`aiStyle` predicate.

---

## 4. RNG calls

`Projectile.cs` uses exactly one RNG source: `Main.rand` (`Terraria.Utilities.UnifiedRandom`). There are **zero** uses of `WorldGen.genRand`, `LocalRandom`, or a `rand` parameter; `Main.rand` is the shared simulation RNG.

Methods observed:

| Form | Example line |
|---|---|
| `Main.rand.Next(int)` | 3110, 23900, 33563 |
| `Main.rand.Next(int, int)` | 10973, 12476, 17455 |
| `Main.rand.NextFloat()` | 12497, 23385, 33706 |
| `Main.rand.NextDouble()` | 17122, 17131 |
| `Main.rand.NextVector2Circular/Edge/FromRectangle` | 12916, 13746, 14425, 20199 |
| `Utils.SelectRandom<int>(Main.rand, ...)` | 13816, 22278 |

The exact total number of call sites in the file is **unknown**: it is not enumerated here. `Main.rand` appears in most of the 210 style bodies, in `SetDefaults` (per-type visual jitter), and in `Kill_Inner`. What follows is every RNG site on the paths a first port will execute, plus the categories that must be reproduced later.

### Spawn path

| Site | Call | Effect |
|---|---|---|
| `NewProjectileSetup` 10893 | `Main.rand.Next(num2)` | random free-slot choice, only when `DebugOptions.Shared_RandomizeProjectileSlots` is on; otherwise first free slot |
| `NewProjectile` 10973-10974 | `Main.rand.Next(-100,101)` ×2 | type 206 initial `ai[0]`, `ai[1]` |
| `NewProjectile` 10977 | `Main.rand.Next(4)` | type 335 `ai[1]` |
| `NewProjectile` 10980 | `Main.rand.Next(10,31)` | type 358 `ai[1]` |
| `NewProjectile` 10983 | `Main.rand.Next(10,21)` | type 406 `ai[1]` |
| `SetDefaultsFromSpawnValues` 22166 | `Main.rand.Next(5)` | type 249 `frame` |
| `SetDefaults` 3110, 7726, 9275, 9336, 9573, 9955 (at least) | `Main.rand.Next(30/51)` | `scale` jitter for several types; spawn therefore advances `Main.rand` |

### Per-tick shared path (runs for every active projectile, before `AI()`)

| Site | Call | Effect |
|---|---|---|
| `Update` 16866, 16948 | `Main.rand.Next(6)` | shimmer splash dust colour (10× loop each) |
| `Update` 17057, 17066, 17074 | `Main.rand.Next(2)`/`Next(5)` | ambient dust for types 103/278/4 |
| `Update` 17081 | `Main.rand.Next(3)` | dust type for projectile type 5 |
| `Update` 17121-17122, 17130-17131 | `Next(2)`, `NextDouble()` | trail dust for types 466/580 |
| `EmitEnchantmentVisualsAt` 17331-17481 | 28 draws across 17334, 17341, 17344, 17356, 17359, 17366, 17378, 17387, 17397, 17407, 17418, 17428, 17438, 17453, 17455, 17457-17461, 17463, 17465, 17467-17471, 17474 | frostburn/magma/melee-enchant/mount dust and gore; called from `UpdateEnchantmentVisuals` (17301) for every non-`npcProj` projectile unless `noEnchantmentVisuals` |

### AI bodies

Each style has its own draws. Verified for the cheap styles in §8:

| Style | Draws | Sites |
|---|---|---|
| 74 | 0 | — |
| 115 | 0 | — |
| 116 | 0 | — |
| 96 | 1 | 33563 `Next(3)` |
| 98 | 1 | 33706 `NextFloat()` |
| 199 | 6 | 40697 `Next(3)`, 40700, 40701, 40707, 40708 (`Next(-40,41)` ×2), 40709 |
| 200 | 3 | 40665 `Next(2)`, 40667, 40673 |
| 201 | 1 | 40627 `NextFloat()` |

Other styles call RNG in both gameplay branches (e.g. `AI_151_SuperStar` 22271 `soundDelay = 20 + Main.rand.Next(40)`) and dust/SFX branches. These must be ported with their style; the full per-style list is not enumerated here (unknown count).

### Damage, death, fishing

- `CheckSpawnChlorophyteStab` 12476 (`Next(0,3)`), 12497-12498 (`NextFloat()` ×2): extra projectiles, gameplay-affecting.
- `Damage_PVE_Inner`/`StatusNPC`/`StatusPvP` (12546-12337): not audited for RNG in this pass — unknown.
- `Kill_Inner` (71782-79008): large type-specific death code; RNG presence not audited — unknown.
- Fishing (`FishingCheck` 20608, `FishingCheck_RollEnemySpawns` 20831, `FishingCheck_RollItemDrop` 20864/20937, `FishingCheck_ProbeForQuestFish` 21522, `FishingCheck_RollDropLevels` 21539) draws `Main.rand`; fishing is entirely driven by the bobber projectile (`aiStyle 61`).

### Does draw order affect simulation?

**Yes, always.** `Main.rand` is one shared stream. A "visual-only" draw in `UpdateEnchantmentVisuals`, dust code, or a `Kill` explosion still advances the stream and shifts every subsequent draw in the tick (other projectiles, NPC AI, item drops, world events). Therefore:

1. Every `Main.rand` call must execute in the same order, including dust-only ones, or the tick desyncs.
2. The order inside a tick is: `UpdateEnchantmentVisuals` → `AI()` → ambient dust in `Update` → `HandleMovement` → `Damage()` → trail handling. Any reordering breaks determinism.
3. If the port ever wants to skip dust, it must still consume identical RNG values (draw and discard), not omit the call.

---

## 5. Wall-clock, `DateTime`, `Environment.TickCount`, frame-time

No `DateTime`, `Environment.TickCount`, `Stopwatch`, `GameTime`, or frame-delta reads exist in this file.

The only time source is the simulation tick counter `Main.GameUpdateCount` (a `long`-comparable counter):

| Site | Use |
|---|---|
| 609 (`IsNPCIndexImmuneToProjectileType`) | `perIDStaticNPCImmunity[type, npc] <= GameUpdateCount` |
| 13750, 13964 | write immunity deadline `GameUpdateCount + idStaticNPCHitCooldown` |
| 39142 (`AI_204_Digtoise`) | `(GameUpdateCount + whoAmI) % 60 * 10 == 0` timing |
| 77577, 77662 (`Kill_Inner`) | `expectedTime = GameUpdateCount + idStaticNPCHitCooldown` |

Port requirement: `GameUpdateCount` must be a `World` field advanced exactly once per simulation tick, identical in offline replay. All immunities are absolute tick deadlines (`uint`), so a tick-counter reset (new world) must also clear `perIDStaticNPCImmunity`, or stale deadlines make NPCs immune.

---

## 6. XNA / FNA / rendering / audio / input

`Projectile.cs` imports `Microsoft.Xna.Framework`, `.Audio`, `.Graphics`, plus many `Terraria.Graphics.*` namespaces, but contains **no `Draw` method**. Drawing lives elsewhere (`Terraria.GameContent.Drawing.ProjectileDrawing`, `Main.DrawProj`).

### Needed by simulation

- `Microsoft.Xna.Framework.Vector2` — everywhere; must be bit-exact (`+=`, `*=`, `Normalize`, `Length`, `Lerp`, `RotatedBy`, `AngleLerp`).
- `Rectangle`, `Point` — hitboxes, tile scans (`Damage_GetHitbox` 14966, `getRect` 16688, `NetSectionCoordinates` 605).
- `Vector3` — light colour arguments to `Lighting.AddLight` (e.g. 17355).
- `MathHelper` — `Clamp` (16790, note: return value discarded there), `WrapAngle` (35026).
- `Color` — used to build dust/light colours (e.g. 16869); only the float components that reach `Lighting`/`Main.dust` matter.
- `Terraria.Audio.SoundEngine.PlaySound` / `SoundID` / `LegacySoundStyle` — audio playback. Not state, but `soundDelay` (a real sim timer) gates some calls, so the *condition* must be ported even if sound is a no-op.
- `Terraria.Lighting` — `AddLight` calls change the light map (16680, 16684, 17355, 34977, 34991, 40712). Needed only once lighting is ported; until then a no-op sink is safe because it does not feed back into projectile logic (except RNG, which it does not consume).

### Presentation only

- `SpriteBatch` (only at 12438, inside `DebugOptions.DrawHitboxes` → `Main.DrawProjectileHitbox`).
- `Main.dust`, `Dust.NewDust*`, `Main.gore`, `Gore.NewGore`, `CombatText` — visual entities; they consume RNG (see §4) but do not alter projectile state.
- Shaders/effects namespaces (`Terraria.Graphics.Effects`, `.Shaders`, `GameContent.Shaders`) — no simulation effect in this file.
- `miscText`, `glowMask`, `drawLayer`, `frame`/`frameCounter` are draw inputs; `frame` is also read by a few AI branches and by `Damage_CanDealDamage` for type 759, so keep the field even if drawing is stubbed.

### Input

None. Projectiles are spawned by `Item`/`Player`/`NPC` code; this class never reads keyboard/mouse/gamepad.

---

## 7. External callers and callees

### Callers into `Projectile`

| Caller | Site | Call |
|---|---|---|
| `Main.UpdateWorld_Projectiles` | `Main.cs:18234-18260` | `projectile[i].Update(i)` for `i = 0..999`, with `ProjectileUpdateLoopIndex` and try/catch reset |
| `Player` | `Player.cs:304` | `Projectile.ResetPlayer(playerIndex)` on player slot reset |
| `Player` | `Player.cs:6467, 6925, 6949, 6975` | `Projectile.NewProjectile(...)` (item use, on-hit procs) |
| `NPC` | `NPC.cs:8415` | `Projectile.ResetNPCSlotData(npcIndex)` |
| `NPC` | `NPC.cs:19275, 21241, 21306` … | `Projectile.NewProjectile(...)` from NPC AI |
| `WorldGen` | `WorldGen.cs:7141` | `Projectile.ClearAll()` during world creation |
| `NetMessage`/`MessageBuffer` | `MessageBuffer.cs:1763, 1891, 3497` | reads `key`, calls `TryLookup`, falls back to `Main.projectile[1000]` |
| `ProjectileDrawing`/`Main` | drawing | reads `oldPos`, `rotation`, `frame`, `scale`, `alpha`, `light`, `WhipPointsForCollision` |
| `Player` (held projectile) | e.g. `Projectile.cs:31086` sets `player.heldProj` | `Main.projectile[heldProj]` |

### Callees out of `Projectile`

| Target | What is called |
|---|---|
| `Main` | `Main.player[]`, `Main.npc[]`, `Main.projectile[]`, `Main.tile[,]`, `Main.dust`, `Main.gore`, `Main.rand`, `Main.windPhysics/windSpeedCurrent/windPhysicsStrength`, `Main.worldSurface`, `Main.leftWorld/rightWorld/topWorld/bottomWorld`, `Main.netMode`, `Main.myPlayer`, `Main.projFrames/projPet`, `Main.GameUpdateCount` |
| `Collision` | `WetCollision` (10952, 16807), `LavaCollision` (16806), `TileCollision` (17610+), `SlopeCollision` (17672, 20489), `SolidTiles` (12643), `SwitchTiles` (17100, 19883), `CheckAABBvLineCollision` (15571) |
| `WorldGen` | `InWorld` (14958, 16168, 34956), `IsTileLoaded` (16703), `KillTile` (15326), `SolidTile3` (14958) |
| `Player` | fields `active`, `dead`, `position`, `velocity`, `Center`, `width`, `height`, `minionDamage`, `numMinions`, `magicQuiver`, `meleeEnchant`, `frostBurn`, `magmaStone`, `mount`, `setSolar`, `miscCounter`, `MinionAttackTargetNPC`, `meleeNPCHitCooldown`; methods `CanHitNPCWithMeleeHit`, `EverySomeYoyoHits`, `TryCancelChannel`, `TryUpdateChannel`, `GetBannerBuffEffect`, `CanNPCBeHitByPlayerOrPlayerProjectile` |
| `NPC` | `life`, `immune[]`, `dontTakeDamage`, `dontTakeDamageFromHostiles`, `friendly`, `netOffset`, `Hitbox`, `HealEffect`, `netUpdate`, `AddBuff` (via `StatusNPC`), `aiStyle`, `ai[]` |
| `NetMessage` | `SendData(27)` sync (11033, 17238), `SendData(29)` kill (71745/71777), `SendData(106)` (14744) |
| `Lighting` | `AddLight` |
| `Dust`/`Gore`/`CombatText` | spawn visual entities |
| `SoundEngine` | `PlaySound` |
| `DD2Event` | `Ongoing` (701, 17208) |
| `PortalHelper` | `SyncPortalSections`, `SupportedTilesAreFine`, `GetPortalColor` (aiStyle 114) |

---

## 8. Update order within the tick

`Update(int i)` (16693-17256). The outer call is once per projectile per `Main.UpdateWorld_Projectiles` pass:

1. **16695** `if (!active) return;`
2. **16699** client-only golf-ball loaded-section gate (`WorldGen.IsTileLoaded` → early return).
3. **16708** `DecrementLocalImmuneTimeCounters()` — decrements `playerImmune[0..254]` then, if `usesLocalNPCImmunity`, `localNPCImmunity[0..maxNPCs-1]` (17270-17290).
4. **16709-17250** `numUpdates = extraUpdates; while (numUpdates >= 0) { numUpdates--; ... }` — one inner step per extra update:
   1. 16713 type 640 delay (`ai[1]--`, `continue`).
   2. 16718 world-bounds/NaN check → minion teleports to owner or `Despawn()`.
   3. 16733 `UpdateEnchantmentVisuals()` (RNG; skipped if `noEnchantmentVisuals`).
   4. 16737 minion/sentry damage recomputed from `player.minionDamage` on the last sub-step.
   5. 16742 minion slot bookkeeping (`player.numMinions++`).
   6. 16750 `gfxOffY` easing toward 0, clamped ±16.
   7. 16775 `wetVelocity = velocity; oldVelocity = velocity; whoAmI = i;`.
   8. 16778 `soundDelay--`.
   9. 16782 `netUpdate = false`.
   10. **16785 `AI()`** — the `aiStyle` body; mutates `velocity`, `ai`, `localAI`, `timeLeft`, `rotation`, etc.
   11. 16787 wind push if `ShouldUseWindPhysics()`, above `worldSurface`, no wall, and horizontal speed < 16. (Note: 16790 calls `MathHelper.Clamp` and discards the result.)
   12. 16792 owner inactive → `Kill()`.
   13. 16800 liquid phase: `Collision.LavaCollision`, `Collision.WetCollision`; sets `wet/lavaWet/honeyWet/shimmerWet`; splash dust/SFX; type-specific water deaths (`type==2` transforms to type 1, `type==80` dies in lava).
   14. 17019 `if (shimmerWet) Shimmer();`.
   15. 17023 `oldPosition = position; oldDirection = direction;`.
   16. 17025 **`HandleMovement(wetVelocity)`** — collision + bounce rules + `Collision.TileCollision`/`SlopeCollision` (including sub-stepping for speeds > 3..16 px) then `UpdatePosition` (20454) integrates `position += wet ? wetVelocity : velocity`.
   17. 17026 `AutomaticallyChangesDirection()` updates `direction` from `velocity.X`.
   18. 17041 `ProjLight()` (light value into `Lighting`).
   19. 17042 magic-quiver arrow gets `extraUpdates = 1`.
   20. 17046-17088 per-type ambient dust for types 2/82, 172, 103, 278, 4, 5 (RNG draws).
   21. 17089 **`Damage()`** — tile cutting, PVE/PVP/EVP, status/buffs.
   22. 17098 `Collision.SwitchTiles` for a fixed type list (99, 1013, 1047, 655, 727, 1014, 1021, 1048, 1053-1057).
   23. 17102-17207 trail history per `ProjectileID.Sets.TrailingMode[type]` (0-5), including RNG for types 466/580.
   24. 17208 DD2 event turret `timeLeft++`.
   25. 17212 `timeLeft--`; 17213 `Kill()` at 0; 17217 `Kill()` if `penetrate == 0`.
   26. 17221+ client network send (`NetMessage.SendData(27)`), `netSpam` backoff.
5. **17251** server-side `RecheckSectionsForSkippedUpdates()`.
6. **17255** `netUpdate = false`.

Ordering that must not change: enchantment RNG → AI → liquid flags → `HandleMovement` → `Damage` → trails. `Damage` sees the post-movement hitbox; AI sees the pre-movement one.

---

## 9. Smallest slice that can be ported and verified first

### Cheapest `aiStyle`s (measured by body length and dependencies)

| Style | Body | Lines | RNG | External deps | Types using it |
|---|---|---|---|---|---|
| **74** | inline 31067-31078 | 12 | 0 | `Kill()` only | `type 434` (5083-5091) |
| **115** | inline 34989-35012 | 24 | 0 | `Lighting.AddLight`, `Kill` | `type 604` (6111-6119) |
| **98** | inline 33687-33708 | 22 | 1 (`NextFloat`) | `Dust`, `Kill` | `type 526` (6002-6010) |
| **96** | inline 33554-33581 | 28 | 1 (`Next(3)`) | `Dust`, `Kill` | `type 524` (5979-5992) |
| **116** | inline 35013-35035 | 23 | 0 | `Player` fields (`setSolar`, `miscCounter`, `velocity`, `Center`) | — |
| **199** | `AI_199_MeteorOre` 40692-40715 | 24 | 6 | `Dust`, `Lighting.AddLight`, `wet` | `type 1078` (10121-10131) |
| **201** | `AI_201_ThrownMelee` 40623-40652 | 30 | 1 | `tileCollide`, `damage`, plus `HandleMovement` special case at 19818-19822 | `types 1082/1083` (10149-10168) |
| **200** | `AI_200_BirdDroppings` 40654-40690 | 37 | 3 | `Dust`, 255-player overlap loop | `type 1080` (10132-10140) |

Avoid starting with style **1** (`AI_001`, 3,868 lines) or **2** (520 lines), even though they cover most bullets.

### Recommended first slice

**Slice A (framework + style 74, then style 115):**

1. `World.projectiles: [Projectile; 1000]`, `active/type/aiStyle/owner/timeLeft/penetrate/position/velocity/ai/localAI/rotation/alpha/scale/width/height/oldPos`, `Main.GameUpdateCount` as `World.tick`.
2. `Projectile.NewProjectile` minimal path: `SetDefaults` for the two/three types being tested (434, 604), `NewProjectileSetup` first-free-slot, position centring, `SetDefaultsFromSpawnValues` (no RNG for these types), `active = true`.
3. `Update` outer shell: active gate, `timeLeft--`, `penetrate==0`, `DecrementLocalImmuneTimeCounters`, the `extraUpdates` loop, `HandleMovement` with `tileCollide = false`, `UpdatePosition`.
4. Styles 74 and 115 inline.
5. `Damage` stub (no NPC/PVP/EVP), `Kill`/`Despawn` without `Kill_Inner`.

This exercises slot lifetime, sub-stepping, velocity damping, alpha/rotation, `extraUpdates`, and RNG-free determinism. Style 74 alone (12 lines) proves the loop; style 115 proves motion and light output.

**Slice B:** style 98 or 96 (one RNG draw + `Dust`), which proves the "dust still consumes RNG" rule and `HandleMovement` with `tileCollide = false`.

**Slice C:** style 199/200/201, then tile collision and `Damage()` against one NPC.

### Dumps this slice needs

Per tick, per active slot, in a fixed field order:

- `whoAmI`, `active`, `type`, `aiStyle`, `owner`, `friendly`, `hostile`, `minion`, `sentry`, `trap`, `npcProj`
- `position.X/Y`, `velocity.X/Y`, `oldPosition.X/Y`, `direction`, `oldDirection`
- `width`, `height`, `rotation`, `scale`, `alpha`, `frame`, `frameCounter`, `spriteDirection`
- `timeLeft`, `extraUpdates`, `numUpdates`, `penetrate`, `maxPenetrate`, `damage`, `originalDamage`, `knockBack`
- `ai[0..2]`, `localAI[0..2]`, `soundDelay`, `wet/lavaWet/honeyWet/shimmerWet/wetCount`
- `oldPos[0..TrailCacheLength-1]` (or just length + first/last for the first slice)
- `key.Spawner/Index/Generation` and `slotGenerations`, `keyToIndex` (identity tests)
- RNG state after the tick (or a per-tick RNG call count + values) — mandatory, because most divergence is a missing/extra draw
- For slice C onward: tile-array hash and liquid levels; for `Damage`: target NPC `life`, `immune[]`, buff list.

No wall-clock fields are needed. Floats should be dumped as raw IEEE bits (or hex) with the agreed tolerance.

---

## 10. Risks

1. **Shared RNG ordering.** All dust/SFX draws consume `Main.rand`. Skipping a visual draw desyncs the whole tick. The report does not enumerate every `Main.rand` site in the 210 style bodies or in `Kill_Inner` (unknown count); each style must be audited as it is ported.
2. **Static state that outlives a world.** `ClearAll()` (646-655) clears only `slotGenerations`, `keyToIndex`, and the 1,000 slots. It does **not** clear `perIDStaticNPCImmunity`, `_CompanionCubeScreamCooldown`, `kiteSoundPitch`, or the scratch lists. A new world can inherit stale absolute immunity deadlines (`uint` compared to `GameUpdateCount`). In Rust put all of these in `World` and reset them on world load.
3. **Statics mutated as scratch.** `_lanceHitboxBounds`, `_javelinsMax*`, `_rainbowBoulderTargets*`, `_medusaHeadTargetList`, `_ai156/158/164_blacklistedTargets`, `_miningHelperPointsToSkip`, `_snappingStoneSkipTargets`, `_availableFishTypesToShow`, `_context` are reused buffers. They make the class non-reentrant and are easy to alias wrongly in Rust (`&mut World` borrows will surface this).
4. **`Main.projectile` is 1001 long.** Index 1000 is a real fallback object used by `MessageBuffer`. Loops use 1000. New code must not assume `len == 1000`.
5. **Per-type hardcoded behaviour.** `SetDefaults` (10k lines), `HandleMovement` (4.4k), `GetCollisionParams` (150), `Damage_CanDealDamage` (one 2,000-character predicate), and `Kill_Inner` (7.2k) are giant `type` switches. `ProjectileID.Sets` tables are indexed by `type` with no bounds guard in many places; wrong/missing data yields silent, type-specific divergence.
6. **Float-order sensitivity.** `position += velocity` and `position += wetVelocity` (20460-20467); `Center`/`Size` recomputed from `position + width/2` on nearly every access; collision sub-stepping at 17716-17731 (clamped 3..16 px); `MathHelper.Clamp` at 16790 whose result is discarded (bug preserved in vanilla). Port with identical operation order, no FMA, `f32` only where C# uses `float`, `f64` only where C# uses `double` (e.g. 16787 `(double)Center.Y < Main.worldSurface * 16.0`).
7. **`aiStyle 2` special-cases and `ShouldUseWindPhysics` read `Main.windSpeedCurrent`/`windPhysicsStrength`**, which depend on `Main.windPhysics` and the weather update. Projectile determinism therefore depends on the world weather state being in `World` even for "simple" styles.
8. **Liquid and tile reads are outside the class.** `Update` calls `Collision.WetCollision`/`LavaCollision` every sub-step and `HandleMovement` calls `Collision.TileCollision`/`SlopeCollision`/`SwitchTiles`; any difference in the Collision port shows up as projectile divergence. `Main.tile` must be stable between AI and movement in the same tick.
9. **Network gates seed behaviour.** `owner == Main.myPlayer`, `Main.netMode` checks, `netUpdate`/`netSpam`, and `ProjectileKey` identity affect whether damage/net sends happen. In offline mode (`netMode 0`, `myPlayer` fixed) collapse these deliberately, not accidentally.
10. **`minion`/`sentry` damage is recomputed from `Player.minionDamage` each tick** (16737-16741) and `numMinions` is incremented inside the projectile loop (16742-16748). Projectile order within the 1000-slot loop therefore affects minion slot numbering and damage.
11. **`Kill()` is re-entrant-safe only via `key` comparison** (71768-71779): `Kill_Inner` may change `key` (transform/spawn), in which case `active` is not cleared. A Rust port must preserve this guard.
12. **Audio is not pure presentation for control flow:** `soundDelay` and `localAI` gates decide when `SoundEngine.PlaySound` is called, and some AI branches set `soundDelay` from RNG (22271). Stub the audio sink, keep the timer and draws.
