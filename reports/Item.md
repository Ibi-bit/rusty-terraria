# `Terraria.Item` — port map (Terraria 1.4.6.1)

Source: `~/terraria-oracle/src/Terraria1461/Terraria/Item.cs`, **42,151 lines**, one
`public class Item : IEntitySourceTarget`.

Also in the file:

- nested `private class DefaultAssignNewItemsToPlayer_OverrideHandle : IDisposable` (L21-36)
- `public delegate void NewItemModifier(WorldItem item)` (L38)
- ~120 method declarations; the bulk is the item-default tables.

`ItemID.Count == 6196` (`Terraria.ID/ItemID.cs:13936`). `Item` itself has **no tick,
no draw, no input and no attack execution**; it is the item *data record* plus the
spawn/prefix/stacking helpers.

Related type with its own file: `WorldItem : Entity`
(`Terraria/WorldItem.cs`), which wraps `Item inner` and owns position, velocity,
wet flags and timers.

---

## 1. Purpose and the simulation states it owns

`Item` owns three things:

1. **Item definition state** — what a stack of a given `type` is: use timing, damage,
   projectile, ammo, tile/wall placement, heal/buff, equip slots, shop value, prefix.
   Populated by `ResetStats` + `SetDefaults` (+ `SetDefaults1..5`, `SetFoodDefaults`,
   `DefaultTo*` helpers).
2. **Per-stack state** — `type`, `stack`, `prefix`, `favorited`, `Variant`, and every
   stat after prefix multiplication. One `Item` per inventory slot, chest slot,
   shop slot, or `WorldItem.inner`.
3. **Spawn/stacking decisions** — `NewItem` / `RequestNewItem` / `DropCache` choose a
   world slot from the 400 `Main.item` entries, roll spawn velocity, roll a prefix,
   and hand a `WorldItem` to `Main.item`. `TryAddStack` / `CanStack` /
   `IsNotTheSameAs` decide merge results.

Not owned here: per-tick world-item physics (`WorldItem.UpdateItem`, L347),
pickup (`WorldItem.FindOwner`), and the actual use/attack flow
(`Player.ItemCheck`, `Player.cs:43000`).

---

## 2. Static and instance fields carrying simulation state

### 2.1 Static mutable fields → must live in / be reachable from the single `World`

| Symbol | Line | Type | Role |
|---|---|---|---|
| `Item.cachedItemSpawnsByType` | 84 | `int[]` (`ItemID.Sets.Factory.CreateIntSet(-1)`) | spawn cache: `-1` = not caching, `>=0` = accumulated stack count. Mutated by `StartCachingType`, `DropCache`, `NewItem`. **World-scoped mutable state.** |
| `Item.coinGrabRange` | 40 | `int` = 350 | read by `Player.cs:35472`, `WorldItem.cs` pickup |
| `Item.manaGrabRange` | 42 | `int` = 300 | `Player.cs:35476,35480`, `WorldItem.cs:229,237` |
| `Item.lifeGrabRange` | 44 | `int` = 250 | `Player.cs:35484`, `WorldItem.cs:233` |
| `Item.treasureGrabRange` | 46 | `int` = 150 | `Player.cs:35488` |
| `Item.potionDelay` | 86 | `int` = 3600 | copied into `Player.potionDelayTime` (`Player.cs:2870`) |
| `Item.restorationDelay` | 88 | `int` = 2700 | `Player.restorationDelayTime` (`Player.cs:2872`) |
| `Item.eggnogDelay` | 90 | `int` = 2400 | `Player.eggnogDelayTime` (`Player.cs:2874`) |
| `Item.mushroomDelay` | 92 | `int` = 1800 | `Player.mushroomDelayTime` (`Player.cs:2876`) |
| `Item.CommonMaxStack` | 82 | `int` = 9999 | default `maxStack` in `ResetStats` |
| `Item._DefaultAssignItemsToNewPlayer` | 324-325 | `[ThreadStatic] private static int?` | transient override set by `DefaultAssignNewItemsToPlayer(int)`; read by `NewItem` (L41945, L41956, L41961). Per-thread → per-World transient. |
| `Item._phaseColors` | 322 | `private static Color[]` = null | lazy presentation cache in `GetPhaseColor` (L41245). Not sim. |

`PickupReplacementTime` (L327) and `SlotsRemainingBeforeEmergencyStackingInMultiplayer`
(L329) are `static readonly int` constants (1200, 40) used by
`PickAnItemSlotToSpawnItemOn`; keep as constants, not World state.

### 2.2 Static content tables (built once by `Main.Initialize_Items`, `Main.cs:6976`)

| Symbol | Line | Type | Written by |
|---|---|---|---|
| `Item.headType` | 96 | `int[ArmorIDs.Head.Count]` | `Main.cs:6984` |
| `Item.bodyType` | 98 | `int[ArmorIDs.Body.Count]` | `Main.cs:6988` |
| `Item.legType` | 100 | `int[ArmorIDs.Legs.Count]` | `Main.cs:6992` |
| `Item.staff` | 102 | `bool[ItemID.Count]` | `Main.cs:7035`; read `Player.cs:51841` |
| `Item.claw` | 104 | `bool[ItemID.Count]` | `Main.cs:7038`; read `Player.cs:51396` |

These are global content, not per-world. `headType`/`bodyType`/`legType` are read for
armor-tile drops (`WorldGen.cs:64217-64225`).

### 2.3 Instance fields

All of these live inside the World-owned item arrays (inventory, chest, shop,
`Main.item[].inner`, `Main.chest[].item`).

**Simulation-critical** (grouped; all `public`):

- identity: `type` (138), `stack` (154), `prefix` (302), `maxStack` (156),
  `uniqueStack` (284), `favorited` (140), `questItem` (94), `Variant` (364),
  `makeNPC` (124).
- use/timing: `useStyle` (144), `holdStyle` (142), `useAnimation` (150),
  `useTime` (152), `reuseDelay` (314), `autoReuse` (184), `channel` (146),
  `consumable` (182), `useTurn` (186), `shootsEveryUse` (290), `potion` (180).
- combat: `damage` (172), `knockBack` (174, float), `crit` (296),
  `armorPenetration` (298), `bonusTagDamage` (300), `shoot` (242),
  `shootSpeed` (244, float), `ammo` (246), `useAmmo` (250), `notAmmo` (248),
  `noMelee` (262), `melee`/`magic`/`ranged`/`summon`/`sentry` (304-312),
  `DD2Summon` (294), `mana` (258), `manaIncrease` (254), `noUseGraphic` (260).
- world interaction: `createTile` (166), `createWall` (168), `placeStyle` (170),
  `tileWand` (110), `tileBoost` (164), `pick` (158), `axe` (160), `hammer` (162),
  `fishingPole` (120), `bait` (122), `mountType` (280), `cartTrack` (282),
  `paint` (134), `paintCoating` (136), `dye` (118), `hairDye` (132),
  `noWet` (274).
- consumables: `healLife` (176), `healMana` (178), `buffType` (276),
  `buffTime` (278), `lifeRegen` (252), `chlorophyteExtractinatorConsumable` (292).
- equip: `accessory` (148), `defense` (200), `headSlot` (202), `bodySlot` (204),
  `legSlot` (206), `handOnSlot`/`handOffSlot`/`backSlot`/`frontSlot`/`shoeSlot`/
  `waistSlot`/`wingSlot`/`shieldSlot`/`neckSlot`/`faceSlot`/`balloonSlot`/
  `beardSlot`/`voiceSlot` (208-232), `vanity` (270), `social` (268),
  `wornArmor` (112), `hasVanityEffects` (318).
- economy: `value` (264), `buy` (266), `buyOnce` (256), `shopSpecialCurrency` (286),
  `shopCustomPrice` (288, `int?`), `isAShopItem` (130), `expertOnly` (126),
  `expert` (128), `rare` (240), `material` (272).
- misc sim: `flame` (106), `mech` (108), `tooltipContext` (114),
  `tooltipSlot` (116), `stringColor` (234).

**Presentation / save-metadata only**: `color` (188, `Color`), `alpha` (190),
`glowMask` (192), `UseSound` (196, `LegacySoundStyle`), `useSoundPitch` (198),
`ToolTip` (236), `BestiaryNotes` (238), `_nameOverride` (48).
`scale` (194) is **not** presentation-only: `Player.GetAdjustedItemScale`
(`Player.cs:42970`) multiplies the melee hitbox by `item.scale`
(`Player.cs:45600-45602`), and prefixes change it.

---

## 3. Every RNG call

Grep of the file: **12 RNG draw statements** (8 `Next`, 4 `NextFromList`) plus
**2 lazy `Main.rand` constructions**. No `NextFloat`, `NextBool`, `NextDouble`,
`NextBytes` in this file.

| # | Method | Line | Call | Draw | Order-sensitive? |
|---|---|---|---|---|---|
| 1 | `Item.Prefix(int, out bool)` | 500-503 | `if (!WorldGen.isGeneratingOrLoadingWorld && Main.rand == null) Main.rand = new UnifiedRandom();` | 0 draws, but seeds unseeded RNG | **Yes** — bypasses harness seed if `Main.rand` was never set |
| 2 | `Item.Prefix` | 522 | `UnifiedRandom unifiedRandom = (WorldGen.isGeneratingOrLoadingWorld ? WorldGen.genRand : Main.rand);` | source select | Yes — different stream during worldgen |
| 3 | `Item.Prefix` | 538 | `unifiedRandom.Next(4) == 0` (only when `rolledPrefix == -1`) | 1 | Yes |
| 4 | `Item.Prefix` | 550 | `unifiedRandom.Next(3) != 0` (only when `prefixWeWant == -1` and `PrefixID.Sets.ReducedNaturalChance[rolledPrefix]`) | 1 | Yes |
| 5 | `Item.RollAPrefix(UnifiedRandom, ref int)` | 1141 | `rollablePrefixes[random.Next(rollablePrefixes.Length)]` | 1 | Yes |
| 6 | `Item.GetRandomVoiceItem()` | 41620 | `WorldGen.genRand.Next(14)` | 1 | Yes; uses **worldgen** stream at runtime |
| 7 | `Item.NewItem(...)` | 41856-41859 | `Main.rand = new UnifiedRandom()` if null | 0 | Yes (same hazard as #1) |
| 8 | `Item.NewItem` | 41864 | `Main.rand.NextFromList(new short[3]{1734,1867,58})` when `Main.tenthAnniversaryWorld` and `type == 58` | 1 | Yes — happens **before** the spawn-cache check |
| 9 | `Item.NewItem` | 41868 | same for `type == 184` → `{1735,1868,184}` | 1 | Yes |
| 10 | `Item.NewItem` | 41875 | `NextFromList(new short[2]{1734,1867})` when `Main.halloween && Main.xMas` and `type == 58` | 1 | Yes |
| 11 | `Item.NewItem` | 41879 | same for `type == 184` → `{1735,1868}` | 1 | Yes |
| 12 | `Item.NewItem` | 41936-41937 | `Main.rand.Next(-30,31) * 0.1f` for X and Y when `ItemID.Sets.ItemNoGravity[type]`, no explicit velocity | 2 | Yes — velocity is simulated |
| 13 | `Item.NewItem` | 41941-41942 | `Next(-30,31) * 0.1f` for X, `Next(-40,-15) * 0.1f` for Y, normal gravity, no explicit velocity | 2 | Yes |
| 14 | `Item.NewItem` → `item.Prefix(prefix)` | 41922 | indirect: 0..N draws per #3-#5 subtree | 0..N | Yes; only when `prefix != 0` and `CanHavePrefixes()` |

Draw-order facts a porter must encode:

- `NewItem` returns **before any draw** when `WorldGen.isGeneratingOrLoadingWorld`
  (L41848), `stack <= 0` (L41852), or `cachedItemSpawnsByType[type] != -1`
  (L41907). The holiday remaps (#8-#11) run *before* the cache check, so a cached
  holiday spawn still consumes one draw.
- Explicit `velocity` or a `modifier` that sets velocity removes both velocity draws
  (L41930-41933).
- `Prefix(0)` returns `false` at L505-508 with no draw; `Prefix(-3)` returns `true`
  at L513-516 with no draw; `!CanHavePrefixes()` returns at L509-512 with no draw.
- The `Prefix` loop (L535-568) redraws on `TryGetPrefixStatMultipliersForItem`
  failure and on `prefixWeWant == -2 && rolledPrefix == 0`. Draw count per call is
  data-dependent.
- `GetRandomVoiceItem` is called by `Player`/`NPC` voice setup, not by the item tick;
  it still shares the global worldgen stream.

Port `UnifiedRandom` (bit-exact) before this file; verify that
`NextFromList(T[])` consumes exactly one `Next(len)` in the 1.4.6.1 implementation.

---

## 4. Wall-clock / `DateTime` / `Environment.TickCount` / frame-time reads

**None in `Item.cs`.** Grep for `DateTime`, `Environment.`, `TickCount`, `Stopwatch`,
`Main.gameTime` returns 0 matches.

Adjacent but not here:

- `WorldItem.UpdateItem` reads `Main.GameUpdateCount % 10` (`WorldItem.cs:382`).
- `Item.MechSpawn` is a pure scan of `Main.item[0..399]`; no time.
- `Main.timeItemSlotCannotBeReusedFor[]` (read/written at L41917, L41974,
  L42008-42022) is a tick counter owned by `Main`, not a clock read.

---

## 5. XNA / FNA / rendering / audio / input dependencies

### Needed by simulation

| Dependency | Where | Why |
|---|---|---|
| `Microsoft.Xna.Framework.Vector2` | `DropCache` L450, `RequestNewItem` L41831, `NewItem` L41841/41846, `MechSpawn` L41581 | positions, spawn velocity, spread |
| `Microsoft.Xna.Framework.MathHelper.Clamp` | `GetVisualCritChance` L637 | crit value used in combat |
| `System.Math.Round` (not XNA) | `Prefix` L571-575, `TryGetPrefixStatMultipliersForItem` L1058-1066 | **banker's rounding**; port must not use Rust `round()` |
| `Item.scale` float and `Player.GetAdjustedItemScale` | `Player.cs:42970`, `45600` | melee hitbox size |

### Presentation only

| Dependency | Where |
|---|---|
| `Color` (`color`, `alpha`, `GetColor`, `GetAlpha`, `GetPopupRarityColor`, `GetPhaseColor`) | L188, 190, 41361, 41535, 41618-41637 |
| `Main.LocalPlayer.miscCounterNormalized` | `GetPhaseColor` L41289 |
| `Rectangle` + `TextureAssets.Item[type].Frame(...)` | `GetDrawHitbox` L41787-41824 |
| `Main.instance.LoadItem(type)` | L41793 |
| `Main.itemAnimations[type].GetFrame(...)` | L41818-41820 |
| `TextureAssets.Item` sizing in `Player.ItemCheck_GetMeleeHitbox` | `Player.cs:45577` |
| `Terraria.Audio.LegacySoundStyle` / `SoundID.*` / `UseSound` | every `SetDefaults*` case |
| `Terraria.Graphics.Shaders.GameShaders.Armor/Hair.GetShaderIdFromItemId` | L40903-40907 (writes `dye`, `hairDye`) |
| `Lang.GetItemNameValue` / `GetPrefixedItemName` / `GetTooltip` | `Name` L331, `AffixName` L1195, `RebuildTooltip` L1202 |
| `Main.dedServ` early-out | `GetDrawHitbox` L41789 |
| `Main.projHook`, `Main.vanityPet`, `Main.lightPet` | `CanBeEquipped` L1156-1162, `SetDefaults` L41083 |

No `SpriteBatch`, `GraphicsDevice`, keyboard/mouse/gamepad read in this file.

---

## 6. External callers and callees

### Callers (who touches `Item`)

| Caller | Lines | Symbols used |
|---|---|---|
| `Main.Initialize_Items` | `Main.cs:6976-7040` | writes `Item.headType/bodyType/legType/staff/claw` |
| `Main` reforge | `Main.cs:42961` | `reforgeItem.Prefix(-2, out bool)` |
| `Player` | `Player.cs:2870-2876` | reads `Item.potionDelay` etc. |
| `Player` | `Player.cs:35472-35488` | reads grab ranges |
| `Player.ItemCheck` / `ItemCheck_*` | `Player.cs:43000`, 43864, 46058, 45571, 46795, 47243 | reads every sim field; no `Item` mutation except ammo/stack in the caller |
| `WorldItem` | `WorldItem.cs:147-149`, 157, 641, 1755 | `Prefix`, `CanStack`, `RequestNewItem`, `SetDefaults` |
| `Wiring` | `Wiring.cs:2458-2485`, 3327-3328, 3408-3409 | `Item.MechSpawn`, `Item.NewItem`, `StartCachingType`, `DropCache` |
| `MessageBuffer` | `MessageBuffer.cs:447-450`, 1519-1573, 1972-1975, 3812-3815 | `SetDefaults`, `Prefix`, `NewItem` |
| `WorldGen` | `WorldGen.cs:25034-25050`, 64217-64225, 36648+ | `Prefix`, `headType/bodyType/legType`, chest loot |
| `Chest` | `Chest.cs:680` | `Item.CanStack` |
| `EquipmentLoadout`, `Lang`, `Animation` | indices | `new Item()`, `SetDefaults` |

### Callees (what `Item` reaches into)

- `ItemID.Sets.*`, `ArmorIDs.*`, `PrefixID.Sets.ReducedNaturalChance`,
  `PrefixLegacy.ItemSets`, `PrefixLegacy.Prefixes`, `AmmoID`, `SoundID`
- `Lang.*`, `ContentSamples.ItemsByType`, `ItemVariants.SelectVariant/HasVariant`,
  `GameShaders.Armor/Hair`, `ShimmerTransforms.*`, `CustomCurrencyManager`
- `Main.item`, `Main.rand`, `Main.netMode`, `Main.myPlayer`, `Main.LocalPlayer`,
  `Main.player`, `Main.recipe`, `Main.timeItemSlotCannotBeReusedFor`,
  `Main.itemAnimations`, `Main.instance`, `Main.projHook`, `Main.vanityPet`,
  `Main.lightPet`, `Main.infectedSeed`, `Main.halloween`, `Main.xMas`,
  `Main.tenthAnniversaryWorld`, `Main.slimeRain`, `Main.dedServ`
- `WorldGen.genRand`, `WorldGen.isGeneratingOrLoadingWorld`
- `Collision.WetCollision` (L41929), `NetMessage.SendData` (21/151),
  `EmergencyStacking.*`, `Utils.MultiLerp`, `MathHelper.Clamp`
- `Invariant.Assert` (`Terraria.Testing`, L569) and `IEntitySource` types

---

## 7. Update order within the tick

**None.** `Item.cs` has no `Update`, `AI`, or `Draw` method. Its state changes only
when another system calls it:

- `Player.ItemCheck` → setting `itemAnimation`, ammo/stack changes (attacker side).
- `WorldItem.UpdateItem` (`WorldItem.cs:347`) → `inner.*` timers/shimmer; then
  pickup calls `Player` inventory code.
- `NewItem`/`Prefix`/`SetDefaults` at spawn / net sync / worldgen.

`Main` calls the item-array update from `Main.UpdateItems`; the exact ordering
against player/NPC ticks is **unknown from this file** — confirm in `Main.cs`.

---

## 8. Smallest slice to port and verify first

Cheapest, highest-value order:

1. **`Item` struct + `ResetStats` (L41134) + `SetDefaults` (L40853) for types 0-5.**
   Verify `Item(type 0..5)` field-for-field. This is the mechanical bulk of the file
   (~26k lines of `SetDefaults1..5` + `SetFoodDefaults`), so start with the first
   100 ids and grow.
2. **Stacking/predicates**: `IsAir` (379), `IsACoin` (366), `CanStack` (42057),
   `TryAddStack` (41734), `IsNotTheSameAs` (42039), `TurnToAir` (42076),
   `FixAgainstExploit` (41680), `Clone`/`DeepClone` (42029/42034).
3. **Prices**: `buyPrice` (41608), `sellPrice` (41613), `GetStoreValue` (42093).
4. **Prefixes** (needs `UnifiedRandom` already ported): `CanHavePrefixes` (487),
   `GetRollablePrefixes` (1096), `RollAPrefix` (1134),
   `TryGetPrefixStatMultipliersForItem` (704), `Prefix` (492/498),
   `CanRollPrefix` (615), `ResetPrefix` (42128), `Refresh` (42137).
5. **`MechSpawn`** (41576) — pure 400-slot scan, no RNG.
6. **`NewItem`/`RequestNewItem`/`PickAnItemSlotToSpawnItemOn`** (41831-42027) —
   needs `Main.item`, `Main.timeItemSlotCannotBeReusedFor`, `Collision.WetCollision`,
   `Main.rand`, net no-ops.
7. Defer `GetDrawHitbox`, `GetAlpha`, `GetColor`, `GetPhaseColor`, `Name`/`AffixName`,
   `RebuildTooltip`, `ToolTip` (presentation).

### Dumps it needs

- `item_defaults` — one row per id 0..6195, fields: `type, stack, maxStack, useStyle,
  holdStyle, useTime, useAnimation, reuseDelay, damage, knockBack, shoot, shootSpeed,
  ammo, useAmmo, mana, manaIncrease, pick, axe, hammer, tileBoost, createTile,
  createWall, placeStyle, consumable, autoReuse, useTurn, channel, shootsEveryUse,
  healLife, healMana, buffType, buffTime, crit, armorPenetration, bonusTagDamage,
  value, rare, defense, accessory, headSlot, bodySlot, legSlot, melee, magic, ranged,
  summon, sentry, noMelee, material, questItem, makeNPC, mountType, dye, hairDye`.
  Start with ids 0-100, then full-range.
- `item_prefix_rolls` — for each seed: item type, `prefixWeWant` ∈ {-1,-2,-3,-4,0,N},
  resulting `prefix`, post-roll `damage/useTime/useAnimation/reuseDelay/mana/
  knockBack/scale/shootSpeed/crit/value/rare`, plus the draw trace
  `(Next arg, result)` so the Rust RNG sequence is checked, not just the outcome.
- `item_spawn` — seed, 400-slot pre-state (`active,type,timeSinceItemSpawned,
  timeItemSlotCannotBeReusedFor`), `NewItem` args, resulting slot index, resulting
  `Item`+`WorldItem` fields (`position`, `velocity`, `wet`, `timeSinceItemSpawned`).
  Include the holiday remap and cached-type variants.
- `item_stack` — pairs of items → `CanStack`, `TryAddStack` mutation and
  `amountLeftToAdd`.
- `item_mechspawn` — 400 item positions/types + query type/xy → bool.

---

## 9. Risks

1. **`Main.rand` lazy construction.** `Prefix` (L500-503) and `NewItem` (L41856-41859)
   do `Main.rand = new UnifiedRandom()` if null. `UnifiedRandom()` with no seed reads
   the clock/`Environment.TickCount` internally (see `UnifiedRandom.cs`). The
   determinism harness must pre-seed `Main.rand`; otherwise the very first item spawn
   or prefix roll diverges. This is the single biggest determinism hazard in the file.
2. **`GetRandomVoiceItem` consumes `WorldGen.genRand` at runtime** (L41620), not
   `Main.rand`. If both streams exist, item code can perturb worldgen state (and
   vice versa) unless the harness maps them exactly as the oracle does.
3. **Spawn caching reorders draws.** `StartCachingType`/`DropCache` (Wiring only)
   make `NewItem` return at L41907 with zero velocity draws; the deferred `DropCache`
   replays `NewItem` later, at a different point in the RNG stream. Any test that
   spawns while a cache is active will not match a naive port.
4. **`SetDefaults` is not a pure table.** It reads world flags mid-table:
   `Main.infectedSeed` (L2051, item 66), `ItemVariants.SelectVariant` →
   `Main.remixWorld/getGoodWorld/skyblockWorld/SpecialSeedFeatures.Mechdusa`
   (L40867, `ItemVariants.cs:118-121`), and `Main.player[Main.myPlayer]` colors for
   vanity items 269-271 and 273xx (L4008-4020, 34619, 34843, 35638). Defaults are
   therefore player/world dependent. Also `GameShaders.Armor/Hair` (L40903-40907)
   fills `dye`/`hairDye`, and `Lang.GetTooltip` (L1202) runs for every item.
5. **Recursive `SetDefaults`/`TurnToAir`.** `SetDefaults(1803..1807)` calls
   `SetDefaults(1533 + type - 1803)` (L41107-41110); `type == 5437` becomes 5358 in
   `OnCreated` (L41126-41132); deprecated ids call `TurnToAir()` (L41114) →
   `SetDefaults(0)` (L42080). `netDefaults` (L1206) maps negative net ids to real ids.
   Port these as calls, not as duplicated tables.
6. **`Prefix` asserts `prefix == 0`** (`Invariant.Assert`, L569). Re-prefixing must
   go through `ResetPrefix`, which assigns `prefix = 0` then `Refresh`. Changing this
   changes behaviour/panics.
7. **Rounding and float order.** `Prefix` uses `Math.Round` (banker's rounding,
   **not** Rust `f32::round`/`f64::round`) for `damage`, `useAnimation`, `useTime`,
   `reuseDelay`, `mana` (L571-575); `value` uses truncating `(int)(float * float)`
   (L610); `TryGetPrefixStatMultipliersForItem` composes `value` as a strict
   left-to-right product (L1041) and compares `Math.Round(...) == (double)damage`
   (L1058-1066). Any reordering changes which prefixes are legal.
8. **`scale` is simulation state.** Prefix `size` changes `Item.scale`, which changes
   the melee hitbox (`Player.cs:42970-42976`, `45600-45602`). Do not model `scale` as
   render-only.
9. **Hidden static mutation from `Main`.** `Item.headType/bodyType/legType/staff/claw`
   are filled by `Main.Initialize_Items`; if a port initializes items before those
   tables, `CanBeEquipped`, `CanShimmer`, and armor drops silently differ.
   `cachedItemSpawnsByType` also persists across world loads unless reset (the oracle
   never resets it on world load).
10. **`_DefaultAssignItemsToNewPlayer` is `[ThreadStatic]`.** Single-threaded Rust can
    model it as a field in `World`, but the oracle's value is per-thread; an async or
    parallel port must not share it.
11. **`Clone`/`DeepClone` are both `MemberwiseClone`** (L42029-42037): `ToolTip`,
    `Variant` and any reference fields are shared. A Rust `Clone` that deep-copies
    `ToolTip`/`Variant` changes identity checks (`Refresh`, L42139) and memory.
12. **`CanShimmer`/`FindDecraftAmount` read `Main.recipe`, `Main.slimeRain`,
    `NPC.unlockedSlimeRainbowSpawn`** (L41639-41665) — shimmer item transformations
    are world state, not pure item data.
13. **Item defaults depend on item *instance* state during prefix validity**: a
    *fresh* `Item` at spawn vs an existing one with modified `damage`/`mana`/
    `knockBack` can accept/reject different prefixes. The prefix dump must therefore
    record the pre-roll item stats, not only `type`.
14. **`Invariant.Assert`/`Terraria.Testing` and `EmergencyStacking`** are build-time
    test hooks; in release they may be no-ops. Confirm before porting
    `PickAnItemSlotToSpawnItemOn` fallbacks (L41990-42026).
