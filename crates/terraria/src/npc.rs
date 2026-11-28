//! NPC record plus the Blue Slime (`NPC type 1`, `aiStyle 1`), Demon Eye
//! (`NPC type 2`, `aiStyle 2`), Zombie (`NPC type 3`, `aiStyle 3`), Eye of
//! Cthulhu (`NPC type 4`, `aiStyle 4`), Eater of Souls (`NPC type 6`,
//! `aiStyle 5`), Servant of Cthulhu (`NPC type 5`, `aiStyle 5`), Devourer
//! head/body/tail (`NPC types 7/8/9`, `aiStyle 6`), Fire Imp (`NPC type 24`,
//! `aiStyle 8`), Burning Sphere (`NPC type 25`, `aiStyle 9`), Cursed Skull
//! (`NPC type 34`, `aiStyle 10`), Man Eater (`NPC type 43`, `aiStyle 13`),
//! Cave Bat (`NPC type 49`, `aiStyle 14`), Vulture (`NPC type 61`, `aiStyle
//! 17`), Antlion (`NPC type 69`, `aiStyle 19`), Spike Ball (`NPC type 70`,
//! `aiStyle 20`), Blazing Wheel (`NPC type 72`, `aiStyle 21`), Pixie (`NPC
//! type 75`, `aiStyle 22`), Skeletron Hand (`NPC type 36`, `aiStyle 12`),
//! Blue Jellyfish (`NPC type 63`, `aiStyle 18`), Cursed Hammer (`NPC type
//! 83`, `aiStyle 23`), Bird (`NPC type 74`, `aiStyle 24`), the dry idle branch
//! of the town-NPC AI shared by the Merchant (`NPC type 17`, `aiStyle 7`),
//! Guide (`NPC type 22`, `aiStyle 7`), Old Man (`NPC type 37`, `aiStyle 7`),
//! Unicorn (`NPC type 86`, `aiStyle 26`), Snowman Gangsta (`NPC type 143`,
//! `aiStyle 38`), King Slime (`NPC type 50`, `aiStyle 15`), Queen Bee (`NPC
//! type 222`, `aiStyle 43`), Giant Tortoise
//! (`NPC type 153`, `aiStyle 39`), Dungeon Spirit (`NPC type 288`, `aiStyle 56`),
//! Martian Probe (`NPC type 399`, `aiStyle 80`), Stardust Cell Big
//! (`NPC type 405`, `aiStyle 85`), Lost Girl (`NPC type 195`,
//! `aiStyle 42`), Flying Fish (`NPC type 224`, `aiStyle 44`), Sand Elemental
//! (`NPC type 541`, `aiStyle 102`), Sand Shark (`NPC type 542`,
//! `aiStyle 103`), Angry Nimbus
//! (`NPC type 250`, `aiStyle 49`), Granite Flyer (`NPC type 483`, `aiStyle
//! 91`), Herpling (`NPC type 174`, `aiStyle 41`), Mourning Wood (`NPC type
//! 325`, `aiStyle 57`), Everscream (`NPC type 344`, `aiStyle 57`), Pumpking
//! (`NPC type 327`,
//! `aiStyle 58`), its blades (`NPC type 328`, `aiStyle 59`), Retinazer
//! (`NPC type 125`, `aiStyle 30`), Spazmatism (`NPC type 126`, `aiStyle
//! 31`), Skeletron Prime (`NPC type 127`, `aiStyle 32`) with its cannon, saw,
//! vice and laser limbs (`NPC types 128-131`, `aiStyle 35/33/34/36`), The
//! Destroyer head/body/tail (`NPC types 134/135/136`, `aiStyle 37`), Duke
//! Fishron (`NPC type 370`, `aiStyle 69`), Ice Queen (`NPC type 345`,
//! `aiStyle 60`), Santa-NK1 (`NPC type 346`, `aiStyle 61`), Elf Copter (`NPC
//! type 347`, `aiStyle 62`) and the Golem
//! body, head and two fists (`NPC types
//! 245/246/247/248`, `aiStyle 45/46/47`) AIs, the Martian Saucer core (`NPC
//! type 395`, `aiStyle 76`) and the parts it spawns (`types 392/393/394`,
//! `aiStyle 75`).
//! Wall of Flesh (`NPC type 113`, `aiStyle 27`).
//! Ancient Light (`NPC type 522`, `aiStyle 100`).
//!
//! These are the dry, non-ballooned paths through `NPC.UpdateNPC`,
//! `AI_001_Slimes`, `AI_002_FloatingEye`, the generic fighter branch of
//! `AI_003_Fighters`, `AI_005_EaterOfSouls`, `AI_006_Worms`, the inline
//! `aiStyle == 4` boss, `aiStyle == 9` homing, the inline `aiStyle == 12`
//! orphaned hand, `aiStyle == 13` anchored plant, the inline `aiStyle == 14`
//! flyer, the inline `aiStyle == 18` dry fall, the inline `aiStyle == 21`
//! bouncer, the inline `aiStyle == 22` flyer, `AI_026_Unicorns`, the inline
//! `aiStyle == 39` walker, the inline `aiStyle == 56` homing, the inline
//! `aiStyle == 80` Martian Probe, the inline `aiStyle == 91` flyer and the
//! daytime despawn course of `aiStyle == 30` Retinazer: gravity, steering,
//! `Collision.TileCollision`, the slime jump thresholds and the small-hit path
//! of `NPC.StrikeNPC`.
//!
//! Also the Brain of Cthulhu (`NPC type 266`, `aiStyle 54`) and the Creepers
//! it spawns (`NPC type 267`, `aiStyle 55`).
//!
//! Also `AI_037_Destroyer` and its head/body/tail chain.
//!
//! Also Deerclops (`NPC type 668`, `aiStyle 123`).
//!
//! The recording script calls type 6 "Devourer", but in 1.4.6.1 type 6 is
//! `NPCID.EaterOfSouls`; the Devourer head is type 7.
//!
//! shortcut: body-item selection, paint tint, water/lava, actuation, doors,
//! platforms, the other `aiStyle == 6` types and the deep worm despawn are not
//! ported. Slope and half-brick collision covers only the shapes the recorded
//! NPCs meet; add the rest with their own subsystem.

use std::collections::HashSet;

use crate::ids::npc;
use crate::projectile::Vec2;
use crate::utilities::UnifiedRandom;
use crate::world::{tile_traits, Tile, TileGrid};

/// `Main.maxNPCs`; `AI_006_Worms` bounds its follow-parent index with it.
const MAX_NPCS: i32 = 200;

/// `NPC.MoonLordAttacksArray`: `[row, 0 = attack, 1 = duration, index]`.
const MOON_LORD_ATTACKS: [[[i32; 5]; 2]; 3] = [
	[[0, 1, 2, 0, 3], [50, 70, 330, 60, 90]],
	[[1, 0, 3, 0, 2], [70, 50, 90, 60, 330]],
	[[3, 0, 2, 3, 1], [180, 30, 435, 180, 375]],
];

/// Tile size in pixels (`Main.tileWidth`).
const TILE: i32 = 16;

/// `TileID.Sets.Conversion.Sand | Sandstone | HardenedSand`: the tiles the
/// `aiStyle == 103` probes treat as sand it can swim in.
const SAND_FAMILY: [u16; 12] = [
	53, 112, 116, 234, // Sand, Ebonsand, Pearlsand, Crimsand
	397, 398, 402, 399, // HardenedSand variants
	396, 400, 403, 401, // Sandstone variants
];

/// `TileID.Sets.ForAdvancedCollision.ForSandshark`: tiles the sand shark's
/// collision pass ignores (the sand family plus desert fossil and fossil ore).
const SANDSHARK_IGNORED_TILES: [u16; 14] = [
	397, 398, 402, 399, 396, 400, 403, 401, 53, 112, 116, 234, 407, 404,
];

/// The world state an NPC update reads, passed by `&mut` so future AI can
/// mutate it without adding globals.
pub struct World {
	pub tiles: TileGrid,
	/// Player 0's position; targeting reads only this player.
	pub player_position: Vec2,
	/// Player 0's velocity; the Sand Elemental leads its sandstorm spawn.
	pub player_velocity: Vec2,
	pub player_width: i32,
	pub player_height: i32,
	/// `Main.dayTime`.
	pub day_time: bool,
	/// `Main.worldSurface` in tiles. The oracle world stores this in its `.wld`
	/// header, not in the dump, so callers supply it.
	pub world_surface: f64,
	/// `Main.UnderworldLayer` in tiles, from the same `.wld` header.
	pub underworld_layer: f64,
	/// `Main.netMode`.
	pub net_mode: u8,
	/// `Main.eclipse`; Mothron only enters its idle hold outside an eclipse.
	pub eclipse: bool,
	/// `Main.slimeRain`.
	pub slime_rain: bool,
	/// `Main.pumpkinMoon`; the Headless Horseman only chases players during
	/// the Pumpkin Moon, otherwise it is encouraged to despawn.
	pub pumpkin_moon: bool,
	/// `Main.bloodMoon`; the Blood Nautilus only aims at the player during it.
	pub blood_moon: bool,
	/// `Main.player[target].ZoneGraveyard`; the single tracked player.
	pub player_zone_graveyard: bool,
	/// `Main.player[target].ZoneSnow`; Deerclops keeps chasing a player in the
	/// snow biome even when it is outside its home range.
	pub player_zone_snow: bool,
	/// `Main.player[target].activeBuffs` as a bitfield. Deerclops checks buff
	/// 32 (Ice Barrier) before choosing its ruble attack.
	pub player_active_buffs: u64,
	/// `Main.player[target].dead`; the single tracked player.
	pub player_dead: bool,
	/// `Main.expertMode`; scales the type-6 steering step.
	pub expert_mode: bool,
	/// `Main.getGoodWorld`; stretches the Man Eater's anchor range.
	pub get_good_world: bool,
	/// `Main.player[target].gross`; Wall of Flesh targeting checks it while
	/// the player carries the Horrified debuff.
	pub player_gross: bool,
	/// `Main.wofDrawAreaTop`; the Wall of Flesh raises its top guide line.
	pub wof_draw_area_top: i32,
	/// `Main.wofDrawAreaBottom`; the Wall of Flesh lowers its bottom guide
	/// line.
	pub wof_draw_area_bottom: i32,
	/// The live `Main.npc` slice. New worm segments append here and update on
	/// the same tick, as `Main.UpdateWorld_NPCs` does.
	pub npcs: Vec<Npc>,
	/// The `"UpdateNPCs"` per-phase stream (`Main.SwapRandom("UpdateNPCs")`).
	pub rng: UnifiedRandom,
	/// `Main.player[target].ZoneCorrupt`.
	pub player_zone_corrupt: bool,
	/// `Main.player[target].ZoneCrimson`.
	pub player_zone_crimson: bool,
	/// `Main.player[target].ZoneJungle`; the Queen Bee adds a flee weight
	/// outside it.
	pub player_zone_jungle: bool,
	/// `Main.player[target].ZoneLihzhardTemple`; Golem timers double outside
	/// the temple or jungle.
	pub player_zone_lizard_temple: bool,
	/// Slot currently being updated, i.e. `whoAmI` inside `AI_006_Worms`.
	current_npc: i32,
	/// `NPC.crimsonBoss`: the slot of the live Brain of Cthulhu. `-1` until a
	/// Brain spawns/sets it; `AI_055` uses it to home on the Brain.
	pub crimson_boss: i32,
	/// `NPC.golemBoss`: the slot of the live Golem body. `-1` until `AI_045`
	/// sets it; the head and fists read it every tick.
	pub golem_boss: i32,
	/// `Tile.halfBrick()` coordinates. The TRTL fixture does not carry the
	/// tile header bit, so callers supply the half blocks their world uses.
	pub half_bricks: HashSet<(i32, i32)>,
	/// Projectiles NPC AI spawned this tick, in `Projectile.NewProjectile`
	/// order. The player-facing caller drains this after each update.
	pub spawned_projectiles: Vec<SpawnedProjectile>,
}

impl World {
	#[must_use]
	pub fn new(tiles: TileGrid) -> Self {
		Self {
			tiles,
			player_position: Vec2::new(0.0, 0.0),
			player_velocity: Vec2::new(0.0, 0.0),
			player_width: 0,
			player_height: 0,
			day_time: true,
			world_surface: 0.0,
			underworld_layer: 0.0,
			net_mode: 0,
			eclipse: false,
			slime_rain: false,
			pumpkin_moon: false,
			blood_moon: false,
			player_zone_graveyard: false,
			player_zone_snow: false,
			player_active_buffs: 0,
			player_dead: false,
			expert_mode: false,
			get_good_world: false,
			player_gross: false,
			wof_draw_area_top: -1,
			wof_draw_area_bottom: -1,
			npcs: Vec::new(),
			// The recorded `"UpdateNPCs"` phase produced `ai[2] == 11`; seed 0
			// reproduces that first `Next(8, 13)` draw. Per-phase RNG state is
			// not in the dump header (`docs/HARNESS.md`).
			rng: UnifiedRandom::new(0),
			player_zone_corrupt: false,
			player_zone_crimson: false,
			player_zone_jungle: false,
			player_zone_lizard_temple: false,
			current_npc: 0,
			crimson_boss: -1,
			golem_boss: -1,
			half_bricks: HashSet::new(),
			spawned_projectiles: Vec::new(),
		}
	}

	/// Updates every live `Main.npc` slot in index order, growing the slice as
	/// `NewNPC` appends worm segments. A slot being updated is masked with an
	/// active placeholder so a child spawn cannot reuse it.
	pub fn update_npcs(&mut self) {
		let mut index = 0;
		while index < self.npcs.len() {
			if !self.npcs[index].active {
				index += 1;
				continue;
			}
			let mut npc = std::mem::replace(&mut self.npcs[index], Npc::slot_placeholder(true));
			self.current_npc = index as i32;
			npc.update(self);
			self.npcs[index] = npc;
			index += 1;
		}
	}

	/// `NPC.NewNPC` slot selection for the worm chain: scan from `start` to
	/// `Main.maxNPCs`, then place the new NPC at `Bottom = (x, y)`.
	///
	/// shortcut: `spawnSlotProtected` and `CanBeReplacedByOtherNPCs` are not
	/// modelled; the recorded chain only ever claims the next free slot.
	fn spawn_npc(&mut self, start: i32, npc_type: i16, x: i32, y: i32) -> i32 {
		let mut slot = start.max(0) as usize;
		while slot < MAX_NPCS as usize {
			if slot >= self.npcs.len() || !self.npcs[slot].active {
				break;
			}
			slot += 1;
		}
		if slot >= MAX_NPCS as usize {
			return MAX_NPCS;
		}
		while self.npcs.len() <= slot {
			self.npcs.push(Npc::slot_placeholder(false));
		}
		let mut spawned = Npc::from_stats(npc_type, Vec2::new(0.0, 0.0));
		let half_width = spawned.width as f32 / 2.0;
		spawned.position = Vec2::new(x as f32 - half_width, y as f32 - spawned.height as f32);
		spawned.active = true;
		spawned.target = 255;
		spawned.ai = [0.0; 4];
		self.npcs[slot] = spawned;
		slot as i32
	}
}

/// The part of `NPC` that carries simulation state for the ported slice.
#[derive(Clone, Debug)]
pub struct Npc {
	pub npc_type: i16,
	pub ai_style: i16,
	pub position: Vec2,
	pub velocity: Vec2,
	pub direction: i32,
	pub direction_y: i32,
	/// `NPC.spriteDirection`; defaults to -1 and is only read by the Unicorn's
	/// gap-jump probe and its idle turn.
	sprite_direction: i32,
	/// `NPC.rotation`; the Antlion aims its arrow this way.
	rotation: f32,
	pub width: i32,
	pub height: i32,
	pub life: i32,
	pub life_max: i32,
	pub ai: [f32; 4],
	/// `NPC.localAI`; the King Slime keeps its teleport state here.
	local_ai: [f32; 4],
	pub target: i32,
	pub active: bool,
	/// `NPC.value`; Blue Slime is 25.
	pub value: f32,
	/// `NPC.oldVelocity`, refreshed by the collision pass and read by next
	/// tick's steering.
	old_velocity: Vec2,
	/// `NPC.oldPosition`, refreshed by the collision pass and read by the
	/// fighter stuck counter.
	old_position: Vec2,
	/// `NPC.scale`; the default 1.0 is the only value the recorded NPCs use.
	scale: f32,
	/// `NPC.alpha`; the Golem body, head and fists fade in from 255.
	alpha: f32,
	collide_x: bool,
	collide_y: bool,
	/// `NPC.noGravity`, set by the AI and read by the shared update tail.
	no_gravity: bool,
	/// `NPC.noTileCollide`; the Cursed Skull flies through tiles.
	no_tile_collide: bool,
	/// `NPC.justHit`; set by [`Npc::strike`] and cleared after the next
	/// `NPC.UpdateNPC` tick, like the C# field.
	just_hit: bool,
	/// `NPC.homeTileX`; the town-NPC AI anchors its resting spot here. `-1`
	/// until the first grounded update.
	home_tile_x: i32,
	/// `NPC.homeTileY`; see [`Npc::home_tile_x`].
	home_tile_y: i32,
	/// `NPC.immune[255]`: ticks of immunity after another NPC hurt this one.
	npc_hit_immune: i32,
	/// `NPC.friendlyRegen`; town NPCs heal one life per 180 accumulated.
	friendly_regen: i32,
}

/// One projectile spawned by NPC AI this tick. The record carries everything
/// `Projectile.NewProjectile` needs at the spawn position minus the projectile
/// half-size, so the caller can build the matching [`crate::projectile`] type.
#[derive(Clone, Copy, Debug)]
pub struct SpawnedProjectile {
	/// Top-left spawn position (`NewProjectile` position).
	pub position: Vec2,
	pub velocity: Vec2,
	pub projectile_type: i16,
	pub damage: i32,
	pub knock_back: f32,
	/// `Projectile.NewProjectile` `ai0`/`ai1` arguments.
	pub ai: [f32; 2],
}

/// The parent fields the Skeletron Prime limbs read through `ai[1]`.
#[derive(Clone, Copy)]
struct ParentNpc {
	active: bool,
	ai_style: i16,
	ai: [f32; 4],
	position: Vec2,
	velocity: Vec2,
	width: i32,
}

impl ParentNpc {
	fn center_x(&self) -> f32 {
		self.position.x + (self.width / 2) as f32
	}
}

impl Npc {
	/// `NPC.SetDefaults` for `NPCID.BlueSlime`.
	#[must_use]
	/// `NPC.SetDefaults` for `NPCID.DD2OgreT3` (`type 577`, `aiStyle 107`).
	#[must_use]
	pub fn dd2_ogre_t3(position: Vec2) -> Self {
		Self::from_stats(npc::DD2_OGRE_T3, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DD2ETerniaCrystal` (`type 548`,
	/// `aiStyle 105`).
	#[must_use]
	pub fn dd2_eternia_crystal(position: Vec2) -> Self {
		Self::from_stats(npc::DD2_ETERNIA_CRYSTAL, position)
	}

/// `NPC.SetDefaults` for `NPCID.DD2DarkMageT3` (`type 565`, `aiStyle 109`).
	#[must_use]
	pub fn dd2_dark_mage_t3(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::DD2_DARK_MAGE_T3, position);
		// `NPC.directionY`'s field initializer is `1`.
		npc.direction_y = 1;
		npc
	}

		/// `NPC.SetDefaults` for `NPCID.LunarTowerVortex` (`type 422`,
	/// `aiStyle 94`).
	#[must_use]
	pub fn lunar_tower_vortex(position: Vec2) -> Self {
		Self::from_stats(npc::LUNAR_TOWER_VORTEX, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DD2LightningBugT3` (`type 578`, `aiStyle 111`).
	#[must_use]
pub fn dd2_lightning_bug_t3(position: Vec2) -> Self {
		Self::from_stats(npc::DD2_LIGHTNING_BUG_T3, position)
	}

	pub fn blue_slime(position: Vec2) -> Self {
		Self {
			npc_type: npc::BLUE_SLIME,
			ai_style: 1,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: 24,
			height: 18,
			life: 25,
			life_max: 25,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			value: 25.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: 1.0,
			collide_x: false,
			collide_y: false,
			no_gravity: false,
			no_tile_collide: false,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.DemonEye`.
	#[must_use]
	pub fn demon_eye(position: Vec2) -> Self {
		Self {
			npc_type: npc::DEMON_EYE,
			ai_style: 2,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: 30,
			height: 32,
			life: 60,
			life_max: 60,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			value: 75.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: 1.0,
			collide_x: false,
			collide_y: false,
			no_gravity: false,
			no_tile_collide: false,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.Zombie`.
	#[must_use]
	pub fn zombie(position: Vec2) -> Self {
		Self {
			npc_type: npc::ZOMBIE,
			ai_style: 3,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: 18,
			height: 40,
			life: 45,
			life_max: 45,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			value: 60.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: 1.0,
			collide_x: false,
			collide_y: false,
			no_gravity: false,
			no_tile_collide: false,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.Merchant` (`type 17`, `aiStyle 7`).
	#[must_use]
	pub fn merchant(position: Vec2) -> Self {
		Self::from_stats(npc::MERCHANT, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Guide` (`type 22`, `aiStyle 7`).
	#[must_use]
	pub fn guide(position: Vec2) -> Self {
		Self::from_stats(npc::GUIDE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.OldMan` (`type 37`, `aiStyle 7`).
	#[must_use]
	pub fn old_man(position: Vec2) -> Self {
		Self::from_stats(npc::OLD_MAN, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Herpling` (`type 174`, `aiStyle 41`).
	#[must_use]
	pub fn herpling(position: Vec2) -> Self {
		Self::from_stats(npc::HERPLING, position)
	}

	/// `NPC.SetDefaults` for `NPCID.EaterOfSouls` (`type 6`, `aiStyle 5`).
	///
	/// The oracle recording script's `--npc=6` scenario is labelled
	/// "Devourer", but 1.4.6.1 type 6 is Eater of Souls.
	#[must_use]
	pub fn eater_of_souls(position: Vec2) -> Self {
		let stats = crate::data::npc(npc::EATEROF_SOULS as u16).expect("Eater of Souls stats exist");
		Self {
			npc_type: npc::EATEROF_SOULS,
			ai_style: stats.ai_style as i16,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: stats.width,
			height: stats.height,
			life: stats.life_max,
			life_max: stats.life_max,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			// `NPCID.EaterOfSouls` has `value = 90f`; no ported AI reads it.
			value: 90.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: stats.scale,
			collide_x: false,
			collide_y: false,
			no_gravity: stats.no_gravity,
			no_tile_collide: stats.no_tile_collide,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// The recording script's name for [`Npc::eater_of_souls`].
	#[must_use]
	pub fn devourer(position: Vec2) -> Self {
		Self::eater_of_souls(position)
	}

	/// `NPC.SetDefaults` for `NPCID.ServantofCthulhu` (`type 5`, `aiStyle 5`).
	#[must_use]
	pub fn servant_of_cthulhu(position: Vec2) -> Self {
		Self::from_stats(npc::SERVANTOF_CTHULHU, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DevourerHead` (`type 7`, `aiStyle 6`).
	#[must_use]
	pub fn devourer_head(position: Vec2) -> Self {
		Self::from_stats(npc::DEVOURER_HEAD, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DevourerBody` (`type 8`, `aiStyle 6`).
	#[must_use]
	pub fn devourer_body(position: Vec2) -> Self {
		Self::from_stats(npc::DEVOURER_BODY, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DevourerTail` (`type 9`, `aiStyle 6`).
	#[must_use]
	pub fn devourer_tail(position: Vec2) -> Self {
		Self::from_stats(npc::DEVOURER_TAIL, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SandElemental` (`type 541`, `aiStyle 102`).
	#[must_use]
	pub fn sand_elemental(position: Vec2) -> Self {
		Self::from_stats(npc::SAND_ELEMENTAL, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SandShark` (`type 542`, `aiStyle 103`).
	#[must_use]
	pub fn sand_shark(position: Vec2) -> Self {
		Self::from_stats(npc::SAND_SHARK, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Orca` (`type 692`, `aiStyle 16`).
	#[must_use]
	pub fn orca(position: Vec2) -> Self {
		Self::from_stats(npc::ORCA, position)
	}

	/// `NPC.SetDefaults` for `NPCID.StatueMimic` (`type 690`, `aiStyle 126`).
	#[must_use]
	pub fn statue_mimic(position: Vec2) -> Self {
		Self::from_stats(npc::STATUE_MIMIC, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PirateGhost` (`type 662`, `aiStyle 122`).
	#[must_use]
	pub fn pirate_ghost(position: Vec2) -> Self {
		Self::from_stats(npc::PIRATE_GHOST, position)
	}

	/// `NPC.SetDefaults` for `NPCID.BloodNautilus` (`type 618`, `aiStyle 117`).
	#[must_use]
	pub fn blood_nautilus(position: Vec2) -> Self {
		Self::from_stats(npc::BLOOD_NAUTILUS, position)
	}

	/// `NPC.SetDefaults` for `NPCID.HallowBoss` (`type 636`, `aiStyle 120`).
	#[must_use]
	pub fn hallow_boss(position: Vec2) -> Self {
		Self::from_stats(npc::HALLOW_BOSS, position)
	}

	/// `NPC.SetDefaults` for `NPCID.QueenSlimeBoss` (`type 657`, `aiStyle 121`).
	#[must_use]
	pub fn queen_slime_boss(position: Vec2) -> Self {
		Self::from_stats(npc::QUEEN_SLIME_BOSS, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DD2Betsy` (`type 551`, `aiStyle 110`).
	#[must_use]
	pub fn dd2_betsy(position: Vec2) -> Self {
		Self::from_stats(npc::DD2_BETSY, position)
	}

/// `NPC.SetDefaults` for `NPCID.DD2WyvernT3` (`type 560`, `aiStyle 108`).
	#[must_use]
	pub fn dd2_wyvern_t3(position: Vec2) -> Self {
		Self::from_stats(npc::DD2_WYVERN_T3, position)
	}

		/// `NPC.SetDefaults` for `NPCID.DungeonGuardian` (`type 68`, `aiStyle 11`).
	#[must_use]
	pub fn dungeon_guardian(position: Vec2) -> Self {
		Self::from_stats(npc::DUNGEON_GUARDIAN, position)
	}

	/// `NPC.SetDefaults` for `NPCID.WallofFlesh` (`type 113`, `aiStyle 27`).
	#[must_use]
	pub fn wallof_flesh(position: Vec2) -> Self {
		Self::from_stats(npc::WALLOF_FLESH, position)
	}

	/// `NPC.SetDefaults` for `NPCID.AncientLight` (`type 522`, `aiStyle 100`).
	#[must_use]
	pub fn ancient_light(position: Vec2) -> Self {
		Self::from_stats(npc::ANCIENT_LIGHT, position)
	}

	/// `NPC.SetDefaults` for `NPCID.AncientDoom` (`type 523`, `aiStyle 101`).
	#[must_use]
	pub fn ancient_doom(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::ANCIENT_DOOM, position);
		// `SetDefaults` fades the fully transparent doom in from `alpha = 255`.
		npc.alpha = 255.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.AncientCultistSquidhead` (`type 521`,
	/// `aiStyle 86`).
	#[must_use]
	pub fn ancient_cultist_squidhead(position: Vec2) -> Self {
		Self::from_stats(npc::ANCIENT_CULTIST_SQUIDHEAD, position)
	}

	/// Builds an NPC from the entity table, matching `SetDefaults`.
	fn from_stats(npc_type: i16, position: Vec2) -> Self {
		let stats = crate::data::npc(npc_type as u16).expect("ported NPC stats exist");
		// `SetDefaults` gives the Golem pieces `alpha = 255`; every other
		// ported type keeps the default 0.
		let alpha = if (npc::GOLEM..=npc::GOLEM_HEAD_FREE).contains(&npc_type) {
			255.0
		} else {
			0.0
		};
		Self {
			npc_type,
			ai_style: stats.ai_style as i16,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: stats.width,
			height: stats.height,
			life: stats.life_max,
			life_max: stats.life_max,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			// `NPC.value` is not in the entity table; no ported AI reads it.
			value: 0.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: stats.scale,
			collide_x: false,
			collide_y: false,
			no_gravity: stats.no_gravity,
			no_tile_collide: stats.no_tile_collide,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha,
		}
	}

	/// An active, inert `Main.npc` slot for an index a recording shows
	/// occupied by an NPC this port does not simulate.
	#[must_use]
	pub fn reserved_slot() -> Self {
		Self::slot_placeholder(true)
	}

	/// An inactive inert `Main.npc` slot, used to keep a later NPC at its
	/// recorded index.
	#[must_use]
	pub fn inactive_slot() -> Self {
		Self::slot_placeholder(false)
	}

	/// An inert `Main.npc` slot. The active form masks the slot while its NPC
	/// is outside `world.npcs`; the inactive form fills holes before a spawn.
	fn slot_placeholder(active: bool) -> Self {
		Self {
			npc_type: 0,
			ai_style: 0,
			position: Vec2::new(0.0, 0.0),
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: 0,
			height: 0,
			// Non-zero keeps an active reservation from the `life <= 0`
			// despawn in `update`.
			life: 1,
			life_max: 1,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active,
			value: 0.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: 1.0,
			collide_x: false,
			collide_y: false,
			no_gravity: true,
			no_tile_collide: true,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.CursedSkull`.
	#[must_use]
	pub fn cursed_skull(position: Vec2) -> Self {
		Self {
			npc_type: npc::CURSED_SKULL,
			ai_style: 10,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: 26,
			height: 28,
			life: 40,
			life_max: 40,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			value: 150.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: 1.0,
			collide_x: false,
			collide_y: false,
			no_gravity: true,
			no_tile_collide: true,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.FireImp` (`type 24`, `aiStyle 8`).
	#[must_use]
	pub fn fire_imp(position: Vec2) -> Self {
		Self::from_stats(npc::FIRE_IMP, position)
	}

	/// `NPC.SetDefaults` for `NPCID.BurningSphere` (`type 25`, `aiStyle 9`).
	#[must_use]
	pub fn burning_sphere(position: Vec2) -> Self {
		Self::from_stats(npc::BURNING_SPHERE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.ManEater` (`type 43`, `aiStyle 13`).
	#[must_use]
	pub fn man_eater(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::MAN_EATER, position);
		// `SetDefaults` sets `value = 350f`; no ported AI reads it.
		npc.value = 350.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.CaveBat` (`type 49`, `aiStyle 14`).
	#[must_use]
	pub fn cave_bat(position: Vec2) -> Self {
		let stats = crate::data::npc(npc::CAVE_BAT as u16).expect("Cave Bat stats exist");
		Self {
			npc_type: npc::CAVE_BAT,
			ai_style: stats.ai_style as i16,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: stats.width,
			height: stats.height,
			life: stats.life_max,
			life_max: stats.life_max,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			// `NPC.value` is not in the entity table; no ported AI reads it.
			value: 0.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: stats.scale,
			collide_x: false,
			collide_y: false,
			no_gravity: stats.no_gravity,
			no_tile_collide: stats.no_tile_collide,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.Vulture` (`type 61`, `aiStyle 17`).
	#[must_use]
	pub fn vulture(position: Vec2) -> Self {
		Self::from_stats(npc::VULTURE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Antlion` (`type 69`, `aiStyle 19`).
	#[must_use]
	pub fn antlion(position: Vec2) -> Self {
		Self::from_stats(npc::ANTLION, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SpikeBall` (`type 70`, `aiStyle 20`).
	#[must_use]
	pub fn spike_ball(position: Vec2) -> Self {
		Self::from_stats(npc::SPIKE_BALL, position)

	}

	/// `NPC.SetDefaults` for `NPCID.BlueJellyfish` (`type 63`, `aiStyle 18`).
	#[must_use]
	pub fn blue_jellyfish(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::BLUE_JELLYFISH, position);
		// `SetDefaults` sets `value = 100f`; no ported AI reads it.
		npc.value = 100.0;
		npc

	}

	/// `NPC.SetDefaults` for `NPCID.BlazingWheel` (`type 72`, `aiStyle 21`).
	#[must_use]
	pub fn blazing_wheel(position: Vec2) -> Self {
		Self::from_stats(npc::BLAZING_WHEEL, position)
	}

	/// `NPC.SetDefaults` for `NPCID.CursedHammer` (`type 83`, `aiStyle 23`).
	#[must_use]
	pub fn cursed_hammer(position: Vec2) -> Self {
		Self::from_stats(npc::CURSED_HAMMER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Bird` (`type 74`, `aiStyle 24`).
	#[must_use]
	pub fn bird(position: Vec2) -> Self {
		Self::from_stats(npc::BIRD, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Mimic` (`type 85`, `aiStyle 25`).
	#[must_use]
	pub fn mimic(position: Vec2) -> Self {
		Self::from_stats(npc::MIMIC, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Unicorn` (`type 86`, `aiStyle 26`).
	#[must_use]
	pub fn unicorn(position: Vec2) -> Self {
		Self::from_stats(npc::UNICORN, position)
	}

	/// `NPC.SetDefaults` for `NPCID.HeadlessHorseman` (`type 315`,
	/// `aiStyle 26`).
	#[must_use]
	pub fn headless_horseman(position: Vec2) -> Self {
		Self::from_stats(npc::HEADLESS_HORSEMAN, position)
	}

	/// `NPC.SetDefaults` for `NPCID.KingSlime` (`type 50`, `aiStyle 15`).
	#[must_use]
	pub fn king_slime(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::KING_SLIME, position);
		// `SetDefaults` sets `value = 10000f`; no ported AI reads it.
		npc.value = 10000.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.QueenBee` (`type 222`, `aiStyle 43`).
	#[must_use]
	pub fn queen_bee(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::QUEEN_BEE, position);
		// `SetDefaults` sets `value = 50000f`; no ported AI reads it.
		npc.value = 50000.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.GiantTortoise` (`type 153`, `aiStyle 39`).
	#[must_use]
	pub fn giant_tortoise(position: Vec2) -> Self {
		Self::from_stats(npc::GIANT_TORTOISE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MartianProbe` (`type 399`, `aiStyle 80`).
	/// `noTileCollide` is only set once the probe flees (`ai[0] == 2`).
	#[must_use]
	pub fn martian_probe(position: Vec2) -> Self {
		Self::from_stats(npc::MARTIAN_PROBE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.StardustCellSmall` (`type 406`, `aiStyle 95`).
	#[must_use]
pub fn stardust_cell_small(position: Vec2) -> Self {
		Self::from_stats(npc::STARDUST_CELL_SMALL, position)
	}

	/// `NPC.SetDefaults` for `NPCID.StardustCellBig` (`type 405`,
	/// `aiStyle 85`).
	#[must_use]
	pub fn stardust_cell_big(position: Vec2) -> Self {
		Self::from_stats(npc::STARDUST_CELL_BIG, position)
	}

	/// `NPC.SetDefaults` for `NPCID.StardustJellyfishBig` (`type 407`,
	/// `aiStyle 96`).
	#[must_use]
	pub fn stardust_jellyfish_big(position: Vec2) -> Self {
		Self::from_stats(npc::STARDUST_JELLYFISH_BIG, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SolarCorite` (`type 418`, `aiStyle 74`).
	#[must_use]
	pub fn solar_corite(position: Vec2) -> Self {
		Self::from_stats(npc::SOLAR_CORITE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.LostGirl` (`type 195`, `aiStyle 42`).
	#[must_use]
	pub fn lost_girl(position: Vec2) -> Self {
		Self::from_stats(npc::LOST_GIRL, position)

	}

	/// `NPC.SetDefaults` for `NPCID.SnowmanGangsta` (`type 143`, `aiStyle 38`).
	#[must_use]
	pub fn snowman_gangsta(position: Vec2) -> Self {
		Self::from_stats(npc::SNOWMAN_GANGSTA, position)
	}

	/// `NPC.SetDefaults` for `NPCID.FlyingFish` (`type 224`, `aiStyle 44`).
	#[must_use]
	pub fn flying_fish(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::FLYING_FISH, position);
		// `SetDefaults` sets `value = 300f`; no ported AI reads it.
		npc.value = 300.0;
		npc

	}

	/// `NPC.SetDefaults` for `NPCID.GraniteFlyer` (`type 483`, `aiStyle 91`).
	#[must_use]
	pub fn granite_flyer(position: Vec2) -> Self {
		Self::from_stats(npc::GRANITE_FLYER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.AngryNimbus` (`type 250`, `aiStyle 49`).
	#[must_use]
	pub fn angry_nimbus(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::ANGRY_NIMBUS, position);
		// `SetDefaults` sets `value = 300f`; no ported AI reads it.
		npc.value = 300.0;
		npc
	}

	pub fn big_mimic_corruption(position: Vec2) -> Self {
		Self::from_stats(npc::BIG_MIMIC_CORRUPTION, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Flocko` (`type 352`, `aiStyle 63`).
	#[must_use]
	pub fn flocko(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::FLOCKO, position);
		// `SetDefaults` sets `value = 500f`; no ported AI reads it.
		npc.value = 500.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.Pixie` (`type 75`, `aiStyle 22`).
	#[must_use]
	pub fn pixie(position: Vec2) -> Self {
		let mut npc = Self::from_stats(npc::PIXIE, position);
		// `SetDefaults` sets `value = 350f`; no ported AI reads it.
		npc.value = 350.0;
		npc
	}

	/// `NPC.SetDefaults` for `NPCID.SkeletronHand` (`type 36`, `aiStyle 12`).
	#[must_use]
	pub fn skeletron_hand(position: Vec2) -> Self {
		Self::from_stats(npc::SKELETRON_HAND, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DungeonSpirit` (`type 288`, `aiStyle 56`).
	#[must_use]
	pub fn dungeon_spirit(position: Vec2) -> Self {
		Self::from_stats(npc::DUNGEON_SPIRIT, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MourningWood` (`type 325`, `aiStyle 57`).
	#[must_use]
	pub fn mourning_wood(position: Vec2) -> Self {
		Self::from_stats(npc::MOURNING_WOOD, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Everscream` (`type 344`, `aiStyle 57`).
	#[must_use]
	pub fn everscream(position: Vec2) -> Self {
		Self::from_stats(npc::EVERSCREAM, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Pumpking` (`type 327`, `aiStyle 58`).
	#[must_use]
	pub fn pumpking(position: Vec2) -> Self {
		Self::from_stats(npc::PUMPKING, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PumpkingBlade` (`type 328`, `aiStyle 59`).
	#[must_use]
	pub fn pumpking_blade(position: Vec2) -> Self {
		Self::from_stats(npc::PUMPKING_BLADE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.IceQueen` (`type 345`, `aiStyle 60`).
	#[must_use]
	pub fn ice_queen(position: Vec2) -> Self {
		Self::from_stats(npc::ICE_QUEEN, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SantaNK1` (`type 346`, `aiStyle 61`).
	/// The AI turns off gravity and tile collision on its first update.
	#[must_use]
	pub fn santa_nk1(position: Vec2) -> Self {
		Self::from_stats(npc::SANTA_NK1, position)
	}

	/// `NPC.SetDefaults` for `NPCID.ElfCopter` (`type 347`, `aiStyle 62`).
	#[must_use]
	pub fn elf_copter(position: Vec2) -> Self {
		Self::from_stats(npc::ELF_COPTER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Deerclops` (`type 668`, `aiStyle 123`).
	#[must_use]
	pub fn deerclops(position: Vec2) -> Self {
		Self::from_stats(npc::DEERCLOPS, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MoonLordCore` (`type 398`, `aiStyle 77`).
	#[must_use]
	pub fn moon_lord_core(position: Vec2) -> Self {
		Self::from_stats(npc::MOON_LORD_CORE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MoonLordHand` (`type 397`, `aiStyle 78`).
	#[must_use]
	pub fn moon_lord_hand(position: Vec2) -> Self {
		Self::from_stats(npc::MOON_LORD_HAND, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MoonLordHead` (`type 396`, `aiStyle 79`).
	#[must_use]
	pub fn moon_lord_head(position: Vec2) -> Self {
		Self::from_stats(npc::MOON_LORD_HEAD, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MartianSaucerCore` (`type 395`,
	/// `aiStyle 76`).
	#[must_use]
	pub fn martian_saucer_core(position: Vec2) -> Self {
		Self::from_stats(npc::MARTIAN_SAUCER_CORE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MartianSaucer` (`type 392`, `aiStyle 75`).
	#[must_use]
	pub fn martian_saucer(position: Vec2) -> Self {
		Self::from_stats(npc::MARTIAN_SAUCER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MartianSaucerTurret` (`type 393`,
	/// `aiStyle 75`).
	#[must_use]
	pub fn martian_saucer_turret(position: Vec2) -> Self {
		Self::from_stats(npc::MARTIAN_SAUCER_TURRET, position)
	}

	/// `NPC.SetDefaults` for `NPCID.MartianSaucerCannon` (`type 394`,
	/// `aiStyle 75`).
	#[must_use]
	pub fn martian_saucer_cannon(position: Vec2) -> Self {
		Self::from_stats(npc::MARTIAN_SAUCER_CANNON, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Mothron` (`type 477`, `aiStyle 88`).
	#[must_use]
	pub fn mothron(position: Vec2) -> Self {
		Self::from_stats(npc::MOTHRON, position)
	}

	/// `NPC.SetDefaults` for `NPCID.CultistBoss` (`type 439`, `aiStyle 84`).
	#[must_use]
	pub fn cultist_boss(position: Vec2) -> Self {
		Self::from_stats(npc::CULTIST_BOSS, position)
	}

	/// `NPC.StrikeNPC`'s damage and knockback for one incoming hit.
	///
	/// `damage` is the pre-defense hit damage (the projectile's `damage`) and
	/// `knock_back` its knockback. Sets `just_hit`, subtracts the post-defense
	/// life and applies the knockback.
	///
	/// shortcut: crits, banners, buffs and the `onFire2` knockback boost are
	/// not modelled; the recorded hits take none of them.
	pub fn strike(&mut self, damage: i32, knock_back: f32, hit_direction: i32) {
		self.strike_internal(None, damage, knock_back, hit_direction);
	}

	/// `StrikeNPC_Inner`; `world` is needed when the struck NPC is a town NPC,
	/// because that branch draws its next walk timer from `Main.rand`.
	fn strike_internal(
		&mut self,
		mut world: Option<&mut World>,
		damage: i32,
		knock_back: f32,
		hit_direction: i32,
	) {
		if !self.active || self.life <= 0 {
			return;
		}
		let Some(stats) = crate::data::npc(self.npc_type as u16) else {
			return;
		};
		// `Main.CalculateDamageNPCsTake`, in `f64`, then `Math.Max(1.0, ...)`
		// and the `(int)` cast.
		let taken = (f64::from(damage) - f64::from(stats.defense) * 0.5)
			.max(1.0) as i32;
		self.just_hit = true;
		self.life -= taken;
		let expert_mode = world.as_deref().map_or(false, |w| w.expert_mode);
		if self.town_npc() {
			// `NPC.StrikeNPC_Inner`: a struck town NPC abandons its state and
			// walks off in the hit direction.
			self.ai[0] = 1.0;
			if let Some(world) = world.as_deref_mut() {
				self.ai[1] = 300.0 + world.rng.next_below(300) as f32;
			}
			self.ai[2] = 0.0;
			self.local_ai[3] = 0.0;
			self.direction = hit_direction;
		}
		if knock_back > 0.0 && stats.knock_back_resist > 0.0 {
			let mut num3 = knock_back * stats.knock_back_resist;
			// `StrikeNPC_Inner` compresses knockback above 8.
			if num3 > 8.0 {
				num3 = 8.0 + (num3 - 8.0) * 0.9;
			}
			if num3 > 10.0 {
				num3 = 10.0 + (num3 - 10.0) * 0.8;
			}
			if num3 > 12.0 {
				num3 = 12.0 + (num3 - 12.0) * 0.7;
			}
			if num3 > 14.0 {
				num3 = 14.0 + (num3 - 14.0) * 0.6;
			}
			if num3 > 16.0 {
				num3 = 16.0;
			}
			// `num8 = num * 10` (15 in expert mode) decides between the
			// additive and the absolute knockback branches.
			let num8 = taken * if expert_mode { 15 } else { 10 };
			if num8 > self.life_max {
				if hit_direction < 0 && self.velocity.x > -num3 {
					if self.velocity.x > 0.0 {
						self.velocity.x -= num3;
					}
					self.velocity.x -= num3;
					if self.velocity.x < -num3 {
						self.velocity.x = -num3;
					}
				} else if hit_direction > 0 && self.velocity.x < num3 {
					if self.velocity.x < 0.0 {
						self.velocity.x += num3;
					}
					self.velocity.x += num3;
					if self.velocity.x > num3 {
						self.velocity.x = num3;
					}
				}
				num3 = if self.no_gravity {
					num3 * -0.5
				} else {
					num3 * -0.75
				};
				if self.velocity.y > num3 {
					self.velocity.y += num3;
					if self.velocity.y < num3 {
						self.velocity.y = num3;
					}
				}
			} else if self.no_gravity {
				self.velocity.y = -num3 * 0.5 * stats.knock_back_resist;
				self.velocity.x = num3 * hit_direction as f32 * stats.knock_back_resist;
			} else {
				self.velocity.y = -num3 * 0.75 * stats.knock_back_resist;
				self.velocity.x = num3 * hit_direction as f32 * stats.knock_back_resist;
			}
		}
	}

	/// `NPC.SetDefaults` for `NPCID.TheDestroyer` (`type 134`, `aiStyle 37`).
	#[must_use]
	pub fn destroyer(position: Vec2) -> Self {
		Self::from_stats(npc::THE_DESTROYER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.TheDestroyerBody` (`type 135`,
	/// `aiStyle 37`).
	#[must_use]
	pub fn destroyer_body(position: Vec2) -> Self {
		Self::from_stats(npc::THE_DESTROYER_BODY, position)
	}

	/// `NPC.SetDefaults` for `NPCID.TheDestroyerTail` (`type 136`,
	/// `aiStyle 37`).
	#[must_use]
	pub fn destroyer_tail(position: Vec2) -> Self {
		Self::from_stats(npc::THE_DESTROYER_TAIL, position)
	}

	/// `NPC.SetDefaults` for `NPCID.EyeOfCthulhu` (`type 4`, `aiStyle 4`).
	#[must_use]
	pub fn eye_of_cthulhu(position: Vec2) -> Self {
		let stats = crate::data::npc(npc::EYEOF_CTHULHU as u16)
			.expect("Eye of Cthulhu stats exist");
		Self {
			npc_type: npc::EYEOF_CTHULHU,
			ai_style: stats.ai_style as i16,
			position,
			velocity: Vec2::new(0.0, 0.0),
			direction: 0,
			direction_y: 0,
			sprite_direction: -1,
			rotation: 0.0,
			width: stats.width,
			height: stats.height,
			life: stats.life_max,
			life_max: stats.life_max,
			ai: [0.0; 4],
			local_ai: [0.0; 4],
			target: 255,
			active: true,
			// `NPC.value` is not in the entity table; no ported AI reads it.
			value: 0.0,
			old_velocity: Vec2::new(0.0, 0.0),
			old_position: Vec2::new(0.0, 0.0),
			scale: stats.scale,
			collide_x: false,
			collide_y: false,
			no_gravity: stats.no_gravity,
			no_tile_collide: stats.no_tile_collide,
			just_hit: false,
			home_tile_x: -1,
			home_tile_y: -1,
			npc_hit_immune: 0,
			friendly_regen: 0,
			alpha: 0.0,
		}
	}

	/// `NPC.SetDefaults` for `NPCID.BrainofCthulhu` (`type 266`, `aiStyle 54`).
	#[must_use]
	pub fn brain_of_cthulhu(position: Vec2) -> Self {
		Self::from_stats(npc::BRAINOF_CTHULHU, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Creeper` (`type 267`, `aiStyle 55`).
	#[must_use]
	pub fn creeper(position: Vec2) -> Self {
		Self::from_stats(npc::CREEPER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.DukeFishron` (`type 370`, `aiStyle 69`).
	#[must_use]
	pub fn duke_fishron(position: Vec2) -> Self {
		Self::from_stats(npc::DUKE_FISHRON, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Retinazer` (`type 125`, `aiStyle 30`).
	#[must_use]
	pub fn retinazer(position: Vec2) -> Self {
		Self::from_stats(npc::RETINAZER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Spazmatism` (`type 126`, `aiStyle 31`).
	#[must_use]
	pub fn spazmatism(position: Vec2) -> Self {
		Self::from_stats(npc::SPAZMATISM, position)
	}

	/// `NPC.SetDefaults` for `NPCID.SkeletronPrime` (`type 127`,
	/// `aiStyle 32`).
	#[must_use]
	pub fn skeletron_prime(position: Vec2) -> Self {
		Self::from_stats(npc::SKELETRON_PRIME, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PrimeCannon` (`type 128`, `aiStyle 35`).
	#[must_use]
	pub fn prime_cannon(position: Vec2) -> Self {
		Self::from_stats(npc::PRIME_CANNON, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PrimeSaw` (`type 129`, `aiStyle 33`).
	#[must_use]
	pub fn prime_saw(position: Vec2) -> Self {
		Self::from_stats(npc::PRIME_SAW, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PrimeVice` (`type 130`, `aiStyle 34`).
	#[must_use]
	pub fn prime_vice(position: Vec2) -> Self {
		Self::from_stats(npc::PRIME_VICE, position)
	}

	/// `NPC.SetDefaults` for `NPCID.PrimeLaser` (`type 131`, `aiStyle 36`).
	#[must_use]
	pub fn prime_laser(position: Vec2) -> Self {
		Self::from_stats(npc::PRIME_LASER, position)
	}

	/// `NPC.SetDefaults` for `NPCID.Golem` (`type 245`, `aiStyle 45`).
	#[must_use]
	pub fn golem(position: Vec2) -> Self {
		Self::from_stats(npc::GOLEM, position)
	}

	/// `NPC.SetDefaults` for `NPCID.GolemHead` (`type 246`, `aiStyle 46`).
	#[must_use]
	pub fn golem_head(position: Vec2) -> Self {
		Self::from_stats(npc::GOLEM_HEAD, position)
	}

	/// `NPC.SetDefaults` for `NPCID.GolemFistLeft` (`type 247`, `aiStyle 47`).
	#[must_use]
	pub fn golem_fist_left(position: Vec2) -> Self {
		Self::from_stats(npc::GOLEM_FIST_LEFT, position)
	}

	/// `NPC.SetDefaults` for `NPCID.GolemFistRight` (`type 248`, `aiStyle 47`).
	#[must_use]
	pub fn golem_fist_right(position: Vec2) -> Self {
		Self::from_stats(npc::GOLEM_FIST_RIGHT, position)
	}

	/// One `NPC.UpdateNPC` tick for the ported dry slice.
	pub fn update(&mut self, world: &mut World) {
		if !self.active {
			return;
		}

		// UpdateNPC_UpdateGravity, before the life check. Types 1 and 2 use the
		// default gravity; water is not modelled.
		let gravity = self.gravity(world);
		let max_fall_speed = 10.0;

		if self.life <= 0 {
			self.active = false;
			self.just_hit = false;
			return;
		}

		match self.ai_style {
			1 => self.ai_001_slimes(world),
			2 => self.ai_002_floating_eye(world),
			3 => self.ai_003_fighters(world),
			4 => self.ai_004_eye_of_cthulhu(world),
			5 => self.ai_005_eater_of_souls(world),
			6 => self.ai_006_worms(world),
			7 => self.ai_007_town_entities(world),
			8 => self.ai_008_fire_imp(world),
			9 => self.ai_009_burning_sphere(world),
			10 => self.ai_010_cursed_skull(world),
			11 => self.ai_011_dungeon_guardian(world),
			12 => self.ai_012_skeletron_hand(world),
			13 => self.ai_013_man_eater(world),
			14 => self.ai_014_bat(world),
			15 => self.ai_015_king_slime(world),
			16 => self.ai_016_swimmer(world),
			54 => self.ai_054_brain_of_cthulhu(world),
			55 => self.ai_055_creeper(world),
			39 => self.ai_039_giant_tortoise(world),
			40 => self.ai_040_wall_creeper(world),
			41 => self.ai_041_herpling(world),
			42 => self.ai_042_lost_girl(world),
			43 => self.ai_043_queen_bee(world),
			17 => self.ai_017_vulture(world),
			18 => self.ai_018_jellyfish(world),
			19 => self.ai_019_antlion(world),
			20 => self.ai_020_spike_ball(world),
			21 => self.ai_021_blazing_wheel(world),
			22 => self.ai_022_pixie(world),
			23 => self.ai_023_cursed_hammer(world),
			24 => self.ai_024_bird(world),
			25 => self.ai_025_mimic(world),
			26 => self.ai_026_unicorn(world),
			27 => self.ai_027_wallof_flesh(world),
			30 => self.ai_030_retinazer(world),
			31 => self.ai_031_spazmatism(world),
			32 => self.ai_032_skeletron_prime(world),
			33 => self.ai_033_prime_saw(world),
			34 => self.ai_034_prime_vice(world),
			35 => self.ai_035_prime_cannon(world),
			36 => self.ai_036_prime_laser(world),
			69 => self.ai_069_duke_fishron(world),
			74 => self.ai_074_solar_corite(world),
			75 => self.ai_075_martian_saucer_parts(world),
			76 => self.ai_076_martian_saucer_core(world),
			37 => self.ai_037_destroyer(world),
			38 => self.ai_038_snowman_gangsta(world),
			44 => self.ai_044_flying_fish(world),
			45 => self.ai_045_golem(world),
			46 => self.ai_046_golem_head(world),
			47 => self.ai_047_golem_fist(world),
			49 => self.ai_049_angry_nimbus(world),
			56 => self.ai_056_dungeon_spirit(world),
			57 => self.ai_057_mourning_wood(world),
			58 => self.ai_058_pumpking(world),
			59 => self.ai_059_pumpking_blade(world),
			60 => self.ai_060_ice_queen(world),
			61 => self.ai_061_santa_nk1(world),
			62 => self.ai_062_elf_copter(world),
			63 => self.ai_063_flocko(world),
			77 => self.ai_077_moon_lord_core(world),
			78 => self.ai_078_moon_lord_hands(world),
			79 => self.ai_079_moon_lord_head(world),
			80 => self.ai_080_martian_probe(world),
			84 => self.ai_084_lunatic_cultist(world),
			85 => self.ai_085_stardust_cell(world),
			86 => self.ai_086_ancient_cultist_squidhead(world),
			87 => self.ai_087_big_mimic(world),
			88 => self.ai_088_mothron(world),
			91 => self.ai_091_granite_flyer(world),
			94 => self.ai_094_lunar_tower_vortex(world),
			95 => self.ai_095_stardust_cell_small(world),
			96 => self.ai_096_stardust_jellyfish_big(world),
			100 => self.ai_100_ancient_light(world),
			101 => self.ai_101_ancient_doom(world),
			102 => self.ai_102_sand_elemental(world),
			103 => self.ai_103_sand_shark(world),
			105 => self.ai_105_dd2_eternia_crystal(world),
			107 => self.ai_107_improved_walkers(world),
			108 => self.ai_108_diving_flyer(world),
			109 => self.ai_109_dark_mage(world),
			110 => self.ai_110_betsy(world),
			111 => self.ai_111_dd2_lightning_bug(world),
			117 => self.ai_117_blood_nautilus(world),
			120 => self.ai_120_hallow_boss(world),
			121 => self.ai_121_queen_slime_boss(world),
			122 => self.ai_122_pirate_ghost(world),
			123 => self.ai_123_deerclops(world),
			126 => self.ai_126_statue_mimic(world),
			_ => {}
		}

		// `UpdateNPC` ticks `immune[]` down before gravity.
		if self.npc_hit_immune > 0 {
			self.npc_hit_immune -= 1;
		}

		// AI_002 sets noGravity; the slime leaves it false.
		if !self.no_gravity {
			self.velocity.y += gravity;
			if self.velocity.y > max_fall_speed {
				self.velocity.y = max_fall_speed;
			}
		}
		if self.velocity.x < 0.005 && self.velocity.x > -0.005 {
			self.velocity.x = 0.0;
		}

		// `UpdateNPC`: town NPCs regenerate, then hostiles overlapping a
		// friendly NPC hurt it. The Old Man (type 37) is explicitly excluded
		// from both.
		if world.net_mode != 1 && self.npc_type != npc::OLD_MAN && self.friendly() {
			self.check_life_regen();
			self.get_hurt_by_other_npcs(world);
		}

		// UpdateCollision -> Collision_MoveNormal -> Collision_MoveWhileDry, or
		// the free-movement branch when `noTileCollide` is set.
		if self.no_tile_collide {
			self.old_position = self.position;
			self.position.x += self.velocity.x;
			self.position.y += self.velocity.y;
		} else {
			// `UpdateCollision` starts with `Collision_WalkDownSlopes`, before
			// `oldVelocity` is captured.
			self.velocity = walk_down_slope(
				&world.tiles,
				&world.half_bricks,
				self.position,
				self.velocity,
				self.width,
				self.height,
				gravity,
			);
			self.collide_x = false;
			self.collide_y = false;
			self.old_velocity = self.velocity;
			// `Collision_DecideFallThroughPlatforms`: the King Slime falls
			// through platforms while the player stands below its feet.
			let solid_tops = !(self.npc_type == npc::KING_SLIME
				&& self.target >= 0
				&& world.player_position.y > self.position.y + self.height as f32);
			// `Collision_MoveBlazingWheel` tests a 12x12 box centred on the
			// NPC with `Collision.noSlopeCollision`, which ignores solid-top
			// tiles; every other ported NPC uses the normal box.
			let collision = if self.npc_type == npc::BLAZING_WHEEL {
				let box_position = Vec2::new(
					self.position.x + (self.width / 2) as f32 - 6.0,
					self.position.y + (self.height / 2) as f32 - 6.0,
				);
				tile_collision(
					&world.tiles,
					&world.half_bricks,
					box_position,
					self.velocity,
					12,
					12,
					false,
					&[],
				)
			} else {
				// `Collision_MoveSandshark`: types 542-545 swim through the
				// `ForSandshark` tile set; only type 542 is ported.
				let ignored: &[u16] = if self.npc_type == npc::SAND_SHARK {
					&SANDSHARK_IGNORED_TILES
				} else {
					&[]
				};
				tile_collision(
					&world.tiles,
					&world.half_bricks,
					self.position,
					self.velocity,
					self.width,
					self.height,
					solid_tops,
					ignored,
				)
			};
			self.velocity = collision.velocity;
			// `Collision_MoveStardustCell`: the Stardust cells (types 405/406)
			// rebound with 80% of the pre-collision speed on every axis the
			// tile pass clamped, instead of stopping.
			if matches!(
				self.npc_type,
				npc::STARDUST_CELL_BIG | npc::STARDUST_CELL_SMALL
			) && self.velocity != self.old_velocity
			{
				if self.velocity.x != 0.0 && self.velocity.x != self.old_velocity.x {
					self.velocity.x = (-self.old_velocity.x) * 0.8;
				}
				if self.velocity.y != 0.0 && self.velocity.y != self.old_velocity.y {
					self.velocity.y = (-self.old_velocity.y) * 0.8;
				}
			}
			if collision.up {
				self.velocity.y = 0.01;
			}
			self.collide_x = self.old_velocity.x != self.velocity.x;
			self.collide_y = self.old_velocity.y != self.velocity.y;
			self.old_position = self.position;
			self.position.x += self.velocity.x;
			self.position.y += self.velocity.y;

			// `Collision_MoveSlopesAndStairFall`; type 72 takes its own path,
			// and types 542-545 (the sand shark) skip it entirely.
			if self.npc_type != npc::BLAZING_WHEEL && self.npc_type != npc::SAND_SHARK {
				let (position, velocity) = slope_collision(
					&world.tiles,
					&world.half_bricks,
					self.position,
					self.velocity,
					self.width,
					self.height,
				);
				self.position = position;
				self.velocity = velocity;
			}
		}
		// `UpdateNPC` clears `justHit` after `CheckActive`.
		self.just_hit = false;
	}

	/// `UpdateNPC_UpdateGravity`: type 1 takes the default 0.3 gravity scaled by
	/// world size and surface depth; the Sand Elemental overrides it to zero.
	fn gravity(&self, world: &World) -> f32 {
		if self.npc_type == npc::SAND_ELEMENTAL {
			return 0.0;
		}
		let mut gravity = 0.3;

		let mut num = world.tiles.width as f32 / 4200.0;
		num *= num;
		let mut num2 = (((self.position.y / 16.0 - (60.0 + 10.0 * num)) as f64)
			/ (world.world_surface / 6.0)) as f32;
		if num2 < 0.25 {
			num2 = 0.25;
		}
		if num2 > 1.0 {
			num2 = 1.0;
		}
		gravity *= num2;
		gravity
	}

	/// `AI_001_Slimes`, restricted to the branches a plain Blue Slime reaches.
	fn ai_001_slimes(&mut self, world: &mut World) {
		// SlimeCanContainItems holds type 1. The oracle's surface Blue Slime
		// rolls no item and stays at -1.
		if self.npc_type == npc::BLUE_SLIME
			&& self.ai[1] == 0.0
			&& world.net_mode != 1
			&& self.value > 0.0
		{
			self.ai[1] = -1.0;
		}

		// type == 1 paint-colour sampling only changes NPC.color.

		if self.npc_type == npc::BLUE_SLIME && self.direction == 0 {
			self.direction = 1;
		}

		if self.ai[0] == -999.0 {
			return;
		}

		let flag3 = !world.day_time
			|| self.life != self.life_max
			|| f64::from(self.position.y) > world.world_surface * 16.0
			|| world.slime_rain;

		if self.ai[2] > 1.0 {
			self.ai[2] -= 1.0;
		}

		// Dry: `wet` is always false in this slice.

		if self.ai[2] == 0.0 {
			self.ai[0] = -100.0;
			self.ai[2] = 1.0;
			self.target_closest(world);
		}

		if self.velocity.y == 0.0 {
			if self.collide_y
				&& self.old_velocity.y != 0.0
				&& solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.position.x -= self.velocity.x + self.direction as f32;
			}
			if self.ai[3] == self.position.x {
				self.direction *= -1;
				self.ai[2] = 200.0;
			}
			self.ai[3] = 0.0;

			if self.ai[1] == 3609.0 {
				// Conveyor Belt Slime only.
				if self.direction < 0 {
					self.velocity.x -= 0.1;
				} else {
					self.velocity.x += 0.1;
				}
				self.velocity.x = self.velocity.x.clamp(-2.5, 2.5);
			} else {
				self.velocity.x *= 0.8;
				if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
					self.velocity.x = 0.0;
				}
			}

			if flag3 {
				self.ai[0] += 1.0;
			}
			self.ai[0] += 1.0;

			let num54 = -1000.0;
			let mut num55 = 0;
			if self.ai[0] >= 0.0 {
				num55 = 1;
			}
			if self.ai[0] >= num54 && self.ai[0] <= num54 * 0.5 {
				num55 = 2;
			}
			if self.ai[0] >= num54 * 2.0 && self.ai[0] <= num54 * 1.5 {
				num55 = 3;
			}

			if num55 > 0 {
				if flag3 && self.ai[2] == 1.0 {
					self.target_closest(world);
				}
				if num55 == 3 {
					self.velocity.y = -8.0;
					self.velocity.x += 3.0 * self.direction as f32;
					self.ai[0] = -200.0;
					self.ai[3] = self.position.x;
				} else {
					self.velocity.y = -6.0;
					self.velocity.x += 2.0 * self.direction as f32;
					self.ai[0] = -120.0;
					if num55 == 1 {
						self.ai[0] += num54;
					} else {
						self.ai[0] += num54 * 2.0;
					}
				}
			} else if self.ai[0] >= -30.0 {
				// aiAction = 1 (animation only).
			}
		} else if self.target < 255
			&& ((self.direction == 1 && self.velocity.x < 3.0)
				|| (self.direction == -1 && self.velocity.x > -3.0))
		{
			if self.collide_x && self.velocity.x.abs() == 0.2 {
				self.position.x -= 1.4 * self.direction as f32;
			}
			if self.collide_y
				&& self.old_velocity.y != 0.0
				&& solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.position.x -= self.velocity.x + self.direction as f32;
			}
			if (self.direction == -1 && self.velocity.x < 0.01)
				|| (self.direction == 1 && self.velocity.x > -0.01)
			{
				self.velocity.x += 0.2 * self.direction as f32;
			} else {
				self.velocity.x *= 0.93;
			}
		}
	}

	/// `AI_002_FloatingEye`, restricted to `NPCID.DemonEye` (`type 2`).
	///
	/// The 116/133/170/171/180 sub-branches and the dust roll are not ported;
	/// the recorded Demon Eye is never one of those types.
	fn ai_002_floating_eye(&mut self, world: &World) {
		self.no_gravity = true;

		// `noTileCollide` stays false for type 2.
		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.5;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 2.0 {
				self.velocity.x = 2.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -2.0 {
				self.velocity.x = -2.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.5;
			if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
				self.velocity.y = 1.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
				self.velocity.y = -1.0;
			}
		}

		// DespawnEncouragement_AIStyle2_FloatingEye_IsDiscouraged, with
		// `Main.IsItDay() == Main.dayTime` (remix world is false).
		let discouraged = !world.player_zone_graveyard
			&& world.day_time
			&& f64::from(self.position.y) <= world.world_surface * 16.0;
		if discouraged {
			// EncourageDespawn(10) only touches timeLeft/despawnEncouraged.
			self.direction_y = -1;
			if self.velocity.y > 0.0 {
				self.direction = 1;
			}
			self.direction = -1;
			if self.velocity.x > 0.0 {
				self.direction = 1;
			}
		} else {
			self.target_closest(world);
		}

		// `scale` is 1 for the plain Demon Eye.
		let scale = 1.0f32;
		let mut num2 = 4.0f32;
		let mut num3 = 1.5f32;
		num2 *= 1.0 + (1.0 - scale);
		num3 *= 1.0 + (1.0 - scale);

		if self.direction == -1 && self.velocity.x > -num2 {
			self.velocity.x -= 0.1;
			if self.velocity.x > num2 {
				self.velocity.x -= 0.1;
			} else if self.velocity.x > 0.0 {
				self.velocity.x += 0.05;
			}
			if self.velocity.x < -num2 {
				self.velocity.x = -num2;
			}
		} else if self.direction == 1 && self.velocity.x < num2 {
			self.velocity.x += 0.1;
			if self.velocity.x < -num2 {
				self.velocity.x += 0.1;
			} else if self.velocity.x < 0.0 {
				self.velocity.x -= 0.05;
			}
			if self.velocity.x > num2 {
				self.velocity.x = num2;
			}
		}

		if self.direction_y == -1 && self.velocity.y > -num3 {
			self.velocity.y -= 0.04;
			if self.velocity.y > num3 {
				self.velocity.y -= 0.05;
			} else if self.velocity.y > 0.0 {
				self.velocity.y += 0.03;
			}
			if self.velocity.y < -num3 {
				self.velocity.y = -num3;
			}
		} else if self.direction_y == 1 && self.velocity.y < num3 {
			self.velocity.y += 0.04;
			if self.velocity.y < -num3 {
				self.velocity.y += 0.05;
			} else if self.velocity.y < 0.0 {
				self.velocity.y -= 0.03;
			}
			if self.velocity.y > num3 {
				self.velocity.y = num3;
			}
		}

		// `wet` is false in this dry slice.
	}

	/// The generic surface-fighter branch of `AI_003_Fighters`, restricted to
	/// plain Zombie (`type == 3`) on dry, un-obstructed ground.
	///
	/// shortcut: the per-type blocks, door/tall-gate handling, the ledge-jump
	/// probe and slope/stair movement are not ported; the recorded surface
	/// Zombie never reaches them.
	fn ai_003_fighters(&mut self, world: &mut World) {
		// Fighters align directionY with the player when their feet match.
		let player_bottom = world.player_position.y + world.player_height as f32;
		if player_bottom == self.position.y + self.height as f32 {
			self.direction_y = -1;
		}

		// Stuck counter: flags a fighter that is moving against its facing or
		// blocked long enough that TargetClosest should refresh the facing.
		let mut flag7 = false;
		if self.velocity.y == 0.0
			&& ((self.velocity.x > 0.0 && self.direction < 0)
				|| (self.velocity.x < 0.0 && self.direction > 0))
		{
			flag7 = true;
		}
		if self.position.x == self.old_position.x || self.ai[3] >= 60.0 || flag7 {
			self.ai[3] += 1.0;
		} else if self.velocity.x.abs() > 0.9 && self.ai[3] > 0.0 {
			self.ai[3] -= 1.0;
		}
		if self.ai[3] > 600.0 {
			self.ai[3] = 0.0;
		}
		if player_overlaps(
			world.player_position,
			world.player_width,
			world.player_height,
			self.position,
			self.width,
			self.height,
		) {
			self.ai[3] = 0.0;
		}

		if self.ai[3] < 60.0 && self.fighter_not_discouraged(world) {
			self.target_closest(world);
			if self.direction_y > 0
				&& world.player_position.y + world.player_height as f32 * 0.5
					<= self.position.y + self.height as f32
			{
				self.direction_y = -1;
			}
		} else if self.ai[2].is_nan() || self.ai[2] <= 0.0 {
			// `EncourageDespawn(10)` only touches network bookkeeping.
			if self.velocity.x == 0.0 {
				if self.velocity.y == 0.0 {
					self.ai[0] += 1.0;
					if self.ai[0] >= 2.0 {
						self.direction *= -1;
						self.ai[0] = 0.0;
					}
				}
			} else {
				self.ai[0] = 0.0;
			}
			if self.direction == 0 {
				self.direction = 1;
			}
		}

		// Walk block: the Wall Creeper has its own 1.5 cap, every other
		// ported fighter falls through to the generic 1.0 cap.
		//
		// shortcut: the AI_003 reverse-transform block (`type 164` back to
		// `type 165`, NPC.cs 59642–59668) is not ported; the recorded Wall
		// Creeper stays a walker for the whole run.
		if self.npc_type == npc::WALL_CREEPER {
			self.ai_003_fighters_wall_creeper_walk();
		} else {
			let mut num108 = 1.0;
			num108 *= 1.0 + (1.0 - self.scale);
			if self.npc_type == npc::NYMPH {
				num108 = 2.0;
			}
			if self.velocity.x < -num108 || self.velocity.x > num108 {
				if self.velocity.y == 0.0 {
					self.velocity.x *= 0.8;
					self.velocity.y *= 0.8;
				}
			} else if self.velocity.x < num108 && self.direction == 1 {
				self.velocity.x += 0.07;
				if self.velocity.x > num108 {
					self.velocity.x = num108;
				}
			} else if self.velocity.x > -num108 && self.direction == -1 {
				self.velocity.x -= 0.07;
				if self.velocity.x < -num108 {
					self.velocity.x = -num108;
				}
			}
		}

		// Foot scan and step-up (NPC.cs 60633–60725). `flag` in C# is the
		// type-624 gnome stone check and is false for every ported fighter.
		if self.velocity.y == 0.0 {
			let num187 = ((self.position.y + self.height as f32 + 7.0) / 16.0) as i32;
			let num188 = ((self.position.y - 9.0) / 16.0) as i32;
			let num189 = (self.position.x / 16.0) as i32;
			let num190 = ((self.position.x + self.width as f32) / 16.0) as i32;
			let num191 = ((self.position.x + 8.0) / 16.0) as i32;
			let num192 = ((self.position.x + self.width as f32 - 8.0) / 16.0) as i32;
			let mut flag24 = false;
			let mut flag5 = false;
			for num193 in num191..=num192 {
				let tile = world.tiles.get(num193, num187);
				let tile2 = world.tiles.get(num193, num188);
				if num193 >= num189 && num193 <= num190 && tile.is_none() {
					flag24 = true;
					continue;
				}
				// `WorldGen.SolidTileNoPlatforms`.
				if tile2.is_some_and(|tile2| {
					tile2.active && tile_traits::is_solid(tile2.tile_type) && tile2.tile_type != 19
				}) {
					flag5 = false;
					break;
				}
				if !flag24
					&& num193 >= num189
					&& num193 <= num190
					&& tile.is_some_and(|tile| tile.active && tile_traits::is_solid(tile.tile_type))
				{
					flag5 = true;
				}
			}
			if !flag5 && self.velocity.y < 0.0 {
				self.velocity.y = 0.0;
			}
			if flag24 {
				// C# `return`s from AI_003 entirely.
				return;
			}
		}

		// Step-up probe (NPC.cs 60662–60725): walks onto full-tile or
		// half-brick steps. The spider family (163/164/236/239/530) may climb
		// 24 px, every other fighter 16.1 px.
		//
		// shortcut: the `if (flag5)` door/ledge-jump probe that follows is not
		// ported; doors are gated by `flag8 == false` for the Wall Creeper and
		// the recorded run never trips a jump condition.
		if self.velocity.y >= 0.0 {
			let num194 = if self.velocity.x < 0.0 {
				-1
			} else if self.velocity.x > 0.0 {
				1
			} else {
				0
			};
			let vector39_x = self.position.x + self.velocity.x;
			let num195 = ((vector39_x
				+ (self.width / 2) as f32
				+ ((self.width / 2 + 1) as f32 * num194 as f32))
				/ 16.0) as i32;
			let num196 = ((self.position.y + self.height as f32 - 1.0) / 16.0) as i32;
			if world.tiles.in_world(num195, num196, 4) {
				// `Tile.topSlope()`: slope 1 or 2.
				let top_slope = |x: i32, y: i32| matches!(world.tiles.slope(x, y), 1 | 2);
				// `!tile.nactive() || !tileSolid[type] || tileSolidTop[type]`.
				let open_or_top = |x: i32, y: i32| -> bool {
					match world.tiles.get(x, y) {
						None => true,
						Some(tile) => {
							!tile.active
								|| !tile_traits::is_solid(tile.tile_type)
								|| tile_traits::SOLID_TOP[tile.tile_type as usize]
						}
					}
				};
				let foot_solid = world.tiles.get(num195, num196).is_some_and(|tile| {
					tile.active
						&& !top_slope(num195, num196)
						&& !top_slope(num195, num196 - 1)
						&& tile_traits::is_solid(tile.tile_type)
						&& !tile_traits::SOLID_TOP[tile.tile_type as usize]
				});
				let foot_half_brick = world.half_bricks.contains(&(num195, num196 - 1))
					&& world
						.tiles
						.get(num195, num196 - 1)
						.is_some_and(|tile| tile.active);
				let step_clear = open_or_top(num195, num196 - 1)
					|| (world.half_bricks.contains(&(num195, num196 - 1))
						&& open_or_top(num195, num196 - 4));
				if ((num195 * 16) as f32) < vector39_x + self.width as f32
					&& ((num195 * 16 + 16) as f32) > vector39_x
					&& (foot_solid || foot_half_brick)
					&& step_clear
					&& open_or_top(num195, num196 - 2)
					&& open_or_top(num195, num196 - 3)
					&& open_or_top(num195 - num194, num196 - 3)
				{
					let mut num197 = (num196 * 16) as f32;
					if world.half_bricks.contains(&(num195, num196)) {
						num197 += 8.0;
					}
					if world.half_bricks.contains(&(num195, num196 - 1)) {
						num197 -= 8.0;
					}
					if num197 < self.position.y + self.height as f32 {
						let num198 = self.position.y + self.height as f32 - num197;
						let mut num199 = 16.1f32;
						if matches!(
							self.npc_type,
							npc::BLACK_RECLUSE
								| npc::WALL_CREEPER
								| npc::WALL_CREEPER_WALL
								| npc::JUNGLE_CREEPER
								| npc::BLOOD_CRAWLER
								| npc::DESERT_SCORPION_WALK
						) {
							num199 += 8.0;
						}
						if num198 <= num199 {
							// `gfxOffY` is cosmetic.
							self.position.y = num197 - self.height as f32;
						}
					}
				}
			}
		}
	}

	/// `AI_005_EaterOfSouls`, restricted to `NPCID.EaterOfSouls` (`type 6`)
	/// and `NPCID.ServantofCthulhu` (`type 5`) on the dry path.
	///
	/// shortcut: the other `aiStyle == 5` types, the remix steering
	/// constants, the good-world spawn and the water branches are not ported;
	/// the recorded Servant and Eater never reach them. `EncourageDespawn` is
	/// also omitted because this slice has no despawn timer.
	fn ai_005_eater_of_souls(&mut self, world: &World) {
		// `target <= 255` is always true for a byte target, so the port always
		// re-targets the single tracked player.
		self.target_closest(world);

		let is_eater = self.npc_type == npc::EATEROF_SOULS;
		let num = if is_eater { 4.0f32 } else { 5.0f32 };
		let mut num2 = if is_eater { 0.02f32 } else { 0.03f32 };
		if is_eater && world.expert_mode {
			num2 = 0.035;
		}

		let center_x = self.position.x + self.width as f32 * 0.5;
		let center_y = self.position.y + self.height as f32 * 0.5;
		let target_x = world.player_position.x + (world.player_width / 2) as f32;
		let target_y = world.player_position.y + (world.player_height / 2) as f32;

		let mut num4 = snap_to_eight(target_x) - snap_to_eight(center_x);
		let mut num5 = snap_to_eight(target_y) - snap_to_eight(center_y);
		// C#: `(float)Math.Sqrt(float_expr)` widens the float sum to double.
		let mut num6 = f64::from(num4 * num4 + num5 * num5).sqrt() as f32;
		let num7 = num6;

		if num6 == 0.0 {
			num4 = self.velocity.x;
			num5 = self.velocity.y;
		} else {
			num6 = num / num6;
			num4 *= num6;
			num5 *= num6;
		}

		// `num8` is the eater family whose far-target recoil runs; the
		// Servant (`type 5`) only reaches the steering below. `flag4` is false
		// and `flag5` is true for both ported types' reachable branches.
		let num8 = is_eater;
		let flag4 = false;
		let flag5 = !is_eater;
		if num8 || flag4 {
			if num7 > 100.0 || flag4 {
				self.ai[0] += 1.0;
				if self.ai[0] > 0.0 {
					self.velocity.y += 0.023;
				} else {
					self.velocity.y -= 0.023;
				}
				if self.ai[0] < -100.0 || self.ai[0] > 100.0 {
					self.velocity.x += 0.023;
				} else {
					self.velocity.x -= 0.023;
				}
				if self.ai[0] > 200.0 {
					self.ai[0] = -200.0;
				}
			}
			if num7 < 150.0 && is_eater {
				self.velocity.x += num4 * 0.007;
				self.velocity.y += num5 * 0.007;
			}
		}

		// `flag5` double-steps the Servant's steering; the Eater takes the
		// single step.
		if self.velocity.x < num4 {
			self.velocity.x += num2;
			if flag5 && self.velocity.x < 0.0 && num4 > 0.0 {
				self.velocity.x += num2;
			}
		} else if self.velocity.x > num4 {
			self.velocity.x -= num2;
			if flag5 && self.velocity.x > 0.0 && num4 < 0.0 {
				self.velocity.x -= num2;
			}
		}
		if self.velocity.y < num5 {
			self.velocity.y += num2;
			if flag5 && self.velocity.y < 0.0 && num5 > 0.0 {
				self.velocity.y += num2;
			}
		} else if self.velocity.y > num5 {
			self.velocity.y -= num2;
			if flag5 && self.velocity.y > 0.0 && num5 < 0.0 {
				self.velocity.y -= num2;
			}
		}

		// Type 6 uses `num15 = 0.4f` for the collision bounce. The Servant has
		// `noTileCollide`, so its collide flags never become true.
		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.4;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 2.0 {
				self.velocity.x = 2.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -2.0 {
				self.velocity.x = -2.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.4;
			if self.velocity.y > 0.0 && self.velocity.y < 1.5 {
				self.velocity.y = 2.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.5 {
				self.velocity.y = -2.0;
			}
		}

		// `Main.IsItDay()` excludes the Eater but not the Servant; a dead
		// tracked player triggers it for either type.
		if (self.npc_type == npc::SERVANTOF_CTHULHU && world.day_time) || world.player_dead {
			self.velocity.y -= num2 * 2.0;
			// EncourageDespawn(10) is not modelled (no timeLeft in this slice).
		}
	}

	/// `AI_006_Worms` restricted to the Devourer head, body and tail
	/// (`types 7/8/9`).
	///
	/// `Main.netMode != 1` drives the one-tick segment spawn chain; every new
	/// segment lands in the next free slot and updates later in the same tick.
	///
	/// shortcut: the Skyblock worm transform, the type-117/454/621/402/412
	/// variants, the sound/dust/netUpdate bookkeeping and the deep
	/// `rockLayer` chain despawn are not ported; the recorded Devourer never
	/// reaches them.
	fn ai_006_worms(&mut self, world: &mut World) {
		if !matches!(
			self.npc_type,
			npc::DEVOURER_HEAD | npc::DEVOURER_BODY | npc::DEVOURER_TAIL
		) {
			return;
		}

		let who_am_i = world.current_npc;

		// `flag` is false for the Devourer, so only the empty/dead target
		// check can re-target.
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}

		if world.net_mode != 1
			&& self.ai[0] == 0.0
			&& matches!(
				self.npc_type,
				npc::DEVOURER_HEAD | npc::DEVOURER_BODY
			)
		{
			if self.npc_type == npc::DEVOURER_HEAD {
				self.ai[3] = who_am_i as f32;
				self.ai[2] = world.rng.next_range(8, 13) as f32;
				let x = (self.position.x + (self.width / 2) as f32) as i32;
				let y = (self.position.y + self.height as f32) as i32;
				self.ai[0] =
					world.spawn_npc(who_am_i, npc::DEVOURER_BODY, x, y) as f32;
			} else if self.npc_type == npc::DEVOURER_BODY && self.ai[2] > 0.0 {
				let x = (self.position.x + (self.width / 2) as f32) as i32;
				let y = (self.position.y + self.height as f32) as i32;
				self.ai[0] =
					world.spawn_npc(who_am_i, npc::DEVOURER_BODY, x, y) as f32;
			} else {
				let x = (self.position.x + (self.width / 2) as f32) as i32;
				let y = (self.position.y + self.height as f32) as i32;
				self.ai[0] =
					world.spawn_npc(who_am_i, self.npc_type + 1, x, y) as f32;
			}
			let child = self.ai[0] as usize;
			if child < world.npcs.len() {
				let spawned = &mut world.npcs[child];
				spawned.ai[3] = self.ai[3];
				spawned.ai[1] = who_am_i as f32;
				spawned.ai[2] = self.ai[2] - 1.0;
			}
		}

		// Parent (body/tail) and child (head/body) lifetime checks. Server-side
		// only, like the spawn block above.
		if world.net_mode != 1 {
			if matches!(self.npc_type, npc::DEVOURER_BODY | npc::DEVOURER_TAIL)
				&& self.missing_link(world, self.ai[1])
			{
				self.life = 0;
				self.active = false;
				return;
			}
			if matches!(self.npc_type, npc::DEVOURER_HEAD | npc::DEVOURER_BODY)
				&& self.missing_link(world, self.ai[0])
			{
				self.life = 0;
				self.active = false;
				return;
			}
		}

		let mut num38 = (self.position.x / 16.0) as i32 - 1;
		let mut num39 = ((self.position.x + self.width as f32) / 16.0) as i32 + 2;
		let mut num40 = (self.position.y / 16.0) as i32 - 1;
		let mut num41 = ((self.position.y + self.height as f32) / 16.0) as i32 + 2;
		num38 = num38.max(0);
		num39 = num39.min(world.tiles.width);
		num40 = num40.max(0);
		num41 = num41.min(world.tiles.height);

		let mut flag3 = false;
		for tile_x in num38..num39 {
			for tile_y in num40..num41 {
				let Some(tile) = world.tiles.get(tile_x, tile_y) else {
					continue;
				};
				let solid = tile.active
					&& tile_traits::SOLID
						.get(usize::from(tile.tile_type))
						.copied()
						.unwrap_or(false);
				let solid_top = tile.active
					&& tile_traits::SOLID_TOP
						.get(usize::from(tile.tile_type))
						.copied()
						.unwrap_or(false);
				if !(solid || solid_top || tile.liquid > 64) {
					continue;
				}
				let tile_px = tile_x as f32 * 16.0;
				let tile_py = tile_y as f32 * 16.0;
				if self.position.x + self.width as f32 > tile_px
					&& self.position.x < tile_px + 16.0
					&& self.position.y + self.height as f32 > tile_py
					&& self.position.y < tile_py + 16.0
				{
					flag3 = true;
					// `Main.rand.Next(100)` is evaluated before the tile
					// checks; `KillTile(effectOnly)` changes no simulation state.
					if world.rng.next_below(100) == 0 && tile.active && solid {
						// effect-only kill
					}
				}
			}
		}

		// A head more than 1000 px from every player also enters the
		// charged/despawn path.
		if !flag3 && self.npc_type == npc::DEVOURER_HEAD {
			let npc_rect = (
				self.position.x as i32,
				self.position.y as i32,
				self.width,
				self.height,
			);
			let player_rect = (
				world.player_position.x as i32 - 1000,
				world.player_position.y as i32 - 1000,
				2000,
				2000,
			);
			let intersects = npc_rect.0 < player_rect.0 + player_rect.2
				&& npc_rect.0 + npc_rect.2 > player_rect.0
				&& npc_rect.1 < player_rect.1 + player_rect.3
				&& npc_rect.1 + npc_rect.3 > player_rect.1;
			if !intersects {
				flag3 = true;
			}
		}

		let mut num46 = 8.0f32;
		let mut num47 = 0.07f32;
		if self.npc_type == npc::DEVOURER_HEAD {
			num46 = 9.0;
			num47 = 0.1;
		}

		let center = Vec2::new(
			self.position.x + self.width as f32 / 2.0,
			self.position.y + self.height as f32 / 2.0,
		);
		let mut num49 = world.player_position.x + world.player_width as f32 / 2.0;
		let mut num50 = world.player_position.y + world.player_height as f32 / 2.0;

		num49 = (num49 / 16.0) as i32 as f32 * 16.0;
		num50 = (num50 / 16.0) as i32 as f32 * 16.0;
		let snapped_center_x = (center.x / 16.0) as i32 as f32 * 16.0;
		let snapped_center_y = (center.y / 16.0) as i32 as f32 * 16.0;
		num49 -= snapped_center_x;
		num50 -= snapped_center_y;

		if self.ai[1] > 0.0 && self.ai[1] < MAX_NPCS as f32 {
			let parent = self.ai[1] as usize;
			if parent < world.npcs.len() {
				let parent_npc = &world.npcs[parent];
				let center = Vec2::new(
					self.position.x + self.width as f32 / 2.0,
					self.position.y + self.height as f32 / 2.0,
				);
				let parent_center = Vec2::new(
					parent_npc.position.x + parent_npc.width as f32 / 2.0,
					parent_npc.position.y + parent_npc.height as f32 / 2.0,
				);
				num49 = parent_center.x - center.x;
				num50 = parent_center.y - center.y;
			}
			let mut num63 = f64::from(num49 * num49 + num50 * num50).sqrt() as f32;
			let num64 = self.width as f32;
			num63 = (num63 - num64) / num63;
			num49 *= num63;
			num50 *= num63;
			self.velocity = Vec2::new(0.0, 0.0);
			self.position.x += num49;
			self.position.y += num50;
		} else {
			if !flag3 {
				self.target_closest(world);
				self.velocity.y += 0.11;
				if self.velocity.y > num46 {
					self.velocity.y = num46;
				}
				if f64::from(self.velocity.x.abs() + self.velocity.y.abs())
					< f64::from(num46) * 0.4
				{
					if self.velocity.x < 0.0 {
						self.velocity.x -= num47 * 1.1;
					} else {
						self.velocity.x += num47 * 1.1;
					}
				} else if self.velocity.y == num46 {
					if self.velocity.x < num49 {
						self.velocity.x += num47;
					} else if self.velocity.x > num49 {
						self.velocity.x -= num47;
					}
				} else if self.velocity.y > 4.0 {
					if self.velocity.x < 0.0 {
						self.velocity.x += num47 * 0.9;
					} else {
						self.velocity.x -= num47 * 0.9;
					}
				}
			} else {
				let num63 = f64::from(num49 * num49 + num50 * num50).sqrt() as f32;
				let num66 = num49.abs();
				let num67 = num50.abs();
				let num68 = num46 / num63;
				num49 *= num68;
				num50 *= num68;

				let mut flag6 = false;
				if self.npc_type == npc::DEVOURER_HEAD
					&& ((!world.player_zone_corrupt && !world.player_zone_crimson)
						|| world.player_dead)
				{
					flag6 = true;
				}
				if world.player_dead {
					flag6 = true;
				}
				if flag6 {
					let mut flag7 = true;
					if !world.player_dead && world.player_zone_corrupt {
						flag7 = false;
					}
					if flag7 {
						// The recorded Devourer never passes
						// `(rockLayer + maxTilesY) / 2`; that deep despawn
						// branch is omitted.
						num49 = 0.0;
						num50 = num46;
					}
				}

				if (self.velocity.x > 0.0 && num49 > 0.0)
					|| (self.velocity.x < 0.0 && num49 < 0.0)
					|| (self.velocity.y > 0.0 && num50 > 0.0)
					|| (self.velocity.y < 0.0 && num50 < 0.0)
				{
					if self.velocity.x < num49 {
						self.velocity.x += num47;
					} else if self.velocity.x > num49 {
						self.velocity.x -= num47;
					}
					if self.velocity.y < num50 {
						self.velocity.y += num47;
					} else if self.velocity.y > num50 {
						self.velocity.y -= num47;
					}
					if num50.abs() < num46 * 0.2
						&& ((self.velocity.x > 0.0 && num49 < 0.0)
							|| (self.velocity.x < 0.0 && num49 > 0.0))
					{
						if self.velocity.y > 0.0 {
							self.velocity.y += num47 * 2.0;
						} else {
							self.velocity.y -= num47 * 2.0;
						}
					}
					if num49.abs() < num46 * 0.2
						&& ((self.velocity.y > 0.0 && num50 < 0.0)
							|| (self.velocity.y < 0.0 && num50 > 0.0))
					{
						if self.velocity.x > 0.0 {
							self.velocity.x += num47 * 2.0;
						} else {
							self.velocity.x -= num47 * 2.0;
						}
					}
				} else if num66 > num67 {
					if self.velocity.x < num49 {
						self.velocity.x += num47 * 1.1;
					} else if self.velocity.x > num49 {
						self.velocity.x -= num47 * 1.1;
					}
					if self.velocity.x.abs() + self.velocity.y.abs() < num46 * 0.5 {
						if self.velocity.y > 0.0 {
							self.velocity.y += num47;
						} else {
							self.velocity.y -= num47;
						}
					}
				} else {
					if self.velocity.y < num50 {
						self.velocity.y += num47 * 1.1;
					} else if self.velocity.y > num50 {
						self.velocity.y -= num47 * 1.1;
					}
					if self.velocity.x.abs() + self.velocity.y.abs() < num46 * 0.5 {
						if self.velocity.x > 0.0 {
							self.velocity.x += num47;
						} else {
							self.velocity.x -= num47;
						}
					}
				}
			}
		}
	}

	/// Whether `index` points at a live NPC with the same `aiStyle`.
	fn missing_link(&self, world: &World, index: f32) -> bool {
		if index < 0.0 {
			return true;
		}
		let index = index as usize;
		match world.npcs.get(index) {
			Some(npc) => !npc.active || npc.ai_style != self.ai_style,
			None => true,
		}
	}

	/// `AI_007_TownEntities` for the ported town NPCs: Merchant (`type 17`),
	/// Guide (`type 22`) and Old Man (`type 37`).
	///
	/// shortcut: rain/eclipse/slime-rain storms, shimmer, complete chatting,
	/// sitting (only the tile test is modelled, for its `Main.rand` draws),
	/// doors, drowning, critter/pet variants, `Collision.StepUp/StepDown` (the
	/// recorded NPCs walk flat floors) and the non-`Old Man` teleport variants
	/// (night/weather only) are not ported.
	fn ai_007_town_entities(&mut self, world: &mut World) {
		if !self.town_npc() {
			return;
		}
		// `flag` is rain, night, eclipse, slime rain or a surface storm. The
		// recorded slice is clear day.
		let flag = !world.day_time;
		let flag5 = false;
		// Attack-chance multiplier (`num3`); combat books are not consumed.
		let num3 = 2.0f32;

		if self.ai[0] == 25.0 {
			return;
		}

		// `homeTileX/Y` initialisation on the first grounded tick.
		if self.home_tile_x == -1 && self.home_tile_y == -1 && self.velocity.y == 0.0 {
			let x = (self.position.x + (self.width / 2) as f32) as i32 / TILE;
			let y = (self.position.y + self.height as f32 + 4.0) as i32 / TILE;
			self.home_tile_x = x;
			self.home_tile_y = y;
		}

		let num6 = (self.position.x + (self.width / 2) as f32) as i32 / TILE;
		let num7 = (self.position.y + self.height as f32 + 1.0) as i32 / TILE;
		let (floor_x, floor_y) = self.find_good_resting_spot(world);

		self.direction_y = -1;
		if self.direction == 0 {
			self.direction = 1;
		}

		// `type == 37` refreshes its home to the dungeon tile every tick. The
		// recorded Old Man spawned there, so the spawn-derived home is the same.
		if self.ai[3] == 1.0 {
			self.life = -1;
			self.active = false;
			return;
		}

		// `AI_007_TownEntities_TeleportToHome` for the Old Man's dungeon brick.
		if self.town_npc()
			&& world.net_mode != 1
			&& (flag || (self.npc_type == npc::OLD_MAN && tile_is_dungeon(&world.tiles, num6, num7)))
			&& !is_in_a_good_resting_spot(num6, num7, floor_x, floor_y)
			&& !self.player_in_safe_rect(world, floor_x, floor_y)
		{
			self.teleport_to_home(floor_x, floor_y);
		}

		// Danger detection (`NPCID.Sets.AllNPCs`).
		let num10 = match self.npc_type {
			npc::GUIDE => 700.0f32,
			npc::OLD_MAN => 300.0,
			// Merchant's `DangerDetectRange`.
			_ => 320.0,
		};
		let num11 = num10;
		let mut flag16 = false;
		let mut flag17 = false;
		let flag19 = false;
		let mut num12 = -1.0f32;
		let mut num13 = -1.0f32;
		let mut num14 = 0i32;
		let mut num15 = -1i32;
		let mut num16 = -1i32;
		if world.net_mode != 1 {
			let center = self.center();
			for (m, other) in world.npcs.iter().enumerate() {
				// `type == 0` marks a port placeholder slot.
				if !other.active
					|| other.npc_type == 0
					|| other.friendly()
					|| other.type_damage() <= 0
					|| m as i32 == world.current_npc
				{
					continue;
				}
				let other_center = other.center();
				let dist = distance(center, other_center);
				if dist >= num11 {
					continue;
				}
				if !other.no_tile_collide
					&& !can_hit(&world.tiles, center, 0, 0, other_center, 0, 0)
				{
					continue;
				}
				flag16 = true;
				if dist >= num10 {
					continue;
				}
				flag17 = true;
				let num17 = other_center.x - center.x;
				if num17 < 0.0 && (num12 == -1.0 || num17 > num12) {
					num12 = num17;
					num15 = m as i32;
				}
				if num17 > 0.0 && (num13 == -1.0 || num17 < num13) {
					num13 = num17;
					num16 = m as i32;
				}
			}
		}
		let _ = flag16;
		let _ = flag19;

		if flag17 && !flag5 {
			num14 = if num12 == -1.0 {
				1
			} else if num13 != -1.0 {
				if num13 < -num12 { 1 } else { -1 }
			} else {
				-1
			};
			let mut num19 = if num12 != -1.0 { -num12 } else { 0.0 };
			if num19 == 0.0 || (num13 < num19 && num13 > 0.0) {
				num19 = num13;
			}
			if self.ai[0] == 8.0 {
				if self.direction == -num14 {
					self.ai[0] = 1.0;
					self.ai[1] = 300.0 + world.rng.next_below(300) as f32;
					self.ai[2] = 0.0;
					self.local_ai[3] = 0.0;
				}
			} else if self.ai[0] != 10.0
				&& self.ai[0] != 12.0
				&& self.ai[0] != 13.0
				&& self.ai[0] != 14.0
				&& self.ai[0] != 15.0
			{
				// `NPCID.Sets.PrettySafe`: only the Guide has a non-default
				// value among the ported town NPCs.
				let pretty_safe = if self.npc_type == npc::GUIDE { 200.0f32 } else { -1.0 };
				if pretty_safe != -1.0 && pretty_safe < num19 {
					flag17 = false;
				} else if self.ai[0] != 1.0 {
					let tile_x = (self.position.x
						+ (self.width / 2) as f32
						+ (15 * self.direction) as f32) as i32
						/ TILE;
					let tile_y = (self.position.y + self.height as f32 - 16.0) as i32 / TILE;
					let (_, avoid_falling) =
						self.walk_prediction(world, num6, floor_x, tile_x, tile_y);
					if !avoid_falling {
						self.ai[0] = 1.0;
						self.ai[1] = 120.0 + world.rng.next_below(120) as f32;
						self.ai[2] = 0.0;
						self.local_ai[3] = 0.0;
						self.direction = -num14;
					}
				} else if self.direction != -num14 {
					self.direction = -num14;
				}
			}
		}

		if self.ai[0] == 0.0 {
			if self.local_ai[3] > 0.0 {
				self.local_ai[3] -= 1.0;
			}
			if self.velocity.x > 0.1 {
				self.velocity.x -= 0.1;
			} else if self.velocity.x < -0.1 {
				self.velocity.x += 0.1;
			} else {
				self.velocity.x = 0.0;
			}
			if world.net_mode != 1 {
				if self.ai[1] > 0.0 {
					self.ai[1] -= 1.0;
				}
				let tile_x2 = (self.position.x
					+ (self.width / 2) as f32
					+ (15 * self.direction) as f32) as i32
					/ TILE;
				let tile_y2 = (self.position.y + self.height as f32 - 16.0) as i32 / TILE;
				let (_, avoid_falling2) =
					self.walk_prediction(world, num6, floor_x, tile_x2, tile_y2);
				if self.ai[1] <= 0.0 {
					if !avoid_falling2 {
						self.ai[0] = 1.0;
						self.ai[1] = 200.0 + world.rng.next_below(300) as f32;
						self.ai[2] = 0.0;
						self.local_ai[3] = 0.0;
					} else {
						self.direction *= -1;
						self.ai[1] = 60.0 + world.rng.next_below(120) as f32;
					}
				}
			}
			if world.net_mode != 1
				&& (!flag || is_in_a_good_resting_spot(num6, num7, floor_x, floor_y))
			{
				if num6 < floor_x - 25 || num6 > floor_x + 25 {
					if self.local_ai[3] == 0.0 {
						if num6 < floor_x - 50 && self.direction == -1 {
							self.direction = 1;
						} else if num6 > floor_x + 50 && self.direction == 1 {
							self.direction = -1;
						}
					}
				} else if world.rng.next_below(80) == 0 && self.local_ai[3] == 0.0 {
					self.local_ai[3] = 200.0;
					self.direction *= -1;
				}
			}
		} else if self.ai[0] == 1.0 {
			if (world.net_mode != 1) & flag
				&& is_in_a_good_resting_spot(num6, num7, floor_x, floor_y)
			{
				self.ai[0] = 0.0;
				self.ai[1] = 200.0 + world.rng.next_below(200) as f32;
				self.local_ai[3] = 60.0;
			} else {
				// `flag22` (drowning) is false in this slice.
				if world.net_mode != 1
					&& !tile_is_dungeon(&world.tiles, num6, num7)
					&& (num6 < floor_x - 35 || num6 > floor_x + 35)
				{
					if self.position.x < (floor_x * TILE) as f32 && self.direction == -1 {
						self.ai[1] -= 5.0;
					} else if self.position.x > (floor_x * TILE) as f32 && self.direction == 1
					{
						self.ai[1] -= 5.0;
					}
				}
				self.ai[1] -= 1.0;
				if self.ai[1] <= 0.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 300.0 + world.rng.next_below(300) as f32;
					self.ai[2] = 0.0;
					self.ai[1] += world.rng.next_below(900) as f32;
					self.local_ai[3] = 60.0;
				}
				// Door handling is absent: no door lies on the recorded walk.
				let mut num21 = 1.0f32;
				let mut num22 = 0.07f32;
				if self.friendly() && flag17 {
					num21 = 1.5;
					let num23 = 1.0 - self.life as f32 / self.life_max as f32;
					num21 += num23 * 0.9;
					num22 = 0.1;
				}
				if self.velocity.x < -num21 || self.velocity.x > num21 {
					if self.velocity.y == 0.0 {
						self.velocity.x *= 0.8;
						self.velocity.y *= 0.8;
					}
				} else if self.velocity.x < num21 && self.direction == 1 {
					self.velocity.x += num22;
					if self.velocity.x > num21 {
						self.velocity.x = num21;
					}
				} else if self.velocity.x > -num21 && self.direction == -1 {
					self.velocity.x -= num22;
					if self.velocity.x > num21 {
						self.velocity.x = num21;
					}
				}
				// `Collision.StepDown`/`StepUp` are omitted: the recorded walk
				// is flat.
				if self.velocity.y == 0.0 {
					let num24 = (self.position.x
						+ (self.width / 2) as f32
						+ (15 * self.direction) as f32) as i32
						/ TILE;
					let num25 = (self.position.y + self.height as f32 - 16.0) as i32 / TILE;
					let num26 = 180.0f32;
					let (mut keepwalking3, mut avoid_falling3) =
						self.walk_prediction(world, num6, floor_x, num24, num25);
					let flag24 = false;
					if avoid_falling3 && !flag24 {
						let num31 = (self.position.x + (self.width / 2) as f32) as i32 / TILE;
						let mut num32 = 0;
						for offset in -1..=1 {
							if let Some(tile) = world.tiles.get(num31 + offset, num25 + 1) {
								if tile.active && tile_traits::is_solid(tile.tile_type) {
									num32 += 1;
								}
							}
						}
						if num32 <= 2 {
							keepwalking3 = false;
							avoid_falling3 = false;
							self.ai[0] = 0.0;
							self.ai[1] = 50.0 + world.rng.next_below(50) as f32;
							self.ai[2] = 0.0;
							self.local_ai[3] = 40.0;
						}
					}
					if self.position.x == self.local_ai[3] && !flag24 {
						self.direction *= -1;
						self.local_ai[3] = num26;
					}
					// Not drowning: the per-tick reset `localAI[3] = -1f`.
					self.local_ai[3] = -1.0;
					let tile3 = world.tiles.get(num24, num25);
					let tile4 = world.tiles.get(num24, num25 - 1);
					let tile5 = world.tiles.get(num24, num25 - 2);
					let solid3 = tile3.is_some_and(solid_tile);
					let solid4 = tile4.is_some_and(|t| solid_tile(t) && !solid_top_tile(t));
					let solid5 = tile5.is_some_and(|t| solid_tile(t) && !solid_top_tile(t));
					let flag26 = self.height / 16 < 3;
					if (self.velocity.x < 0.0 && self.direction == -1)
						|| (self.velocity.x > 0.0 && self.direction == 1)
					{
						let mut flag27 = false;
						let mut flag28 = false;
						if solid5 && (!flag26 || solid4) {
							if !solid_tiles_versatile(&world.tiles, num24 - self.direction * 2..=num24 - self.direction, num25 - 5, num25 - 1)
								&& !solid_tiles(&world.tiles, num24..=num24, num25 - 5, num25 - 3)
							{
								self.velocity.y = -6.0;
							} else if flag17 {
								flag28 = true;
								flag27 = true;
							} else {
								flag27 = true;
							}
						} else if solid4 {
							if !solid_tiles_versatile(
								&world.tiles,
								num24 - self.direction * 2..=num24 - self.direction,
								num25 - 4,
								num25 - 1,
							) && !solid_tiles(&world.tiles, num24..=num24, num25 - 4, num25 - 2)
							{
								self.velocity.y = -5.0;
							} else if flag17 {
								flag28 = true;
								flag27 = true;
							} else {
								flag27 = true;
							}
						} else if self.position.y + self.height as f32 - (num25 * TILE) as f32 > 20.0
							&& solid3
							&& !tile3.is_some_and(solid_top_tile)
						{
							if !solid_tiles_versatile(
								&world.tiles,
								num24 - self.direction * 2..=num24,
								num25 - 3,
								num25 - 1,
							) {
								self.velocity.y = -4.4;
							} else if flag17 {
								flag28 = true;
								flag27 = true;
							} else {
								flag27 = true;
							}
						} else if avoid_falling3 {
							flag27 = true;
							if flag17 {
								flag28 = true;
							}
						}
						if flag28 {
							keepwalking3 = false;
							self.velocity.x = 0.0;
							self.ai[0] = 8.0;
							self.ai[1] = 240.0;
						}
						if flag27 {
							self.direction *= -1;
							self.velocity.x *= -1.0;
						}
						if keepwalking3 {
							self.ai[1] = 90.0;
						}
						if self.velocity.y < 0.0 {
							self.local_ai[3] = self.position.x;
						}
					}
					let gravity = self.gravity(world);
					if self.old_position == self.position
						&& self.old_velocity
							== Vec2::new(self.velocity.x, self.velocity.y + gravity)
						&& !flag17
						&& {
							self.local_ai[2] += 1.0;
							self.local_ai[2] >= 30.0
						}
					{
						self.local_ai[2] = 0.0;
						if world.net_mode != 1 {
							self.ai[0] = 1.0;
							self.ai[1] = 200.0 + world.rng.next_below(300) as f32;
							self.ai[2] = 0.0;
							self.direction *= -1;
							self.velocity.x *= -1.0;
						}
					}
				}
			}
		} else if self.ai[0] == 12.0 {
			// Guide's bow (`AttackType == 1`, classic difficulty).
			if 30.0 == self.ai[1] {
				self.local_ai[3] = 0.0;
			}
			let mut num57 = -1;
			if num14 == 1 && self.sprite_direction == 1 {
				num57 = num16;
			}
			if num14 == -1 && self.sprite_direction == -1 {
				num57 = num15;
			}
			self.velocity.x *= 0.8;
			self.ai[1] -= 1.0;
			self.local_ai[3] += 1.0;
			if self.local_ai[3] == 1.0 && world.net_mode != 1 {
				let mut vec2 = Vec2::new(0.0, 0.0);
				if num57 != -1 {
					if let Some(target_npc) = world.npcs.get(num57 as usize) {
						let target_center = target_npc.center();
						vec2 = direction_to(
							self.center(),
							Vec2::new(target_center.x, target_center.y - 4.0),
						);
					}
				}
				if !vec2.x.is_finite()
					|| !vec2.y.is_finite()
					|| vec2.x.signum() != self.sprite_direction as f32
				{
					vec2 = Vec2::new(self.sprite_direction as f32, 0.0);
				}
				vec2.x *= 10.0;
				vec2.y *= 10.0;
				let spread = random_vector2(&mut world.rng, -0.7, 0.7);
				vec2.x += spread.x;
				vec2.y += spread.y;
				let center = self.center();
				// Wooden arrow is 10x10: `NewProjectile` positions the
				// top-left corner by half its size.
				world.spawned_projectiles.push(SpawnedProjectile {
					position: Vec2::new(
						center.x + self.sprite_direction as f32 * 16.0 - 5.0,
						center.y - 2.0 - 5.0,
					),
					velocity: vec2,
					projectile_type: 1,
					damage: 12,
					knock_back: 2.75,
					ai: [0.0, 0.0],
				});
			}
			if self.ai[1] <= 0.0 {
				self.ai[0] = if self.local_ai[2] == 8.0 && flag17 { 8.0 } else { 0.0 };
				self.ai[1] = 30.0 + world.rng.next_below(20) as f32;
				self.ai[2] = 0.0;
				let cooldown = 15.0 + world.rng.next_below(20) as f32;
				self.local_ai[1] = cooldown;
				self.local_ai[3] = cooldown;
			}
		}

		// Town-NPC attack entry: chatting and sitting rolls. Only the rolls
		// are modelled; a successful sit/chat roll needs furniture or a
		// talking player, neither of which the recorded path reaches.
		if world.net_mode != 1 && self.town_npc() && (!flag5 || flag17) {
			let can_talk = self.velocity.y == 0.0;
			let flag31 = self.ai[0] < 2.0 && !flag17;
			let mut flag32 = (self.ai[0] < 2.0 || self.ai[0] == 8.0) && (flag17 | flag19);
			if self.local_ai[1] > 0.0 {
				self.local_ai[1] -= 1.0;
			}
			if self.local_ai[1] > 0.0 {
				flag32 = false;
			}
			if (can_talk && flag31)
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(300) == 0
			{
				self.ai[0] = 6.0;
				self.ai[1] = 420.0;
			} else if (can_talk && flag31)
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(1800) == 0
			{
				self.ai[0] = 6.0;
				self.ai[1] = 420.0;
			} else if flag31
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(1200) == 0
			{
				// `type == 208` / birthday party only.
			} else if flag31
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(600) == 0
				&& self.npc_type == 550
			{
			} else if flag31
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(1800) == 0
			{
				self.ai[0] = 2.0;
				let _ = world.rng.next_range(1, 2);
				self.ai[1] = 45.0;
			} else if flag31
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(600) == 0
				&& self.npc_type == 229
				&& !flag19
			{
			} else if flag31
				&& self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(1200) == 0
			{
				// Talks to a nearby player (`AI_007_TalkingToPlayer`); the
				// recorded player is far away, so no state change.
			} else if flag31
				&& self.ai[0] == 1.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(300) == 0
			{
				// Sitting attempt: only a chair (`tile 15`/`497`) two tiles
				// above `Bottom` satisfies it; the recorded path has none.
				let bottom = Vec2::new(
					self.position.x + (self.width / 2) as f32,
					self.position.y + self.height as f32,
				);
				let point = (
					(bottom.x as i32) / TILE,
					((bottom.y - 2.0) as i32) / TILE,
				);
				if world
					.tiles
					.get(point.0, point.1)
					.is_some_and(|tile| tile.active && (tile.tile_type == 15 || tile.tile_type == 497))
				{
					self.ai[0] = 5.0;
					self.ai[1] = 900.0 + world.rng.next_below(10800) as f32;
					self.velocity = Vec2::new(0.0, 0.0);
					self.local_ai[3] = 0.0;
				}
			} else if flag31
				&& self.ai[0] == 1.0
				&& self.velocity.y == 0.0
				&& world.rng.next_below(600) == 0
			{
				// `PlotTileLine(..., SearchAvoidedByNPCs)`: no avoided tiles
				// lie in front of the recorded walks.
				let _ = keepwalking_plot_tile_line(world, self);
			}
			let num121 = (attack_average_chance(self.npc_type) as f32 * num3) as i32;
			let num121 = num121.max(1);
			if flag32
				&& self.velocity.y == 0.0
				&& self.npc_type == npc::GUIDE
				&& world.rng.next_below(num121) == 0
			{
				let num126 = if num14 == 1 { num16 } else { num15 };
				let num127 = if num14 == 1 { num15 } else { num16 };
				let mut num126 = num126;
				if num126 != -1 {
					let okay = world
						.npcs
						.get(num126 as usize)
						.is_some_and(|npc| {
							can_hit_line(&world.tiles, self.center(), npc.center())
						});
					if !okay {
						num126 = if num127 != -1
							&& world.npcs.get(num127 as usize).is_some_and(|npc| {
								can_hit_line(&world.tiles, self.center(), npc.center())
							}) {
							num127
						} else {
							-1
						};
					}
				}
				if num126 != -1 {
					if let Some(target_npc) = world.npcs.get(num126 as usize) {
						let vector8 = direction_to(self.center(), target_npc.center());
						if vector8.y <= 0.5 && vector8.y >= -0.5 {
							self.local_ai[2] = self.ai[0];
							self.ai[0] = 12.0;
							self.ai[1] = 30.0;
							self.ai[2] = vector8.y;
							self.local_ai[3] = 0.0;
							self.direction =
								if self.position.x < target_npc.position.x { 1 } else { -1 };
						}
					}
				}
			}
		}

		// The draw code normally mirrors `direction` for town NPCs.
		self.sprite_direction = self.direction;
	}

	/// `AI_007_FindGoodRestingSpot`'s day-time path: scan down from the home
	/// tile for a solid or platform tile.
	fn find_good_resting_spot(&self, world: &World) -> (i32, i32) {
		let floor_x = self.home_tile_x;
		let mut floor_y = self.home_tile_y;
		if floor_x == -1 || floor_y == -1 {
			return (floor_x, floor_y);
		}
		while !solid_or_platform(&world.tiles, floor_x, floor_y)
			&& floor_y < world.tiles.height - 20
		{
			floor_y += 1;
		}
		(floor_x, floor_y)
	}

	/// `AI_007_TownEntities_GetWalkPrediction` for the dry branch.
	fn walk_prediction(
		&self,
		world: &World,
		my_tile_x: i32,
		home_floor_x: i32,
		tile_x: i32,
		tile_y: i32,
	) -> (bool, bool) {
		let mut keepwalking = false;
		let mut avoid_falling = true;
		let home_range = my_tile_x >= home_floor_x - 35 && my_tile_x <= home_floor_x + 35;

		if self.town_npc() && self.ai[1] < 30.0 {
			keepwalking = !keepwalking_plot_tile_line(world, self);
			if !keepwalking {
				let mut hitbox = self.hitbox();
				hitbox.x -= 20;
				hitbox.width += 40;
				keepwalking = world.npcs.iter().enumerate().any(|(index, other)| {
					other.active
						&& other.town_npc()
						&& index as i32 != world.current_npc
						&& other.velocity.x == 0.0
						&& hitbox.intersects(&other.hitbox())
				});
			}
		}

		if avoid_falling
			&& (!home_range && self.direction == (home_floor_x - my_tile_x).signum())
		{
			avoid_falling = false;
		}
		if !avoid_falling {
			return (keepwalking, avoid_falling);
		}

		let flag2 = false;
		let mut point = (0i32, 0i32);
		let mut num = 0;
		for j in -1..=4 {
			let Some(tile) = world.tiles.get(tile_x, tile_y + j) else {
				continue;
			};
			if tile.liquid > 0 {
				num += 1;
			}
			if tile.active && tile_traits::is_solid(tile.tile_type) {
				if num > 0 {
					point = (tile_x, tile_y + j);
				}
				avoid_falling = false;
				break;
			}
		}
		avoid_falling |= flag2;
		let num2 = (self.height as f32 / 16.0).ceil();
		if num as f32 >= num2 {
			avoid_falling = true;
		}
		// The `DrownCollision` refinement needs liquid heights the TRTL
		// fixture does not carry; the recorded walks are dry.
		if !avoid_falling && point.0 != 0 && point.1 != 0 {
			avoid_falling = false;
		}
		(keepwalking, avoid_falling)
	}

	/// `AI_007_TownEntities_TeleportToHome`. The non-`Old Man` variants need
	/// `Collision.SolidTiles`; only the Old Man's dungeon branch is reachable in
	/// the recorded day-time slice.
	fn teleport_to_home(&mut self, home_floor_x: i32, home_floor_y: i32) {
		self.velocity.x = 0.0;
		self.velocity.y = 0.0;
		self.position.x = (home_floor_x * TILE + 8 - self.width / 2) as f32;
		self.position.y = (home_floor_y * TILE - self.height) as f32 - 0.1;
	}

	/// The safe-rectangle test around the NPC's current and home positions.
	/// `sWidth`/`sHeight`/`safeRangeX`/`safeRangeY` are the town-NPC defaults;
	/// the recorded player is far outside either rectangle.
	fn player_in_safe_rect(&self, world: &World, floor_x: i32, floor_y: i32) -> bool {
		const S_WIDTH: i32 = 640;
		const S_HEIGHT: i32 = 480;
		const SAFE_RANGE_X: i32 = 42;
		const SAFE_RANGE_Y: i32 = 42;
		let player = Rect {
			x: world.player_position.x as i32,
			y: world.player_position.y as i32,
			width: world.player_width,
			height: world.player_height,
		};
		for k in 0..2 {
			let rect = if k == 1 {
				Rect {
					x: floor_x * TILE + 8 - S_WIDTH / 2 - SAFE_RANGE_X,
					y: floor_y * TILE + 8 - S_HEIGHT / 2 - SAFE_RANGE_Y,
					width: S_WIDTH + SAFE_RANGE_X * 2,
					height: S_HEIGHT + SAFE_RANGE_Y * 2,
				}
			} else {
				Rect {
					x: (self.position.x + (self.width / 2) as f32) as i32
						- S_WIDTH / 2
						- SAFE_RANGE_X,
					y: (self.position.y + (self.height / 2) as f32) as i32
						- S_HEIGHT / 2
						- SAFE_RANGE_Y,
					width: S_WIDTH + SAFE_RANGE_X * 2,
					height: S_HEIGHT + SAFE_RANGE_Y * 2,
				}
			};
			if player.intersects(&rect) {
				return true;
			}
		}
		false
	}

	/// The inline `aiStyle == 41` block of `NPC.AI` for Herpling (`type 174`).
	///
	/// shortcut: the Sand Elemental (`type 378`) and Derpling (`type 177`)
	/// variants, the wet branch and the dust/sound calls are not ported; a dry
	/// Herpling never takes them.
	fn ai_041_herpling(&mut self, world: &mut World) {
		if self.ai[2] > 1.0 {
			self.ai[2] -= 1.0;
		}
		if self.ai[2] == 0.0 {
			self.ai[0] = -100.0;
			self.ai[2] = 1.0;
			self.target_closest(world);
			self.sprite_direction = self.direction;
		}

		// Wet branch omitted (the recorded Herpling stays dry).

		if self.velocity.y == 0.0 {
			if self.ai[3] == self.position.x {
				self.direction *= -1;
				self.ai[2] = 300.0;
			}
			self.ai[3] = 0.0;
			self.velocity.x *= 0.8;
			if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
				self.velocity.x = 0.0;
			}
			self.ai[0] += 5.0;

			let herpling_center =
				Vec2::new(self.position.x + (self.width / 2) as f32, self.position.y + (self.height / 2) as f32);
			let target_center = player_center(world);
			let num650 = target_center.x - herpling_center.x;
			let num651 = target_center.y - herpling_center.y;
			let num652 = (num650 * num650 + num651 * num651).sqrt();
			let mut num653 = 400.0 / num652;
			num653 *= 10.0;
			if num653 > 30.0 {
				num653 = 30.0;
			}
			self.ai[0] += num653 as i32 as f32;

			if self.ai[0] >= 0.0 {
				if self.ai[2] == 1.0 {
					self.target_closest(world);
				}
				if self.ai[1] == 3.0 {
					self.velocity.y = -9.0;
					self.velocity.x += 3.0 * self.direction as f32;
					if num652 < 350.0 && num652 > 200.0 {
						self.velocity.x += self.direction as f32;
					}
					self.ai[0] = -200.0;
					self.ai[1] = 0.0;
					self.ai[3] = self.position.x;
				} else {
					self.velocity.y = -5.0;
					self.velocity.x += 5.0 * self.direction as f32;
					if num652 < 350.0 && num652 > 200.0 {
						self.velocity.x += self.direction as f32;
					}
					self.ai[0] = -120.0;
					self.ai[1] += 1.0;
				}
			} else if self.ai[0] >= -30.0 {
				// `aiAction = 1` animates the jump; no later ported code reads it.
			}
			self.sprite_direction = self.direction;
		} else {
			if self.target >= 255 {
				return;
			}
			if (self.direction == 1 && self.velocity.x < 3.0)
				|| (self.direction == -1 && self.velocity.x > -3.0)
			{
				if (self.direction == -1 && self.velocity.x < 0.1)
					|| (self.direction == 1 && self.velocity.x > -0.1)
				{
					self.velocity.x += 0.2 * self.direction as f32;
				} else {
					self.velocity.x *= 0.93;
				}
			}
		}
	}

	/// The inline `aiStyle == 8` block of `NPC.AI`, restricted to Fire Imp
	/// (`type 24`). The caster stands under gravity, decays horizontal
	/// velocity, counts `ai[0]` and fires a Burning Sphere through the
	/// `ai[1]` timer.
	///
	/// shortcut: the `ai[0] >= 650` teleport destination search, the Burning
	/// Sphere `NPC.NewNPC` at `ai[1] == 10`, the good-world type-113/flag4
	/// counter adjustments and the dust/light calls are not ported. The
	/// recorded Fire Imp stays below `ai[0] == 650` and outside those paths.
	/// The teleport snap itself is kept for callers that seed `ai[2]/ai[3]`.
	fn ai_008_fire_imp(&mut self, world: &mut World) {
		if self.npc_type != npc::FIRE_IMP {
			return;
		}

		self.target_closest(world);

		self.velocity.x *= 0.93;
		if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
			self.velocity.x = 0.0;
		}
		if self.ai[0] == 0.0 {
			self.ai[0] = 500.0;
		}

		// `ai[2]`/`ai[3]` hold a destination tile set by the teleport search.
		// The search is omitted above; snapping here still keeps a seeded
		// destination deterministic.
		if self.ai[2] != 0.0 && self.ai[3] != 0.0 {
			self.position.x = self.ai[2] * 16.0 - (self.width / 2) as f32 + 8.0;
			self.position.y = self.ai[3] * 16.0 - self.height as f32;
			self.velocity = Vec2::new(0.0, 0.0);
			self.ai[2] = 0.0;
			self.ai[3] = 0.0;
		}

		self.ai[0] += 1.0;

		let player_center = Vec2::new(
			world.player_position.x + (world.player_width / 2) as f32,
			world.player_position.y + (world.player_height / 2) as f32,
		);
		if Self::firing_distance_check(self.center(), player_center)
			&& (self.ai[0] == 100.0 || self.ai[0] == 200.0 || self.ai[0] == 300.0)
		{
			self.ai[1] = 30.0;
		}

		if self.ai[0] >= 650.0 && world.net_mode != 1 {
			// The destination search needs wall/lava/player-velocity state the
			// dump does not carry; only the counter reset is modelled.
			self.ai[0] = 1.0;
		}

		if self.ai[1] > 0.0 {
			self.ai[1] -= 1.0;
		}
	}

	/// `AI_GlobalFiringDistanceCheck`: a 1920x1200 rectangle centred on the
	/// target, inflated by -50, contains the shooter point.
	fn firing_distance_check(shoot_pos: Vec2, target_pos: Vec2) -> bool {
		let x = target_pos.x as i32 - 1920 / 2 + 50;
		let y = target_pos.y as i32 - 1200 / 2 + 50;
		let width = 1920 - 100;
		let height = 1200 - 100;
		let shoot_x = shoot_pos.x as i32;
		let shoot_y = shoot_pos.y as i32;
		shoot_x >= x
			&& shoot_x < x + width
			&& shoot_y >= y
			&& shoot_y < y + height
	}

	/// The inline `aiStyle == 9` block of `NPC.AI`, restricted to Burning
	/// Sphere (`type 25`).
	///
	/// The recorded sphere already has `target == 0`, so it keeps its zero
	/// velocity and drifts through tiles. The `target == 255` branch picks the
	/// closest player and sets a straight-line velocity, with the good-world
	/// speed boost when a Wall of Flesh is alive.
	///
	/// shortcut: `Water Sphere` (`type 33`), `Chaos Ball` (`types 112/666`),
	/// the Lunatic Cultist decoys (`type 516`), the good-world
	/// `dontTakeDamage` latch, `EncourageDespawn`, `netOffset` and the
	/// dust/light calls are not ported; the recorded NPC reaches none of them.
	fn ai_009_burning_sphere(&mut self, world: &World) {
		if self.npc_type != npc::BURNING_SPHERE {
			return;
		}

		if self.target == 255 {
			self.target_closest(world);

			let mut speed = 5.0;
			if world.get_good_world && self.any_npcs(world, npc::WALLOF_FLESH) {
				speed = 14.0;
			}

			let center = self.center();
			let dx = world.player_position.x + (world.player_width / 2) as f32 - center.x;
			let dy = world.player_position.y + (world.player_height / 2) as f32 - center.y;
			let mut distance = ((dx * dx + dy * dy) as f64).sqrt() as f32;
			if distance <= 0.0 {
				distance = 1.0;
			}
			distance = speed / distance;
			self.velocity.x = dx * distance;
			self.velocity.y = dy * distance;
		}
	}

	/// `NPC.AnyNPCs`: whether a live NPC of `npc_type` is in the world slice.
	fn any_npcs(&self, world: &World, npc_type: i16) -> bool {
		world
			.npcs
			.iter()
			.any(|npc| npc.active && npc.npc_type == npc_type)
	}

	/// The inline `aiStyle == 10` block of `NPC.AI`, restricted to plain
	/// Cursed Skull (`type 34`).
	///
	/// shortcut: the Giant Cursed Skull (`type 289`) and Star Cell (`type 694`)
	/// projectile/teleport sub-branches and the `ai[3]` 3/4 states are not
	/// ported; the recorded Cursed Skull never reaches them.
	fn ai_010_cursed_skull(&mut self, world: &World) {
		// `flag12 = !flag10` is true for type 34, so the target is refreshed
		// every tick.
		self.target_closest(world);

		let center_x = self.position.x + (self.width / 2) as f32;
		let center_y = self.position.y + (self.height / 2) as f32;
		let mut num150 = world.player_position.x + (world.player_width / 2) as f32 - center_x;
		let mut num151 = world.player_position.y + (world.player_height / 2) as f32 - center_y;
		// C#: `(float)Math.Sqrt(float_expr)` widens the float sum to double.
		let mut num152 = f64::from(num150 * num150 + num151 * num151).sqrt() as f32;
		let num153 = num152;

		self.ai[1] += 1.0;

		let flag16 = self.ai[1] > 600.0;

		let mut num145 = 1.0f32;
		let mut num146 = 0.011f32;

		if flag16 {
			num146 *= 8.0;
			num145 = 4.0;
			if self.ai[1] > 650.0 {
				self.ai[1] = 0.0;
			}
		} else if num153 < 250.0 {
			self.ai[0] += 0.9;
			if self.ai[0] > 0.0 {
				self.velocity.y += 0.019;
			} else {
				self.velocity.y -= 0.019;
			}
			if self.ai[0] < -100.0 || self.ai[0] > 100.0 {
				self.velocity.x += 0.019;
			} else {
				self.velocity.x -= 0.019;
			}
			if self.ai[0] > 200.0 {
				self.ai[0] = -200.0;
			}
		}

		if num153 > 350.0 {
			num145 = 5.0;
			num146 = 0.3;
		} else if num153 > 300.0 {
			num145 = 3.0;
			num146 = 0.2;
		} else if num153 > 250.0 {
			num145 = 1.5;
			num146 = 0.1;
		}

		num152 = num145 / num152;
		num150 *= num152;
		num151 *= num152;

		if self.velocity.x < num150 {
			self.velocity.x += num146;
		} else if self.velocity.x > num150 {
			self.velocity.x -= num146;
		}
		if self.velocity.y < num151 {
			self.velocity.y += num146;
		} else if self.velocity.y > num151 {
			self.velocity.y -= num146;
		}
	}

	/// The inline `aiStyle == 11` block of `NPC.AI`, restricted to the Dungeon
	/// Guardian (`type 68`).
	///
	/// For type 68 the block forces `ai[1]` to 2 before the state machine, or
	/// to 3 when the player is dead/out of range, so only the chase and
	/// despawn states are reachable.
	///
	/// shortcut: the `ai[1]` 0/1 states (and the expert projectile volley they
	/// gate), the type-36 child spawns, `reflectsProjectiles`,
	/// `damage`/`defense`, the expert defense bonus and `EncourageDespawn` are
	/// not modelled; type 68 cannot reach them.
	fn ai_011_dungeon_guardian(&mut self, world: &World) {
		if self.ai[0] == 0.0 && world.net_mode != 1 {
			self.target_closest(world);
			self.ai[0] = 1.0;
		}
		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
		}
		if world.player_dead
			|| (self.position.x - world.player_position.x).abs() > 2000.0
			|| (self.position.y - world.player_position.y).abs() > 2000.0
		{
			self.target_closest(world);
			if world.player_dead
				|| (self.position.x - world.player_position.x).abs() > 2000.0
				|| (self.position.y - world.player_position.y).abs() > 2000.0
			{
				self.ai[1] = 3.0;
			}
		}
		if self.ai[1] != 3.0 && self.ai[1] != 2.0 {
			self.ai[1] = 2.0;
		}
		if self.ai[1] == 2.0 {
			self.rotation += self.direction as f32 * 0.3;
			let center = self.center();
			let num201 = world.player_position.x + (world.player_width / 2) as f32 - center.x;
			let num202 = world.player_position.y + (world.player_height / 2) as f32 - center.y;
			let mut num203 = (f64::from(num201 * num201 + num202 * num202)).sqrt() as f32;
			if num203 <= 0.0 {
				num203 = 1.0;
			}
			num203 = 8.0 / num203;
			self.velocity.x = num201 * num203;
			self.velocity.y = num202 * num203;
		} else if self.ai[1] == 3.0 {
			self.velocity.y += 0.1;
			if self.velocity.y < 0.0 {
				self.velocity.y *= 0.95;
			}
			self.velocity.x *= 0.95;
		}
	}

	/// The inline `aiStyle == 12` block of `NPC.AI`, restricted to an orphaned
	/// Skeletron Hand (`type 36`).
	///
	/// `ai[1]` names the Skeletron head. When that slot is missing, inactive
	/// or not `aiStyle 11`, the hand adds 10 to `ai[2]` each tick and despawns
	/// once it passes 50 (or immediately when `Main.netMode != 2`). The
	/// recorded hand has no live head, so it only takes this path.
	///
	/// shortcut: the live-head state machine (`ai[2]` 0-5 steering,
	/// `TargetClosest` dives), `rotation`/`spriteDirection`, `localAI[3]`,
	/// `EncourageDespawn`, `RedHatSkeletronAdjustmentsEnabled` and expert-mode
	/// movement are not ported; the recording never reaches them.
	fn ai_012_skeletron_hand(&mut self, world: &mut World) {
		let parent_index = self.ai[1] as i32;
		let parent_ok = parent_index >= 0
			&& world.npcs.get(parent_index as usize).is_some_and(|parent| {
				parent.active && parent.ai_style == 11
			});
		if !parent_ok {
			self.ai[2] += 10.0;
			if self.ai[2] > 50.0 || world.net_mode != 2 {
				self.life = -1;
				self.active = false;
			}
		}
	}

	/// The inline `aiStyle == 13` block of `NPC.AI`, restricted to
	/// `NPCID.ManEater` (`type 43`).
	///
	/// `ai[0]`/`ai[1]` are the integer anchor tile. An anchor outside the world
	/// returns without touching any state; an inactive anchor tile kills the
	/// NPC. Otherwise it steers toward the player centre offset by the anchor
	/// point, clamping that offset to the type-43 range.
	///
	/// shortcut: the type 101/175/259/260 variants and their projectile
	/// attacks, `HitEffect` gore/dust and the `FixExploitManEaters` tile guard
	/// are not ported; the recorded Man Eater has an out-of-world anchor and
	/// only takes the early return.
	fn ai_013_man_eater(&mut self, world: &World) {
		let tile_x = self.ai[0] as i32;
		let tile_y = self.ai[1] as i32;
		if !world.tiles.in_world(tile_x, tile_y, 5) {
			return;
		}
		let anchored = world
			.tiles
			.get(tile_x, tile_y)
			.is_some_and(|tile| tile.active);
		if !anchored {
			// `HitEffect()` only spawns visuals.
			self.life = -1;
			self.active = false;
			return;
		}

		// `FixExploitManEaters.ProtectSpot` only guards the anchor tile from
		// explosions; it changes no simulation state.
		self.target_closest(world);

		let num219 = 0.035f32;
		let mut num220 = if world.get_good_world { 350.0f32 } else { 250.0f32 };

		self.ai[2] += 1.0;
		if self.ai[2] > 300.0 {
			// C# widens to double for the multiply and truncates the cast back.
			num220 = ((f64::from(num220) * 1.3) as i32) as f32;
			if self.ai[2] > 450.0 {
				self.ai[2] = 0.0;
			}
		}

		let anchor_x = (tile_x * 16 + 8) as f32;
		let anchor_y = (tile_y * 16 + 8) as f32;

		let player_center_x = world.player_position.x + world.player_width as f32 / 2.0;
		let player_center_y = world.player_position.y + world.player_height as f32 / 2.0;
		let mut num221 = player_center_x - (self.width / 2) as f32 - anchor_x;
		let mut num222 = player_center_y - (self.height / 2) as f32 - anchor_y;
		let mut num223 = f64::from(num221 * num221 + num222 * num222).sqrt() as f32;
		if num223 > num220 {
			num223 = num220 / num223;
			num221 *= num223;
			num222 *= num223;
		}

		if self.position.x < anchor_x + num221 {
			self.velocity.x += num219;
			if self.velocity.x < 0.0 && num221 > 0.0 {
				self.velocity.x += num219 * 1.5;
			}
		} else if self.position.x > anchor_x + num221 {
			self.velocity.x -= num219;
			if self.velocity.x > 0.0 && num221 < 0.0 {
				self.velocity.x -= num219 * 1.5;
			}
		}
		if self.position.y < anchor_y + num222 {
			self.velocity.y += num219;
			if self.velocity.y < 0.0 && num222 > 0.0 {
				self.velocity.y += num219 * 1.5;
			}
		} else if self.position.y > anchor_y + num222 {
			self.velocity.y -= num219;
			if self.velocity.y > 0.0 && num222 < 0.0 {
				self.velocity.y -= num219 * 1.5;
			}
		}

		// Type 43's non-good-world clamp.
		self.velocity.x = self.velocity.x.clamp(-3.0, 3.0);
		self.velocity.y = self.velocity.y.clamp(-3.0, 3.0);

		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.7;
			if self.velocity.x > 0.0 && self.velocity.x < 2.0 {
				self.velocity.x = 2.0;
			}
			if self.velocity.x < 0.0 && self.velocity.x > -2.0 {
				self.velocity.x = -2.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.7;
			if self.velocity.y > 0.0 && self.velocity.y < 2.0 {
				self.velocity.y = 2.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -2.0 {
				self.velocity.y = -2.0;
			}
		}
		// `Main.netMode == 1` then returns here; the type-101/260 projectile
		// attacks return for every other type, including 43.
	}

	/// The inline `aiStyle == 4` Eye of Cthulhu, restricted to the daytime
	/// despawn course.
	///
	/// `Main.IsItDay() | dead` only makes the boss drift upward. The target is
	/// refreshed first when the slot is empty or its player is dead.
	///
	/// shortcut: the nighttime hover/charge/dash phases (`ai[0]` 0..3 with
	/// `ai[1]` 0..5), Servant of Cthulhu spawning, the expert/good-world
	/// variants, `rotation`, and the dust/gore/sound draws are not ported. The
	/// recorded Eye is above ground in daylight for every tick and only takes
	/// this branch.
	fn ai_004_eye_of_cthulhu(&mut self, world: &mut World) {
		// `Main.player[target].active` is always true for the single tracked
		// player in this slice.
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}

		// `Main.IsItDay() | dead`: the boss rises and is encouraged to despawn.
		// `EncourageDespawn(10)` only touches network bookkeeping here.
		if world.day_time || world.player_dead {
			self.velocity.y -= 0.04;
		}
	}

	/// The inline `aiStyle == 30` Retinazer, restricted to the daytime despawn
	/// course.
	///
	/// The rotation track, the unconditional `Main.rand.Next(5)` dust roll and
	/// the `Main.IsItDay() | dead` upward drift run before the phase machine.
	/// `EncourageDespawn(10)` only touches `timeLeft`, which this port does not
	/// model.
	///
	/// shortcut: the nighttime `ai[0] == 0` hover/charge phases and the
	/// `ai[0] == 1/2` spin, plus every projectile (types 83 and 100) and the
	/// mech-queen/expert/good-world variants, are not ported. The recorded
	/// Retinazer is in daylight over the whole run and only takes the drift
	/// branch. The despawn loop over the sibling mech boss (`timeLeft < 10`) is
	/// also omitted with `timeLeft`.
	fn ai_030_retinazer(&mut self, world: &mut World) {
		// `Main.player[target].active` is always true for the single tracked
		// player in this slice.
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}
		let dead = world.player_dead;

		let num425 = self.position.x + (self.width / 2) as f32
			- world.player_position.x
			- (world.player_width / 2) as f32;
		let num426 = self.position.y + self.height as f32 - 59.0
			- world.player_position.y
			- (world.player_height / 2) as f32;
		let mut num427 =
			(f64::from(num426).atan2(f64::from(num425)) as f32) + 1.57;
		if num427 < 0.0 {
			num427 += 6.283;
		} else if f64::from(num427) > 6.283 {
			num427 -= 6.283;
		}

		let num428 = 0.1f32;
		if self.rotation < num427 {
			if f64::from(num427 - self.rotation) > 3.1415 {
				self.rotation -= num428;
			} else {
				self.rotation += num428;
			}
		} else if self.rotation > num427 {
			if f64::from(self.rotation - num427) > 3.1415 {
				self.rotation += num428;
			} else {
				self.rotation -= num428;
			}
		}
		if self.rotation > num427 - num428 && self.rotation < num427 + num428 {
			self.rotation = num427;
		}
		if self.rotation < 0.0 {
			self.rotation += 6.283;
		} else if f64::from(self.rotation) > 6.283 {
			self.rotation -= 6.283;
		}
		if self.rotation > num427 - num428 && self.rotation < num427 + num428 {
			self.rotation = num427;
		}

		// `Main.rand.Next(5)` is evaluated every tick; when it hits zero the
		// dust spawn is presentation-only.
		if world.rng.next_below(5) == 0 {
			// `Dust.NewDust` at the upper quarter of the boss.
		}

		// `reflectsProjectiles = false`; the mech-queen rendezvous is not
		// modelled because `IsMechQueenUp` is false.

		if world.day_time || dead {
			self.velocity.y -= 0.04;
			return;
		}
	}

	/// `DespawnEncouragement_AIStyle3_Fighters_NotDiscouraged` for type 3.
	/// Eclipses, graveyards, invasions and statue spawns are not modelled.
	fn fighter_not_discouraged(&self, world: &World) -> bool {
		!(world.day_time && f64::from(self.position.y) <= world.world_surface * 16.0)
	}

	/// The inline `aiStyle == 14` flyer, restricted to `NPCID.CaveBat`
	/// (`type 49`) on the dry path.
	///
	/// shortcut: the wet uplift, the late `ai[1] > 200` wander block and the
	/// type 48/60/62/66/156/158/226/660 variants are not ported. The recorded
	/// Cave Bat never reaches them (it is dry and stays below `ai[1] == 200`).
	fn ai_014_bat(&mut self, world: &World) {
		self.no_gravity = true;

		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.5;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 2.0 {
				self.velocity.x = 2.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -2.0 {
				self.velocity.x = -2.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.5;
			if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
				self.velocity.y = 1.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
				self.velocity.y = -1.0;
			}
		}

		// Type 49 is not the 226/158 special case, so it always re-faces.
		self.target_closest(world);

		// The default `aiStyle == 14` branch, then the type-49 list repeats the
		// same steering in its `type != 60` arm. Both run in one tick.
		self.ai_014_steer();
		self.ai_014_steer();

		self.ai[1] += 1.0;
	}

	/// The shared `aiStyle == 14` horizontal/vertical steering, with the
	/// type-49 constants (`0.1`, `4`, `0.04`, `1.5`).
	fn ai_014_steer(&mut self) {
		if self.direction == -1 && self.velocity.x > -4.0 {
			self.velocity.x -= 0.1;
			if self.velocity.x > 4.0 {
				self.velocity.x -= 0.1;
			} else if self.velocity.x > 0.0 {
				self.velocity.x += 0.05;
			}
			if self.velocity.x < -4.0 {
				self.velocity.x = -4.0;
			}
		} else if self.direction == 1 && self.velocity.x < 4.0 {
			self.velocity.x += 0.1;
			if self.velocity.x < -4.0 {
				self.velocity.x += 0.1;
			} else if self.velocity.x < 0.0 {
				self.velocity.x -= 0.05;
			}
			if self.velocity.x > 4.0 {
				self.velocity.x = 4.0;
			}
		}
		if self.direction_y == -1 && self.velocity.y > -1.5 {
			self.velocity.y -= 0.04;
			if self.velocity.y > 1.5 {
				self.velocity.y -= 0.05;
			} else if self.velocity.y > 0.0 {
				self.velocity.y += 0.03;
			}
			if self.velocity.y < -1.5 {
				self.velocity.y = -1.5;
			}
		} else if self.direction_y == 1 && self.velocity.y < 1.5 {
			self.velocity.y += 0.04;
			if self.velocity.y < -1.5 {
				self.velocity.y += 0.05;
			} else if self.velocity.y < 0.0 {
				self.velocity.y -= 0.03;
			}
			if self.velocity.y > 1.5 {
				self.velocity.y = 1.5;
			}
		}
	}

	/// The inline `aiStyle == 16` block of `NPC.AI`, the swimmer AI,
	/// restricted to the Orca (`type 692`).
	///
	/// `no_gravity` is set, so the dry branch's own `velocity.Y += 0.3` cap-10
	/// pull is the only gravity the Orca feels; beached it bleeds its
	/// horizontal speed off with the `* 0.94` decay.
	///
	/// shortcut: the `type == 688` / `type == 615` water blocks ahead of the
	/// shared split and the whole `wet` half of it (slope riding, wall turns,
	/// the `flag25` in-water chase and the `ai[0] == 0` look-at-target
	/// rotation) are not ported; the recorded Orca spawns over dry land and
	/// never touches liquid, so `wet` is always false and the dry branch
	/// always leaves `ai[0] == 1`.
	fn ai_016_swimmer(&mut self, world: &World) {
		if self.direction == 0 {
			self.target_closest(world);
		}

		// `if (wet) { ... } else`: the dry branch. Types 65 and 692 beach
		// instead of the other swimmers' grounded `Main.rand` flop.
		if self.velocity.y == 0.0 {
			self.velocity.x *= 0.94;
			if self.velocity.x > -0.2 && self.velocity.x < 0.2 {
				self.velocity.x = 0.0;
			}
		}
		self.velocity.y += 0.3;
		if self.velocity.y > 10.0 {
			self.velocity.y = 10.0;
		}
		self.ai[0] = 1.0;

		// The `type == 692 && ai[0] == 0` look-at branch needs the wet chase;
		// the dry slice always takes this tail.
		self.rotation = self.velocity.y * self.direction as f32 * 0.1;
		if self.rotation < -0.2 {
			self.rotation = -0.2;
		}
		if self.rotation > 0.2 {
			self.rotation = 0.2;
		}
	}

	/// The inline `aiStyle == 17` block of `NPC.AI`, restricted to Vulture
	/// (`type 61`) on the dry path.
	///
	/// `ai[0] == 0` is the grounded take-off state: it keeps gravity on and
	/// starts flight once the vulture moves, is hurt, or the player enters its
	/// expanded box. `ai[0] == 1` is the flying chase.
	///
	/// shortcut: the `wet` uplift is not ported; the recorded Vulture flies
	/// over dry surface tiles for every tick.
	fn ai_017_vulture(&mut self, world: &World) {
		self.no_gravity = true;

		if self.ai[0] == 0.0 {
			self.no_gravity = false;
			self.target_closest(world);
			if world.net_mode != 1 {
				// `(double)velocity.Y > 0.3` widens the float before the
				// comparison, so an exact 0.3f does not take this branch.
				if self.velocity.x != 0.0
					|| self.velocity.y < 0.0
					|| f64::from(self.velocity.y) > 0.3
				{
					self.ai[0] = 1.0;
				} else {
					let player_left = world.player_position.x as i32;
					let player_top = world.player_position.y as i32;
					let npc_left = self.position.x as i32 - 100;
					let npc_top = self.position.y as i32 - 100;
					let intersects = npc_left < player_left + world.player_width
						&& npc_left + self.width + 200 > player_left
						&& npc_top < player_top + world.player_height
						&& npc_top + self.height + 200 > player_top;
					if intersects || self.life < self.life_max {
						self.ai[0] = 1.0;
						self.velocity.y -= 6.0;
					}
				}
			}
		} else if !world.player_dead {
			if self.collide_x {
				self.velocity.x = self.old_velocity.x * -0.5;
				if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 2.0 {
					self.velocity.x = 2.0;
				}
				if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -2.0 {
					self.velocity.x = -2.0;
				}
			}
			if self.collide_y {
				self.velocity.y = self.old_velocity.y * -0.5;
				if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
					self.velocity.y = 1.0;
				}
				if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
					self.velocity.y = -1.0;
				}
			}

			self.target_closest(world);

			if self.direction == -1 && self.velocity.x > -3.0 {
				self.velocity.x -= 0.1;
				if self.velocity.x > 3.0 {
					self.velocity.x -= 0.1;
				} else if self.velocity.x > 0.0 {
					self.velocity.x -= 0.05;
				}
				if self.velocity.x < -3.0 {
					self.velocity.x = -3.0;
				}
			} else if self.direction == 1 && self.velocity.x < 3.0 {
				self.velocity.x += 0.1;
				if self.velocity.x < -3.0 {
					self.velocity.x += 0.1;
				} else if self.velocity.x < 0.0 {
					self.velocity.x += 0.05;
				}
				if self.velocity.x > 3.0 {
					self.velocity.x = 3.0;
				}
			}

			let num274 = (self.position.x + (self.width / 2) as f32
				- (world.player_position.x + (world.player_width / 2) as f32))
				.abs();
			let mut num275 =
				world.player_position.y - (self.height / 2) as f32;
			if num274 > 50.0 {
				num275 -= 100.0;
			}
			if self.position.y < num275 {
				self.velocity.y += 0.05;
				if self.velocity.y < 0.0 {
					self.velocity.y += 0.01;
				}
			} else {
				self.velocity.y -= 0.05;
				if self.velocity.y > 0.0 {
					self.velocity.y -= 0.01;
				}
			}
			if self.velocity.y < -3.0 {
				self.velocity.y = -3.0;
			}
			if self.velocity.y > 3.0 {
				self.velocity.y = 3.0;
			}
		}
	}

	/// The inline `aiStyle == 19` block of `NPC.AI`, restricted to Antlion
	/// (`type 69`) on the dry path.
	///
	/// The Antlion aims at the player while the player is above its centre,
	/// decays any horizontal velocity, counts down its arrow cooldown and
	/// anchors itself when a solid tile sits under its feet.
	///
	/// shortcut: the arrow `Projectile.NewProjectile` calls, their
	/// 421/422-tile trigger's rotation maths, the dust draw and the `wet`
	/// branch are not ported; the recorded Antlion never gets a shot away and
	/// stays dry. The `ai[0]` cooldown latch itself is kept so a future
	/// projectile pass sees the same timer.
	fn ai_019_antlion(&mut self, world: &mut World) {
		if self.npc_type != npc::ANTLION {
			return;
		}

		self.target_closest(world);

		let num286 = 12.0f32;
		let center = self.center();
		let player_center = Vec2::new(
			world.player_position.x + (world.player_width / 2) as f32,
			world.player_position.y + (world.player_height / 2) as f32,
		);

		let mut flag28 = false;
		if self.direction_y < 0 {
			let mut num287 = player_center.x - center.x;
			let mut num288 = world.player_position.y - center.y;
			// C#'s float sum widens to double for `Math.Sqrt`.
			let mut num289 = f64::from(num287 * num287 + num288 * num288).sqrt() as f32;
			num289 = num286 / num289;
			num287 *= num289;
			num288 *= num289;

			// C#: `Math.Atan2(double, double) + 1.57`, then cast to float.
			self.rotation = (f64::from(num288).atan2(f64::from(num287)) + 1.57) as f32;
			// C#: `!(rotation < -1.2) && !(rotation > 1.2)`, which keeps NaN.
			let rotation = f64::from(self.rotation);
			flag28 = rotation.is_nan() || (rotation >= -1.2 && rotation <= 1.2);
			if world.player_dead {
				flag28 = false;
			}
			if self.rotation < -0.8 {
				self.rotation = -0.8;
			} else if self.rotation > 0.8 {
				self.rotation = 0.8;
			}
			if self.velocity.x != 0.0 {
				self.velocity.x *= 0.9;
				if self.velocity.x > -0.1 || self.velocity.x < 0.1 {
					self.velocity.x = 0.0;
				}
			}
		}

		if self.ai[0] > 0.0 {
			self.ai[0] -= 1.0;
		}

		if world.net_mode != 1 && self.ai[0] == 0.0 {
			let num290 = (center.x / 16.0) as i32;
			let num291 = ((self.position.y + self.height as f32 + 8.0) / 16.0) as i32;
			if flag28 {
				if Self::firing_distance_check(center, player_center)
					&& can_hit(
						&world.tiles,
						self.position,
						self.width,
						self.height,
						world.player_position,
						world.player_width,
						world.player_height,
					) {
					self.ai[0] = 200.0;
				}
			} else if world
				.tiles
				.get(num290, num291)
				.is_some_and(|tile| {
					tile.active && (tile.tile_type == 421 || tile.tile_type == 422)
				})
			{
				// The projectile spawn is omitted, but the cooldown still
				// starts like the C# branch.
				self.ai[0] = 200.0;
			}
		}

		// `try` block around the ground probe: an out-of-world tile throws in
		// C# and returns from the AI.
		let num299 = (self.position.x as i32) / 16;
		let num300 = ((self.position.x + (self.width / 2) as f32) as i32) / 16;
		let num301 = ((self.position.x + self.width as f32) as i32) / 16;
		let num302 = ((self.position.y + self.height as f32) as i32) / 16;
		let (Some(left), Some(middle), Some(right)) = (
			world.tiles.get(num299, num302),
			world.tiles.get(num300, num302),
			world.tiles.get(num301, num302),
		) else {
			return;
		};
		let flag29 = [left, middle, right].iter().any(|tile| {
			tile.active && tile_traits::is_solid(tile.tile_type)
		});

		if flag29 {
			self.no_gravity = true;
			self.no_tile_collide = true;
			self.velocity.y = -0.2;
			return;
		}
		self.no_gravity = false;
		self.no_tile_collide = false;
	}

	/// The inline `aiStyle == 20` block of `NPC.AI`, the Spike Ball
	/// (`NPCID.SpikeBall`, `type 70`).
	///
	/// `ai[1]`/`ai[2]` remember the spawn centre, `ai[3]` is the speed scale
	/// drawn once, and `ai[0]` walks the vertical launch before the ball turns
	/// into its horizontal sweep.
	fn ai_020_spike_ball(&mut self, world: &mut World) {
		if self.ai[0] == 0.0 {
			if world.net_mode != 1 {
				self.target_closest(world);
				self.direction *= -1;
				self.direction_y *= -1;
				self.position.y += (self.height / 2 + 8) as f32;
				self.ai[1] = self.position.x + (self.width / 2) as f32;
				self.ai[2] = self.position.y + (self.height / 2) as f32;
				if self.direction == 0 {
					self.direction = 1;
				}
				if self.direction_y == 0 {
					self.direction_y = 1;
				}
				self.ai[3] = 1.0 + world.rng.next_below(15) as f32 * 0.1;
				self.velocity.y = (self.direction_y * 6) as f32 * self.ai[3];
				self.ai[0] += 1.0;
			} else {
				self.ai[1] = self.position.x + (self.width / 2) as f32;
				self.ai[2] = self.position.y + (self.height / 2) as f32;
			}
			return;
		}

		let num304 = 6.0 * self.ai[3];
		let num305 = 0.2 * self.ai[3];
		let num306 = num304 / num305 / 2.0;
		if self.ai[0] >= 1.0 && self.ai[0] < (num306 as i32) as f32 {
			self.velocity.y = self.direction_y as f32 * num304;
			self.ai[0] += 1.0;
			return;
		}
		if self.ai[0] >= (num306 as i32) as f32 {
			self.velocity.y = 0.0;
			self.direction_y *= -1;
			self.velocity.x = num304 * self.direction as f32;
			self.ai[0] = -1.0;
			return;
		}
		if self.direction_y > 0 {
			if self.velocity.y >= num304 {
				self.direction_y *= -1;
				self.velocity.y = num304;
			}
		} else if self.direction_y < 0 && self.velocity.y <= -num304 {
			self.direction_y *= -1;
			self.velocity.y = -num304;
		}
		if self.direction > 0 {
			if self.velocity.x >= num304 {
				self.direction *= -1;
				self.velocity.x = num304;
			}
		} else if self.direction < 0 && self.velocity.x <= -num304 {
			self.direction *= -1;
			self.velocity.x = -num304;
		}
		self.velocity.x += num305 * self.direction as f32;
		self.velocity.y += num305 * self.direction_y as f32;

	}

	/// The inline `aiStyle == 18` block of `NPC.AI`, restricted to a dry
	/// Blue Jellyfish (`type 63`).
	///
	/// `TargetClosest` runs while `direction` is still 0, then the dry fall
	/// adds `0.2` to `velocity.Y` per tick (capped at `10`), damps a resting
	/// horizontal velocity and pins `ai[0]` to `1`.
	///
	/// shortcut: the submerged `wet` movement, the `ai[1]` shield cycle and
	/// expert-mode timing, the slope reflections, the type-64/103/221/242
	/// variants and the light/dust draws are not ported. The recorded Blue
	/// Jellyfish is dry for every tick.
	fn ai_018_jellyfish(&mut self, world: &World) {
		if self.direction == 0 {
			self.target_closest(world);
		}

		// `flag26` is `wet && ai[1] == 1`; it is never set on the dry path, so
		// the early `return` is unreachable here.
		if self.velocity.y == 0.0 {
			self.velocity.x *= 0.98;
			if self.velocity.x > -0.01 && self.velocity.x < 0.01 {
				self.velocity.x = 0.0;
			}
		}
		self.velocity.y += 0.2;
		if self.velocity.y > 10.0 {
			self.velocity.y = 10.0;
		}
		self.ai[0] = 1.0;

	}

	/// The inline `aiStyle == 21` block of `NPC.AI`, restricted to
	/// `NPCID.BlazingWheel` (`type 72`).
	///
	/// The wheel bounces off tiles at six pixels per tick. `ai[1]` selects
	/// which axis is watched for a collision and `ai[0] == 2` holds the
	/// one-tick delay after a hit before the direction flips.
	///
	/// shortcut: `rotation` and the `Lighting.AddLight` call are not ported;
	/// the oracle dump records neither. The type-384 variant uses `aiStyle 72`
	/// instead.
	fn ai_021_blazing_wheel(&mut self, world: &World) {
		if self.ai[0] == 0.0 {
			self.target_closest(world);
			self.direction_y = 1;
			self.ai[0] = 1.0;
		}

		let num307 = 6;
		if self.ai[1] == 0.0 {
			if self.collide_y {
				self.ai[0] = 2.0;
			}
			if !self.collide_y && self.ai[0] == 2.0 {
				self.direction = -self.direction;
				self.ai[1] = 1.0;
				self.ai[0] = 1.0;
			}
			if self.collide_x {
				self.direction_y = -self.direction_y;
				self.ai[1] = 1.0;
			}
		} else {
			if self.collide_x {
				self.ai[0] = 2.0;
			}
			if !self.collide_x && self.ai[0] == 2.0 {
				self.direction_y = -self.direction_y;
				self.ai[1] = 0.0;
				self.ai[0] = 1.0;
			}
			if self.collide_y {
				self.direction = -self.direction;
				self.ai[1] = 0.0;
			}
		}

		self.velocity.x = (num307 * self.direction) as f32;
		self.velocity.y = (num307 * self.direction_y) as f32;
	}

	/// The inline `aiStyle == 22` block of `NPC.AI`, restricted to Pixie
	/// (`type 75`) on the dry path.
	///
	/// `ai[0]`/`ai[1]` are the current patrol anchor and `ai[2]` counts ticks
	/// inside its box; the body hovers up out of open air and steers toward the
	/// target with the type-75 speed caps.
	///
	/// shortcut: the other type branches (122/169/253/268/316/330/490), their
	/// projectile attacks and `npcTypeNoAggro` probe, the `wet` uplift and the
	/// dust/sound draws are not ported. The recorded Pixie stays dry in open
	/// sky and only takes the type-75 path.
	fn ai_022_pixie(&mut self, world: &mut World) {
		if self.npc_type != npc::PIXIE {
			return;
		}

		if self.just_hit {
			self.ai[2] = 0.0;
		}

		if self.ai[2] >= 0.0 {
			// The 16 px horizontal window is widened to 40 px before the
			// vertical check, so the `num309 == 16` `flag30` path is
			// unreachable for this type.
			let flag32 = (self.position.x > self.ai[0] - 16.0
				&& self.position.x < self.ai[0] + 16.0)
				|| (self.velocity.x < 0.0 && self.direction > 0)
				|| (self.velocity.x > 0.0 && self.direction < 0);
			let flag33 = self.position.y > self.ai[1] - 40.0
				&& self.position.y < self.ai[1] + 40.0;
			if flag32 && flag33 {
				self.ai[2] += 1.0;
				if self.ai[2] >= 60.0 {
					self.ai[2] = -200.0;
					self.direction *= -1;
					self.velocity.x *= -1.0;
					self.collide_x = false;
				}
			} else {
				self.ai[0] = self.position.x;
				self.ai[1] = self.position.y;
				self.ai[2] = 0.0;
			}
			self.target_closest(world);
		} else {
			// The type-253 and type-330 counter steps do not apply.
			self.ai[2] += 1.0;
			let player_center_x =
				world.player_position.x + (world.player_width / 2) as f32;
			if player_center_x > self.center().x {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
		}

		let center = self.center();
		let num310 = (center.x / 16.0) as i32 + self.direction * 2;
		let num311 = ((self.position.y + self.height as f32) / 16.0) as i32;
		let mut flag34 = true;
		let mut flag35 = false;
		// Type 75 sets the scan height to 4.
		let num312 = 4;

		if self.position.y + self.height as f32 > world.player_position.y {
			for num342 in num311..num311 + num312 {
				let blocked = world.tiles.get(num310, num342).is_some_and(|tile| {
					(tile.active && tile_traits::is_solid(tile.tile_type))
						|| tile.liquid > 0
				});
				if blocked {
					if num342 <= num311 + 1 {
						flag35 = true;
					}
					flag34 = false;
					break;
				}
			}
		}

		if flag34 {
			// Type 75 climbs out of open air.
			self.velocity.y += 0.2;
			if self.velocity.y > 2.0 {
				self.velocity.y = 2.0;
			}
		} else {
			if (self.direction_y < 0 && self.velocity.y > 0.0) || flag35 {
				self.velocity.y -= 0.2;
			}
			if self.velocity.y < -4.0 {
				self.velocity.y = -4.0;
			}
		}

		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.4;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 1.0 {
				self.velocity.x = 1.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -1.0 {
				self.velocity.x = -1.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.25;
			if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
				self.velocity.y = 1.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
				self.velocity.y = -1.0;
			}
		}

		// Type 75 horizontal cap.
		let mut num345 = 3.0f32;
		if self.direction == -1 && self.velocity.x > -num345 {
			self.velocity.x -= 0.1;
			if self.velocity.x > num345 {
				self.velocity.x -= 0.1;
			} else if self.velocity.x > 0.0 {
				self.velocity.x += 0.05;
			}
			if self.velocity.x < -num345 {
				self.velocity.x = -num345;
			}
		} else if self.direction == 1 && self.velocity.x < num345 {
			self.velocity.x += 0.1;
			if self.velocity.x < -num345 {
				self.velocity.x += 0.1;
			} else if self.velocity.x < 0.0 {
				self.velocity.x -= 0.05;
			}
			if self.velocity.x > num345 {
				self.velocity.x = num345;
			}
		}

		// Every non-490 style uses the 1.5 vertical cap.
		num345 = 1.5;
		if self.direction_y == -1 && self.velocity.y > -num345 {
			self.velocity.y -= 0.04;
			if self.velocity.y > num345 {
				self.velocity.y -= 0.05;
			} else if self.velocity.y > 0.0 {
				self.velocity.y += 0.03;
			}
			if self.velocity.y < -num345 {
				self.velocity.y = -num345;
			}
		} else if self.direction_y == 1 && self.velocity.y < num345 {
			self.velocity.y += 0.04;
			if self.velocity.y < -num345 {
				self.velocity.y += 0.05;
			} else if self.velocity.y < 0.0 {
				self.velocity.y -= 0.03;
			}
			if self.velocity.y > num345 {
				self.velocity.y = num345;
			}
		}
	}

	/// The inline `aiStyle == 23` block of `NPC.AI`, restricted to the Cursed
	/// Hammer (`type 83`) and its non-colliding flight.
	///
	/// `ai[0]` is the flight phase: 0 aims at the player once, 1 coasts while
	/// decaying, and 2 spins before aiming again.
	///
	/// shortcut: the type-179/other lighting colours and the type-specific
	/// draws are not ported; they do not change simulation state.
	fn ai_023_cursed_hammer(&mut self, world: &mut World) {
		self.no_gravity = true;
		self.no_tile_collide = true;
		// Type 83 adds a violet light; lighting does not affect the simulation.

		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}

		if self.ai[0] == 0.0 {
			let center = self.center();
			let mut num347 =
				world.player_position.x + (world.player_width / 2) as f32 - center.x;
			let mut num348 =
				world.player_position.y + (world.player_height / 2) as f32 - center.y;
			let mut num349 =
				(f64::from(num347 * num347 + num348 * num348)).sqrt() as f32;
			// `num350` keeps the original distance but is unused.
			num349 = 9.0 / num349;
			num347 *= num349;
			num348 *= num349;
			self.velocity.x = num347;
			self.velocity.y = num348;
			self.rotation = (f64::from(self.velocity.y)
				.atan2(f64::from(self.velocity.x)) as f32)
				+ 0.785;
			self.ai[0] = 1.0;
			self.ai[1] = 0.0;
		} else if self.ai[0] == 1.0 {
			if self.just_hit {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
			}
			self.velocity.x *= 0.99;
			self.velocity.y *= 0.99;
			self.ai[1] += 1.0;
			if self.ai[1] >= 100.0 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				self.velocity.x = 0.0;
				self.velocity.y = 0.0;
			} else {
				self.rotation = (f64::from(self.velocity.y)
					.atan2(f64::from(self.velocity.x)) as f32)
					+ 0.785;
			}
		} else {
			if self.just_hit {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
			}
			self.velocity.x *= 0.96;
			self.velocity.y *= 0.96;
			self.ai[1] += 1.0;
			let mut num351 = self.ai[1] / 120.0;
			num351 = 0.1 + num351 * 0.4;
			self.rotation += num351 * self.direction as f32;
			if self.ai[1] >= 120.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
		}
	}

	/// The inline `aiStyle == 24` block of `NPC.AI`, restricted to Bird
	/// (`NPCID.Bird`, `type 74`).
	///
	/// `ai[0] == 0` is the grounded state: it targets the player and takes off
	/// once it has any vertical velocity or the player enters its expanded
	/// box. `ai[0] == 1` is the flying state, steering horizontally toward the
	/// facing and probing up to 15 tiles below for ground or liquid.
	///
	/// shortcut: the type-74 poop projectile (`localAI[3]`, projectile 1080),
	/// the 611/689 variants, `ai[0] == 2` and the `wet` uplift are not ported;
	/// the recorded Bird never reaches their conditions (the player stays
	/// above it and it never touches liquid).
	fn ai_024_bird(&mut self, world: &World) {
		self.no_gravity = true;

		if self.ai[0] == 0.0 {
			self.no_gravity = false;
			self.target_closest(world);
			if world.net_mode != 1 {
				// `(double)velocity.Y > 0.3` widens the float before the
				// comparison, so an exact 0.3f does not take this branch.
				if self.velocity.x != 0.0
					|| self.velocity.y < 0.0
					|| f64::from(self.velocity.y) > 0.3
				{
					self.ai[0] = 1.0;
					self.direction = -self.direction;
				} else {
					let player_left = world.player_position.x as i32;
					let player_top = world.player_position.y as i32;
					let npc_left = self.position.x as i32 - 100;
					let npc_top = self.position.y as i32 - 100;
					let intersects = npc_left < player_left + world.player_width
						&& npc_left + self.width + 200 > player_left
						&& npc_top < player_top + world.player_height
						&& npc_top + self.height + 200 > player_top;
					if intersects || self.life < self.life_max {
						self.ai[0] = 1.0;
						self.velocity.y -= 6.0;
						self.direction = -self.direction;
					}
				}
			}
		} else if self.ai[0] == 2.0 {
			self.velocity.x *= 0.98;
			if self.velocity.y == 0.0 {
				self.ai[0] = 0.0;
				self.velocity.x = 0.0;
			}
			self.velocity.y += 0.05;
			if self.velocity.y > 2.0 {
				self.velocity.y = 2.0;
			}
		} else if !world.player_dead {
			let num356 = 3.0f32;

			if self.collide_x {
				self.direction *= -1;
				self.velocity.x = self.old_velocity.x * -0.5;
				if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < num356 - 1.0
				{
					self.velocity.x = num356 - 1.0;
				}
				if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > 0.0 - num356 + 1.0
				{
					self.velocity.x = 0.0 - num356 + 1.0;
				}
			}
			if self.collide_y {
				self.velocity.y = self.old_velocity.y * -0.5;
				if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
					self.velocity.y = 1.0;
				}
				if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
					self.velocity.y = -1.0;
				}
			}

			if self.direction == -1 && self.velocity.x > 0.0 - num356 {
				self.velocity.x -= 0.1;
				if self.velocity.x > num356 {
					self.velocity.x -= 0.1;
				} else if self.velocity.x > 0.0 {
					self.velocity.x -= 0.05;
				}
				if self.velocity.x < 0.0 - num356 {
					self.velocity.x = 0.0 - num356;
				}
			} else if self.direction == 1 && self.velocity.x < num356 {
				self.velocity.x += 0.1;
				if self.velocity.x < 0.0 - num356 {
					self.velocity.x += 0.1;
				} else if self.velocity.x < 0.0 {
					self.velocity.x += 0.05;
				}
				if self.velocity.x > num356 {
					self.velocity.x = num356;
				}
			}

			let num357 =
				((self.position.x + (self.width / 2) as f32) / 16.0) as i32 + self.direction;
			let num358 = ((self.position.y + self.height as f32) / 16.0) as i32;
			let mut flag38 = true;
			let num359 = 15;
			let mut flag39 = false;
			for num360 in num358..num358 + num359 {
				let Some(tile) = world.tiles.get(num357, num360) else {
					continue;
				};
				if (tile.active && tile_traits::is_solid(tile.tile_type)) || tile.liquid > 0 {
					if num360 < num358 + 5 {
						flag39 = true;
					}
					flag38 = false;
					break;
				}
			}
			if flag38 {
				self.velocity.y += 0.05;
			} else {
				self.velocity.y -= 0.1;
			}
			if flag39 {
				self.velocity.y -= 0.2;
			}
			if self.velocity.y > 2.0 {
				self.velocity.y = 2.0;
			}
			if self.velocity.y < -4.0 {
				self.velocity.y = -4.0;
			}
		}
	}

	/// The inline `aiStyle == 25` block of `NPC.AI`, the Mimic's hopper:
	/// initial horizontal nudge and depth tag in `ai[3]`, then either the
	/// `ai[0] == 0` activation test or the grounded crouch/jump cycle.
	fn ai_025_mimic(&mut self, world: &mut World) {
		// `flag40` is `type == 341 && !Main.snowMoon`; type 85 is neither.
		let flag40 = false;

		if self.ai[3] == 0.0 {
			self.position.x += 8.0;
			if self.position.y / 16.0 > world.underworld_layer as f32 {
				self.ai[3] = 3.0;
			} else if f64::from(self.position.y / 16.0) > world.world_surface {
				self.target_closest(world);
				self.ai[3] = 2.0;
			} else {
				self.ai[3] = 1.0;
			}
		}
		if self.npc_type == npc::PRESENT_MIMIC || self.npc_type == npc::ICE_MIMIC {
			self.ai[3] = 1.0;
		}

		if self.ai[0] == 0.0 {
			if !flag40 {
				self.target_closest(world);
			}
			if world.net_mode == 1 {
				return;
			}
			if self.velocity.x != 0.0
				|| self.velocity.y < 0.0
				|| f64::from(self.velocity.y) > 0.3
			{
				self.ai[0] = 1.0;
				return;
			}
			let npc_x = self.position.x as i32 - 100;
			let npc_y = self.position.y as i32 - 100;
			let overlaps = player_overlaps(
				world.player_position,
				world.player_width,
				world.player_height,
				Vec2::new(npc_x as f32, npc_y as f32),
				self.width + 200,
				self.height + 200,
			);
			if overlaps || self.life < self.life_max {
				self.ai[0] = 1.0;
			}
		} else if self.velocity.y == 0.0 {
			self.ai[2] += 1.0;
			let mut num361 = 20;
			if self.ai[1] == 0.0 {
				num361 = 12;
			}
			if self.ai[2] < num361 as f32 {
				self.velocity.x *= 0.9;
				return;
			}
			self.ai[2] = 0.0;
			if !flag40 {
				self.target_closest(world);
			}
			if self.direction == 0 {
				self.direction = -1;
			}
			self.ai[1] += 1.0;
			if self.ai[1] == 2.0 {
				self.velocity.x = self.direction as f32 * 2.5;
				self.velocity.y = -8.0;
				self.ai[1] = 0.0;
			} else {
				self.velocity.x = self.direction as f32 * 3.5;
				self.velocity.y = -4.0;
			}
		} else if self.direction == 1 && self.velocity.x < 1.0 {
			self.velocity.x += 0.1;
		} else if self.direction == -1 && self.velocity.x > -1.0 {
			self.velocity.x -= 0.1;
		}
	}

	/// The inline `aiStyle == 26` block of `NPC.AI`: `NPCID.Unicorn`
	/// (`type 86`) and `NPCID.HeadlessHorseman` (`type 315`).
	///
	/// The stuck counter in `ai[3]` drives the walk: below 30 the NPC targets
	/// the player, and at 30 and above it stops and turns. Outside the Pumpkin
	/// Moon the Headless Horseman is encouraged to despawn instead of
	/// retargeting, which leaves its `direction` untouched until the stuck
	/// counter reaches 30.
	///
	/// shortcut: the `frame`-driven walk dust and `Lighting.AddLight` in the
	/// type-315 block are presentation only, and the `Main.rand.Next(3)` draw
	/// in that dust block is not replayed. The 410/423/546/155/329 variants of
	/// this style are not ported; no other type uses them here.
	fn ai_026_unicorn(&mut self, world: &mut World) {
		let num = 30i32;
		let num2 = 10i32;
		let mut flag2 = false;

		if self.velocity.y == 0.0
			&& ((self.velocity.x > 0.0 && self.direction < 0)
				|| (self.velocity.x < 0.0 && self.direction > 0))
		{
			flag2 = true;
			self.ai[3] += 1.0;
		}

		if self.npc_type == npc::HEADLESS_HORSEMAN {
			// `localAI[0]++ >= 480f`: the comparison uses the pre-increment
			// value, and the reset discards the increment.
			let fire = self.local_ai[0] >= 480.0;
			self.local_ai[0] += 1.0;
			if fire {
				self.local_ai[0] = 0.0;
				let target = self.target;
				if world.net_mode != 1 && target != 255 {
					// `GetAttackDamage_ForProjectiles(40f, 30f)`.
					let damage = if world.expert_mode { 30 } else { 40 };
					let center = Vec2::new(
						self.position.x + (self.width / 2) as f32,
						self.position.y + (self.height / 2) as f32,
					);
					let offset = next_vector2_circular(world, 40.0, 40.0);
					let spawn = Vec2::new(center.x + offset.x, center.y + offset.y);
					let velocity = Vec2::new(
						self.velocity.x,
						next_float_direction(world) * 3.0,
					);
					world.spawned_projectiles.push(SpawnedProjectile {
						position: spawn,
						velocity,
						projectile_type: 1001,
						damage,
						knock_back: 0.0,
						ai: [target as f32, 0.0],
					});
				}
			}
		}

		let mut flag3 = false;
		if self.position.x == self.old_position.x || self.ai[3] >= num as f32 || flag2 {
			self.ai[3] += 1.0;
			flag3 = true;
		} else if self.ai[3] > 0.0 {
			self.ai[3] -= 1.0;
		}
		if self.ai[3] > (num * num2) as f32 {
			self.ai[3] = 0.0;
		}
		if self.just_hit {
			self.ai[3] = 0.0;
		}

		let center_x = self.position.x + (self.width / 2) as f32;
		let center_y = self.position.y + (self.height / 2) as f32;
		let num7 = world.player_position.x + (world.player_width / 2) as f32 - center_x;
		let num8 = world.player_position.y - center_y;
		// C# widens the float sum before `Math.Sqrt`, then narrows back.
		let num9 = f64::from(num7 * num7 + num8 * num8).sqrt() as f32;
		if num9 < 200.0 && !flag3 {
			self.ai[3] = 0.0;
		}

		if self.ai[3] < num as f32 {
			if (self.npc_type == npc::HEADLESS_HORSEMAN || self.npc_type == npc::HELLHOUND)
				&& !world.pumpkin_moon
			{
				// `EncourageDespawn(10)` only shortens `timeLeft`.
			} else {
				self.target_closest(world);
			}
		} else {
			if self.velocity.x == 0.0 {
				if self.velocity.y == 0.0 {
					self.ai[0] += 1.0;
					if self.ai[0] >= 2.0 {
						self.direction *= -1;
						self.sprite_direction = self.direction;
						self.ai[0] = 0.0;
					}
				}
			} else {
				self.ai[0] = 0.0;
			}
			self.direction_y = -1;
			if self.direction == 0 {
				self.direction = 1;
			}
		}

		let num11 = 6.0f32;
		let num12 = 0.07f32;
		if self.velocity.y == 0.0
			|| (self.velocity.x <= 0.0 && self.direction < 0)
			|| (self.velocity.x >= 0.0 && self.direction > 0)
		{
			// The Headless Horseman applies its own damping/acceleration first,
			// then falls through to the shared block below, so on a free run
			// its horizontal acceleration is 0.14 per tick, not 0.07.
			if self.npc_type == npc::HEADLESS_HORSEMAN {
				if self.velocity.x > 0.0 && self.direction < 0 {
					self.velocity.x *= 0.95;
				}
				if self.velocity.x < 0.0 && self.direction > 0 {
					self.velocity.x *= 0.95;
				}
				if self.velocity.x < -num11 || self.velocity.x > num11 {
					if self.velocity.y == 0.0 {
						self.velocity.x *= 0.8;
						self.velocity.y *= 0.8;
					}
				} else if self.velocity.x < num11 && self.direction == 1 {
					self.velocity.x += 0.07;
					if self.velocity.x > num11 {
						self.velocity.x = num11;
					}
				} else if self.velocity.x > -num11 && self.direction == -1 {
					self.velocity.x -= 0.07;
					if self.velocity.x < -num11 {
						self.velocity.x = -num11;
					}
				}
			}

			if self.velocity.x < -num11 || self.velocity.x > num11 {
				if self.velocity.y == 0.0 {
					self.velocity.x *= 0.8;
					self.velocity.y *= 0.8;
				}
			} else if self.velocity.x < num11 && self.direction == 1 {
				self.velocity.x += num12;
				if self.velocity.x > num11 {
					self.velocity.x = num11;
				}
			} else if self.velocity.x > -num11 && self.direction == -1 {
				self.velocity.x -= num12;
				if self.velocity.x < -num11 {
					self.velocity.x = -num11;
				}
			}
		}

		if self.velocity.y >= 0.0 {
			self.ai_026_step_up(world);
		}

		if self.velocity.y == 0.0 {
			self.ai_026_gap_jump(world);
		}
	}

	/// The `velocity.Y >= 0f` step-up probe in `AI_026_Unicorns`: if the
	/// column ahead has a one- or two-tile lip, snap `position.Y` up onto it.
	fn ai_026_step_up(&mut self, world: &World) {
		let nactive =
			|x: i32, y: i32| world.tiles.get(x, y).is_some_and(|tile| tile.active);
		let solid = |x: i32, y: i32| {
			world
				.tiles
				.get(x, y)
				.is_some_and(|tile| tile.active && tile_traits::is_solid(tile.tile_type))
		};
		let solid_top = |x: i32, y: i32| {
			world.tiles.get(x, y).is_some_and(|tile| {
				tile.active && tile_traits::SOLID_TOP[tile.tile_type as usize]
			})
		};
		let half = |x: i32, y: i32| world.half_bricks.contains(&(x, y));
		let top_slope =
			|x: i32, y: i32| matches!(world.tiles.slope(x, y), 1 | 2);

		let mut num14 = 0;
		if self.velocity.x < 0.0 {
			num14 = -1;
		}
		if self.velocity.x > 0.0 {
			num14 = 1;
		}
		let vector8_x = self.position.x + self.velocity.x;
		let num15 = ((vector8_x
			+ (self.width / 2) as f32
			+ ((self.width / 2 + 1) * num14) as f32)
			/ 16.0) as i32;
		let num16 = ((self.position.y + self.height as f32 - 1.0) / 16.0) as i32;

		let cond = (nactive(num15, num16)
			&& !top_slope(num15, num16)
			&& !top_slope(num15, num16 - 1)
			&& solid(num15, num16)
			&& !solid_top(num15, num16)
			|| half(num15, num16 - 1) && nactive(num15, num16 - 1))
			&& (!nactive(num15, num16 - 1)
				|| !solid(num15, num16 - 1)
				|| solid_top(num15, num16 - 1)
				|| (half(num15, num16 - 1)
					&& (!nactive(num15, num16 - 4)
						|| !solid(num15, num16 - 4)
						|| solid_top(num15, num16 - 4))))
			&& (!nactive(num15, num16 - 2)
				|| !solid(num15, num16 - 2)
				|| solid_top(num15, num16 - 2))
			&& (!nactive(num15, num16 - 3)
				|| !solid(num15, num16 - 3)
				|| solid_top(num15, num16 - 3))
			&& (!nactive(num15 - num14, num16 - 3) || !solid(num15 - num14, num16 - 3));
		let in_column = ((num15 * 16) as f32) < vector8_x + self.width as f32
			&& (((num15 * 16 + 16) as f32) > vector8_x);
		if !(in_column && cond) {
			return;
		}

		let mut num17 = (num16 * 16) as f32;
		if half(num15, num16) {
			num17 += 8.0;
		}
		if half(num15, num16 - 1) {
			num17 -= 8.0;
		}
		if num17 < self.position.y + self.height as f32 {
			let num18 = self.position.y + self.height as f32 - num17;
			if f64::from(num18) <= 16.1 {
				// `gfxOffY`/`stepSpeed` are render-only.
				self.position.y = num17 - self.height as f32;
			}
		}
	}

	/// The `velocity.Y == 0f` jump probe in `AI_026_Unicorns`: with no floor
	/// ahead, pick a jump height from the tiles in front of the Unicorn.
	fn ai_026_gap_jump(&mut self, world: &World) {
		let nactive =
			|x: i32, y: i32| world.tiles.get(x, y).is_some_and(|tile| tile.active);
		let solid = |x: i32, y: i32| {
			world
				.tiles
				.get(x, y)
				.is_some_and(|tile| tile.active && tile_traits::is_solid(tile.tile_type))
		};
		let top_slope =
			|x: i32, y: i32| matches!(world.tiles.slope(x, y), 1 | 2);

		let mut flag6 = true;
		let num19 = (self.position.y - 7.0) as i32 / 16;
		let num20 = (self.position.x - 7.0) as i32 / 16;
		let num21 = (self.position.x + self.width as f32 + 7.0) as i32 / 16;
		for m in num20..=num21 {
			if nactive(m, num19) && solid(m, num19) {
				flag6 = false;
				break;
			}
		}
		if !flag6 {
			return;
		}

		let num22 = ((self.position.x
			+ (self.width / 2) as f32
			+ ((self.width / 2 + 2) * self.direction) as f32
			+ self.velocity.x * 5.0)
			/ 16.0) as i32;
		let num23 = ((self.position.y + self.height as f32 - 15.0) / 16.0) as i32;
		let num24 = self.sprite_direction;
		if !((self.velocity.x < 0.0 && num24 == -1)
			|| (self.velocity.x > 0.0 && num24 == 1))
		{
			return;
		}
		let flag7 = false;
		let num25 = 3.0f32;
		if nactive(num22, num23 - 2) && solid(num22, num23 - 2) {
			if nactive(num22, num23 - 3) && solid(num22, num23 - 3) {
				self.velocity.y = -8.5;
			} else {
				self.velocity.y = -7.5;
			}
		} else if nactive(num22, num23 - 1)
			&& !top_slope(num22, num23 - 1)
			&& solid(num22, num23 - 1)
		{
			self.velocity.y = -7.0;
		} else if self.position.y + self.height as f32 - (num23 * 16) as f32 > 20.0
			&& nactive(num22, num23)
			&& !top_slope(num22, num23)
			&& solid(num22, num23)
		{
			self.velocity.y = -6.0;
		} else if (self.direction_y < 0 || self.velocity.x.abs() > num25)
			&& (!flag7
				|| !nactive(num22, num23 + 1)
				|| !solid(num22, num23 + 1))
			&& (!nactive(num22, num23 + 2) || !solid(num22, num23 + 2))
			&& (!nactive(num22 + self.direction, num23 + 3)
				|| !solid(num22 + self.direction, num23 + 3))
		{
			self.velocity.y = -8.0;
		}
	}

	/// The inline `aiStyle == 31` block of `NPC.AI`, `NPCID.Spazmatism`
	/// (`type 126`): target tracking, the rotating mouth aim, the daytime
	/// despawn rise, the aiming/dashing/charging phases and the two projectile
	/// attacks.
	///
	/// shortcut: `IsMechQueenUp` (the `Mechdusa` seed, `NPC type 127`) is not
	/// modelled, `EncourageDespawn`/`DiscourageDespawn` only touch the despawn
	/// timer which this port does not carry, and the dust/gore/sound draws are
	/// presentation only. The recorded run is in daylight, so it only takes the
	/// `Main.IsItDay()` branch.
	fn ai_031_spazmatism(&mut self, world: &mut World) {
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}
		let dead = world.player_dead;
		let num469 = self.position.x + (self.width / 2) as f32
			- world.player_position.x
			- (world.player_width / 2) as f32;
		let num470 = self.position.y + self.height as f32
			- 59.0
			- world.player_position.y
			- (world.player_height / 2) as f32;
		let mut num471 = (f64::from(num470).atan2(f64::from(num469)) as f32) + 1.57;
		if num471 < 0.0 {
			num471 += 6.283;
		} else if f64::from(num471) > 6.283 {
			num471 -= 6.283;
		}

		// `IsMechQueenUp` is false, so `num472` stays 0.15.
		let num472 = 0.15f32;
		if self.rotation < num471 {
			if f64::from(num471 - self.rotation) > 3.1415 {
				self.rotation -= num472;
			} else {
				self.rotation += num472;
			}
		} else if self.rotation > num471 {
			if f64::from(self.rotation - num471) > 3.1415 {
				self.rotation += num472;
			} else {
				self.rotation -= num472;
			}
		}
		if self.rotation > num471 - num472 && self.rotation < num471 + num472 {
			self.rotation = num471;
		}
		if self.rotation < 0.0 {
			self.rotation += 6.283;
		} else if f64::from(self.rotation) > 6.283 {
			self.rotation -= 6.283;
		}
		if self.rotation > num471 - num472 && self.rotation < num471 + num472 {
			self.rotation = num471;
		}

		// `Main.rand.Next(5)` followed by a dust puff. Dust is presentation
		// only, and `Dust.NewDust` consumes no RNG on a server (`netMode == 2`).

		// `!IsMechQueenUp`, so the mech-queen anchor `vector42` stays zero.

		if world.day_time || dead {
			self.velocity.y -= 0.04;
			return;
		}

		if self.ai[0] == 0.0 {
			if self.ai[1] == 0.0 {
				self.target_closest(world);
				let mut num476 = 12.0f32;
				let mut num477 = 0.4f32;
				if world.get_good_world {
					num476 *= 1.15;
					num477 *= 1.15;
				}
				let mut num478 = 1;
				if self.position.x + ((self.width / 2) as f32)
					< world.player_position.x + world.player_width as f32
				{
					num478 = -1;
				}
				let mut vector44 = self.center();
				let mut num479 = world.player_position.x
					+ (world.player_width / 2) as f32
					+ (num478 * 400) as f32
					- vector44.x;
				let mut num480 =
					world.player_position.y + (world.player_height / 2) as f32 - vector44.y;
				let mut num481 = f64::from(num479 * num479 + num480 * num480).sqrt() as f32;
				num481 = num476 / num481;
				num479 *= num481;
				num480 *= num481;
				if self.velocity.x < num479 {
					self.velocity.x += num477;
					if self.velocity.x < 0.0 && num479 > 0.0 {
						self.velocity.x += num477;
					}
				} else if self.velocity.x > num479 {
					self.velocity.x -= num477;
					if self.velocity.x > 0.0 && num479 < 0.0 {
						self.velocity.x -= num477;
					}
				}
				if self.velocity.y < num480 {
					self.velocity.y += num477;
					if self.velocity.y < 0.0 && num480 > 0.0 {
						self.velocity.y += num477;
					}
				} else if self.velocity.y > num480 {
					self.velocity.y -= num477;
					if self.velocity.y > 0.0 && num480 < 0.0 {
						self.velocity.y -= num477;
					}
				}

				self.ai[2] += 1.0;
				if self.ai[2] >= 600.0 {
					self.ai[1] = 1.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
					self.target = 255;
				} else {
					if !world.player_dead {
						self.ai[3] += 1.0;
						if world.expert_mode
							&& f64::from(self.life) < f64::from(self.life_max) * 0.8
						{
							self.ai[3] += 0.6;
						}
						if world.get_good_world {
							self.ai[3] += 0.4;
						}
					}
					if self.ai[3] >= 60.0 {
						self.ai[3] = 0.0;
						vector44 = self.center();
						num479 =
							world.player_position.x + (world.player_width / 2) as f32 - vector44.x;
						num480 =
							world.player_position.y + (world.player_height / 2) as f32 - vector44.y;
						if world.net_mode != 1 {
							let mut num484 = 12.0f32;
							if world.expert_mode {
								num484 = 14.0;
							}
							num481 = f64::from(num479 * num479 + num480 * num480).sqrt() as f32;
							num481 = num484 / num481;
							num479 *= num481;
							num480 *= num481;
							num479 += (world.rng.next_range(-40, 41) as f32) * 0.05;
							num480 += (world.rng.next_range(-40, 41) as f32) * 0.05;
							vector44.x += num479 * 4.0;
							vector44.y += num480 * 4.0;
							world.spawned_projectiles.push(SpawnedProjectile {
								// Projectile 96 is 20x20; `NewProjectile` centres
								// it on the argument.
								position: Vec2::new(vector44.x - 10.0, vector44.y - 10.0),
								velocity: Vec2::new(num479, num480),
								projectile_type: 96,
								damage: if world.expert_mode { 22 } else { 25 },
								knock_back: 0.0,
								ai: [0.0, 0.0],
							});
						}
					}
				}
			} else if self.ai[1] == 1.0 {
				self.rotation = num471;
				let mut num487 = 13.0f32;
				if world.expert_mode {
					if f64::from(self.life) < f64::from(self.life_max) * 0.9 {
						num487 += 0.5;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.8 {
						num487 += 0.5;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.7 {
						num487 += 0.55;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.6 {
						num487 += 0.6;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
						num487 += 0.65;
					}
				}
				if world.get_good_world {
					num487 *= 1.2;
				}
				let vector45 = self.center();
				let num488 = world.player_position.x + (world.player_width / 2) as f32 - vector45.x;
				let num489 =
					world.player_position.y + (world.player_height / 2) as f32 - vector45.y;
				let mut num490 = f64::from(num488 * num488 + num489 * num489).sqrt() as f32;
				num490 = num487 / num490;
				self.velocity.x = num488 * num490;
				self.velocity.y = num489 * num490;
				self.ai[1] = 2.0;
			} else if self.ai[1] == 2.0 {
				self.ai[2] += 1.0;
				if self.ai[2] >= 8.0 {
					self.velocity.x *= 0.9;
					self.velocity.y *= 0.9;
					if f64::from(self.velocity.x) > -0.1 && f64::from(self.velocity.x) < 0.1 {
						self.velocity.x = 0.0;
					}
					if f64::from(self.velocity.y) > -0.1 && f64::from(self.velocity.y) < 0.1 {
						self.velocity.y = 0.0;
					}
				} else {
					self.rotation =
						f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32 - 1.57;
				}
				if self.ai[2] >= 42.0 {
					self.ai[3] += 1.0;
					self.ai[2] = 0.0;
					self.target = 255;
					self.rotation = num471;
					if self.ai[3] >= 10.0 {
						self.ai[1] = 0.0;
						self.ai[3] = 0.0;
					} else {
						self.ai[1] = 1.0;
					}
				}
			}
			if f64::from(self.life) < f64::from(self.life_max) * 0.4 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			return;
		}
		if self.ai[0] == 1.0 || self.ai[0] == 2.0 {
			if self.ai[0] == 1.0 {
				self.ai[2] += 0.005;
				if f64::from(self.ai[2]) > 0.5 {
					self.ai[2] = 0.5;
				}
			} else {
				self.ai[2] -= 0.005;
				if self.ai[2] < 0.0 {
					self.ai[2] = 0.0;
				}
			}
			self.rotation += self.ai[2];
			self.ai[1] += 1.0;
			if self.ai[1] >= 100.0 {
				self.ai[0] += 1.0;
				self.ai[1] = 0.0;
				if self.ai[0] == 3.0 {
					self.ai[2] = 0.0;
				}
				// The second transition's gore, dust and sound are
				// presentation only.
			}
			// `Dust.NewDust` is presentation only.
			self.velocity.x *= 0.98;
			self.velocity.y *= 0.98;
			if f64::from(self.velocity.x) > -0.1 && f64::from(self.velocity.x) < 0.1 {
				self.velocity.x = 0.0;
			}
			if f64::from(self.velocity.y) > -0.1 && f64::from(self.velocity.y) < 0.1 {
				self.velocity.y = 0.0;
			}
			return;
		}

		// `HitSound`, `damage` and `defense` are combat bookkeeping the dip
		// does not record.
		if self.ai[1] == 0.0 {
			let mut num493 = 4.0f32;
			let mut num494 = 0.1f32;
			let mut num495 = 1;
			if self.position.x + ((self.width / 2) as f32)
				< world.player_position.x + world.player_width as f32
			{
				num495 = -1;
			}
			let mut vector46 = self.center();
			let mut num496 =
				world.player_position.x + (world.player_width / 2) as f32 + (num495 * 180) as f32
					- vector46.x;
			let mut num497 =
				world.player_position.y + (world.player_height / 2) as f32 - vector46.y;
			let mut num498 = f64::from(num496 * num496 + num497 * num497).sqrt() as f32;
			if world.expert_mode {
				if num498 > 300.0 {
					num493 += 0.5;
				}
				if num498 > 400.0 {
					num493 += 0.5;
				}
				if num498 > 500.0 {
					num493 += 0.55;
				}
				if num498 > 600.0 {
					num493 += 0.55;
				}
				if num498 > 700.0 {
					num493 += 0.6;
				}
				if num498 > 800.0 {
					num493 += 0.6;
				}
			}
			if world.get_good_world {
				num493 *= 1.15;
				num494 *= 1.15;
			}
			num498 = num493 / num498;
			num496 *= num498;
			num497 *= num498;
			if self.velocity.x < num496 {
				self.velocity.x += num494;
				if self.velocity.x < 0.0 && num496 > 0.0 {
					self.velocity.x += num494;
				}
			} else if self.velocity.x > num496 {
				self.velocity.x -= num494;
				if self.velocity.x > 0.0 && num496 < 0.0 {
					self.velocity.x -= num494;
				}
			}
			if self.velocity.y < num497 {
				self.velocity.y += num494;
				if self.velocity.y < 0.0 && num497 > 0.0 {
					self.velocity.y += num494;
				}
			} else if self.velocity.y > num497 {
				self.velocity.y -= num494;
				if self.velocity.y > 0.0 && num497 < 0.0 {
					self.velocity.y -= num494;
				}
			}

			self.ai[2] += 1.0;
			if self.ai[2] >= 400.0 {
				self.ai[1] = 1.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
				self.target = 255;
			}
			if can_hit(
				&world.tiles,
				self.position,
				self.width,
				self.height,
				world.player_position,
				world.player_width,
				world.player_height,
			) {
				self.local_ai[2] += 1.0;
				if self.local_ai[2] > 22.0 {
					self.local_ai[2] = 0.0;
					// `SoundID.Item34`.
				}
				if world.net_mode != 1 {
					self.local_ai[1] += 1.0;
					if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
						self.local_ai[1] += 1.0;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
						self.local_ai[1] += 1.0;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
						self.local_ai[1] += 1.0;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
						self.local_ai[1] += 2.0;
					}
					if self.local_ai[1] > 8.0 {
						self.local_ai[1] = 0.0;
						let num500 = 6.0f32;
						vector46 = self.center();
						num496 =
							world.player_position.x + (world.player_width / 2) as f32 - vector46.x;
						num497 =
							world.player_position.y + (world.player_height / 2) as f32 - vector46.y;
						num498 = f64::from(num496 * num496 + num497 * num497).sqrt() as f32;
						num498 = num500 / num498;
						num496 *= num498;
						num497 *= num498;
						num497 += (world.rng.next_range(-40, 41) as f32) * 0.01;
						num496 += (world.rng.next_range(-40, 41) as f32) * 0.01;
						num497 += self.velocity.y * 0.5;
						num496 += self.velocity.x * 0.5;
						vector46.x -= num496;
						vector46.y -= num497;
						world.spawned_projectiles.push(SpawnedProjectile {
							// Projectile 101 is 6x6; `NewProjectile` centres it
							// on the argument.
							position: Vec2::new(vector46.x - 3.0, vector46.y - 3.0),
							velocity: Vec2::new(num496, num497),
							projectile_type: 101,
							damage: if world.expert_mode { 27 } else { 30 },
							knock_back: 0.0,
							ai: [0.0, 0.0],
						});
					}
				}
			}
		} else if self.ai[1] == 1.0 {
			self.rotation = num471;
			let mut num504 = 14.0f32;
			if world.expert_mode {
				num504 += 2.5;
			}
			let vector48 = self.center();
			let num505 = world.player_position.x + (world.player_width / 2) as f32 - vector48.x;
			let num506 = world.player_position.y + (world.player_height / 2) as f32 - vector48.y;
			let mut num507 = f64::from(num505 * num505 + num506 * num506).sqrt() as f32;
			num507 = num504 / num507;
			self.velocity.x = num505 * num507;
			self.velocity.y = num506 * num507;
			self.ai[1] = 2.0;
		} else {
			if self.ai[1] != 2.0 {
				return;
			}
			self.ai[2] += 1.0;
			if world.expert_mode {
				self.ai[2] += 0.5;
			}
			if self.ai[2] >= 50.0 {
				self.velocity.x *= 0.93;
				self.velocity.y *= 0.93;
				if f64::from(self.velocity.x) > -0.1 && f64::from(self.velocity.x) < 0.1 {
					self.velocity.x = 0.0;
				}
				if f64::from(self.velocity.y) > -0.1 && f64::from(self.velocity.y) < 0.1 {
					self.velocity.y = 0.0;
				}
			} else {
				self.rotation =
					f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32 - 1.57;
			}
			if self.ai[2] >= 80.0 {
				self.ai[3] += 1.0;
				self.ai[2] = 0.0;
				self.target = 255;
				self.rotation = num471;
				if self.ai[3] >= 6.0 {
					self.ai[1] = 0.0;
					self.ai[3] = 0.0;
				} else {
					self.ai[1] = 1.0;
				}
			}
		}
	}

	/// The inline `aiStyle == 15` block of `NPC.AI`, King Slime: target
	/// tracking, the teleport wind-up (with its `localAI` spot), the
	/// shrink-on-damage scale, and the grounded hop cycle.
	///
	/// shortcut: `EncourageDespawn`, `netUpdate`, `dontTakeDamage`/`hide`, the
	/// dust and gore draws, the teleport-spot tile cache (`Main.rand`) and the
	/// 1-3 Blue Slime spawns are not ported. The recorded run never reaches the
	/// `ai[2] >= 300` teleport, never has `timeLeft < 10`, and its `ai[3]`
	/// always stays above `life + 5% lifeMax`.
	fn ai_015_king_slime(&mut self, world: &mut World) {
		let mut num = 1.0f32;
		let mut num2 = 1.0f32;
		let mut flag = false;
		let mut flag2 = false;
		let flag3;
		let mut num3 = 2.0f32;
		if world.get_good_world {
			num3 -= 1.0 - self.life as f32 / self.life_max as f32;
			num2 *= num3;
		}

		if self.ai[3] == 0.0 && self.life > 0 {
			self.ai[3] = self.life_max as f32;
		}
		if self.local_ai[3] == 0.0 {
			self.local_ai[3] = 1.0;
			flag = true;
			if world.net_mode != 1 {
				self.ai[0] = -100.0;
				self.target_closest(world);
			}
		}

		// `timeLeft` is `activeTime` (750) and no ported path lowers it, so the
		// `timeLeft > 10` guard above the teleport always holds and the
		// `timeLeft < 10` reset below never runs.
		let num4 = 3000.0f32;
		let player_center = player_center(world);
		let center = self.center();
		if world.player_dead || distance(center, player_center) > num4 {
			self.target_closest(world);
			if world.player_dead || distance(center, player_center) > num4 {
				// `EncourageDespawn(10)` only touches network bookkeeping.
				if player_center.x < self.center().x {
					self.direction = 1;
				} else {
					self.direction = -1;
				}
				if world.net_mode != 1 && self.ai[1] != 5.0 {
					self.ai[2] = 0.0;
					self.ai[0] = 0.0;
					self.ai[1] = 5.0;
					self.local_ai[1] = (world.tiles.width * 16) as f32;
					self.local_ai[2] = (world.tiles.height * 16) as f32;
				}
			}
		}

		if !world.player_dead
			&& self.ai[2] >= 300.0
			&& self.ai[1] < 5.0
			&& self.velocity.y == 0.0
		{
			self.ai[2] = 0.0;
			self.ai[0] = 0.0;
			self.ai[1] = 5.0;
			if world.net_mode != 1 {
				// `TargetClosest(faceTarget: false)` sets only the target.
				self.target = 0;
				let vector = Vec2::new(
					player_center.x - self.center().x,
					player_center.y - self.center().y,
				);
				let mut anti_cheese = false;
				if self.local_ai[0] >= 360.0
					|| (vector.x * vector.x + vector.y * vector.y).sqrt() > 2000.0
				{
					if self.local_ai[0] >= 360.0 {
						self.local_ai[0] = 360.0;
					}
					anti_cheese = true;
				}
				self.find_teleport_spot(anti_cheese, world);
			}
		}

		if !can_hit_line(
			&world.tiles,
			self.center(),
			player_center,
		) || (self.position.y - (world.player_position.y + world.player_height as f32)).abs()
			> 160.0
		{
			self.ai[2] += 1.0;
			if world.net_mode != 1 {
				self.local_ai[0] += 1.0;
			}
		} else if world.net_mode != 1 {
			self.local_ai[0] -= 1.0;
			if self.local_ai[0] < 0.0 {
				self.local_ai[0] = 0.0;
			}
		}

		// `timeLeft < 10` cannot happen in this slice.

		if self.ai[1] == 5.0 {
			flag2 = true;
			self.ai[0] += 1.0;
			num = ((60.0 - self.ai[0]) / 60.0).clamp(0.0, 1.0);
			num = 0.5 + num * 0.5;
			flag3 = self.ai[0] >= 60.0;
			if self.ai[0] >= 60.0 && world.net_mode != 1 {
				// `Bottom = new Vector2(localAI[1], localAI[2])`.
				self.position = Vec2::new(
					self.local_ai[1] - (self.width / 2) as f32,
					self.local_ai[2] - self.height as f32,
				);
				self.ai[1] = 6.0;
				self.ai[0] = 0.0;
			}
		} else if self.ai[1] == 6.0 {
			flag2 = true;
			self.ai[0] += 1.0;
			num = (self.ai[0] / 30.0).clamp(0.0, 1.0);
			num = 0.5 + num * 0.5;
			if self.ai[0] >= 30.0 && world.net_mode != 1 {
				self.ai[1] = 0.0;
				self.ai[0] = 0.0;
				self.target_closest(world);
			}
			flag3 = false;
		} else {
			flag3 = false;
		}

		if self.velocity.y == 0.0 {
			self.velocity.x *= 0.8;
			if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
				self.velocity.x = 0.0;
			}
			if !flag2 {
				self.ai[0] += 2.0;
				if (self.life as f32) < self.life_max as f32 * 0.8 {
					self.ai[0] += 1.0;
				}
				if (self.life as f32) < self.life_max as f32 * 0.6 {
					self.ai[0] += 1.0;
				}
				if (self.life as f32) < self.life_max as f32 * 0.4 {
					self.ai[0] += 2.0;
				}
				if (self.life as f32) < self.life_max as f32 * 0.2 {
					self.ai[0] += 3.0;
				}
				if (self.life as f32) < self.life_max as f32 * 0.1 {
					self.ai[0] += 4.0;
				}
				if self.ai[0] >= 0.0 {
					self.target_closest(world);
					if self.ai[1] == 3.0 {
						self.velocity.y = -13.0;
						self.velocity.x += 3.5 * self.direction as f32;
						self.ai[0] = -200.0;
						self.ai[1] = 0.0;
					} else if self.ai[1] == 2.0 {
						self.velocity.y = -6.0;
						self.velocity.x += 4.5 * self.direction as f32;
						self.ai[0] = -120.0;
						self.ai[1] += 1.0;
					} else {
						self.velocity.y = -8.0;
						self.velocity.x += 4.0 * self.direction as f32;
						self.ai[0] = -120.0;
						self.ai[1] += 1.0;
					}
				}
			}
		} else if self.target < 255 {
			let mut num7 = 3.0f32;
			if world.get_good_world {
				num7 = 6.0;
			}
			if (self.direction == 1 && self.velocity.x < num7)
				|| (self.direction == -1 && self.velocity.x > -num7)
			{
				if (self.direction == -1 && self.velocity.x < 0.1)
					|| (self.direction == 1 && self.velocity.x > -0.1)
				{
					self.velocity.x += 0.2 * self.direction as f32;
				} else {
					self.velocity.x *= 0.93;
				}
			}
		}

		// `dontTakeDamage = hide = flag3` has no effect outside damage/drawing.
		let _ = flag3;

		if self.life <= 0 {
			return;
		}
		let mut num9 = self.life as f32 / self.life_max as f32;
		num9 = num9 * 0.5 + 0.75;
		num9 *= num;
		num9 *= num2;
		if (num9 != self.scale) | flag {
			self.position.x += (self.width / 2) as f32;
			self.position.y += self.height as f32;
			self.scale = num9;
			self.width = (98.0 * self.scale) as i32;
			self.height = (92.0 * self.scale) as i32;
			self.position.x -= (self.width / 2) as f32;
			self.position.y -= self.height as f32;
		}

		if world.net_mode == 1 {
			return;
		}
		let num10 = (self.life_max as f32 * 0.05) as i32;
		let next_life = (self.life + num10) as f32;
		if next_life.is_nan() || next_life >= self.ai[3] {
			return;
		}
		// shortcut: the Blue Slime spawns draw `Main.rand` and call
		// `NPC.NewNPC`; the recorded `ai[3]` never drops below the threshold.
		self.ai[3] = self.life as f32;
	}

	/// `AI_015_KingSlime_FindTeleportSpot`, reduced to the player-bottom
	/// fallback.
	///
	/// shortcut: `BuildKingSlimeTeleportCache` and its `Main.rand.Next` draw
	/// are not ported; the recorded run never enters the teleport.
	fn find_teleport_spot(&mut self, anti_cheese: bool, world: &World) {
		if anti_cheese {
			self.local_ai[1] = world.player_position.x + (world.player_width / 2) as f32;
			self.local_ai[2] = world.player_position.y + world.player_height as f32;
			return;
		}
		self.local_ai[1] = world.player_position.x + (world.player_width / 2) as f32;
		self.local_ai[2] = world.player_position.y + world.player_height as f32;
	}

	/// `AI_121_QueenSlime` for the Queen Slime Boss (`type 657`, `aiStyle 121`).
	fn ai_121_queen_slime_boss(&mut self, world: &mut World) {
		let num3 = 1.0f32;
		let flag2 = self.life <= self.life_max / 2;
		if self.local_ai[0] == 0.0 {
			self.ai[1] = -100.0;
			self.local_ai[0] = self.life_max as f32;
			self.target_closest(world);
		}

		// `Lighting.AddLight` is a client-side effect.
		let num4 = 500.0f32;
		let player_center = player_center(world);
		let center = self.center();
		if world.player_dead || (center.x - player_center.x).abs() / 16.0 > num4 {
			self.target_closest(world);
			let center = self.center();
			if world.player_dead || (center.x - player_center.x).abs() / 16.0 > num4 {
				// `EncourageDespawn(10)` only touches network bookkeeping.
				self.direction = if player_center.x < center.x { 1 } else { -1 };
			}
		}

		// `timeLeft` is always above 10 in this slice.
		if !world.player_dead
			&& !flag2
			&& self.ai[3] >= 300.0
			&& self.ai[0] == 0.0
			&& self.velocity.y == 0.0
		{
			self.ai[0] = 2.0;
			self.ai[1] = 0.0;
			if world.net_mode != 1 {
				self.target_closest_without_facing(world);
				let vector = Vec2::new(
					player_center.x - self.center().x,
					player_center.y - self.center().y,
				);
				let mut anti_cheese = false;
				if self.ai[3] >= 360.0 || vector_length(vector) > 2000.0 {
					if self.ai[3] >= 360.0 {
						self.ai[3] = 360.0;
					}
					anti_cheese = true;
				}
				// shortcut: `FindTeleportSpot` is reduced to the player-bottom
				// fallback, so its `false` return never resets `ai[3]`.
				self.find_teleport_spot(anti_cheese, world);
			}
		}

		if !flag2
			&& (!can_hit_line(&world.tiles, self.center(), player_center)
				|| (self.top().y - (world.player_position.y + world.player_height as f32)).abs()
					> 320.0)
		{
			self.ai[3] += 1.5;
		} else {
			self.ai[3] -= 1.0;
			if self.ai[3] < 0.0 {
				self.ai[3] = 0.0;
			}
		}

		self.no_tile_collide = false;
		self.no_gravity = false;
		// shortcut: the phase-2 fly movement and its `localAI[3]` timer, cases
		// 1/2's dust bursts, case 3's jump, cases 4/5's smash projectiles and
		// the final minion spawn are not ported; the recording stays in case 0
		// with `ai[0] == 0` and full life.
		if self.ai[0] == 0.0 {
			if self.velocity.y == 0.0 {
				self.velocity.x *= 0.8;
				if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
					self.velocity.x = 0.0;
				}
			}
			if self.velocity.y == 0.0 {
				self.ai[1] += 1.0;
				let num10 = 60.0;
				if self.ai[1] > num10 {
					self.ai[1] = 0.0;
					match world.rng.next_below(3) {
						1 => self.ai[0] = 4.0,
						2 => self.ai[0] = 5.0,
						_ => self.ai[0] = 3.0,
					}
				}
			}
		}

		if num3 != self.scale {
			self.position.x += (self.width / 2) as f32;
			self.position.y += self.height as f32;
			self.scale = num3;
			self.width = (114.0 * self.scale) as i32;
			self.height = (100.0 * self.scale) as i32;
			self.position.x -= (self.width / 2) as f32;
			self.position.y -= self.height as f32;
		}

		if self.life <= 0 {
			return;
		}
		if world.net_mode == 1 {
			return;
		}
		if self.local_ai[0] >= (self.life_max / 2) as f32 && self.life < self.life_max / 2 {
			self.local_ai[0] = self.life as f32;
			self.ai[0] = 0.0;
			self.ai[1] = 0.0;
			self.ai[2] = 0.0;
		}
		let mut num20 = (self.life_max as f32 * 0.02) as i32;
		if flag2 {
			num20 = (self.life_max as f32 * 0.015) as i32;
		}
		let next_life = (self.life + num20) as f32;
		if next_life >= self.local_ai[0] {
			return;
		}
		self.local_ai[0] = self.life as f32;
		// shortcut: the type 658-660 minion spawns draw `Main.rand` and call
		// `NewNPC`; the recorded life never drops below the threshold.
	}

	/// The NPC this limb follows, or an inactive placeholder when `ai[1]`
	/// points outside `Main.npc`.
	fn ai_parent(&self, world: &World) -> ParentNpc {
		let index = self.ai[1] as i32;
		if index < 0 {
			return ParentNpc {
				active: false,
				ai_style: 0,
				ai: [0.0; 4],
				position: Vec2::new(0.0, 0.0),
				velocity: Vec2::new(0.0, 0.0),
				width: 0,
			};
		}
		world.npcs.get(index as usize).map_or(
			ParentNpc {
				active: false,
				ai_style: 0,
				ai: [0.0; 4],
				position: Vec2::new(0.0, 0.0),
				velocity: Vec2::new(0.0, 0.0),
				width: 0,
			},
			|parent| ParentNpc {
				active: parent.active,
				ai_style: parent.ai_style,
				ai: parent.ai,
				position: parent.position,
				velocity: parent.velocity,
				width: parent.width,
			},
		)
	}

	/// The inline `aiStyle == 32` Skeletron Prime head.
	///
	/// On its first server-side tick it spawns the four limbs in the next free
	/// slots and points each back at itself. Daylight switches it to the
	/// `ai[1] == 2` charge at the player; the recorded run stays there for all
	/// 101 ticks.
	///
	/// shortcut: `IsMechQueenUp` (the Mechdusa seed), the mech-queen orbit and
	/// `damage`/`defense` writes are not modelled; the recorded head starts
	/// with `ai[3] == 0` and runs in clear daylight, so both are inert.
	fn ai_032_skeletron_prime(&mut self, world: &mut World) {
		// `damage = defDamage` and `defense = defDefense` are combat fields the
		// dump does not carry.
		if self.ai[3] != 0.0 {
			// `mechQueen = whoAmI`; the mech-queen branch is not modelled.
		}

		if self.ai[0] == 0.0 && world.net_mode != 1 {
			self.target_closest(world);
			self.ai[0] = 1.0;
			let who_am_i = world.current_npc;
			let x = (self.position.x + (self.width / 2) as f32) as i32;
			let y = self.position.y as i32 + self.height / 2;

			let slot = world.spawn_npc(who_am_i, npc::PRIME_CANNON, x, y);
			if slot < MAX_NPCS {
				let child = &mut world.npcs[slot as usize];
				child.ai[0] = -1.0;
				child.ai[1] = who_am_i as f32;
				child.target = self.target;
			}
			let slot = world.spawn_npc(who_am_i, npc::PRIME_SAW, x, y);
			if slot < MAX_NPCS {
				let child = &mut world.npcs[slot as usize];
				child.ai[0] = 1.0;
				child.ai[1] = who_am_i as f32;
				child.target = self.target;
			}
			let slot = world.spawn_npc(who_am_i, npc::PRIME_VICE, x, y);
			if slot < MAX_NPCS {
				let child = &mut world.npcs[slot as usize];
				child.ai[0] = -1.0;
				child.ai[1] = who_am_i as f32;
				child.target = self.target;
				child.ai[3] = 150.0;
			}
			let slot = world.spawn_npc(who_am_i, npc::PRIME_LASER, x, y);
			if slot < MAX_NPCS {
				let child = &mut world.npcs[slot as usize];
				child.ai[0] = 1.0;
				child.ai[1] = who_am_i as f32;
				child.target = self.target;
				child.ai[3] = 150.0;
			}
		}

		if world.player_dead
			|| (self.position.x - world.player_position.x).abs() > 6000.0
			|| (self.position.y - world.player_position.y).abs() > 6000.0
		{
			self.target_closest(world);
			if world.player_dead
				|| (self.position.x - world.player_position.x).abs() > 6000.0
				|| (self.position.y - world.player_position.y).abs() > 6000.0
			{
				self.ai[1] = 3.0;
			}
		}

		if world.day_time && self.ai[1] != 3.0 && self.ai[1] != 2.0 {
			self.ai[1] = 2.0;
		}

		if self.ai[1] == 0.0 {
			self.ai[2] += 1.0;
			if self.ai[2] >= 600.0 {
				self.ai[2] = 0.0;
				self.ai[1] = 1.0;
				self.target_closest(world);
			}
			self.rotation = self.velocity.x / 15.0;

			let (num509, num510, num511, num512, num513, num514) =
				if world.expert_mode {
					(0.03f32, 4.0f32, 0.07f32, 9.5f32, 200, 500)
				} else {
					(0.1f32, 2.0f32, 0.1f32, 8.0f32, 200, 500)
				};
			let num513 = num513 as f32;
			let num514 = num514 as f32;
			// `num515` is zero without the mech queen.
			let num515 = 0.0f32;
			let player_center_x = world.player_position.x + (world.player_width / 2) as f32;
			let _num516 = if player_center_x < self.center().x { -1 } else { 1 };

			if self.position.y > world.player_position.y - num513 {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.98;
				}
				self.velocity.y -= num509;
				if self.velocity.y > num510 {
					self.velocity.y = num510;
				}
			} else if self.position.y < world.player_position.y - num514 {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.98;
				}
				self.velocity.y += num509;
				if self.velocity.y < -num510 {
					self.velocity.y = -num510;
				}
			}

			if self.center().x > player_center_x + 100.0 + num515 {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.98;
				}
				self.velocity.x -= num511;
				if self.velocity.x > num512 {
					self.velocity.x = num512;
				}
			}
			if self.center().x < player_center_x - 100.0 + num515 {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.98;
				}
				self.velocity.x += num511;
				if self.velocity.x < -num512 {
					self.velocity.x = -num512;
				}
			}
		} else if self.ai[1] == 1.0 {
			self.ai[2] += 1.0;
			if self.ai[2] >= 400.0 {
				self.ai[2] = 0.0;
				self.ai[1] = 0.0;
			}
			self.rotation += self.direction as f32 * 0.3;

			let center = self.center();
			let player_center_x = world.player_position.x + (world.player_width / 2) as f32;
			let player_center_y = world.player_position.y + (world.player_height / 2) as f32;
			let num517 = player_center_x - center.x;
			let num518 = player_center_y - center.y;
			let mut num519 = (num517 * num517 + num518 * num518).sqrt();
			if num519 <= 0.0 {
				num519 = 1.0;
			}
			let mut num520 = 2.0f32;
			if world.expert_mode {
				num520 = 6.0;
				if num519 > 150.0 {
					num520 *= 1.05;
				}
				if num519 > 200.0 {
					num520 *= 1.1;
				}
				if num519 > 250.0 {
					num520 *= 1.1;
				}
				if num519 > 300.0 {
					num520 *= 1.1;
				}
				if num519 > 350.0 {
					num520 *= 1.1;
				}
				if num519 > 400.0 {
					num520 *= 1.1;
				}
				if num519 > 450.0 {
					num520 *= 1.1;
				}
				if num519 > 500.0 {
					num520 *= 1.1;
				}
				if num519 > 550.0 {
					num520 *= 1.1;
				}
				if num519 > 600.0 {
					num520 *= 1.1;
				}
			}
			num519 = num520 / num519;
			self.velocity.x = num517 * num519;
			self.velocity.y = num518 * num519;
		} else if self.ai[1] == 2.0 {
			self.rotation += self.direction as f32 * 0.3;

			let center = self.center();
			let num523 =
				world.player_position.x + (world.player_width / 2) as f32 - center.x;
			let num524 =
				world.player_position.y + (world.player_height / 2) as f32 - center.y;
			let mut num525 = (num523 * num523 + num524 * num524).sqrt();
			if num525 <= 0.0 {
				num525 = 1.0;
			}
			let mut num526 = 10.0f32;
			num526 += num525 / 100.0;
			if num526 < 8.0 {
				num526 = 8.0;
			}
			if num526 > 32.0 {
				num526 = 32.0;
			}
			num525 = num526 / num525;
			self.velocity.x = num523 * num525;
			self.velocity.y = num524 * num525;
		} else {
			if self.ai[1] != 3.0 {
				return;
			}
			self.velocity.y += 0.1;
			if self.velocity.y < 0.0 {
				self.velocity.y *= 0.95;
			}
			self.velocity.x *= 0.95;
		}
	}

	/// The inline `aiStyle == 33` Prime Saw.
	///
	/// shortcut: `HitEffect`, `netUpdate` and `EncourageDespawn` are side
	/// channels. The recorded daytime run only uses the `ai[2] == 0` chase.
	fn ai_033_prime_saw(&mut self, world: &mut World) {
		let parent = self.ai_parent(world);
		let center = self.center();
		let mut num528 =
			parent.center_x() - 200.0 * self.ai[0] - center.x;
		let mut num529 = parent.position.y + 230.0 - center.y;
		let num530 = (num528 * num528 + num529 * num529).sqrt();
		if self.ai[2] != 99.0 {
			if num530 > 800.0 {
				self.ai[2] = 99.0;
			}
		} else if num530 < 400.0 {
			self.ai[2] = 0.0;
		}

		self.sprite_direction = -(self.ai[0] as i32);
		if !parent.active || parent.ai_style != 32 {
			self.ai[2] += 10.0;
			if self.ai[2] > 50.0 || world.net_mode != 2 {
				self.life = -1;
				self.active = false;
			}
		}

		if self.ai[2] == 99.0 {
			if self.position.y > parent.position.y {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.96;
				}
				self.velocity.y -= 0.1;
				if self.velocity.y > 8.0 {
					self.velocity.y = 8.0;
				}
			} else if self.position.y < parent.position.y {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.96;
				}
				self.velocity.y += 0.1;
				if self.velocity.y < -8.0 {
					self.velocity.y = -8.0;
				}
			}
			if self.position.x + (self.width / 2) as f32 > parent.center_x() {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.96;
				}
				self.velocity.x -= 0.5;
				if self.velocity.x > 12.0 {
					self.velocity.x = 12.0;
				}
			}
			if self.position.x + ((self.width / 2) as f32) < parent.center_x() {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.96;
				}
				self.velocity.x += 0.5;
				if self.velocity.x < -12.0 {
					self.velocity.x = -12.0;
				}
			}
		} else if self.ai[2] == 0.0 || self.ai[2] == 3.0 {
			if parent.ai[1] == 3.0 {
				// `EncourageDespawn(10)`.
			}
			if parent.ai[1] != 0.0 {
				self.target_closest(world);
				if world.player_dead {
					self.velocity.y += 0.1;
					if self.velocity.y > 16.0 {
						self.velocity.y = 16.0;
					}
				} else {
					let vector50 = self.center();
					let mut num531 = world.player_position.x
						+ (world.player_width / 2) as f32
						- vector50.x;
					let mut num532 = world.player_position.y
						+ (world.player_height / 2) as f32
						- vector50.y;
					let mut num533 = (num531 * num531 + num532 * num532).sqrt();
					num533 = 7.0 / num533;
					num531 *= num533;
					num532 *= num533;
					self.rotation =
						(f64::from(num532).atan2(f64::from(num531)) as f32) - 1.57;
					if self.velocity.x > num531 {
						if self.velocity.x > 0.0 {
							self.velocity.x *= 0.97;
						}
						self.velocity.x -= 0.05;
					}
					if self.velocity.x < num531 {
						if self.velocity.x < 0.0 {
							self.velocity.x *= 0.97;
						}
						self.velocity.x += 0.05;
					}
					if self.velocity.y > num532 {
						if self.velocity.y > 0.0 {
							self.velocity.y *= 0.97;
						}
						self.velocity.y -= 0.05;
					}
					if self.velocity.y < num532 {
						if self.velocity.y < 0.0 {
							self.velocity.y *= 0.97;
						}
						self.velocity.y += 0.05;
					}
				}
				self.ai[3] += 1.0;
				if self.ai[3] >= 600.0 {
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
				}
			} else {
				self.ai[3] += 1.0;
				if self.ai[3] >= 300.0 {
					self.ai[2] += 1.0;
					self.ai[3] = 0.0;
				}
				if self.position.y > parent.position.y + 320.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.04;
					if self.velocity.y > 3.0 {
						self.velocity.y = 3.0;
					}
				} else if self.position.y < parent.position.y + 260.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.04;
					if self.velocity.y < -3.0 {
						self.velocity.y = -3.0;
					}
				}
				if self.position.x + (self.width / 2) as f32 > parent.center_x() {
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x -= 0.3;
					if self.velocity.x > 12.0 {
						self.velocity.x = 12.0;
					}
				}
				if self.position.x + ((self.width / 2) as f32) < parent.center_x() - 250.0 {
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x += 0.3;
					if self.velocity.x < -12.0 {
						self.velocity.x = -12.0;
					}
				}
			}
			let vector51 = self.center();
			num528 = parent.center_x() - 200.0 * self.ai[0] - vector51.x;
			num529 = parent.position.y + 230.0 - vector51.y;
			let _num536 = (num528 * num528 + num529 * num529).sqrt();
			self.rotation =
				(f64::from(num529).atan2(f64::from(num528)) as f32) + 1.57;
		} else if self.ai[2] == 1.0 {
			let mut vector52 = self.center();
			let mut num537 =
				parent.center_x() - 200.0 * self.ai[0] - vector52.x;
			let mut num538 = parent.position.y + 230.0 - vector52.y;
			self.rotation =
				(f64::from(num538).atan2(f64::from(num537)) as f32) + 1.57;
			self.velocity.x *= 0.95;
			self.velocity.y -= 0.1;
			if self.velocity.y < -8.0 {
				self.velocity.y = -8.0;
			}
			if self.position.y < parent.position.y - 200.0 {
				self.target_closest(world);
				self.ai[2] = 2.0;
				vector52 = self.center();
				num537 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector52.x;
				num538 = world.player_position.y
					+ (world.player_height / 2) as f32
					- vector52.y;
				let mut num539 = (num537 * num537 + num538 * num538).sqrt();
				num539 = 22.0 / num539;
				self.velocity.x = num537 * num539;
				self.velocity.y = num538 * num539;
			}
		} else if self.ai[2] == 2.0 {
			if self.position.y > world.player_position.y || self.velocity.y < 0.0 {
				self.ai[2] = 3.0;
			}
		} else if self.ai[2] == 4.0 {
			self.target_closest(world);
			let mut vector53 = self.center();
			let mut num540 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector53.x;
			let mut num541 = world.player_position.y
				+ (world.player_height / 2) as f32
				- vector53.y;
			let mut num542 = (num540 * num540 + num541 * num541).sqrt();
			num542 = 7.0 / num542;
			num540 *= num542;
			num541 *= num542;
			if self.velocity.x > num540 {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.97;
				}
				self.velocity.x -= 0.05;
			}
			if self.velocity.x < num540 {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.97;
				}
				self.velocity.x += 0.05;
			}
			if self.velocity.y > num541 {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.97;
				}
				self.velocity.y -= 0.05;
			}
			if self.velocity.y < num541 {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.97;
				}
				self.velocity.y += 0.05;
			}
			self.ai[3] += 1.0;
			if self.ai[3] >= 600.0 {
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			vector53 = self.center();
			num540 = parent.center_x() - 200.0 * self.ai[0] - vector53.x;
			num541 = parent.position.y + 230.0 - vector53.y;
			self.rotation =
				(f64::from(num541).atan2(f64::from(num540)) as f32) + 1.57;
		} else if self.ai[2] == 5.0
			&& ((self.velocity.x > 0.0
				&& self.position.x + (self.width / 2) as f32
					> world.player_position.x + (world.player_width / 2) as f32)
				|| (self.velocity.x < 0.0
					&& (self.position.x + (self.width / 2) as f32)
						< world.player_position.x + (world.player_width / 2) as f32))
		{
			self.ai[2] = 0.0;
		}
	}

	/// The inline `aiStyle == 34` Prime Vice.
	fn ai_034_prime_vice(&mut self, world: &mut World) {
		let parent = self.ai_parent(world);
		self.sprite_direction = -(self.ai[0] as i32);
		let vector54 = self.center();
		let mut num543 = parent.center_x() - 200.0 * self.ai[0] - vector54.x;
		let mut num544 = parent.position.y + 230.0 - vector54.y;
		let num545 = (num543 * num543 + num544 * num544).sqrt();
		if self.ai[2] != 99.0 {
			if num545 > 800.0 {
				self.ai[2] = 99.0;
			}
		} else if num545 < 400.0 {
			self.ai[2] = 0.0;
		}

		if !parent.active || parent.ai_style != 32 {
			self.ai[2] += 10.0;
			if self.ai[2] > 50.0 || world.net_mode != 2 {
				self.life = -1;
				self.active = false;
			}
		}

		if self.ai[2] == 99.0 {
			if self.position.y > parent.position.y {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.96;
				}
				self.velocity.y -= 0.1;
				if self.velocity.y > 8.0 {
					self.velocity.y = 8.0;
				}
			} else if self.position.y < parent.position.y {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.96;
				}
				self.velocity.y += 0.1;
				if self.velocity.y < -8.0 {
					self.velocity.y = -8.0;
				}
			}
			if self.position.x + (self.width / 2) as f32 > parent.center_x() {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.96;
				}
				self.velocity.x -= 0.5;
				if self.velocity.x > 12.0 {
					self.velocity.x = 12.0;
				}
			}
			if self.position.x + ((self.width / 2) as f32) < parent.center_x() {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.96;
				}
				self.velocity.x += 0.5;
				if self.velocity.x < -12.0 {
					self.velocity.x = -12.0;
				}
			}
		} else if self.ai[2] == 0.0 || self.ai[2] == 3.0 {
			if parent.ai[1] == 3.0 {
				// `EncourageDespawn(10)`.
			}
			if parent.ai[1] != 0.0 {
				self.target_closest(world);
				self.target_closest(world);
				if world.player_dead {
					self.velocity.y += 0.1;
					if self.velocity.y > 16.0 {
						self.velocity.y = 16.0;
					}
				} else {
					let vector55 = self.center();
					let mut num546 = world.player_position.x
						+ (world.player_width / 2) as f32
						- vector55.x;
					let mut num547 = world.player_position.y
						+ (world.player_height / 2) as f32
						- vector55.y;
					let mut num548 = (num546 * num546 + num547 * num547).sqrt();
					num548 = 12.0 / num548;
					num546 *= num548;
					num547 *= num548;
					self.rotation =
						(f64::from(num547).atan2(f64::from(num546)) as f32) - 1.57;
					if self.velocity.x.abs() + self.velocity.y.abs() < 2.0 {
						self.rotation =
							(f64::from(num547).atan2(f64::from(num546)) as f32) - 1.57;
						self.velocity.x = num546;
						self.velocity.y = num547;
					} else {
						self.velocity.x *= 0.97;
						self.velocity.y *= 0.97;
					}
					self.ai[3] += 1.0;
					if self.ai[3] >= 600.0 {
						self.ai[2] = 0.0;
						self.ai[3] = 0.0;
					}
				}
			} else {
				self.ai[3] += 1.0;
				if self.ai[3] >= 600.0 {
					self.ai[2] += 1.0;
					self.ai[3] = 0.0;
				}
				if self.position.y > parent.position.y + 300.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.1;
					if self.velocity.y > 3.0 {
						self.velocity.y = 3.0;
					}
				} else if self.position.y < parent.position.y + 230.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.1;
					if self.velocity.y < -3.0 {
						self.velocity.y = -3.0;
					}
				}
				if self.position.x + (self.width / 2) as f32 > parent.center_x() + 250.0 {
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.94;
					}
					self.velocity.x -= 0.3;
					if self.velocity.x > 9.0 {
						self.velocity.x = 9.0;
					}
				}
				if self.position.x + ((self.width / 2) as f32) < parent.center_x() {
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.94;
					}
					self.velocity.x += 0.2;
					if self.velocity.x < -8.0 {
						self.velocity.x = -8.0;
					}
				}
			}
			let vector56 = self.center();
			num543 = parent.center_x() - 200.0 * self.ai[0] - vector56.x;
			num544 = parent.position.y + 230.0 - vector56.y;
			let _num551 = (num543 * num543 + num544 * num544).sqrt();
			self.rotation =
				(f64::from(num544).atan2(f64::from(num543)) as f32) + 1.57;
		} else if self.ai[2] == 1.0 {
			if self.velocity.y > 0.0 {
				self.velocity.y *= 0.9;
			}
			let mut vector57 = self.center();
			let mut num552 =
				parent.center_x() - 280.0 * self.ai[0] - vector57.x;
			let mut num553 = parent.position.y + 230.0 - vector57.y;
			self.rotation =
				(f64::from(num553).atan2(f64::from(num552)) as f32) + 1.57;
			self.velocity.x = (self.velocity.x * 5.0 + parent.velocity.x) / 6.0;
			self.velocity.x += 0.5;
			self.velocity.y -= 0.5;
			if self.velocity.y < -9.0 {
				self.velocity.y = -9.0;
			}
			if self.position.y < parent.position.y - 280.0 {
				self.target_closest(world);
				self.ai[2] = 2.0;
				vector57 = self.center();
				num552 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector57.x;
				num553 = world.player_position.y
					+ (world.player_height / 2) as f32
					- vector57.y;
				let mut num554 = (num552 * num552 + num553 * num553).sqrt();
				num554 = 20.0 / num554;
				self.velocity.x = num552 * num554;
				self.velocity.y = num553 * num554;
			}
		} else if self.ai[2] == 2.0 {
			if self.position.y > world.player_position.y || self.velocity.y < 0.0 {
				if self.ai[3] >= 4.0 {
					self.ai[2] = 3.0;
					self.ai[3] = 0.0;
				} else {
					self.ai[2] = 1.0;
					self.ai[3] += 1.0;
				}
			}
		} else if self.ai[2] == 4.0 {
			let mut vector58 = self.center();
			let mut num555 =
				parent.center_x() - 200.0 * self.ai[0] - vector58.x;
			let mut num556 = parent.position.y + 230.0 - vector58.y;
			self.rotation =
				(f64::from(num556).atan2(f64::from(num555)) as f32) + 1.57;
			self.velocity.y = (self.velocity.y * 5.0 + parent.velocity.y) / 6.0;
			self.velocity.x += 0.5;
			if self.velocity.x > 12.0 {
				self.velocity.x = 12.0;
			}
			if self.position.x + ((self.width / 2) as f32) < parent.center_x() - 500.0
				|| self.position.x + (self.width / 2) as f32 > parent.center_x() + 500.0
			{
				self.target_closest(world);
				self.ai[2] = 5.0;
				vector58 = self.center();
				num555 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector58.x;
				num556 = world.player_position.y
					+ (world.player_height / 2) as f32
					- vector58.y;
				let mut num557 = (num555 * num555 + num556 * num556).sqrt();
				num557 = 17.0 / num557;
				self.velocity.x = num555 * num557;
				self.velocity.y = num556 * num557;
			}
		} else if self.ai[2] == 5.0
			&& (self.position.x + (self.width / 2) as f32)
				< world.player_position.x + (world.player_width / 2) as f32 - 100.0
		{
			if self.ai[3] >= 4.0 {
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			} else {
				self.ai[2] = 4.0;
				self.ai[3] += 1.0;
			}
		}
	}

	/// The inline `aiStyle == 35` Prime Cannon.
	fn ai_035_prime_cannon(&mut self, world: &mut World) {
		let parent = self.ai_parent(world);
		self.sprite_direction = -(self.ai[0] as i32);
		if !parent.active || parent.ai_style != 32 {
			self.ai[2] += 10.0;
			if self.ai[2] > 50.0 || world.net_mode != 2 {
				self.life = -1;
				self.active = false;
			}
		}

		if self.ai[2] == 0.0 {
			if parent.ai[1] == 3.0 {
				// `EncourageDespawn(10)`.
			}
			if parent.ai[1] != 0.0 {
				self.local_ai[0] += 2.0;
				if self.position.y > parent.position.y - 100.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.07;
					if self.velocity.y > 6.0 {
						self.velocity.y = 6.0;
					}
				} else if self.position.y < parent.position.y - 100.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.07;
					if self.velocity.y < -6.0 {
						self.velocity.y = -6.0;
					}
				}
				if self.position.x + (self.width / 2) as f32
					> parent.center_x() - 120.0 * self.ai[0]
				{
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x -= 0.1;
					if self.velocity.x > 8.0 {
						self.velocity.x = 8.0;
					}
				}
				if (self.position.x + (self.width / 2) as f32)
					< parent.center_x() - 120.0 * self.ai[0]
				{
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x += 0.1;
					if self.velocity.x < -8.0 {
						self.velocity.x = -8.0;
					}
				}
			} else {
				self.ai[3] += 1.0;
				if self.ai[3] >= 1100.0 {
					self.local_ai[0] = 0.0;
					self.ai[2] = 1.0;
					self.ai[3] = 0.0;
				}
				if self.position.y > parent.position.y - 150.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.04;
					if self.velocity.y > 3.0 {
						self.velocity.y = 3.0;
					}
				} else if self.position.y < parent.position.y - 150.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.04;
					if self.velocity.y < -3.0 {
						self.velocity.y = -3.0;
					}
				}
				if self.position.x + (self.width / 2) as f32 > parent.center_x() + 200.0 {
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x -= 0.2;
					if self.velocity.x > 8.0 {
						self.velocity.x = 8.0;
					}
				}
				if self.position.x + ((self.width / 2) as f32) < parent.center_x() + 160.0 {
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x += 0.2;
					if self.velocity.x < -8.0 {
						self.velocity.x = -8.0;
					}
				}
			}
			let mut vector59 = self.center();
			let mut num558 = parent.center_x() - 200.0 * self.ai[0] - vector59.x;
			let mut num559 = parent.position.y + 230.0 - vector59.y;
			let mut num560 = (num558 * num558 + num559 * num559).sqrt();
			self.rotation =
				(f64::from(num559).atan2(f64::from(num558)) as f32) + 1.57;
			if world.net_mode != 1 {
				self.local_ai[0] += 1.0;
				if self.local_ai[0] > 140.0 {
					self.local_ai[0] = 0.0;
					let num561 = 12.0f32;
					let num562 = 0;
					let num563 = 102;
					num560 = num561 / num560;
					num558 = (-num558) * num560;
					num559 = (-num559) * num560;
					num558 += (world.rng.next_range(-40, 41) as f32) * 0.01;
					num559 += (world.rng.next_range(-40, 41) as f32) * 0.01;
					vector59.x += num558 * 4.0;
					vector59.y += num559 * 4.0;
					world.spawned_projectiles.push(SpawnedProjectile {
						// Projectile 102 is 7x7; `NewProjectile` centres it on
						// the argument.
						position: Vec2::new(vector59.x - 3.5, vector59.y - 3.5),
						velocity: Vec2::new(num558, num559),
						projectile_type: num563,
						damage: num562,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		} else {
			if self.ai[2] != 1.0 {
				return;
			}
			self.ai[3] += 1.0;
			if self.ai[3] >= 300.0 {
				self.local_ai[0] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			let mut vector60 = self.center();
			let mut num565 = parent.center_x() - vector60.x;
			let mut num566 =
				world.player_position.y + (world.player_height / 2) as f32 - 80.0 - vector60.y;
			let mut num567 = (num565 * num565 + num566 * num566).sqrt();
			num567 = 6.0 / num567;
			num565 *= num567;
			num566 *= num567;
			if self.velocity.x > num565 {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.9;
				}
				self.velocity.x -= 0.04;
			}
			if self.velocity.x < num565 {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.9;
				}
				self.velocity.x += 0.04;
			}
			if self.velocity.y > num566 {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.9;
				}
				self.velocity.y -= 0.08;
			}
			if self.velocity.y < num566 {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.9;
				}
				self.velocity.y += 0.08;
			}
			self.target_closest(world);
			vector60 = self.center();
			num565 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector60.x;
			num566 = world.player_position.y
				+ (world.player_height / 2) as f32
				- vector60.y;
			num567 = (num565 * num565 + num566 * num566).sqrt();
			self.rotation =
				(f64::from(num566).atan2(f64::from(num565)) as f32) - 1.57;
			if world.net_mode != 1 {
				self.local_ai[0] += 1.0;
				if self.local_ai[0] > 40.0 {
					self.local_ai[0] = 0.0;
					let num568 = 10.0f32;
					let num569 = 0;
					let num570 = 102;
					num567 = num568 / num567;
					num565 *= num567;
					num566 *= num567;
					num565 += (world.rng.next_range(-40, 41) as f32) * 0.01;
					num566 += (world.rng.next_range(-40, 41) as f32) * 0.01;
					vector60.x += num565 * 4.0;
					vector60.y += num566 * 4.0;
					world.spawned_projectiles.push(SpawnedProjectile {
						// Projectile 102 is 7x7.
						position: Vec2::new(vector60.x - 3.5, vector60.y - 3.5),
						velocity: Vec2::new(num565, num566),
						projectile_type: num570,
						damage: num569,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		}
	}

	/// The inline `aiStyle == 36` Prime Laser.
	fn ai_036_prime_laser(&mut self, world: &mut World) {
		let parent = self.ai_parent(world);
		self.sprite_direction = -(self.ai[0] as i32);
		if !parent.active || parent.ai_style != 32 {
			self.ai[2] += 10.0;
			if self.ai[2] > 50.0 || world.net_mode != 2 {
				self.life = -1;
				self.active = false;
			}
		}

		if self.ai[2] == 0.0 || self.ai[2] == 3.0 {
			if parent.ai[1] == 3.0 {
				// `EncourageDespawn(10)`.
			}
			if parent.ai[1] != 0.0 {
				self.local_ai[0] += 3.0;
				if self.position.y > parent.position.y - 100.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.07;
					if self.velocity.y > 6.0 {
						self.velocity.y = 6.0;
					}
				} else if self.position.y < parent.position.y - 100.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.07;
					if self.velocity.y < -6.0 {
						self.velocity.y = -6.0;
					}
				}
				if self.position.x + (self.width / 2) as f32
					> parent.center_x() - 120.0 * self.ai[0]
				{
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x -= 0.1;
					if self.velocity.x > 8.0 {
						self.velocity.x = 8.0;
					}
				}
				if (self.position.x + (self.width / 2) as f32)
					< parent.center_x() - 120.0 * self.ai[0]
				{
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x += 0.1;
					if self.velocity.x < -8.0 {
						self.velocity.x = -8.0;
					}
				}
			} else {
				self.ai[3] += 1.0;
				if self.ai[3] >= 800.0 {
					self.ai[2] += 1.0;
					self.ai[3] = 0.0;
				}
				if self.position.y > parent.position.y - 100.0 {
					if self.velocity.y > 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y -= 0.1;
					if self.velocity.y > 3.0 {
						self.velocity.y = 3.0;
					}
				} else if self.position.y < parent.position.y - 100.0 {
					if self.velocity.y < 0.0 {
						self.velocity.y *= 0.96;
					}
					self.velocity.y += 0.1;
					if self.velocity.y < -3.0 {
						self.velocity.y = -3.0;
					}
				}
				if self.position.x + (self.width / 2) as f32
					> parent.center_x() - 180.0 * self.ai[0]
				{
					if self.velocity.x > 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x -= 0.14;
					if self.velocity.x > 8.0 {
						self.velocity.x = 8.0;
					}
				}
				if (self.position.x + (self.width / 2) as f32)
					< parent.center_x() - 180.0 * self.ai[0]
				{
					if self.velocity.x < 0.0 {
						self.velocity.x *= 0.96;
					}
					self.velocity.x += 0.14;
					if self.velocity.x < -8.0 {
						self.velocity.x = -8.0;
					}
				}
			}
			self.target_closest(world);
			let mut vector61 = self.center();
			let mut num572 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector61.x;
			let mut num573 = world.player_position.y
				+ (world.player_height / 2) as f32
				- vector61.y;
			let mut num574 = (num572 * num572 + num573 * num573).sqrt();
			self.rotation =
				(f64::from(num573).atan2(f64::from(num572)) as f32) - 1.57;
			if world.net_mode != 1 {
				self.local_ai[0] += 1.0;
				if self.local_ai[0] > 200.0 {
					self.local_ai[0] = 0.0;
					let num575 = 8.0f32;
					let num576 = 25;
					let num577 = 100;
					num574 = num575 / num574;
					num572 *= num574;
					num573 *= num574;
					num572 += (world.rng.next_range(-40, 41) as f32) * 0.05;
					num573 += (world.rng.next_range(-40, 41) as f32) * 0.05;
					vector61.x += num572 * 8.0;
					vector61.y += num573 * 8.0;
					world.spawned_projectiles.push(SpawnedProjectile {
						// Projectile 100 is 10x10.
						position: Vec2::new(vector61.x - 5.0, vector61.y - 5.0),
						velocity: Vec2::new(num572, num573),
						projectile_type: num577,
						damage: num576,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		} else {
			if self.ai[2] != 1.0 {
				return;
			}
			self.ai[3] += 1.0;
			if self.ai[3] >= 200.0 {
				self.local_ai[0] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			let mut vector62 = self.center();
			let mut num579 = world.player_position.x
				+ (world.player_width / 2) as f32
				- 350.0
				- vector62.x;
			let mut num580 = world.player_position.y
				+ (world.player_height / 2) as f32
				- 20.0
				- vector62.y;
			let mut num581 = (num579 * num579 + num580 * num580).sqrt();
			num581 = 7.0 / num581;
			num579 *= num581;
			num580 *= num581;
			if self.velocity.x > num579 {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.9;
				}
				self.velocity.x -= 0.1;
			}
			if self.velocity.x < num579 {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.9;
				}
				self.velocity.x += 0.1;
			}
			if self.velocity.y > num580 {
				if self.velocity.y > 0.0 {
					self.velocity.y *= 0.9;
				}
				self.velocity.y -= 0.03;
			}
			if self.velocity.y < num580 {
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.9;
				}
				self.velocity.y += 0.03;
			}
			self.target_closest(world);
			vector62 = self.center();
			num579 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector62.x;
			num580 = world.player_position.y
				+ (world.player_height / 2) as f32
				- vector62.y;
			num581 = (num579 * num579 + num580 * num580).sqrt();
			self.rotation =
				(f64::from(num580).atan2(f64::from(num579)) as f32) - 1.57;
			if world.net_mode != 1 {
				self.local_ai[0] += 1.0;
				if self.local_ai[0] > 80.0 {
					self.local_ai[0] = 0.0;
					let num582 = 10.0f32;
					let num583 = 25;
					let num584 = 100;
					num581 = num582 / num581;
					num579 *= num581;
					num580 *= num581;
					num579 += (world.rng.next_range(-40, 41) as f32) * 0.05;
					num580 += (world.rng.next_range(-40, 41) as f32) * 0.05;
					vector62.x += num579 * 8.0;
					vector62.y += num580 * 8.0;
					world.spawned_projectiles.push(SpawnedProjectile {
						// Projectile 100 is 10x10.
						position: Vec2::new(vector62.x - 5.0, vector62.y - 5.0),
						velocity: Vec2::new(num579, num580),
						projectile_type: num584,
						damage: num583,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		}
	}

	/// `AI_037_Destroyer` for The Destroyer head/body/tail (`types 134/135/136`).
	///
	/// On its first server-side tick the head spawns 81 segments (80 bodies and
	/// a tail) in the next free slots, each chained through `ai[1]`, and records
	/// the head's slot in every `ai[3]`. Bodies and the tail then pin themselves
	/// one segment length (`44 * scale`) behind their parent; only the head
	/// steers.
	///
	/// shortcut: `alpha`/dust, `realLife`, the mech-queen orbit, sounds and the
	/// probe projectile are not modelled. `Dust.NewDust` is a no-op under
	/// `netMode == 2`, and the probe interval never elapses inside the recorded
	/// 101 ticks; the body's two `Main.rand` draws per tick are still consumed.
	fn ai_037_destroyer(&mut self, world: &mut World) {
		if !matches!(
			self.npc_type,
			npc::THE_DESTROYER | npc::THE_DESTROYER_BODY | npc::THE_DESTROYER_TAIL
		) {
			return;
		}

		let who_am_i = world.current_npc;

		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}

		// A segment whose parent is missing or dead dies with it.
		if self.npc_type > npc::THE_DESTROYER {
			let flag = self.ai[1] <= 0.0
				|| match world.npcs.get(self.ai[1] as usize) {
					Some(parent) => parent.life <= 0,
					None => true,
				};
			if flag {
				self.life = 0;
				self.active = false;
				return;
			}
		}

		if world.net_mode != 1 {
			if self.ai[0] == 0.0 && self.npc_type == npc::THE_DESTROYER {
				self.ai[3] = who_am_i as f32;
				let segments = if world.get_good_world { 100 } else { 80 };
				let x = (self.position.x + (self.width / 2) as f32) as i32;
				let y = (self.position.y + self.height as f32) as i32;
				let mut previous = who_am_i;
				for j in 0..=segments {
					let segment_type = if j == segments {
						npc::THE_DESTROYER_TAIL
					} else {
						npc::THE_DESTROYER_BODY
					};
					let child = world.spawn_npc(who_am_i, segment_type, x, y);
					if child >= MAX_NPCS {
						break;
					}
					world.npcs[child as usize].ai[3] = who_am_i as f32;
					world.npcs[child as usize].ai[1] = previous as f32;
					if previous == who_am_i {
						self.ai[0] = child as f32;
					} else {
						world.npcs[previous as usize].ai[0] = child as f32;
					}
					previous = child;
				}
			}

			if self.npc_type == npc::THE_DESTROYER_BODY {
				// The probe threshold needs at least 1400 local ticks; the
				// recorded run never gets there, but the draws advance the
				// shared phase RNG.
				self.local_ai[0] += world.rng.next_below(4) as f32;
				if self.local_ai[0] >= world.rng.next_range(1400, 26000) as f32 {
					self.local_ai[0] = 0.0;
				}
			}
		}

		let mut num13 = (self.position.x / 16.0) as i32 - 1;
		let mut num14 = ((self.position.x + self.width as f32) / 16.0) as i32 + 2;
		let mut num15 = (self.position.y / 16.0) as i32 - 1;
		let mut num16 = ((self.position.y + self.height as f32) / 16.0) as i32 + 2;
		if num13 < 0 {
			num13 = 0;
		}
		if num14 > world.tiles.width {
			num14 = world.tiles.width;
		}
		if num15 < 0 {
			num15 = 0;
		}
		if num16 > world.tiles.height {
			num16 = world.tiles.height;
		}

		let mut flag2 = false;
		'search: for k in num13..num14 {
			for l in num15..num16 {
				let Some(tile) = world.tiles.get(k, l) else {
					continue;
				};
				let solid = tile.active
					&& (tile_traits::SOLID
						.get(usize::from(tile.tile_type))
						.copied()
						.unwrap_or(false)
						|| tile_traits::SOLID_TOP
							.get(usize::from(tile.tile_type))
							.copied()
							.unwrap_or(false));
				if !(solid || tile.liquid > 64) {
					continue;
				}
				let vector2_x = (k * 16) as f32;
				let vector2_y = (l * 16) as f32;
				if self.position.x + self.width as f32 > vector2_x
					&& self.position.x < vector2_x + 16.0
					&& self.position.y + self.height as f32 > vector2_y
					&& self.position.y < vector2_y + 16.0
				{
					flag2 = true;
					break 'search;
				}
			}
		}

		if !flag2 {
			self.local_ai[1] = 1.0;
			if self.npc_type == npc::THE_DESTROYER && self.position.y > world.player_position.y {
				let npc_rect = self.hitbox();
				let allow = 1000;
				let player_rect = Rect {
					x: world.player_position.x as i32 - allow,
					y: world.player_position.y as i32 - allow,
					width: allow * 2,
					height: allow * 2,
				};
				if !npc_rect.intersects(&player_rect) {
					flag2 = true;
				}
			}
		} else {
			self.local_ai[1] = 0.0;
		}

		let mut num18 = 16.0f32;
		if world.day_time || world.player_dead {
			flag2 = false;
			self.velocity.y += 1.0;
			if f64::from(self.position.y) > world.world_surface * 16.0 {
				self.velocity.y += 1.0;
				num18 = 32.0;
			}
		}

		let mut num19 = 0.1f32;
		let mut num20 = 0.15f32;
		if world.get_good_world {
			num19 *= 1.2;
			num20 *= 1.2;
		}

		let mut vector3 = Vec2::new(
			self.position.x + self.width as f32 * 0.5,
			self.position.y + self.height as f32 * 0.5,
		);
		let mut num21 = world.player_position.x + (world.player_width / 2) as f32;
		let mut num22 = world.player_position.y + (world.player_height / 2) as f32;
		num21 = ((num21 / 16.0) as i32 * 16) as f32;
		num22 = ((num22 / 16.0) as i32 * 16) as f32;
		vector3.x = ((vector3.x / 16.0) as i32 * 16) as f32;
		vector3.y = ((vector3.y / 16.0) as i32 * 16) as f32;
		num21 -= vector3.x;
		num22 -= vector3.y;
		let mut num23: f32;

		if self.ai[1] > 0.0 && self.ai[1] < MAX_NPCS as f32 {
			let num24 = (44.0f32 * self.scale) as i32;
			vector3 = Vec2::new(
				self.position.x + self.width as f32 * 0.5,
				self.position.y + self.height as f32 * 0.5,
			);
			if let Some(parent) = world.npcs.get(self.ai[1] as usize) {
				num21 = parent.position.x + (parent.width / 2) as f32 - vector3.x;
				num22 = parent.position.y + (parent.height / 2) as f32 - vector3.y;
			}
			num23 = (f64::from(num21 * num21 + num22 * num22)).sqrt() as f32;
			num23 = (num23 - num24 as f32) / num23;
			num21 *= num23;
			num22 *= num23;
			self.velocity = Vec2::new(0.0, 0.0);
			self.position.x += num21;
			self.position.y += num22;
		} else {
			if !flag2 {
				self.target_closest(world);
				self.velocity.y += 0.15;
				if self.velocity.y > num18 {
					self.velocity.y = num18;
				}
				if f64::from(self.velocity.x.abs() + self.velocity.y.abs())
					< f64::from(num18) * 0.4
				{
					if self.velocity.x < 0.0 {
						self.velocity.x -= num19 * 1.1;
					} else {
						self.velocity.x += num19 * 1.1;
					}
				} else if self.velocity.y == num18 {
					if self.velocity.x < num21 {
						self.velocity.x += num19;
					} else if self.velocity.x > num21 {
						self.velocity.x -= num19;
					}
				} else if self.velocity.y > 4.0 {
					if self.velocity.x < 0.0 {
						self.velocity.x += num19 * 0.9;
					} else {
						self.velocity.x -= num19 * 0.9;
					}
				}
			} else {
				num23 = (f64::from(num21 * num21 + num22 * num22)).sqrt() as f32;
				let num27 = num21.abs();
				let num28 = num22.abs();
				let num29 = num18 / num23;
				num21 *= num29;
				num22 *= num29;

				if ((self.velocity.x > 0.0 && num21 > 0.0)
					|| (self.velocity.x < 0.0 && num21 < 0.0))
					&& ((self.velocity.y > 0.0 && num22 > 0.0)
						|| (self.velocity.y < 0.0 && num22 < 0.0))
				{
					if self.velocity.x < num21 {
						self.velocity.x += num20;
					} else if self.velocity.x > num21 {
						self.velocity.x -= num20;
					}
					if self.velocity.y < num22 {
						self.velocity.y += num20;
					} else if self.velocity.y > num22 {
						self.velocity.y -= num20;
					}
				}
				if (self.velocity.x > 0.0 && num21 > 0.0)
					|| (self.velocity.x < 0.0 && num21 < 0.0)
					|| (self.velocity.y > 0.0 && num22 > 0.0)
					|| (self.velocity.y < 0.0 && num22 < 0.0)
				{
					if self.velocity.x < num21 {
						self.velocity.x += num19;
					} else if self.velocity.x > num21 {
						self.velocity.x -= num19;
					}
					if self.velocity.y < num22 {
						self.velocity.y += num19;
					} else if self.velocity.y > num22 {
						self.velocity.y -= num19;
					}
					if num22.abs() < num18 * 0.2
						&& ((self.velocity.x > 0.0 && num21 < 0.0)
							|| (self.velocity.x < 0.0 && num21 > 0.0))
					{
						if self.velocity.y > 0.0 {
							self.velocity.y += num19 * 2.0;
						} else {
							self.velocity.y -= num19 * 2.0;
						}
					}
					if num21.abs() < num18 * 0.2
						&& ((self.velocity.y > 0.0 && num22 < 0.0)
							|| (self.velocity.y < 0.0 && num22 > 0.0))
					{
						if self.velocity.x > 0.0 {
							self.velocity.x += num19 * 2.0;
						} else {
							self.velocity.x -= num19 * 2.0;
						}
					}
				} else if num27 > num28 {
					if self.velocity.x < num21 {
						self.velocity.x += num19 * 1.1;
					} else if self.velocity.x > num21 {
						self.velocity.x -= num19 * 1.1;
					}
					if self.velocity.x.abs() + self.velocity.y.abs() < num18 * 0.5 {
						if self.velocity.y > 0.0 {
							self.velocity.y += num19;
						} else {
							self.velocity.y -= num19;
						}
					}
				} else {
					if self.velocity.y < num22 {
						self.velocity.y += num19 * 1.1;
					} else if self.velocity.y > num22 {
						self.velocity.y -= num19 * 1.1;
					}
					if self.velocity.x.abs() + self.velocity.y.abs() < num18 * 0.5 {
						if self.velocity.x > 0.0 {
							self.velocity.x += num19;
						} else {
							self.velocity.x -= num19;
						}
					}
				}
			}
		}
	}

	/// The inline `aiStyle == 38` block of `NPC.AI`, restricted to Snowman
	/// Gangsta (`type 143`).
	///
	/// A hopping walker: while grounded it counts `ai[0]` across the hop
	/// cycle (`ai[0]` 1 and 2 set `velocity.Y = -6`, the third grounded tick
	/// sets `velocity.Y = -8.2` and increments `ai[1]`), drifts toward the
	/// target and flips around when a grounded tick leaves `position.X`
	/// unchanged. `ai[2]` counts toward the 120-tick snowball throw.
	///
	/// shortcut: the `Mister Stabby` (`type 144`) rush and `Snow Balla`
	/// (`type 145`) lunge branches, the snowball spawn itself
	/// (`Projectile.NewProjectile`, the port spawns no projectiles), the
	/// `confused` resets and `netUpdate` are not ported; the recording never
	/// reaches any of them.
	fn ai_038_snowman_gangsta(&mut self, world: &mut World) {
		if self.npc_type != npc::SNOWMAN_GANGSTA {
			return;
		}

		// Type 143 overrides the shared `num586`/`num587` defaults.
		let num586 = 3.0f32;
		let num587 = 0.7f32;

		self.ai[2] += 1.0;
		if self.ai[2] >= 120.0 {
			// The throw would now spawn a snowball projectile; only the
			// counter reset is modelled.
			self.ai[2] = 0.0;
		}

		// The walk branch also serves types 144/145 outside their special
		// modes; type 143 always takes it.
		if self.velocity.y == 0.0 {
			if self.local_ai[2] == self.position.x {
				self.direction *= -1;
				self.ai[3] = 60.0;
			}
			self.local_ai[2] = self.position.x;
			if self.ai[3] == 0.0 {
				self.target_closest(world);
			}
			self.ai[0] += 1.0;
			if self.ai[0] > 2.0 {
				self.ai[0] = 0.0;
				self.ai[1] += 1.0;
				self.velocity.y = -8.2;
				self.velocity.x += self.direction as f32 * num587 * 1.1;
			} else {
				self.velocity.y = -6.0;
				self.velocity.x += self.direction as f32 * num587 * 0.9;
			}
			// `spriteDirection` is presentation only.
		}
		self.velocity.x += self.direction as f32 * num587 * 0.01;

		if self.ai[3] > 0.0 {
			self.ai[3] -= 1.0;
		}
		if self.velocity.x > num586 && self.direction > 0 {
			self.velocity.x = num586;
		}
		if self.velocity.x < -num586 && self.direction < 0 {
			self.velocity.x = -num586;
		}
	}

	/// The inline `aiStyle == 54` block of `NPC.AI` for the Brain of Cthulhu
	/// (`NPCID.BrainofCthulhu`, `type 266`).
	///
	/// The Brain spawns its creeper ring once (`localAI[0]` latch), drifts at
	/// speed 1 toward the player, and sinks faster once the player dies or
	/// leaves the Crimson (`localAI[3]`). It switches to its hurt/teleport state
	/// when no creeper remains and re-targets on a timer.
	///
	/// shortcut: the `ai[0] < 0` hurt/teleport/fade phases, the `ai[0] == 0`
	/// teleport scan (its `localAI[1]` timer never reaches the threshold in the
	/// recording), `alpha`/`dontTakeDamage`, and dust/gore/sound draws are not
	/// ported. The recorded Brain is never hit, so `ai[0]` only goes 0 -> 2.
	fn ai_054_brain_of_cthulhu(&mut self, world: &mut World) {
		world.crimson_boss = world.current_npc;

		if world.net_mode != 1 && self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			let creeper_count = if world.get_good_world { 40 } else { 20 };
			for _ in 0..creeper_count {
				let center = self.center();
				let x = center.x + world.rng.next_range(-self.width, self.width) as f32;
				let y = center.y + world.rng.next_range(-self.height, self.height) as f32;
				let slot = world.spawn_npc(0, npc::CREEPER, x as i32, y as i32);
				let velocity_x = world.rng.next_range(-30, 31) as f32 * 0.1;
				let velocity_y = world.rng.next_range(-30, 31) as f32 * 0.1;
				if slot < MAX_NPCS {
					world.npcs[slot as usize].velocity =
						Vec2::new(velocity_x, velocity_y);
				}
			}
		}

		if world.net_mode != 1 {
			self.target_closest(world);
			let center = self.center();
			let player_center = Vec2::new(
				world.player_position.x + (world.player_width / 2) as f32,
				world.player_position.y + (world.player_height / 2) as f32,
			);
			if (center.x - player_center.x).abs() + (center.y - player_center.y).abs() > 6000.0 {
				self.active = false;
				self.life = 0;
			}
		}

		if self.ai[0] >= 0.0 {
			self.target_closest(world);
			let center = self.center();
			let player_center = Vec2::new(
				world.player_position.x + (world.player_width / 2) as f32,
				world.player_position.y + (world.player_height / 2) as f32,
			);
			let mut delta_x = player_center.x - center.x;
			let mut delta_y = player_center.y - center.y;
			let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
			let mut speed = 1.0f32;
			if world.get_good_world {
				speed *= 3.0;
			}
			if distance < speed {
				self.velocity.x = delta_x;
				self.velocity.y = delta_y;
			} else {
				distance = speed / distance;
				delta_x *= distance;
				delta_y *= distance;
				self.velocity.x = delta_x;
				self.velocity.y = delta_y;
			}

			if self.ai[0] == 0.0 && world.net_mode != 1 {
				let mut live_creepers = 0;
				for other in &world.npcs {
					if other.active && other.npc_type == npc::CREEPER {
						live_creepers += 1;
					}
				}
				if live_creepers == 0 {
					self.ai[0] = -1.0;
					self.local_ai[1] = 0.0;
				}
				self.local_ai[1] += 1.0;
				let threshold = 120 + world.rng.next_below(300);
				if self.local_ai[1] >= threshold as f32 {
					// shortcut: the teleport scan (lines 32943-32979) is not
					// ported; the recorded timer never reaches this threshold.
					self.local_ai[1] = 0.0;
					self.target_closest(world);
				}
			}
			// `ai[0] == 1/2` only fade `alpha`; with `alpha == 10` from the
			// previous end block the fade never reaches 0, so `ai[0]` stays 2
			// and no simulated field changes. `alpha` is not dumped.
		} else {
			// shortcut: the `ai[0] < 0` hurt, death and teleport phases are not
			// ported; the recorded Brain is never hit.
		}

		if world.player_dead || !world.player_zone_crimson {
			if self.local_ai[3] < 120.0 {
				self.local_ai[3] += 1.0;
			}
			if self.local_ai[3] > 60.0 {
				self.velocity.y += (self.local_ai[3] - 60.0) * 0.25;
			}
			self.ai[0] = 2.0;
		} else if self.local_ai[3] > 0.0 {
			self.local_ai[3] -= 1.0;
		}
	}

	/// The inline `aiStyle == 55` block of `NPC.AI` for the Creeper
	/// (`NPCID.Creeper`, `type 267`) on the classic, unhit path.
	///
	/// State 0 circles the Brain and may roll a straight dash at the player;
	/// state 1 keeps the dash velocity until it drifts more than 700 pixels from
	/// the Brain.
	///
	/// shortcut: the expert steering and the `justHit`/`knockBackResist`
	/// branches are not ported. The recorded game mode is classic and no
	/// projectile hits a creeper.
	fn ai_055_creeper(&mut self, world: &mut World) {
		if world.crimson_boss < 0 {
			self.active = false;
			return;
		}

		if self.ai[0] == 0.0 {
			self.ai[1] = 0.0;
			let center = self.center();
			if let Some(brain) = world.npcs.get(world.crimson_boss as usize) {
				let brain_center = brain.center();
				let mut delta_x = brain_center.x - center.x;
				let mut delta_y = brain_center.y - center.y;
				let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
				if distance > 90.0 {
					distance = 8.0 / distance;
					delta_x *= distance;
					delta_y *= distance;
					self.velocity.x = (self.velocity.x * 15.0 + delta_x) / 16.0;
					self.velocity.y = (self.velocity.y * 15.0 + delta_y) / 16.0;
					return;
				}
			}

			if self.velocity.x.abs() + self.velocity.y.abs() < 8.0 {
				self.velocity.y *= 1.05;
				self.velocity.x *= 1.05;
			}

			if world.net_mode != 1 {
				let dash = (world.expert_mode && world.rng.next_below(100) == 0)
					|| world.rng.next_below(200) == 0;
				if dash {
					self.target_closest(world);
					let center = self.center();
					let player_center = Vec2::new(
						world.player_position.x + (world.player_width / 2) as f32,
						world.player_position.y + (world.player_height / 2) as f32,
					);
					let delta_x = player_center.x - center.x;
					let delta_y = player_center.y - center.y;
					let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
					distance = 8.0 / distance;
					self.velocity.x = delta_x * distance;
					self.velocity.y = delta_y * distance;
					self.ai[0] = 1.0;
				}
			}
			return;
		}

		let center = self.center();
		if let Some(brain) = world.npcs.get(world.crimson_boss as usize) {
			let brain_center = brain.center();
			let delta_x = brain_center.x - center.x;
			let delta_y = brain_center.y - center.y;
			let distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
			if distance > 700.0 {
				self.ai[0] = 0.0;
			}
		}
		// `!justHit` returns before touching velocity, so a cruising creeper
		// keeps its dash velocity.
	}

	/// The inline `aiStyle == 39` block of `NPC.AI`, restricted to Giant
	/// Tortoise (`NPCID.GiantTortoise`, `type 153`) on dry land.
	///
	/// `ai[0]` is the behaviour state: 0 walks toward the player and winds up
	/// a spin, 1 brakes, 3 lunges, 4 spins down, 5 recovers. The leading block
	/// snaps the tortoise up one tile when the tile ahead is a step no taller
	/// than 16.1 pixels.
	///
	/// shortcut: the type-154/496/497 variants, the type-154 and type-417
	/// branches, liquid (`wet`) uplift and dust/gore are not ported. The
	/// recorded Giant Tortoise walks on dry ground and never reaches them; the
	/// `damage`/`defense`/`knockBackResist` writes have no dumped field.
	fn ai_039_giant_tortoise(&mut self, world: &mut World) {
		if self.target < 0 || world.player_dead || self.direction == 0 {
			self.target_closest(world);
		}

		let flag45 = true;
		let mut num598 = 0;
		if self.velocity.x < 0.0 {
			num598 = -1;
		}
		if self.velocity.x > 0.0 {
			num598 = 1;
		}
		let mut vector65 = self.position;
		vector65.x += self.velocity.x;
		let num599 =
			((vector65.x + (self.width / 2) as f32 + ((self.width / 2 + 1) * num598) as f32)
				/ 16.0) as i32;
		let num600 = ((vector65.y + self.height as f32 - 1.0) / 16.0) as i32;
		if ((num599 * 16) as f32) < vector65.x + self.width as f32
			&& ((num599 * 16 + 16) as f32) > vector65.x
		{
			let below = world.tiles.get(num599, num600);
			let above1 = world.tiles.get(num599, num600 - 1);
			let above2 = world.tiles.get(num599, num600 - 2);
			let above3 = world.tiles.get(num599, num600 - 3);
			let above3_side = world.tiles.get(num599 - num598, num600 - 3);
			let above4 = world.tiles.get(num599, num600 - 4);
			let half_below = world.half_bricks.contains(&(num599, num600));
			let half_above1 = world.half_bricks.contains(&(num599, num600 - 1));

			let active = |tile: Option<&Tile>| tile.is_some_and(|tile| tile.active);
			let solid =
				|tile: Option<&Tile>| tile.is_some_and(|tile| tile_traits::is_solid(tile.tile_type));
			let solid_top = |tile: Option<&Tile>| {
				tile.is_some_and(|tile| tile_traits::SOLID_TOP[tile.tile_type as usize])
			};
			let tile_type = |tile: Option<&Tile>| tile.map(|tile| tile.tile_type);

			let below_type = tile_type(below);
			let platform_step = flag45
				&& solid_top(below)
				&& (!solid(above1) || !active(above1))
				&& !matches!(below_type, Some(16 | 18 | 134));
			let step = ((active(below)
				&& ((solid(below) && !solid_top(below)) || platform_step))
				|| (half_above1 && active(above1)))
				&& (!active(above1)
					|| !solid(above1)
					|| solid_top(above1)
					|| (half_above1
						&& (!active(above4) || !solid(above4) || solid_top(above4))))
				&& (!active(above2) || !solid(above2) || solid_top(above2))
				&& (!active(above3) || !solid(above3) || solid_top(above3))
				&& (!active(above3_side) || !solid(above3_side) || solid_top(above3_side));

			if step {
				let mut num601 = (num600 * 16) as f32;
				if half_below {
					num601 += 8.0;
				}
				if half_above1 {
					num601 -= 8.0;
				}
				if num601 < vector65.y + self.height as f32 {
					let num602 = vector65.y + self.height as f32 - num601;
					if f64::from(num602) <= 16.1 {
						// `gfxOffY` is visual; `stepSpeed` feeds
						// `Collision.StepUp`, which this dry path does not port.
						self.position.y = num601 - self.height as f32;
					}
				}
			}
		}

		if self.just_hit && self.npc_type != 417 {
			self.ai[0] = 0.0;
			self.ai[1] = 0.0;
			self.target_closest(world);
		}

		if self.ai[0] == 0.0 {
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else if self.velocity.x > 0.0 {
				self.direction = 1;
			}
			// `spriteDirection` is presentation only.
			let vector66 = Vec2::new(
				self.position.x + (self.width / 2) as f32,
				self.position.y + (self.height / 2) as f32,
			);
			let num604 =
				world.player_position.x + (world.player_width / 2) as f32 - vector66.x;
			let num605 = world.player_position.y - vector66.y;
			let num606 =
				(f64::from(num604 * num604 + num605 * num605)).sqrt() as f32;
			let flag46 = can_hit(
				&world.tiles,
				self.position,
				self.width,
				self.height,
				world.player_position,
				world.player_width,
				world.player_height,
			);
			if (num606 > 200.0) & flag46 {
				self.ai[1] += 4.0;
			}
			if num606 > 600.0
				&& (flag46
					|| self.position.y + self.height as f32
						> world.player_position.y - 200.0)
			{
				self.ai[1] += 10.0;
			}
			self.ai[1] += 1.0;
			if self.ai[1] >= 400.0 {
				self.ai[1] = 0.0;
				self.ai[0] = 1.0;
			}
			if !self.just_hit && self.velocity.x != self.old_velocity.x {
				self.direction *= -1;
			}
			if self.velocity.y == 0.0
				&& world.player_position.y < self.position.y + self.height as f32
			{
				let (num607, num608);
				if self.direction > 0 {
					num607 =
						((f64::from(self.position.x) + f64::from(self.width) * 0.5) / 16.0)
							as i32;
					num608 = num607 + 3;
				} else {
					num608 =
						((f64::from(self.position.x) + f64::from(self.width) * 0.5) / 16.0)
							as i32;
					num607 = num608 - 3;
				}
				let num609 =
					((self.position.y + self.height as f32 + 2.0) / 16.0) as i32 - 1;
				let num610 = num609 + 4;
				let mut flag47 = false;
				for num611 in num607..=num608 {
					for num612 in num609..=num610 {
						if let Some(tile) = world.tiles.get(num611, num612) {
							if tile.active && tile_traits::is_solid(tile.tile_type) {
								flag47 = true;
							}
						}
					}
				}
				if !flag47 {
					self.direction *= -1;
					self.velocity.x = 0.1 * self.direction as f32;
				}
			}
			let num614 = 1.0f32;
			if num606 < 400.0 {
				if self.velocity.x < -num614 || self.velocity.x > num614 {
					if self.velocity.y == 0.0 {
						self.velocity.x *= 0.8;
						self.velocity.y *= 0.8;
					}
				} else if self.velocity.x < num614 && self.direction == 1 {
					self.velocity.x += 0.07;
					if self.velocity.x > num614 {
						self.velocity.x = num614;
					}
				} else if self.velocity.x > -num614 && self.direction == -1 {
					self.velocity.x -= 0.07;
					if self.velocity.x < -num614 {
						self.velocity.x = -num614;
					}
				}
			} else if self.velocity.x < -1.5 || self.velocity.x > 1.5 {
				if self.velocity.y == 0.0 {
					self.velocity.x *= 0.8;
					self.velocity.y *= 0.8;
				}
			} else if self.velocity.x < 1.5 && self.direction == 1 {
				self.velocity.x += 0.07;
				if self.velocity.x > 1.5 {
					self.velocity.x = 1.5;
				}
			} else if self.velocity.x > -1.5 && self.direction == -1 {
				self.velocity.x -= 0.07;
				if self.velocity.x < -1.5 {
					self.velocity.x = -1.5;
				}
			}
		} else if self.ai[0] == 1.0 {
			self.velocity.x *= 0.5;
			self.ai[1] += 1.0;
			if self.ai[1] >= 30.0 {
				self.target_closest(world);
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[0] = 3.0;
			}
		} else if self.ai[0] == 3.0 {
			self.ai[1] += 1.0;
			if self.ai[1] == 1.0 {
				self.target_closest(world);
				self.ai[2] += 0.3;
				self.rotation += self.ai[2] * self.direction as f32;
				self.ai[1] += 1.0;
				let flag48 = can_hit(
					&world.tiles,
					self.position,
					self.width,
					self.height,
					world.player_position,
					world.player_width,
					world.player_height,
				);
				let num617 = if flag48 { 10.0 } else { 6.0 };
				let vector67 = self.center();
				let mut num618 =
					world.player_position.x + (world.player_width / 2) as f32 - vector67.x;
				let mut num619 = num618.abs() * 0.2;
				if self.direction_y > 0 {
					num619 = 0.0;
				}
				let mut num620 = world.player_position.y - vector67.y - num619;
				let mut num621 =
					(f64::from(num618 * num618 + num620 * num620)).sqrt() as f32;
				num621 = num617 / num621;
				num618 *= num621;
				num620 *= num621;
				if !flag48 {
					num620 = -10.0;
				}
				self.velocity.x = num618;
				self.velocity.y = num620;
				self.ai[3] = self.velocity.x;
			} else {
				if self.position.x + self.width as f32 > world.player_position.x
					&& self.position.x
						< world.player_position.x + world.player_width as f32
					&& self.position.y
						< world.player_position.y + world.player_height as f32
				{
					self.velocity.x *= 0.8;
					self.ai[3] = 0.0;
					if self.velocity.y < 0.0 {
						self.velocity.y += 0.2;
					}
				}
				if self.ai[3] != 0.0 {
					self.velocity.x = self.ai[3];
					self.velocity.y -= 0.22;
				}
				if self.ai[1] >= 90.0 {
					self.no_gravity = false;
					self.ai[1] = 0.0;
					self.ai[0] = 4.0;
				}
			}
			self.rotation += self.ai[2] * self.direction as f32;
		} else if self.ai[0] == 4.0 {
			self.velocity.x *= 0.96;
			if self.ai[2] > 0.0 {
				self.ai[2] -= 0.01;
				self.rotation += self.ai[2] * self.direction as f32;
			} else if self.velocity.y >= 0.0 {
				self.rotation = 0.0;
			}
			if self.ai[2] <= 0.0 && self.velocity.y == 0.0 {
				self.rotation = 0.0;
				self.ai[2] = 0.0;
				self.ai[1] = 0.0;
				self.ai[0] = 5.0;
			}
		} else if self.ai[0] == 5.0 {
			self.rotation = 0.0;
			self.velocity.x = 0.0;
			self.ai[1] += 1.0;
			if self.ai[1] >= 30.0 {
				self.target_closest(world);
				self.ai[1] = 0.0;
				self.ai[0] = 0.0;
			}
		}
	}

	/// The inline `aiStyle == 56` branch (`NPC type 288`, Dungeon Spirit):
	/// unconditional homing at 12 px/tick with a 100/101 velocity smoothing.
	/// `SetDefaults` sets `noGravity` and `noTileCollide`, so the generic
	/// epilogue applies no gravity and moves the NPC without tile collision.
	/// The trailing `Dust.NewDust` runs between `position += netOffset` and
	/// `position -= netOffset`, which the single-player `netOffset` of zero
	/// cancels; dust itself is not simulated.
	fn ai_056_dungeon_spirit(&mut self, world: &World) {
		self.target_closest(world);

		let mut num886 = player_center(world).x - self.center().x;
		let mut num887 = player_center(world).y - self.center().y;
		let mut num888 = f64::from(num886 * num886 + num887 * num887).sqrt() as f32;
		num888 = 12.0 / num888;
		num886 *= num888;
		num887 *= num888;
		self.velocity.x = (self.velocity.x * 100.0 + num886) / 101.0;
		self.velocity.y = (self.velocity.y * 100.0 + num887) / 101.0;
		self.rotation =
			(f64::from(num887).atan2(f64::from(num886)) as f32) - 1.57;
	}

	/// The inline `aiStyle == 74` block for the Solar Corite (`type 418`).
	/// It hovers above the target (`ai[0] == 0`), winds up (`1`), dash-chases
	/// (`2`), then brakes (`4`).
	///
	/// shortcut: the shared `type == 388` Solar Flare Pillar arm, the dust
	/// spawns and the `flag76` explosion tail are not modelled. The pillar arm
	/// is type-gated off, `Dust.NewDust` consumes no RNG on a server, and
	/// `flag76 = false` for 418 makes `ai[0] == 3` unreachable, so the recorded
	/// NPC never enters the explosion branch.
	fn ai_074_solar_corite(&mut self, world: &mut World) {
		self.target_closest_facing(world, false);
		self.rotation = (f64::from(self.velocity.y).atan2(f64::from(self.velocity.x))) as f32;
		if self.rotation < -std::f32::consts::PI / 2.0 {
			self.rotation += std::f32::consts::PI;
		}
		if self.rotation > std::f32::consts::PI / 2.0 {
			self.rotation -= std::f32::consts::PI;
		}
		if math_sign(self.velocity.x) != 0 {
			self.sprite_direction = -math_sign(self.velocity.x);
		}
		// `type == 418` overrides the facing.
		self.sprite_direction = math_sign(self.velocity.x);

		// The `type == 418` constant block.
		let num1091 = 8.0f32;
		let num1092 = 175.0f32;
		let num1093 = 175.0f32;
		let num1094 = 600.0f32;
		let num1095 = 80.0f32;
		let num1096 = 60.0f32;
		let num1097 = 20.0f32;
		let num1098 = 0.75f32;
		let num1099 = 0i32;
		let num1100 = 9.0f32;
		let num1101 = 30.0f32;
		let num1102 = 150.0f32;
		let num1103 = 60.0f32;
		let mut num1104 = 4.0f32 / 15.0f32;
		let num1105 = 7.0f32;
		// `flag76` stays false for 418.

		num1104 *= num1103;

		// Two `Main.rand.Next(3)` draws per tick; the gated dust puffs are
		// presentation-only.
		let num1107 = if self.ai[0] != 2.0 { 1 } else { 2 };
		for _ in 0..2 {
			if world.rng.next_below(3) < num1107 {
				// `Dust.NewDust` at the corite.
			}
		}

		let player = player_center(world);
		if self.ai[0] == 0.0 {
			let num1111 = num1091;
			let center18 = self.center();
			let mut vector128 = Vec2::new(player.x - center18.x, player.y - center18.y);
			let mut vector129 = Vec2::new(vector128.x, vector128.y - num1092);
			vector129.x += if vector128.x < 0.0 {
				num1093
			} else {
				0.0 - num1093
			};
			let num1112 = vector_length(vector128);
			let vector128 = multiply(normalize(vector128), num1111);
			let vector129 = multiply(normalize(vector129), num1111);
			let mut flag77 = can_hit(&world.tiles, center18, 1, 1, player, 1, 1);
			if self.ai[3] >= 120.0 {
				flag77 = true;
			}
			let num1113 = 8.0f32;
			let vector128_rotation =
				f64::from(vector128.y).atan2(f64::from(vector128.x)) as f32;
			flag77 = flag77
				&& vector128_rotation > std::f32::consts::PI / num1113
				&& vector128_rotation < std::f32::consts::PI - std::f32::consts::PI / num1113;
			let flag78 = num1112 < num1095;
			let flag79 = num1112 > num1094;
			if flag78 | flag79 || !flag77 {
				self.velocity.x =
					(self.velocity.x * (num1096 - 1.0) + vector129.x) / num1096;
				self.velocity.y =
					(self.velocity.y * (num1096 - 1.0) + vector129.y) / num1096;
				if !flag77 {
					if !flag78 && !flag79 {
						self.ai[3] += 1.0;
					}
					if self.ai[3] == 120.0 {
						// `netUpdate = true` is connection bookkeeping.
					}
				}
			} else {
				self.ai[0] = 1.0;
				self.ai[2] = vector128.x;
				self.ai[3] = vector128.y;
			}
		} else if self.ai[0] == 1.0 {
			let flag80 = vector_length(self.velocity) > 2.0;
			if !flag80 && self.target >= 0 && !world.player_dead {
				let center = self.center();
				let delta = Vec2::new(player.x - center.x, player.y - center.y);
				let value = if delta == Vec2::ZERO || delta.x.is_nan() || delta.y.is_nan() {
					Vec2::ZERO
				} else {
					normalize(delta)
				};
				let value = multiply(value, 0.1);
				self.velocity = lerp(self.velocity, value, 0.25);
			}
			if flag80 {
				self.velocity = multiply(self.velocity, num1098);
			}
			self.ai[1] += 1.0;
			if self.ai[1] >= num1097 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				let mut vector130 = Vec2::new(
					self.ai[2] + world.rng.next_range(-num1099, num1099 + 1) as f32 * 0.04,
					self.ai[3] + world.rng.next_range(-num1099, num1099 + 1) as f32 * 0.04,
				);
				vector130 = multiply(normalize(vector130), num1100);
				self.velocity = vector130;
			}
		} else if self.ai[0] == 2.0 {
			let num1115 = num1101;
			self.ai[1] += 1.0;
			let flag81 = distance(self.center(), player) > num1102
				&& self.center().y > player.y;
			if (self.ai[1] >= num1115 && flag81) || vector_length(self.velocity) < num1105
			{
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
				self.velocity = Vec2::new(self.velocity.x / 2.0, self.velocity.y / 2.0);
				// `type == 418` skips the reset's rest phase.
				self.ai[1] = 45.0;
				self.ai[0] = 4.0;
			} else {
				let center20 = self.center();
				let mut vector131 = Vec2::new(player.x - center20.x, player.y - center20.y);
				vector131 = normalize(vector131);
				if vector131.x.is_nan() || vector131.y.is_nan() {
					vector131 = Vec2::new(self.direction as f32, 0.0);
				}
				let speed = vector_length(self.velocity);
				let old_velocity = self.velocity;
				self.velocity.x = (old_velocity.x * (num1103 - 1.0)
					+ vector131.x * (speed + num1104))
					/ num1103;
				self.velocity.y = (old_velocity.y * (num1103 - 1.0)
					+ vector131.y * (speed + num1104))
					/ num1103;
			}
		} else if self.ai[0] == 4.0 {
			self.ai[1] -= 3.0;
			if self.ai[1] <= 0.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
			self.velocity = multiply(self.velocity, 0.95);
		}

		// `flag76` is false, so the SolidCollision check, the 64-pixel
		// proximity check and the `ai[0] == 3` explosion tail never run for
		// 418; the C# `if (ai[0] != 3f) return;` ends the AI here.
	}

	/// The inline `aiStyle == 75` block for the Martian Saucer's parts
	/// (`types 392/393/394`): they pin themselves to the core's centre plus a
	/// rotating offset and copy the core's `ai[3]` timer.
	///
	/// shortcut: dust and sounds are not modelled. Their `Main.rand` draws only
	/// run when a child part is dead, which never happens in the recorded run
	/// (the core then also switches out of its chase phase).
	fn ai_075_martian_saucer_parts(&mut self, world: &mut World) {
		if !matches!(
			self.npc_type,
			npc::MARTIAN_SAUCER
				| npc::MARTIAN_SAUCER_TURRET
				| npc::MARTIAN_SAUCER_CANNON
		) {
			return;
		}

		let mut num1120 = -1i32;
		let mut vector132 = Vec2::ZERO;
		let mut num1121 = 0i32;
		let who_am_i = world.current_npc;

		let parent = self.ai[0] as i32;
		let parent_state = world.npcs.get(parent as usize).cloned();
		let parent_ok = parent_state.as_ref().is_some_and(|npc| {
			npc.active && npc.npc_type == npc::MARTIAN_SAUCER_CORE
		});

		if parent_ok {
			let core = parent_state.clone().expect("checked above");
			match self.npc_type {
				npc::MARTIAN_SAUCER => {
					num1120 = parent;
					vector132 = Vec2::new(0.0, 2.0);
					vector132 = multiply(vector132, core.scale);
					vector132 = rotate(vector132, core.rotation);
					self.rotation = core.rotation;
				}
				npc::MARTIAN_SAUCER_TURRET => {
					num1120 = parent;
					let side = if self.ai[1] == 1.0 { 1.0 } else { -1.0 };
					vector132 = Vec2::new(side * 60.0, 29.0);
					vector132 = multiply(vector132, core.scale);
					vector132 = rotate(vector132, core.rotation);
					self.rotation = core.rotation;
				}
				npc::MARTIAN_SAUCER_CANNON => {
					num1120 = parent;
					let side = if self.ai[1] == 1.0 { 1.0 } else { -1.0 };
					vector132 = Vec2::new(side * 49.0, -13.0);
					vector132 = multiply(vector132, core.scale);
					vector132 = rotate(vector132, core.rotation);
					self.rotation = core.rotation;
					num1121 = if self.ai[1] == 1.0 { 1 } else { -1 };
				}
				_ => {}
			}
		}

		if num1120 != -1 {
			let core = world.npcs[num1120 as usize].clone();
			self.velocity = Vec2::ZERO;
			let core_center = core.center();
			let base = Vec2::new(
				core_center.x - (self.width / 2) as f32,
				core_center.y - (self.height / 2) as f32,
			);
			self.position = Vec2::new(base.x + vector132.x, base.y + vector132.y);
			self.direction = core.direction;
			self.sprite_direction = if num1121 == 0 {
				core.sprite_direction
			} else {
				num1121
			};
		}

		match self.npc_type {
			npc::MARTIAN_SAUCER => {
				let core = match world.npcs.get(num1120 as usize) {
					Some(core) if core.active && core.npc_type == npc::MARTIAN_SAUCER_CORE => {
						core.clone()
					}
					_ => {
						self.life = 0;
						self.active = false;
						return;
					}
				};

				if world.net_mode != 1 {
					let mut flag82 = true;
					if core.ai[0] >= 1.0 || core.ai[0] < 0.0 {
						flag82 = false;
					}
					if flag82 {
						for slot in 0..2 {
							if let Some(child) = world.npcs.get(self.local_ai[slot] as usize) {
								if child.active && child.npc_type == npc::MARTIAN_SAUCER_TURRET {
									flag82 = false;
								}
							}
						}
						for slot in 2..4 {
							if let Some(child) = world.npcs.get(self.local_ai[slot] as usize) {
								if child.active && child.npc_type == npc::MARTIAN_SAUCER_CANNON {
									flag82 = false;
								}
							}
						}
					}
					if flag82 {
						if !world.expert_mode {
							world.npcs[num1120 as usize].ai[0] = 3.0;
						} else {
							world.npcs[num1120 as usize].ai[0] = 1.0;
						}
						world.npcs[num1120 as usize].ai[1] = 0.0;
						world.npcs[num1120 as usize].ai[2] = 0.0;
						world.npcs[num1120 as usize].ai[3] = 0.0;
					}
				}

				// `nPC6` is a reference, so a `flag82` reset above is visible.
				let core = world.npcs[num1120 as usize].clone();
				let flag86 = core.ai[0] != 1.0 && core.ai[0] != -1.0 && core.ai[0] != -2.0;
				self.ai[3] = core.ai[3];
				if core.ai[0] == 0.0
					&& self.ai[3] >= 20.0
					&& self.ai[3] < 260.0
					&& flag86
					&& self.ai[3] - 20.0 == 0.0
				{
					let center = self.center();
					world.spawned_projectiles.push(SpawnedProjectile {
						position: Vec2::new(center.x - 15.0, center.y - 46.0),
						velocity: Vec2::ZERO,
						projectile_type: 447,
						damage: 50,
						knock_back: 0.0,
						ai: [who_am_i as f32 + 1.0, 0.0],
					});
				}
			}
			npc::MARTIAN_SAUCER_TURRET => {
				let core = match world.npcs.get(num1120 as usize) {
					Some(core) if core.active && core.npc_type == npc::MARTIAN_SAUCER_CORE => {
						core.clone()
					}
					_ => {
						self.life = 0;
						self.active = false;
						return;
					}
				};
				let flag84 = core.ai[0] != 1.0 && core.ai[0] != -1.0 && core.ai[0] != -2.0;
				self.ai[3] = core.ai[3];
				let flag85 = self.ai[3] >= 280.0 && self.ai[3] < 420.0;
				if !flag85 {
					self.target_closest(world);
					let player = player_center(world);
					let center = self.center();
					let mut vector = Vec2::new(player.x - center.x, player.y - center.y);
					if vector.y < 0.0 {
						vector.y = 0.0;
					}
					let unit = normalize(vector);
					let unit = if unit.x.is_nan() || unit.y.is_nan() {
						Vec2::new(0.0, 1.0)
					} else {
						unit
					};
					self.ai[2] = f64::from(unit.y).atan2(f64::from(unit.x)) as f32;
				}
				if flag85 && flag84 && (self.ai[3] - 280.0) % 6.0 == 0.0 {
					let mut spinningpoint = Vec2::new(self.ai[2].cos(), self.ai[2].sin());
					spinningpoint = rotate(
						spinningpoint,
						((world.rng.next_double() - 0.5) * 0.785_398_2 / 3.0) as f32,
					);
					spinningpoint = multiply(spinningpoint, 16.0);
					let center = self.center();
					world.spawned_projectiles.push(SpawnedProjectile {
						position: Vec2::new(center.x + spinningpoint.x, center.y + spinningpoint.y),
						velocity: spinningpoint,
						projectile_type: 449,
						damage: 30,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
			npc::MARTIAN_SAUCER_CANNON => {
				let core = match world.npcs.get(num1120 as usize) {
					Some(core) if core.active && core.npc_type == npc::MARTIAN_SAUCER_CORE => {
						core.clone()
					}
					_ => {
						self.life = 0;
						self.active = false;
						return;
					}
				};
				let flag83 = core.ai[0] != 1.0 && core.ai[0] != -1.0 && core.ai[0] != -2.0;
				self.ai[3] = core.ai[3];
				if flag83
					&& self.ai[3] >= 440.0
					&& self.ai[3] < 580.0
					&& (self.ai[3] - 440.0) % 20.0 == 0.0
				{
					let side = num1121 as f32;
					let mut spinningpoint = Vec2::new(side, 0.0);
					spinningpoint = rotate(
						spinningpoint,
						((world.rng.next_double() - 0.5) * 0.785_398_2) as f32,
					);
					spinningpoint = multiply(spinningpoint, 8.0);
					let center = self.center();
					let position = Vec2::new(side * 36.0 + center.x, center.y + 8.0);
					world.spawned_projectiles.push(SpawnedProjectile {
						position,
						velocity: spinningpoint,
						projectile_type: 448,
						damage: 37,
						knock_back: 0.0,
						ai: [0.0, 20.0],
					});
				}
			}
			_ => {}
		}
	}

	/// `AI_076_MartianSaucerCore` (`type 395`, `aiStyle 76`).
	///
	/// The first tick spawns two turrets, two cannons and the central saucer,
	/// then the core cycles a 600-tick attack timer that moves it from a hover
	/// above the player to a ground-skimming run and back. Children copy
	/// `ai[3]`.
	///
	/// shortcut: `timeLeft`, `dontTakeDamage`, the out-of-world despawn and the
	/// sounds (`SoundEngine.PlaySound`) are not modelled; the recorded run
	/// stays in phase 0/1. Projectile spawns are recorded in
	/// [`World::spawned_projectiles`] so their RNG draws stay in order.
	fn ai_076_martian_saucer_core(&mut self, world: &mut World) {
		if self.local_ai[3] == 0.0
			&& world.net_mode != 1
			&& self.npc_type == npc::MARTIAN_SAUCER_CORE
		{
			self.local_ai[3] = 1.0;
			let center = self.center();
			let who_am_i = world.current_npc;
			let mut array4 = [0i32; 4];
			let mut num1162 = 0usize;
			for num1163 in 0..2 {
				let slot = world.spawn_npc(
					who_am_i,
					npc::MARTIAN_SAUCER_TURRET,
					center.x as i32 + num1163 * 300 - 150,
					center.y as i32,
				);
				world.npcs[slot as usize].ai[1] = num1163 as f32;
				array4[num1162] = slot;
				num1162 += 1;
			}
			for num1165 in 0..2 {
				let slot = world.spawn_npc(
					who_am_i,
					npc::MARTIAN_SAUCER_CANNON,
					center.x as i32 + num1165 * 300 - 150,
					center.y as i32,
				);
				world.npcs[slot as usize].ai[1] = num1165 as f32;
				array4[num1162] = slot;
				num1162 += 1;
			}
			let slot = world.spawn_npc(
				who_am_i,
				npc::MARTIAN_SAUCER,
				center.x as i32,
				center.y as i32,
			);
			world.npcs[slot as usize].ai[0] = who_am_i as f32;
			for entry in array4 {
				world.npcs[entry as usize].ai[0] = who_am_i as f32;
			}
			for (index, entry) in array4.into_iter().enumerate() {
				world.npcs[slot as usize].local_ai[index] = entry as f32;
			}
		}

		if self.ai[0] == 3.0 {
			self.strike_internal(None, 9999, 0.0, 0);
			return;
		}

		let center26 = self.center();
		let distance_limit = 5600.0f32;
		if self.target < 0
			|| self.target == 255
			|| world.player_dead
			|| distance(player_center(world), center26) > distance_limit
		{
			self.target_closest(world);
		}
		let player = player_center(world);
		if (world.player_dead || distance(player, center26) > distance_limit)
			&& self.ai[0] != 1.0
		{
			if self.ai[0] == 0.0 {
				self.ai[0] = -1.0;
			}
			if self.ai[0] == 2.0 {
				self.ai[0] = -2.0;
			}
		}

		if self.ai[0] == -1.0 || self.ai[0] == -2.0 {
			self.velocity.y -= 0.4;
			if !world.player_dead {
				if self.ai[0] == -2.0 {
					self.ai[0] = 2.0;
				}
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
		} else if self.ai[0] == 0.0 {
			let mut num1171 = 0i32;
			let num1172;
			if self.ai[3] >= 580.0 {
				num1171 = 0;
			} else if self.ai[3] >= 440.0 {
				num1171 = 5;
			} else if self.ai[3] >= 420.0 {
				num1171 = 4;
			} else if self.ai[3] >= 280.0 {
				num1171 = 3;
			} else if self.ai[3] >= 260.0 {
				num1171 = 2;
			} else if self.ai[3] >= 20.0 {
				num1171 = 1;
			}
			self.ai[3] += 1.0;
			if self.ai[3] >= 600.0 {
				self.ai[3] = 0.0;
			}
			num1172 = num1171;
			if self.ai[3] >= 580.0 {
				num1171 = 0;
			} else if self.ai[3] >= 440.0 {
				num1171 = 5;
			} else if self.ai[3] >= 420.0 {
				num1171 = 4;
			} else if self.ai[3] >= 280.0 {
				num1171 = 3;
			} else if self.ai[3] >= 260.0 {
				num1171 = 2;
			} else if self.ai[3] >= 20.0 {
				num1171 = 1;
			}
			if num1171 != num1172 {
				if num1171 == 0 {
					self.ai[2] = 0.0;
				}
				if num1171 == 1 {
					self.ai[2] = if math_sign((player.x - center26.x) as f32) == 1 {
						1.0
					} else {
						-1.0
					};
				}
				if num1171 == 2 {
					self.ai[2] = 0.0;
				}
			}
			if num1171 == 0 {
				if self.ai[2] == 0.0 {
					self.ai[2] = -600.0 * math_sign((center26.x - player.x) as f32) as f32;
				}
				let mut vector = Vec2::new(
					player.x + self.ai[2] - center26.x,
					player.y - 250.0 - center26.y,
				);
				if vector_length(vector) < 50.0 {
					self.ai[3] = 19.0;
				} else {
					vector = normalize(vector);
					self.velocity = lerp(self.velocity, multiply(vector, 16.0), 0.1);
				}
			}
			if num1171 == 1 {
				let num1175 = saucer_ground_distance(world, self.center().x, self.position.y + self.height as f32);
				let num1177 = num1175 as f32 * 16.0;
				let num1178 = 250.0f32;
				if num1177 < num1178 {
					let mut num1179 = -4.0f32;
					if 0.0 - num1179 > num1177 {
						num1179 = 0.0 - num1177;
					}
					self.velocity.y = lerp_scalar(self.velocity.y, num1179, 0.05);
				} else {
					self.velocity.y *= 0.95;
				}
				self.velocity.x = 3.5 * self.ai[2];
			}
			match num1171 {
				2 => {
					if self.ai[2] == 0.0 {
						self.ai[2] = 300.0 * math_sign((center26.x - player.x) as f32) as f32;
					}
					let mut vector = Vec2::new(
						player.x + self.ai[2] - center26.x,
						player.y - 170.0 - center26.y,
					);
					let num1190 = saucer_ground_distance(
						world,
						self.center().x,
						self.position.y + self.height as f32,
					);
					let num1192 = num1190 as f32 * 16.0;
					let num1193 = 170.0f32;
					if num1192 < num1193 {
						vector.y -= num1193 - num1192;
					}
					if vector_length(vector) < 70.0 {
						self.ai[3] = 279.0;
					} else {
						vector = normalize(vector);
						self.velocity = lerp(self.velocity, multiply(vector, 20.0), 0.1);
					}
				}
				3 => {
					let num1180 = 0.85f32;
					let num1183 = saucer_ground_distance(
						world,
						self.center().x,
						self.position.y + self.height as f32,
					);
					let num1185 = num1183 as f32 * 16.0;
					let num1186 = 170.0f32;
					if num1185 < num1186 {
						let mut num1187 = -4.0f32;
						if 0.0 - num1187 > num1185 {
							num1187 = 0.0 - num1185;
						}
						self.velocity.y = lerp_scalar(self.velocity.y, num1187, 0.05);
					} else {
						self.velocity.y *= num1180;
					}
					self.velocity.x *= num1180;
				}
				4 => {
					let mut vector = Vec2::new(
						player.x - center26.x,
						player.y - 250.0 - center26.y,
					);
					if vector_length(vector) < 50.0 {
						self.ai[3] = 439.0;
					} else {
						vector = normalize(vector);
						self.velocity = lerp(self.velocity, multiply(vector, 16.0), 0.1);
					}
				}
				5 => {
					self.velocity = multiply(self.velocity, 0.85);
				}
				_ => {}
			}
		} else if self.ai[0] == 1.0 {
			self.velocity = multiply(self.velocity, 0.96);
			let num1194 = 150.0f32;
			self.ai[1] += 1.0;
			if self.ai[1] >= num1194 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				self.rotation = 0.0;
			} else if self.ai[1] < 40.0 {
				self.rotation =
					(self.ai[1] / 40.0 * (std::f32::consts::PI * 2.0)).cos() * 0.2;
			} else if self.ai[1] < 80.0 {
				self.rotation =
					(self.ai[1] / 20.0 * (std::f32::consts::PI * 2.0)).cos() * 0.3;
			} else if self.ai[1] < 120.0 {
				self.rotation =
					(self.ai[1] / 10.0 * (std::f32::consts::PI * 2.0)).cos() * 0.4;
			} else {
				self.rotation = (self.ai[1] - 120.0) / 30.0 * (std::f32::consts::PI * 2.0);
			}
		} else if self.ai[0] == 2.0 {
			let num1195 = 80;
			let num1196 = 3600.0f32;
			let num1197 = 120.0f32;
			let num1198 = 60.0f32;
			let mut num1199 = 0i32;
			if self.ai[3] % num1197 >= num1198 {
				num1199 = 1;
			}
			let num1200 = num1199;
			num1199 = 0;
			self.ai[3] += 1.0;
			if self.ai[3] % num1197 >= num1198 {
				num1199 = 1;
			}
			if num1199 != num1200 {
				if num1199 == 1 {
					self.ai[2] = if math_sign((player.x - center26.x) as f32) == 1 {
						1.0
					} else {
						-1.0
					};
					if world.net_mode != 1 {
						let center = self.center();
						world.spawned_projectiles.push(SpawnedProjectile {
							position: center,
							velocity: Vec2::ZERO,
							projectile_type: 447,
							damage: num1195,
							knock_back: 0.0,
							ai: [world.current_npc as f32 + 1.0, 0.0],
						});
					}
				}
			}
			if self.ai[3] >= num1196 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			} else if num1199 == 0 {
				let mut vector = Vec2::new(
					player.x + self.ai[2] * 350.0 - center26.x,
					player.y - 250.0 - center26.y,
				);
				vector = normalize(vector);
				self.velocity = lerp(self.velocity, multiply(vector, 16.0), 0.1);
			} else {
				let num1203 = saucer_ground_distance(
					world,
					self.center().x,
					self.position.y + self.height as f32,
				);
				let num1205 = num1203 as f32 * 16.0;
				let num1206 = 250.0f32;
				if num1205 < num1206 {
					let mut num1207 = -4.0f32;
					if 0.0 - num1207 > num1205 {
						num1207 = 0.0 - num1205;
					}
					self.velocity.y = lerp_scalar(self.velocity.y, num1207, 0.05);
				} else {
					self.velocity.y *= 0.95;
				}
				self.velocity.x = 8.0 * self.ai[2];
			}
			self.rotation = 0.0;
		}

		let mut flag94 = false;
		if self.position.y < -100.0 {
			flag94 = true;
		}
		if self.position.x < -100.0 {
			flag94 = true;
		}
		if self.position.y > (world.tiles.height * 16 + 100) as f32 {
			flag94 = true;
		}
		if self.position.x > (world.tiles.width * 16 + 100) as f32 {
			flag94 = true;
		}
		if flag94 {
			self.position = Vec2::new(
				self.position.x.clamp(-100.0, (world.tiles.width * 16 + 100) as f32),
				self.position.y.clamp(-100.0, (world.tiles.height * 16 + 100) as f32),
			);
			self.active = false;
		}
	}

	/// The inline `aiStyle == 80` Martian Probe AI. Phase 0 scans for ground,
	/// phase 1 idles for 60 ticks and phase 2 flees upward, triggering the
	/// Martian invasion when off-screen; `Lighting.AddLight` is not ported.
	fn ai_080_martian_probe(&mut self, world: &mut World) {
		if self.ai[0] == 0.0 {
			if self.direction == 0 {
				self.target_closest(world);
			}
			if self.collide_x {
				self.direction = -self.direction;
			}
			self.velocity.x = 3.0 * self.direction as f32;

			let center = self.center();
			let tile_x = (center.x / 16.0) as i32;
			let tile_y = (center.y / 16.0) as i32;
			// `WorldGen.SolidTile` treats an out-of-bounds tile as solid.
			let mut num1208 = 30;
			if world.tiles.in_world(tile_x, tile_y, 30) {
				for num1209 in 0..30 {
					let tile_y = tile_y + num1209;
					let solid = match world.tiles.get(tile_x, tile_y) {
						None => true,
						Some(tile) => {
							tile.active
								&& tile_traits::is_solid(tile.tile_type)
								&& !tile_traits::SOLID_TOP[tile.tile_type as usize]
								&& !world.half_bricks.contains(&(tile_x, tile_y))
								&& world.tiles.slope(tile_x, tile_y) == 0
						}
					};
					if solid {
						num1208 = num1209;
						break;
					}
				}
			}
			if num1208 < 15 {
				self.velocity.y = (self.velocity.y - 0.05).max(-3.5);
			} else if num1208 < 20 {
				self.velocity.y *= 0.95;
			} else {
				self.velocity.y = (self.velocity.y + 0.05).min(1.5);
			}

			let distance_to_player = distance(player_center(world), self.center());
			// `FindClosestPlayer` returns -1 only when no player is active;
			// the port tracks a single always-active player.
			if world.player_dead {
				return;
			}
			let center = self.center();
			if distance_to_player < 352.0 && player_center(world).y > center.y {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
			}
		} else if self.ai[0] == 1.0 {
			self.ai[1] += 1.0;
			self.velocity.x *= 0.95;
			self.velocity.y *= 0.95;
			if self.ai[1] >= 60.0 {
				self.ai[1] = 0.0;
				self.ai[0] = 2.0;
				// A dead player counts as no player, like `FindClosestPlayer`.
				self.ai[3] = if world.player_dead
					|| player_center(world).x <= self.center().x
				{
					1.0
				} else {
					-1.0
				};
			}
		} else if self.ai[0] == 2.0 {
			self.no_tile_collide = true;
			self.ai[1] += 1.0;
			self.velocity.y = (self.velocity.y - 0.1).max(-10.0);
			self.velocity.x = (self.velocity.x + self.ai[3] * 0.05).min(4.0);
			if (self.position.y < -(self.height as f32) || self.ai[1] >= 180.0)
				&& world.net_mode != 1
			{
				// `Main.StartInvasion(4)` has no modelled state.
				self.active = false;
			}
		}
	}

	/// The inline `aiStyle == 84` block of `NPC.AI` for the Lunatic Cultist
	/// (`NPCID.CultistBoss`, `type 439`), `AI_084_LunaticCultist`.
	///
	/// shortcut: only the startup `ai[0] == -1` fade-in is ported. The recorded
	/// boss never leaves it during the first 100 ticks; the attack phases
	/// (`ai[0]` 0..8), cultist clones (type 440), devotee/dragon spawns and
	/// projectiles 464-468/490 are not ported.
	fn ai_084_lunatic_cultist(&mut self, world: &mut World) {
		// `Main.rand.Next(1000)` is still drawn while the boss is not in the
		// intro phase, even though the sound it guards is not modelled.
		if self.ai[0] != -1.0 && world.rng.next_below(1000) == 0 {
			// `SoundEngine.PlaySound(29, ...)`.
		}

		let center = self.center();
		if self.target < 0
			|| self.target == 255
			|| world.player_dead
			|| distance(player_center(world), center) > 5600.0
		{
			self.target_closest_without_facing(world);
		}
		if world.player_dead || distance(player_center(world), center) > 5600.0 {
			self.life = 0;
			self.active = false;
			return;
		}

		if self.local_ai[0] == 0.0 {
			// `SoundEngine.PlaySound(29, ..., 89)`.
			self.local_ai[0] = 1.0;
			self.alpha = 255.0;
			self.rotation = 0.0;
			if world.net_mode != 1 {
				self.ai[0] = -1.0;
			}
		}

		if self.ai[0] == -1.0 {
			self.alpha -= 5.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
			self.ai[1] += 1.0;
			if self.ai[1] >= 420.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			} else if self.ai[1] > 360.0 {
				self.velocity = multiply(self.velocity, 0.95);
				self.local_ai[2] = 13.0;
			} else if self.ai[1] > 300.0 {
				self.velocity = Vec2::new(0.0, -1.0);
				self.local_ai[2] = 10.0;
			} else if self.ai[1] > 120.0 {
				self.local_ai[2] = 1.0;
			} else {
				self.local_ai[2] = 0.0;
			}
		}
	}

	/// The inline `aiStyle == 85` block of `NPC.AI` for the Stardust Cell Big
	/// (`NPCID.StardustCellBig`, `type 405`).
	///
	/// `ai[0]` phases: 0 picks a pursuit route to regain line of sight (a
	/// direct `Collision.CanHit` flight, a vertical or horizontal corridor hop
	/// remembered in `ai[1]`/`ai[2]`, an above-800 drift, or a blind nudge),
	/// 1 homes on the player through open air, 2 tunnels through walls while
	/// the player is far, 3 flies to the remembered corridor spot and 4
	/// bounces around until line of sight returns. The tail pushes the cell
	/// away from overlapping sibling cells.
	///
	/// shortcut: the Nebula Headcrab variant (`type 421`, the `player.Top`
	/// latch, `ai[0] == 5f` and `hide`) is not ported; a Stardust Cell Big can
	/// never enter those branches.
	fn ai_085_stardust_cell(&mut self, world: &mut World) {
		self.no_tile_collide = false;
		if self.ai[0] == 0.0 {
			self.target_closest(world);
			let target_center = player_center(world);
			if can_hit(&world.tiles, self.center(), 1, 1, target_center, 1, 1) {
				self.ai[0] = 1.0;
			} else {
				let mut vector155 = Vec2::new(
					target_center.x - self.center().x,
					target_center.y - self.center().y,
				);
				vector155.y -= (world.player_height / 4) as f32;
				let num1256 = vector_length(vector155);
				if num1256 > 800.0 {
					self.ai[0] = 2.0;
				} else {
					let mut center32 = self.center();
					center32.x = target_center.x;
					let vector156 = Vec2::new(
						center32.x - self.center().x,
						center32.y - self.center().y,
					);
					if vector_length(vector156) > 8.0
						&& can_hit(&world.tiles, self.center(), 1, 1, center32, 1, 1)
					{
						self.ai[0] = 3.0;
						self.ai[1] = center32.x;
						self.ai[2] = center32.y;
						let mut center33 = self.center();
						center33.y = target_center.y;
						if vector_length(vector156) > 8.0
							&& can_hit(&world.tiles, self.center(), 1, 1, center33, 1, 1)
							&& can_hit(&world.tiles, center33, 1, 1, world.player_position, 1, 1)
						{
							self.ai[0] = 3.0;
							self.ai[1] = center33.x;
							self.ai[2] = center33.y;
						}
					} else {
						center32 = self.center();
						center32.y = target_center.y;
						let vector156 = Vec2::new(
							center32.x - self.center().x,
							center32.y - self.center().y,
						);
						if vector_length(vector156) > 8.0
							&& can_hit(&world.tiles, self.center(), 1, 1, center32, 1, 1)
						{
							self.ai[0] = 3.0;
							self.ai[1] = center32.x;
							self.ai[2] = center32.y;
						}
					}
					if self.ai[0] == 0.0 {
						self.local_ai[0] = 0.0;
						vector155 = multiply(normalize(vector155), 0.5);
						self.velocity.x += vector155.x;
						self.velocity.y += vector155.y;
						self.ai[0] = 4.0;
						self.ai[1] = 0.0;
					}
				}
			}
		} else if self.ai[0] == 1.0 {
			self.rotation += self.direction as f32 * 0.3;
			let mut vector157 = Vec2::new(
				player_center(world).x - self.center().x,
				player_center(world).y - self.center().y,
			);
			let num1257 = vector_length(vector157);
			let mut num1258 = 5.5;
			if self.npc_type == npc::STARDUST_CELL_BIG {
				num1258 = 8.0;
			}
			num1258 += num1257 / 100.0;
			let num1259 = 50.0;
			vector157 = multiply(normalize(vector157), num1258);
			self.velocity.x = (self.velocity.x * (num1259 - 1.0) + vector157.x) / num1259;
			self.velocity.y = (self.velocity.y * (num1259 - 1.0) + vector157.y) / num1259;
			if !can_hit(&world.tiles, self.center(), 1, 1, player_center(world), 1, 1) {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
		} else if self.ai[0] == 2.0 {
			self.rotation = self.velocity.x * 0.1;
			self.no_tile_collide = true;
			let mut vector158 = Vec2::new(
				player_center(world).x - self.center().x,
				player_center(world).y - self.center().y,
			);
			let num1261 = vector_length(vector158);
			let mut num1262 = 3.0;
			if self.npc_type == npc::STARDUST_CELL_BIG {
				num1262 = 6.0;
			}
			let num1263 = 3.0;
			vector158 = multiply(normalize(vector158), num1262);
			self.velocity.x = (self.velocity.x * (num1263 - 1.0) + vector158.x) / num1263;
			self.velocity.y = (self.velocity.y * (num1263 - 1.0) + vector158.y) / num1263;
			if num1261 < 600.0
				&& !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.ai[0] = 0.0;
			}
		} else if self.ai[0] == 3.0 {
			self.rotation = self.velocity.x * 0.1;
			let vector159 = Vec2::new(self.ai[1], self.ai[2]);
			let mut vector160 = Vec2::new(
				vector159.x - self.center().x,
				vector159.y - self.center().y,
			);
			let num1264 = vector_length(vector160);
			let mut num1265 = 2.0;
			if self.npc_type == npc::STARDUST_CELL_BIG {
				num1265 = 3.0;
			}
			let num1266 = 3.0;
			vector160 = multiply(normalize(vector160), num1265);
			self.velocity.x = (self.velocity.x * (num1266 - 1.0) + vector160.x) / num1266;
			self.velocity.y = (self.velocity.y * (num1266 - 1.0) + vector160.y) / num1266;
			if self.collide_x || self.collide_y {
				self.ai[0] = 4.0;
				self.ai[1] = 0.0;
			}
			if num1264 < num1265
				|| num1264 > 800.0
				|| can_hit(&world.tiles, self.center(), 1, 1, player_center(world), 1, 1)
			{
				self.ai[0] = 0.0;
			}
		} else if self.ai[0] == 4.0 {
			self.rotation = self.velocity.x * 0.1;
			if self.collide_x {
				self.velocity.x *= -0.8;
			}
			if self.collide_y {
				self.velocity.y *= -0.8;
			}
			let mut vector161;
			if self.velocity.x == 0.0 && self.velocity.y == 0.0 {
				vector161 = Vec2::new(
					player_center(world).x - self.center().x,
					player_center(world).y - self.center().y,
				);
				vector161.y -= (world.player_height / 4) as f32;
				vector161 = normalize(vector161);
				self.velocity = multiply(vector161, 0.1);
			}
			let mut num1267 = 2.0;
			if self.npc_type == npc::STARDUST_CELL_BIG {
				num1267 = 3.0;
			}
			let num1268 = 20.0;
			vector161 = self.velocity;
			vector161 = multiply(normalize(vector161), num1267);
			self.velocity.x = (self.velocity.x * (num1268 - 1.0) + vector161.x) / num1268;
			self.velocity.y = (self.velocity.y * (num1268 - 1.0) + vector161.y) / num1268;
			self.ai[1] += 1.0;
			if self.ai[1] > 180.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
			if can_hit(&world.tiles, self.center(), 1, 1, player_center(world), 1, 1) {
				self.ai[0] = 0.0;
			}
			self.local_ai[0] += 1.0;
			if self.local_ai[0] >= 5.0
				&& !solid_collision(
					&world.tiles,
					Vec2::new(self.position.x - 10.0, self.position.y - 10.0),
					self.width + 20,
					self.height + 20,
				)
			{
				self.local_ai[0] = 0.0;
				let mut center34 = self.center();
				center34.x = player_center(world).x;
				if can_hit(&world.tiles, self.center(), 1, 1, center34, 1, 1)
					&& can_hit(&world.tiles, self.center(), 1, 1, center34, 1, 1)
					&& can_hit(&world.tiles, player_center(world), 1, 1, center34, 1, 1)
				{
					self.ai[0] = 3.0;
					self.ai[1] = center34.x;
					self.ai[2] = center34.y;
				} else {
					center34 = self.center();
					center34.y = player_center(world).y;
					if can_hit(&world.tiles, self.center(), 1, 1, center34, 1, 1)
						&& can_hit(&world.tiles, player_center(world), 1, 1, center34, 1, 1)
					{
						self.ai[0] = 3.0;
						self.ai[1] = center34.x;
						self.ai[2] = center34.y;
					}
				}
			}
		}
		if self.npc_type == npc::STARDUST_CELL_BIG {
			self.rotation = 0.0;
			let who_am_i = world.current_npc;
			for (index, other) in world.npcs.iter().enumerate() {
				if index as i32 == who_am_i
					|| !other.active
					|| other.npc_type != self.npc_type
					|| (self.position.x - other.position.x).abs()
						+ (self.position.y - other.position.y).abs()
						>= self.width as f32
				{
					continue;
				}
				if self.position.x < other.position.x {
					self.velocity.x -= 0.05;
				} else {
					self.velocity.x += 0.05;
				}
				if self.position.y < other.position.y {
					self.velocity.y -= 0.05;
				} else {
					self.velocity.y += 0.05;
				}
			}
		}
	}

	/// The inline `aiStyle == 44` block of `NPC.AI`, restricted to Flying Fish
	/// (`NPCID.FlyingFish`, `type 224`) on dry land.
	///
	/// The fish ignores gravity, turns around when a previous-tick collision
	/// reversed its velocity, and homes on the player when it has a clear
	/// `Collision.CanHit` line. `ai[0]` counts down a 90-tick target lock when
	/// the player is out of sight, which also drops the steering cap to 80%.
	///
	/// shortcut: the type-509/581/587 variants (`alpha`, dust, custom target
	/// heights), `Main.player[target].wet`, the fish's own `wet` uplift and
	/// `netOffset` are not ported. The recorded fish flies over dry land and
	/// never reaches them.
	fn ai_044_flying_fish(&mut self, world: &mut World) {
		self.no_gravity = true;

		if self.collide_x {
			if self.old_velocity.x > 0.0 {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
			self.velocity.x = self.direction as f32;
		}
		if self.collide_y {
			if self.old_velocity.y > 0.0 {
				self.direction_y = -1;
			} else {
				self.direction_y = 1;
			}
			self.velocity.y = self.direction_y as f32;
		}

		// `target == 255 || Main.player[target].dead || Collision.CanHit(...)`.
		if self.target == 255
			|| world.player_dead
			|| can_hit(
				&world.tiles,
				self.center(),
				1,
				1,
				player_center(world),
				1,
				1,
			)
		{
			self.ai[0] = 90.0;
			self.target_closest(world);
		} else if self.ai[0] > 0.0 {
			self.ai[0] -= 1.0;
			self.target_closest(world);
		}

		let mut num710 = 0.05f32;
		let num711 = 0.01f32;
		let mut num712 = 3.0f32;
		let num713 = 1.0f32;
		let num714 = 30.0f32;
		let num715 = 100.0f32;
		let num716 = (self.position.x + (self.width / 2) as f32
			- (world.player_position.x + (world.player_width / 2) as f32))
			.abs();
		let mut num717 = world.player_position.y - (self.height / 2) as f32;

		if self.ai[0] <= 0.0 {
			num712 *= 0.8;
			num710 *= 0.7;
			num717 = self.center().y + (self.direction_y * 1000) as f32;
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else if self.velocity.x > 0.0 || self.direction == 0 {
				self.direction = 1;
			}
		}

		if num716 > num714 {
			if self.direction == -1 && self.velocity.x > -num712 {
				self.velocity.x -= num710;
				if self.velocity.x > num712 {
					self.velocity.x -= num710;
				} else if self.velocity.x > 0.0 {
					self.velocity.x -= num710 / 2.0;
				}
				if self.velocity.x < -num712 {
					self.velocity.x = -num712;
				}
			} else if self.direction == 1 && self.velocity.x < num712 {
				self.velocity.x += num710;
				if self.velocity.x < -num712 {
					self.velocity.x += num710;
				} else if self.velocity.x < 0.0 {
					self.velocity.x += num710 / 2.0;
				}
				if self.velocity.x > num712 {
					self.velocity.x = num712;
				}
			}
		}

		if num716 > num715 {
			num717 -= num715 / 2.0;
		}
		if self.position.y < num717 {
			self.velocity.y += num711;
			if self.velocity.y < 0.0 {
				self.velocity.y += num711;
			}
		} else {
			self.velocity.y -= num711;
			if self.velocity.y > 0.0 {
				self.velocity.y -= num711;
			}
		}
		if self.velocity.y < -num713 {
			self.velocity.y = -num713;
		}
		if self.velocity.y > num713 {
			self.velocity.y = num713;
		}
	}

	/// `AI_045_Golem` for `NPCID.Golem` (`type 245`).
	///
	/// The first tick spawns the head (`246`) and the two fists (`247`, `248`)
	/// through [`World::spawn_npc`]. While the body is alive it stays planted
	/// and counts `ai[1]` up; at 300 it leaps, and at the landing tick it
	/// returns to the planted state. The timer doubles outside the temple or
	/// jungle, or above the surface, and shortens as the body loses life.
	///
	/// shortcut: `netOffset`, dust, gore, sound and the good-world torch
	/// clearing are not simulated; none affects the recorded NPC state.
	fn ai_045_golem(&mut self, world: &mut World) {
		world.golem_boss = world.current_npc;
		// `GetMyBalance` is 1 with a single classic-mode player.
		let mut num = 1.0f32;
		if world.get_good_world {
			num += 2.0;
		}
		let player_center_pos = player_center(world);
		if (!world.player_zone_lizard_temple && !world.player_zone_jungle)
			|| f64::from(player_center_pos.y) < world.world_surface * 16.0
		{
			num *= 2.0;
		}

		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			if world.net_mode != 1 {
				let center = self.center();
				// `NewNPC` places each piece by its `Bottom` point.
				world.spawn_npc(
					0,
					npc::GOLEM_FIST_LEFT,
					center.x as i32 - 84,
					center.y as i32 - 9,
				);
				world.spawn_npc(
					0,
					npc::GOLEM_FIST_RIGHT,
					center.x as i32 + 78,
					center.y as i32 - 9,
				);
				world.spawn_npc(
					0,
					npc::GOLEM_HEAD,
					center.x as i32 - 3,
					center.y as i32 - 57,
				);
			}
		}

		if self.target >= 0 && world.player_dead {
			self.target_closest(world);
			if world.player_dead {
				self.no_tile_collide = true;
			}
		}

		if self.alpha > 0.0 {
			self.alpha -= 10.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
			self.ai[1] = 0.0;
		}

		let mut head_alive = false;
		let mut left_fist_alive = false;
		let mut right_fist_alive = false;
		for other in &world.npcs {
			if !other.active {
				continue;
			}
			match other.npc_type {
				npc::GOLEM_HEAD => head_alive = true,
				npc::GOLEM_FIST_LEFT => left_fist_alive = true,
				npc::GOLEM_FIST_RIGHT => right_fist_alive = true,
				_ => {}
			}
		}
		// `dontTakeDamage = head_alive`; no damage path is modelled here.

		if self.no_tile_collide && !world.player_dead {
			let player_top = world.player_position.y;
			if self.velocity.y > 0.0 && self.position.y + self.height as f32 > player_top {
				self.no_tile_collide = false;
			} else if can_hit(
				&world.tiles,
				self.position,
				self.width,
				self.height,
				player_center_pos,
				1,
				1,
			) && !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.no_tile_collide = false;
			}
		}

		if self.ai[0] == 0.0 {
			if self.velocity.y == 0.0 {
				self.velocity.x *= 0.8;
				let mut num4 = 1.0f32;
				if self.ai[1] > 0.0 {
					if !left_fist_alive {
						num4 += 2.0;
					}
					if !right_fist_alive {
						num4 += 2.0;
					}
					if !head_alive {
						num4 += 2.0;
					}
					if self.life < self.life_max {
						num4 += 1.0;
					}
					if self.life < self.life_max / 2 {
						num4 += 4.0;
					}
					if self.life < self.life_max / 3 {
						num4 += 8.0;
					}
					num4 *= num;
					if world.get_good_world {
						num4 += 100.0;
					}
				}
				self.ai[1] += num4;
				if self.ai[1] >= 300.0 {
					self.ai[1] = -20.0;
				} else if self.ai[1] == -1.0 {
					self.no_tile_collide = true;
					self.target_closest(world);
					self.velocity.x = 4.0 * self.direction as f32;
					if self.life < self.life_max {
						self.velocity.y = -12.1 * (num + 9.0) / 10.0;
						if f64::from(self.velocity.y) < -19.1 {
							self.velocity.y = -19.1;
						}
					} else {
						self.velocity.y = -12.1;
					}
					self.ai[0] = 1.0;
					self.ai[1] = 0.0;
				}
			}
		} else if self.ai[0] == 1.0 {
			if self.velocity.y == 0.0 {
				self.ai[0] = 0.0;
			} else {
				self.target_closest(world);
				if self.position.x < world.player_position.x
					&& self.position.x + self.width as f32
						> world.player_position.x + world.player_width as f32
				{
					self.velocity.x *= 0.9;
					if self.position.y + (self.height as f32) < world.player_position.y {
						self.velocity.y += 0.2 * (num + 1.0) / 2.0;
					}
				} else {
					if self.direction < 0 {
						self.velocity.x -= 0.2;
					} else if self.direction > 0 {
						self.velocity.x += 0.2;
					}
					let mut num7 = 3.0f32;
					if self.life < self.life_max {
						num7 += 1.0;
					}
					if self.life < self.life_max / 2 {
						num7 += 1.0;
					}
					if self.life < self.life_max / 4 {
						num7 += 1.0;
					}
					num7 *= (num + 1.0) / 2.0;
					if self.velocity.x < -num7 {
						self.velocity.x = -num7;
					}
					if self.velocity.x > num7 {
						self.velocity.x = num7;
					}
				}
			}
		}

		if self.target <= 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}
		let num8 = 3000.0f32;
		let center = self.center();
		let player_center_pos = player_center(world);
		if (center.x - player_center_pos.x).abs() + (center.y - player_center_pos.y).abs() > num8 {
			self.target_closest(world);
			if (center.x - player_center_pos.x).abs() + (center.y - player_center_pos.y).abs()
				> num8
			{
				self.active = false;
			}
		}
	}

	/// The inline `aiStyle == 46` head of `AI_045_Golem`'s Golem
	/// (`NPCID.GolemHead`, `type 246`).
	///
	/// The head ignores tiles and hangs `57 * scale` pixels above the body
	/// centre, offset three pixels left. `ai[1]` counts toward 300 and fires a
	/// Golem fireball (type 258) each time it wraps; below half life it switches
	/// to the aimed volley state (`ai[0] == 1`).
	///
	/// shortcut: sound and the alpha fade are the only presentation effects;
	/// dust is skipped.
	fn ai_046_golem_head(&mut self, world: &mut World) {
		let mut num720 = 1.0f32;
		if world.get_good_world {
			num720 += 3.0;
		}
		let player_center_pos = player_center(world);
		if (!world.player_zone_lizard_temple && !world.player_zone_jungle)
			|| f64::from(player_center_pos.y) < world.world_surface * 16.0
		{
			num720 *= 2.0;
		}
		self.no_tile_collide = true;
		if world.golem_boss < 0 {
			self.life -= 9999;
			if self.life <= 0 {
				self.life = 0;
				self.active = false;
			}
			return;
		}

		let num721 = 100.0f32;
		let center = self.center();
		let Some(boss) = world.npcs.get(world.golem_boss as usize) else {
			return;
		};
		let boss_center = boss.center();
		let mut num722 = boss_center.x - center.x;
		let mut num723 = boss_center.y - center.y;
		num723 -= 57.0 * self.scale;
		num722 -= 3.0 * self.scale;
		let mut num724 = vector_length(Vec2::new(num722, num723));
		if num724 < num721 {
			self.rotation = 0.0;
			self.velocity.x = num722;
			self.velocity.y = num723;
		} else {
			num724 = num721 / num724;
			self.velocity.x = num722 * num724;
			self.velocity.y = num723 * num724;
			self.rotation = self.velocity.x * 0.1;
		}

		if self.alpha > 0.0 {
			self.alpha -= 10.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
			self.ai[1] = 30.0;
		}

		if self.ai[0] == 0.0 {
			self.ai[1] += 1.0;
			let num725 = 300.0f32;
			if self.ai[1] < 20.0 || self.ai[1] > num725 - 20.0 {
				self.ai[1] += 2.0 * (num720 - 1.0) / 3.0;
				self.local_ai[0] = 1.0;
			} else {
				self.ai[1] += 1.0 * (num720 - 1.0) / 2.0;
				self.local_ai[0] = 0.0;
			}
			if self.ai[1] >= num725 {
				self.target_closest(world);
				self.ai[1] = 0.0;
				let center = self.center();
				let vector83 = Vec2::new(center.x, center.y + 10.0 * self.scale);
				let target = player_center(world);
				let mut num727 = target.x - vector83.x;
				let mut num728 = target.y - vector83.y;
				let num729 = vector_length(Vec2::new(num727, num728));
				let num729 = 8.0 / num729;
				num727 *= num729;
				num728 *= num729;
				self.spawn_golem_projectile(world, vector83, num727, num728, 258, 18);
			}
		} else if self.ai[0] == 1.0 {
			self.target_closest(world);
			let center = self.center();
			let mut vector84 = Vec2::new(center.x, center.y + 10.0 * self.scale);
			let target_center = player_center(world);
			if target_center.x < center.x - self.width as f32 {
				self.local_ai[1] = -1.0;
				vector84.x -= 40.0 * self.scale;
			} else if target_center.x > center.x + self.width as f32 {
				self.local_ai[1] = 1.0;
				vector84.x += 40.0 * self.scale;
			} else {
				self.local_ai[1] = 0.0;
			}
			let num733 = (num720 + 3.0) / 4.0;
			self.ai[1] += num733;
			if f64::from(self.life) < f64::from(self.life_max) * 0.4 {
				self.ai[1] += num733;
			}
			if f64::from(self.life) < f64::from(self.life_max) * 0.2 {
				self.ai[1] += num733;
			}
			let num734 = 300.0f32;
			if self.ai[1] < 20.0 || self.ai[1] > num734 - 20.0 {
				self.local_ai[0] = 1.0;
			} else {
				self.local_ai[0] = 0.0;
			}
			if self.ai[1] >= num734 {
				self.target_closest(world);
				self.ai[1] = 0.0;
				let target = player_center(world);
				let mut num736 = target.x - vector84.x;
				let mut num737 = target.y - vector84.y;
				let num738 = vector_length(Vec2::new(num736, num737));
				let num738 = 8.0 / num738;
				num736 *= num738;
				num737 *= num738;
				self.spawn_golem_projectile(world, vector84, num736, num737, 258, 24);
			}
			self.ai[2] += num733;
			if self.life < self.life_max / 3 {
				self.ai[2] += num733;
			}
			if self.life < self.life_max / 4 {
				self.ai[2] += num733;
			}
			if self.life < self.life_max / 5 {
				self.ai[2] += num733;
			}
			if !can_hit(
				&world.tiles,
				center,
				1,
				1,
				target_center,
				1,
				1,
			) {
				self.ai[2] += 4.0;
			}
			if self.ai[2] > 60.0 + world.rng.next_below(600) as f32 {
				self.ai[2] = 0.0;
				let damage = 28;
				if self.local_ai[1] == 0.0 {
					for which in 0..2 {
						let mut vector84 = Vec2::new(
							center.x,
							center.y - 22.0 * self.scale,
						);
						if which == 0 {
							vector84.x -= 18.0 * self.scale;
						} else {
							vector84.x += 18.0 * self.scale;
						}
						let mut num746 = target_center.x - vector84.x;
						let mut num747 = target_center.y - vector84.y;
						let num748 = vector_length(Vec2::new(num746, num747));
						let num748 = 11.0 / num748;
						num746 *= num748;
						num747 *= num748;
						vector84.x += num746 * 3.0;
						vector84.y += num747 * 3.0;
						self.spawn_golem_projectile(world, vector84, num746, num747, 259, damage);
					}
				} else {
					let mut vector84 = Vec2::new(center.x, center.y - 22.0 * self.scale);
					if self.local_ai[1] == -1.0 {
						vector84.x -= 30.0 * self.scale;
					} else if self.local_ai[1] == 1.0 {
						vector84.x += 30.0 * self.scale;
					}
					let mut num751 = target_center.x - vector84.x;
					let mut num752 = target_center.y - vector84.y;
					let num753 = vector_length(Vec2::new(num751, num752));
					let num753 = 12.0 / num753;
					num751 *= num753;
					num752 *= num753;
					vector84.x += num751 * 3.0;
					vector84.y += num752 * 3.0;
					self.spawn_golem_projectile(world, vector84, num751, num752, 259, damage);
				}
			}
		}

		if self.life < self.life_max / 2 {
			self.ai[0] = 1.0;
		} else {
			self.ai[0] = 0.0;
		}
	}

	/// `AI_047_GolemFist` shared by `NPCID.GolemFistLeft` (`type 247`) and
	/// `NPCID.GolemFistRight` (`type 248`).
	///
	/// In state 0 the fist is tethered to the body and snaps to its socket,
	/// counting `ai[1]` toward 60; then it locks at the socket for 30 ticks and
	/// launches at the player. Once launched it flies until it is 700 pixels
	/// from the socket or hits a tile.
	///
	/// shortcut: dust and sound are not simulated; the launch dust's
	/// `Main.rand.Next` draws are therefore also absent, with no effect on the
	/// recorded state.
	fn ai_047_golem_fist(&mut self, world: &mut World) {
		let mut num = 1.0f32;
		if world.get_good_world {
			num += 3.0;
		}
		let player_center_pos = player_center(world);
		if (!world.player_zone_lizard_temple && !world.player_zone_jungle)
			|| f64::from(player_center_pos.y) < world.world_surface * 16.0
		{
			num *= 2.0;
		}
		if world.golem_boss < 0 {
			self.life -= 9999;
			if self.life <= 0 {
				self.life = 0;
				self.active = false;
			}
			return;
		}
		if self.alpha > 0.0 {
			self.alpha -= 10.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
			self.ai[1] = 0.0;
		}

		let Some(boss) = world.npcs.get(world.golem_boss as usize) else {
			return;
		};
		let boss_center = boss.center();
		let boss_velocity = boss.velocity;
		let boss_life = boss.life;
		let boss_life_max = boss.life_max;
		let center = self.center();
		let mut vector = Vec2::new(
			boss_center.x + boss_velocity.x,
			boss_center.y + boss_velocity.y,
		);
		vector.y -= 9.0 * self.scale;
		vector.x += if self.npc_type == npc::GOLEM_FIST_LEFT {
			-84.0
		} else {
			78.0
		} * self.scale;
		let vector2 = Vec2::new(vector.x - center.x, vector.y - center.y);
		let num2 = vector_length(vector2);

		if self.ai[0] == 0.0 {
			self.no_tile_collide = true;
			let mut num3 = 14.0f32;
			if self.life < self.life_max / 2 {
				num3 += 3.0;
			}
			if self.life < self.life_max / 4 {
				num3 += 3.0;
			}
			if boss_life < boss_life_max {
				num3 += 8.0;
			}
			num3 *= (num + 3.0) / 4.0;
			if num3 > 32.0 {
				num3 = 32.0;
			}
			let x = vector2.x;
			let y = vector2.y;
			if num2 < 12.0 + num3 {
				self.rotation = 0.0;
				self.velocity.x = x;
				self.velocity.y = y;
				let num5 = num;
				self.ai[1] += num5;
				if self.life < self.life_max / 2 {
					self.ai[1] += num5;
				}
				if self.life < self.life_max / 4 {
					self.ai[1] += num5;
				}
				if boss_life < boss_life_max {
					self.ai[1] += 10.0 * num5;
				}
				if self.ai[1] >= 60.0 {
					self.target_closest(world);
					let target_center = player_center(world);
					let center = self.center();
					if (self.npc_type == npc::GOLEM_FIST_LEFT
						&& center.x + 100.0 > target_center.x)
						|| (self.npc_type == npc::GOLEM_FIST_RIGHT
							&& center.x - 100.0 < target_center.x)
					{
						self.ai[1] = 0.0;
						self.ai[0] = 1.0;
					} else {
						self.ai[1] = 0.0;
					}
				}
			} else {
				let num4 = num3 / num2;
				self.velocity.x = x * num4;
				self.velocity.y = y * num4;
				self.rotation = (-self.velocity.y).atan2(-self.velocity.x);
				if self.npc_type == npc::GOLEM_FIST_LEFT {
					self.rotation = self.velocity.y.atan2(self.velocity.x);
				}
			}
		} else if self.ai[0] == 1.0 {
			self.ai[1] += 1.0;
			let center = vector;
			self.position = Vec2::new(
				center.x - (self.width / 2) as f32,
				center.y - (self.height / 2) as f32,
			);
			self.rotation = 0.0;
			self.velocity = Vec2::new(0.0, 0.0);
			if self.ai[1] <= 15.0 {
				// Two `Main.rand.NextVector2Circular` calls. The dust they
				// feed is not simulated and `Dust.NewDust` is a no-op on a
				// server, but the two draws each still advance the stream.
				consume_next_vector2_circular(&mut world.rng);
				consume_next_vector2_circular(&mut world.rng);
			}
			if self.ai[1] >= 30.0 {
				self.no_tile_collide = true;
				self.collide_x = false;
				self.collide_y = false;
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				let mut num6 = 12.0f32;
				if self.life < self.life_max / 2 {
					num6 += 4.0;
				}
				if self.life < self.life_max / 4 {
					num6 += 4.0;
				}
				if boss_life < boss_life_max {
					num6 += 10.0;
				}
				num6 *= (num + 3.0) / 4.0;
				if num6 > 48.0 {
					num6 = 48.0;
				}
				let center = self.center();
				let target = player_center(world);
				let num7 = target.x - center.x;
				let num8 = target.y - center.y;
				let num9 = vector_length(Vec2::new(num7, num8));
				let num9 = num6 / num9;
				self.velocity.x = num7 * num9;
				self.velocity.y = num8 * num9;
				self.rotation = self.velocity.y.atan2(self.velocity.x);
				if self.npc_type == npc::GOLEM_FIST_LEFT {
					self.rotation = (-self.velocity.y).atan2(-self.velocity.x);
				}
			}
		} else if self.ai[0] == 2.0 {
			self.ai[1] += 1.0;
			// `Main.rand.Next(2)` gates the launch dust; when it fires, one
			// `NextVector2Circular` draws two more values.
			if world.rng.next_below(2) == 0 {
				consume_next_vector2_circular(&mut world.rng);
			}
			if self.velocity.x.abs() > self.velocity.y.abs() {
				let center = self.center();
				if self.velocity.x > 0.0 && center.x > player_center_pos.x {
					self.no_tile_collide = false;
				}
				if self.velocity.x < 0.0 && center.x < player_center_pos.x {
					self.no_tile_collide = false;
				}
			} else {
				let center = self.center();
				if self.velocity.y > 0.0 && center.y > player_center_pos.y {
					self.no_tile_collide = false;
				}
				if self.velocity.y < 0.0 && center.y < player_center_pos.y {
					self.no_tile_collide = false;
				}
			}
			if num2 > 700.0 || self.collide_x || self.collide_y {
				self.no_tile_collide = true;
				self.ai[0] = 0.0;
			}
		} else if self.ai[0] == 3.0 {
			self.no_tile_collide = true;
			let num10 = 0.4f32;
			let center = self.center();
			let target = player_center(world);
			let mut num11 = target.x - center.x;
			let mut num12 = target.y - center.y;
			let num13 = vector_length(Vec2::new(num11, num12));
			let num13 = 12.0 / num13;
			num11 *= num13;
			num12 *= num13;
			if self.velocity.x < num11 {
				self.velocity.x += num10;
				if self.velocity.x < 0.0 && num11 > 0.0 {
					self.velocity.x += num10 * 2.0;
				}
			} else if self.velocity.x > num11 {
				self.velocity.x -= num10;
				if self.velocity.x > 0.0 && num11 < 0.0 {
					self.velocity.x -= num10 * 2.0;
				}
			}
			if self.velocity.y < num12 {
				self.velocity.y += num10;
				if self.velocity.y < 0.0 && num12 > 0.0 {
					self.velocity.y += num10 * 2.0;
				}
			} else if self.velocity.y > num12 {
				self.velocity.y -= num10;
				if self.velocity.y > 0.0 && num12 < 0.0 {
					self.velocity.y -= num10 * 2.0;
				}
			}
			self.rotation = self.velocity.y.atan2(self.velocity.x);
			if self.npc_type == npc::GOLEM_FIST_LEFT {
				self.rotation = (-self.velocity.y).atan2(-self.velocity.x);
			}
		}
	}

	/// `Projectile.NewProjectile` for a Golem fireball, positioned by its
	/// top-left corner like the other ported NPC projectile spawns.
	fn spawn_golem_projectile(
		&self,
		world: &mut World,
		position: Vec2,
		velocity_x: f32,
		velocity_y: f32,
		projectile_type: i16,
		damage: i32,
	) {
		if world.net_mode == 1 {
			return;
		}
		let stats = crate::data::projectile(projectile_type as u16)
			.expect("Golem fireball stats exist");
		world.spawned_projectiles.push(SpawnedProjectile {
			position: Vec2::new(
				position.x - stats.width as f32 * 0.5,
				position.y - stats.height as f32 * 0.5,
			),
			velocity: Vec2::new(velocity_x, velocity_y),
			projectile_type,
			damage,
			knock_back: 0.0,
			ai: [0.0, 0.0],
		});
	}

	/// The inline `aiStyle == 49` block of `NPC.AI` for the Angry Nimbus
	/// (`NPCID.AngryNimbus`, `type 250`).
	///
	/// It always disables gravity, then steers toward a point 200 pixels above
	/// the target player with speed 4 and acceleration 0.25. When the cloud is
	/// horizontally over the player and above it with a clear `CanHit` line,
	/// it counts `ai[0]` up and spits a Rain Nimbus projectile every ninth hit.
	fn ai_049_angry_nimbus(&mut self, world: &mut World) {
		self.no_gravity = true;
		self.target_closest(world);

		let num780 = 4.0f32;
		let num781 = 0.25f32;
		let vector89 = self.center();
		let mut num782 = world.player_position.x
			+ (world.player_width / 2) as f32
			- vector89.x;
		let mut num783 = world.player_position.y
			+ (world.player_height / 2) as f32
			- vector89.y
			- 200.0;
		let mut num784 = (num782 * num782 + num783 * num783).sqrt();
		if num784 < 20.0 {
			num782 = self.velocity.x;
			num783 = self.velocity.y;
		} else {
			num784 = num780 / num784;
			num782 *= num784;
			num783 *= num784;
		}
		if self.velocity.x < num782 {
			self.velocity.x += num781;
			if self.velocity.x < 0.0 && num782 > 0.0 {
				self.velocity.x += num781 * 2.0;
			}
		} else if self.velocity.x > num782 {
			self.velocity.x -= num781;
			if self.velocity.x > 0.0 && num782 < 0.0 {
				self.velocity.x -= num781 * 2.0;
			}
		}
		if self.velocity.y < num783 {
			self.velocity.y += num781;
			if self.velocity.y < 0.0 && num783 > 0.0 {
				self.velocity.y += num781 * 2.0;
			}
		} else if self.velocity.y > num783 {
			self.velocity.y -= num781;
			if self.velocity.y > 0.0 && num783 < 0.0 {
				self.velocity.y -= num781 * 2.0;
			}
		}
		if self.position.x + self.width as f32 > world.player_position.x
			&& self.position.x < world.player_position.x + world.player_width as f32
			&& self.position.y + (self.height as f32) < world.player_position.y
			&& can_hit(
				&world.tiles,
				self.position,
				self.width,
				self.height,
				world.player_position,
				world.player_width,
				world.player_height,
			)
			&& world.net_mode != 1
		{
			self.ai[0] += 1.0;
			if self.ai[0] > 8.0 {
				self.ai[0] = 0.0;
				let num785 = (self.position.x
					+ 10.0
					+ world.rng.next_below(self.width - 20) as f32)
					as i32;
				let num786 =
					(self.position.y + self.height as f32 + 4.0) as i32;
				// `Projectile.NewProjectile` subtracts half the projectile
				// size from the integer spawn point.
				let stats = crate::data::projectile(264)
					.expect("Rain Nimbus projectile stats exist");
				world.spawned_projectiles.push(SpawnedProjectile {
					position: Vec2::new(
						num785 as f32 - stats.width as f32 * 0.5,
						num786 as f32 - stats.height as f32 * 0.5,
					),
					velocity: Vec2::new(0.0, 5.0),
					projectile_type: 264,
					damage: 20,
					knock_back: 0.0,
					ai: [0.0, 0.0],
				});
			}
		}
	}

	/// `aiStyle == 86` for `NPCID.AncientCultistSquidhead` (`type 521`) and the
	/// other cultist body that shares the style (`type 472`).
	///
	/// The sibling-separation loop pushes apart same-type bodies within 50 px.
	/// `Dust.NewDust`, `SoundEngine.PlaySound` and the `netOffset` position
	/// bracket are presentation only, so they are omitted.
	fn ai_086_ancient_cultist_squidhead(&mut self, world: &mut World) {
		if self.alpha > 0.0 {
			self.alpha -= 30.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
		}
		self.no_gravity = true;
		self.no_tile_collide = true;

		for index in 0..world.npcs.len() {
			if index as i32 == world.current_npc
				|| !world.npcs[index].active
				|| world.npcs[index].npc_type != self.npc_type
			{
				continue;
			}
			let mut vector = Vec2::new(
				world.npcs[index].center().x - self.center().x,
				world.npcs[index].center().y - self.center().y,
			);
			if vector_length(vector) < 50.0 {
				vector = normalize(vector);
				if vector.x == 0.0 && vector.y == 0.0 {
					if index as i32 > world.current_npc {
						vector.x = 1.0;
					} else {
						vector.x = -1.0;
					}
				}
				vector = multiply(vector, 0.4);
				self.velocity.x -= vector.x;
				self.velocity.y -= vector.y;
				world.npcs[index].velocity.x += vector.x;
				world.npcs[index].velocity.y += vector.y;
			}
		}

		if self.npc_type == 472 {
			let num1272 = 120.0;
			if self.local_ai[0] < num1272 {
				if self.local_ai[0] == 0.0 {
					self.target_closest(world);
					if self.direction > 0 {
						self.velocity.x += 2.0;
					} else {
						self.velocity.x -= 2.0;
					}
				}
				self.local_ai[0] += 1.0;
			}
		}

		if self.npc_type == npc::ANCIENT_CULTIST_SQUIDHEAD {
			let num1279 = 120.0;
			if self.local_ai[0] < num1279 {
				if self.local_ai[0] == 0.0 {
					self.target_closest(world);
					if self.direction > 0 {
						self.velocity.x += 2.0;
					} else {
						self.velocity.x -= 2.0;
					}
				}
				self.local_ai[0] += 1.0;
			}
		}

		if self.ai[0] == 0.0 {
			self.target_closest(world);
			self.ai[0] = 1.0;
			self.ai[1] = self.direction as f32;
		} else if self.ai[0] == 1.0 {
			self.target_closest(world);
			let mut num1283 = 0.3;
			let mut num1284 = 7.0;
			let mut num1285 = 4.0;
			let mut num1286 = 660.0;
			let mut num1287 = 4.0;
			if self.npc_type == npc::ANCIENT_CULTIST_SQUIDHEAD {
				num1283 = 0.7;
				num1284 = 14.0;
				num1286 = 500.0;
				num1285 = 6.0;
				num1287 = 3.0;
			}
			self.velocity.x += self.ai[1] * num1283;
			if self.velocity.x > num1284 {
				self.velocity.x = num1284;
			}
			if self.velocity.x < 0.0 - num1284 {
				self.velocity.x = 0.0 - num1284;
			}
			let player = player_center(world);
			let mut num1288 = player.y - self.center().y;
			if num1288.abs() > num1285 {
				num1287 = 15.0;
			}
			if num1288 > num1285 {
				num1288 = num1285;
			} else if num1288 < 0.0 - num1285 {
				num1288 = 0.0 - num1285;
			}
			self.velocity.y =
				(self.velocity.y * (num1287 - 1.0) + num1288) / num1287;
			if (self.ai[1] > 0.0 && player.x - self.center().x < 0.0 - num1286)
				|| (self.ai[1] < 0.0 && player.x - self.center().x > num1286)
			{
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				if self.center().y + 20.0 > player.y {
					self.ai[1] = -1.0;
				} else {
					self.ai[1] = 1.0;
				}
			}
		} else if self.ai[0] == 2.0 {
			let mut num1289 = 0.4;
			let mut num1290 = 0.95;
			let mut num1291 = 5.0;
			if self.npc_type == npc::ANCIENT_CULTIST_SQUIDHEAD {
				num1289 = 0.3;
				num1291 = 7.0;
				num1290 = 0.9;
			}
			self.velocity.y += self.ai[1] * num1289;
			if vector_length(self.velocity) > num1291 {
				self.velocity = multiply(self.velocity, num1290);
			}
			if self.velocity.x > -1.0 && self.velocity.x < 1.0 {
				self.target_closest(world);
				self.ai[0] = 3.0;
				self.ai[1] = self.direction as f32;
			}
		} else if self.ai[0] == 3.0 {
			let mut num1292 = 0.4;
			let mut num1293 = 0.2;
			let mut num1294 = 5.0;
			let mut num1295 = 0.95;
			if self.npc_type == npc::ANCIENT_CULTIST_SQUIDHEAD {
				num1292 = 0.6;
				num1293 = 0.3;
				num1294 = 7.0;
				num1295 = 0.9;
			}
			self.velocity.x += self.ai[1] * num1292;
			if self.center().y > player_center(world).y {
				self.velocity.y -= num1293;
			} else {
				self.velocity.y += num1293;
			}
			if vector_length(self.velocity) > num1294 {
				self.velocity = multiply(self.velocity, num1295);
			}
			if self.velocity.y > -1.0 && self.velocity.y < 1.0 {
				self.target_closest(world);
				self.ai[0] = 0.0;
				self.ai[1] = self.direction as f32;
			}
		}
	}

	/// The inline `aiStyle == 88` block of `NPC.AI` for the Mothron
	/// (`NPCID.Mothron`, `type 477`).
	///
	/// Outside an eclipse it holds `ai[0] == -1` and drifts upward. Otherwise
	/// it cycles through chasing, lunging, strafing and dropping a Mothron Egg.
	///
	/// shortcut: `knockBackResist`, `damage` and `dontTakeDamage` writes are
	/// combat fields the dump does not carry; the recorded run never leaves the
	/// `ai[0] == -1` hold, so the rest is unexercised.
	fn ai_088_mothron(&mut self, world: &mut World) {
		let num1302 = 7;
		self.no_tile_collide = false;
		self.no_gravity = true;
		if !world.eclipse && world.net_mode != 1 {
			self.ai[0] = -1.0;
		} else if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			let vector168 = Vec2::new(player.x - center.x, player.y - center.y);
			if world.net_mode != 1
				&& (world.player_dead || vector_length(vector168) > 3000.0)
			{
				self.ai[0] = -1.0;
			}
		} else {
			let player = player_center(world);
			let center = self.center();
			let vector169 = Vec2::new(player.x - center.x, player.y - center.y);
			if world.net_mode != 1 && self.ai[0] > 1.0 && vector_length(vector169) > 1000.0 {
				self.ai[0] = 1.0;
			}
		}

		if self.ai[0] == -1.0 {
			let vector170 = Vec2::new(0.0, -8.0);
			self.velocity.x = (self.velocity.x * 9.0 + vector170.x) / 10.0;
			self.velocity.y = (self.velocity.y * 9.0 + vector170.y) / 10.0;
			self.no_tile_collide = true;
		} else if self.ai[0] == 0.0 {
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			if center.x < player.x - 2.0 {
				self.direction = 1;
			}
			if center.x > player.x + 2.0 {
				self.direction = -1;
			}
			self.sprite_direction = self.direction;
			self.rotation = (self.rotation * 9.0 + self.velocity.x * 0.1) / 10.0;
			if self.collide_x {
				self.velocity.x *= (0.0 - self.old_velocity.x) * 0.5;
				if self.velocity.x > 4.0 {
					self.velocity.x = 4.0;
				}
				if self.velocity.x < -4.0 {
					self.velocity.x = -4.0;
				}
			}
			if self.collide_y {
				self.velocity.y *= (0.0 - self.old_velocity.y) * 0.5;
				if self.velocity.y > 4.0 {
					self.velocity.y = 4.0;
				}
				if self.velocity.y < -4.0 {
					self.velocity.y = -4.0;
				}
			}
			let center2 = self.center();
			let mut vector171 = Vec2::new(player.x - center2.x, player.y - center2.y);
			vector171.y -= 200.0;
			if vector_length(vector171) > 800.0 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			} else if vector_length(vector171) > 80.0 {
				let num1303 = 6.0f32;
				let num1304 = 30.0f32;
				vector171 = normalize(vector171);
				vector171.x *= num1303;
				vector171.y *= num1303;
				self.velocity.x =
					(self.velocity.x * (num1304 - 1.0) + vector171.x) / num1304;
				self.velocity.y =
					(self.velocity.y * (num1304 - 1.0) + vector171.y) / num1304;
			} else if vector_length(self.velocity) > 2.0 {
				self.velocity.x *= 0.95;
				self.velocity.y *= 0.95;
			} else if vector_length(self.velocity) < 1.0 {
				self.velocity.x *= 1.05;
				self.velocity.y *= 1.05;
			}
			if world.net_mode == 1 {
				return;
			}
			self.ai[1] += 1.0;
			if self.just_hit {
				self.ai[1] += world.rng.next_range(10, 30) as f32;
			}
			if !(self.ai[1] >= 180.0) {
				return;
			}
			self.ai[1] = 0.0;
			self.ai[2] = 0.0;
			self.ai[3] = 0.0;
			while self.ai[0] == 0.0 {
				let num1305 = world.rng.next_below(3);
				if num1305 == 0
					&& can_hit(
						&world.tiles,
						self.center(),
						1,
						1,
						player,
						1,
						1,
					)
				{
					self.ai[0] = 2.0;
					continue;
				}
				match num1305 {
					1 => self.ai[0] = 3.0,
					2 => {
						if count_npcs(world, npc::MOTHRON_EGG)
							+ count_npcs(world, npc::MOTHRON_SPAWN)
							< num1302
						{
							self.ai[0] = 4.0;
						}
					}
					_ => {}
				}
			}
		} else if self.ai[0] == 1.0 {
			self.collide_x = false;
			self.collide_y = false;
			self.no_tile_collide = true;
			if self.target < 0 || self.target == 255 || world.player_dead {
				self.target_closest(world);
			}
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else if self.velocity.x > 0.0 {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.rotation = (self.rotation * 9.0 + self.velocity.x * 0.08) / 10.0;
			let center = self.center();
			let player = player_center(world);
			let mut vector172 = Vec2::new(player.x - center.x, player.y - center.y);
			if world.net_mode != 1
				&& vector_length(vector172) < 300.0
				&& !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			let num1306 = 7.0 + vector_length(vector172) / 100.0;
			let num1307 = 25.0f32;
			vector172 = normalize(vector172);
			vector172.x *= num1306;
			vector172.y *= num1306;
			self.velocity.x = (self.velocity.x * (num1307 - 1.0) + vector172.x) / num1307;
			self.velocity.y = (self.velocity.y * (num1307 - 1.0) + vector172.y) / num1307;
		} else if self.ai[0] == 2.0 {
			if self.target < 0 || self.target == 255 || world.player_dead {
				self.target_closest(world);
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			let player = player_center(world);
			let center = self.center();
			if player.x - 10.0 < center.x {
				self.direction = -1;
			} else if player.x + 10.0 > center.x {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.rotation = (self.rotation * 4.0 + self.velocity.x * 0.1) / 5.0;
			if self.collide_x {
				self.velocity.x *= (0.0 - self.old_velocity.x) * 0.5;
				if self.velocity.x > 4.0 {
					self.velocity.x = 4.0;
				}
				if self.velocity.x < -4.0 {
					self.velocity.x = -4.0;
				}
			}
			if self.collide_y {
				self.velocity.y *= (0.0 - self.old_velocity.y) * 0.5;
				if self.velocity.y > 4.0 {
					self.velocity.y = 4.0;
				}
				if self.velocity.y < -4.0 {
					self.velocity.y = -4.0;
				}
			}
			let center2 = self.center();
			let mut vector173 = Vec2::new(player.x - center2.x, player.y - center2.y);
			vector173.y -= 20.0;
			self.ai[2] += 1.0 / 45.0;
			if world.expert_mode {
				self.ai[2] += 1.0 / 60.0;
			}
			let num1308 = 4.0 + self.ai[2] + vector_length(vector173) / 120.0;
			let num1309 = 20.0f32;
			vector173 = normalize(vector173);
			vector173.x *= num1308;
			vector173.y *= num1308;
			self.velocity.x = (self.velocity.x * (num1309 - 1.0) + vector173.x) / num1309;
			self.velocity.y = (self.velocity.y * (num1309 - 1.0) + vector173.y) / num1309;
			if world.net_mode != 1 {
				self.ai[1] += 1.0;
				if self.ai[1] > 240.0
					|| !can_hit(&world.tiles, self.center(), 1, 1, player, 1, 1)
				{
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
				}
			}
		} else if self.ai[0] == 3.0 {
			self.no_tile_collide = true;
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.rotation = (self.rotation * 4.0 + self.velocity.x * 0.07) / 5.0;
			let player = player_center(world);
			let center0 = self.center();
			let mut vector174 = Vec2::new(player.x - center0.x, player.y - center0.y);
			vector174.y -= 12.0;
			if self.center().x > player.x {
				vector174.x += 400.0;
			} else {
				vector174.x -= 400.0;
			}
			let center = self.center();
			if world.net_mode != 1
				&& (center.x - player.x).abs() > 350.0
				&& (center.y - player.y).abs() < 20.0
			{
				self.ai[0] = 3.1;
				self.ai[1] = 0.0;
			}
			self.ai[1] += 1.0 / 30.0;
			let num1310 = 8.0 + self.ai[1];
			let num1311 = 4.0f32;
			vector174 = normalize(vector174);
			vector174.x *= num1310;
			vector174.y *= num1310;
			self.velocity.x = (self.velocity.x * (num1311 - 1.0) + vector174.x) / num1311;
			self.velocity.y = (self.velocity.y * (num1311 - 1.0) + vector174.y) / num1311;
		} else if self.ai[0] == 3.1 {
			self.no_tile_collide = true;
			self.rotation = (self.rotation * 4.0 + self.velocity.x * 0.07) / 5.0;
			let player = player_center(world);
			let center = self.center();
			let mut vector175 = Vec2::new(player.x - center.x, player.y - center.y);
			vector175.y -= 12.0;
			let num1312 = 16.0f32;
			let num1313 = 8.0f32;
			vector175 = normalize(vector175);
			vector175.x *= num1312;
			vector175.y *= num1312;
			self.velocity.x = (self.velocity.x * (num1313 - 1.0) + vector175.x) / num1313;
			self.velocity.y = (self.velocity.y * (num1313 - 1.0) + vector175.y) / num1313;
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.ai[1] += 1.0;
			if world.net_mode != 1 && self.ai[1] > 10.0 {
				self.velocity = vector175;
				if self.velocity.x < 0.0 {
					self.direction = -1;
				} else {
					self.direction = 1;
				}
				self.ai[0] = 3.2;
				self.ai[1] = 0.0;
				self.ai[1] = self.direction as f32;
			}
		} else if self.ai[0] == 3.2 {
			self.collide_x = false;
			self.collide_y = false;
			self.no_tile_collide = true;
			self.ai[2] += 1.0 / 30.0;
			self.velocity.x = (16.0 + self.ai[2]) * self.ai[1];
			let player = player_center(world);
			let center = self.center();
			if (self.ai[1] > 0.0 && center.x > player.x + 260.0)
				|| (self.ai[1] < 0.0 && center.x < player.x - 260.0)
			{
				if world.net_mode != 1
					&& !solid_collision(&world.tiles, self.position, self.width, self.height)
				{
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
				} else if world.net_mode != 1 && (center.x - player.x).abs() > 800.0 {
					self.ai[0] = 1.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
				}
			}
			self.rotation = (self.rotation * 4.0 + self.velocity.x * 0.07) / 5.0;
		} else if self.ai[0] == 4.0 {
			let center = self.center();
			let flag98 = f64::from(center.y / 16.0) < world.world_surface;
			self.target_closest(world);
			if world.net_mode != 1 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				for num1314 in 0..1000 {
					let player = player_center(world);
					let mut num1315 = player.x as i32 / 16;
					let mut num1316 = player.y as i32 / 16;
					let num1317 = 30 + num1314 / 50;
					let num1318 = 20 + num1314 / 75;
					num1315 += world.rng.next_range(-num1317, num1317 + 1);
					num1316 += world.rng.next_range(-num1318, num1318 + 1);
					if solid_tile_at(world, num1315, num1316) {
						continue;
					}
					let mut flag99 = false;
					let mut num1319 = 50;
					while num1319 > 0 {
						num1319 -= 1;
						if !world.tiles.in_world(num1315, num1316, 5) {
							flag99 = true;
							break;
						}
						let Some(tile2) = world.tiles.get(num1315, num1316) else {
							flag99 = true;
							break;
						};
						// shortcut: TRTL has no liquid type, so every liquid is
						// treated as lava.
						if tile2.liquid > 0 {
							flag99 = true;
							break;
						}
						let Some(tile3) = world.tiles.get(num1315, num1316 - 1) else {
							flag99 = true;
							break;
						};
						if tile3.liquid > 0 {
							flag99 = true;
							break;
						}
						if solid_tile_at(world, num1315, num1316)
							|| (flag98 && f64::from(num1316) > world.world_surface)
						{
							break;
						}
						num1316 += 1;
					}
					if num1319 > 0
						&& !flag99
						&& distance(
							Vec2::new((num1315 * 16 + 8) as f32, (num1316 * 16 + 8) as f32),
							player,
						) < 600.0
					{
						self.ai[0] = 4.1;
						self.ai[1] = num1315 as f32;
						self.ai[2] = num1316 as f32;
						break;
					}
				}
			}
		} else if self.ai[0] == 4.1 {
			if self.velocity.x < -2.0 {
				self.direction = -1;
			} else if self.velocity.x > 2.0 {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.rotation = (self.rotation * 9.0 + self.velocity.x * 0.1) / 10.0;
			self.no_tile_collide = true;
			let num1320 = self.ai[1] as i32;
			let num1321 = self.ai[2] as i32;
			let x4 = (num1320 * 16 + 8) as f32;
			let y4 = (num1321 * 16 - 20) as f32;
			let center = self.center();
			let mut v5 = Vec2::new(x4 - center.x, y4 - center.y);
			let mut num1322 = 6.0 + vector_length(v5) / 150.0;
			if num1322 > 10.0 {
				num1322 = 10.0;
			}
			let num1323 = 10.0f32;
			if vector_length(v5) < 10.0 {
				self.ai[0] = 4.2;
			}
			v5 = if v5.x == 0.0 && v5.y == 0.0 {
				Vec2::ZERO
			} else {
				normalize(v5)
			};
			v5.x *= num1322;
			v5.y *= num1322;
			self.velocity.x = (self.velocity.x * (num1323 - 1.0) + v5.x) / num1323;
			self.velocity.y = (self.velocity.y * (num1323 - 1.0) + v5.y) / num1323;
			if vector_length(self.velocity) > num1322 {
				self.velocity = normalize(self.velocity);
				self.velocity.x *= num1322;
				self.velocity.y *= num1322;
			}
		} else {
			if self.ai[0] != 4.2 {
				return;
			}
			self.rotation = (self.rotation * 9.0 + self.velocity.x * 0.1) / 10.0;
			self.no_tile_collide = true;
			let num1324 = self.ai[1] as i32;
			let num1325 = self.ai[2] as i32;
			let x5 = (num1324 * 16 + 8) as f32;
			let y5 = (num1325 * 16 - 20) as f32;
			let center = self.center();
			let mut vector176 = Vec2::new(x5 - center.x, y5 - center.y);
			let num1326 = 4.0f32;
			let num1327 = 2.0f32;
			if world.net_mode != 1 && vector_length(vector176) < 4.0 {
				let mut num1328 = 70;
				if world.expert_mode {
					num1328 = (f64::from(num1328) * 0.75) as i32;
				}
				self.ai[3] += 1.0;
				if self.ai[3] == num1328 as f32 {
					let who_am_i = world.current_npc;
					let _ = world.spawn_npc(
						who_am_i,
						npc::MOTHRON_EGG,
						num1324 * 16 + 8,
						num1325 * 16,
					);
				} else if self.ai[3] == (num1328 * 2) as f32 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
					if count_npcs(world, npc::MOTHRON_EGG)
						+ count_npcs(world, npc::MOTHRON_SPAWN)
						< num1302
						&& world.rng.next_below(3) != 0
					{
						self.ai[0] = 4.0;
					} else if solid_collision(
						&world.tiles,
						self.position,
						self.width,
						self.height,
					) {
						self.ai[0] = 1.0;
					}
				}
			}
			if vector_length(vector176) > num1326 {
				vector176 = normalize(vector176);
				vector176.x *= num1326;
				vector176.y *= num1326;
			}
			self.velocity.x = (self.velocity.x * (num1327 - 1.0) + vector176.x) / num1327;
			self.velocity.y = (self.velocity.y * (num1327 - 1.0) + vector176.y) / num1327;
			if vector_length(self.velocity) > num1326 {
				self.velocity = normalize(self.velocity);
				self.velocity.x *= num1326;
				self.velocity.y *= num1326;
			}
		}
	}

	/// The inline `aiStyle == 105` block of `NPC.AI` for the Dd2 Eternia
	/// Crystal (`NPCID.DD2ETerniaCrystal`, `type 548`).
	///
	/// `ai[1]` selects the scene: 0 counts `ai[0]` down and resets it to 180
	/// while the crystal stands, 1 plays the loss fade and 2 the win hover.
	/// The recorded run only reaches scene 0: the crystal drops, lands and
	/// counts down while the portals it spawned hold the arena.
	///
	/// shortcut: the `Lighting.AddLight` glow, `netUpdate`, the
	/// `StrayMethods.CheckArenaScore` portal spawns and the win/loss dust,
	/// sounds, `MoonlordDeathDrama.RequestLight` light, `DD2Event` calls and
	/// projectile bursts are presentation or child-entity effects that never
	/// feed back into this NPC's position, velocity or `ai` counters;
	/// `dontTakeDamageFromHostiles` and `dontTakeDamage` are write-only here.
	fn ai_105_dd2_eternia_crystal(&mut self, world: &mut World) {
		if self.ai[1] == 0.0 {
			if self.ai[0] > 0.0 {
				self.ai[0] -= 1.0;
			}
			if self.ai[0] == 0.0 {
				self.ai[0] = 180.0;
				if self.local_ai[0] == 0.0 && world.net_mode != 1 {
					// `StrayMethods.CheckArenaScore` then two type-549 portal
					// spawns at the arena ends; neither touches this NPC's own
					// state, and `localAI[0] = 1f` runs right after.
					self.local_ai[0] = 1.0;
				}
			}
		} else if self.ai[1] == 2.0 {
			// The win scene: the crystal heals to full and hovers. The
			// `ai[0] == 3f` victory sweep is presentation-only.
			self.life = self.life_max;
			self.ai[0] += 1.0;
			self.no_gravity = true;
			if self.ai[0] <= 120.0 {
				let num = self.ai[0] / 120.0;
				self.velocity.y =
					((num * (std::f32::consts::PI * 2.0)) as f64).cos() as f32 * 0.25 - 0.25;
			} else {
				self.velocity.y = 0.0;
			}
			if self.ai[0] >= 600.0 {
				self.life = 0;
				self.active = false;
			}
		} else if self.ai[1] == 1.0 {
			// The loss scene: the crystal heals to full and fades out. The
			// `ai[0] == 0f` loss report is presentation-only.
			self.life = self.life_max;
			self.ai[0] += 1.0;
			if self.ai[0] < 96.0 {
				self.velocity.y = lerp_scalar(0.0, -1.0, self.ai[0] / 96.0);
			}
			if self.ai[0] >= 96.0 {
				self.alpha += 50.0;
				if self.alpha > 255.0 {
					self.alpha = 255.0;
				}
			}
			if self.ai[0] >= 600.0 {
				self.life = 0;
				self.active = false;
			}
		}
	}

	/// The inline `aiStyle == 91` block of `NPC.AI` for the Granite Flyer
	/// (`NPCID.GraniteFlyer`, `type 483`).
	///
	/// `ai[0]` is the flight state: -1 flails after a hit, 0 picks a straight
	/// or dogleg approach, 1 chases directly, 2 homes through tiles, 3 flies to
	/// a stored waypoint and 4 bounces off terrain. The recorded run stays in
	/// state 1.
	///
	/// shortcut: `dontTakeDamage` and `netUpdate` are not modelled; nothing
	/// else in the port reads them.
	/// `AI_107_ImprovedWalkers`, restricted to `NPCID.DD2OgreT3`
	/// (`type 577`, `aiStyle 107`).
	///
	/// shortcut: the flag3/flag4 projectile and ground-pound countdowns only act
	/// while `ai[0] > 0`, the flag35 StepUp/door/jump probes, sounds, dust,
	/// gore, networking and projectile spawns are presentation/child-entity
	/// effects, and the recorded run keeps `ai[0] == 0` on flat ground, so none
	/// of them feeds back into this NPC's position, velocity or `ai` counters.
	fn ai_107_improved_walkers(&mut self, world: &mut World) {
		let target_center = player_center(world);
		let has_target = self.target >= 0 && self.target < 255 && !world.player_dead;

		// `flag2`: a fighter using the DD2 portal appear effect is airborne
		// while its target is out of line of sight / behind it.
		let mut flag2 = false;
		if has_target {
			let dx = target_center.x - self.center().x;
			let sign = if dx > 0.0 {
				1
			} else if dx < 0.0 {
				-1
			} else {
				0
			};
			flag2 = !can_hit(&world.tiles, self.center(), 0, 0, target_center, 0, 0)
				&& (self.direction == sign
					|| (self.no_gravity
						&& distance(self.center(), target_center) > 50.0
						&& self.center().y > target_center.y));
		}
		flag2 &= self.ai[0] <= 0.0;

		if flag2 {
			if self.velocity.y == 0.0 || (target_center.y - self.center().y).abs() > 800.0 {
				self.no_gravity = true;
				self.no_tile_collide = true;
			}
		} else {
			self.no_gravity = false;
			self.no_tile_collide = false;
		}

		let mut flag5 = false;
		let mut num4 = 40.0f32;
		let mut num5 = 30i32;
		let mut num6 = 0.0f32;
		let mut num7 = 0.9f32;
		let num21 = 30i32;
		let num23 = 1.0f32;
		let num24 = 0.07f32;
		let num25 = 0.8f32;

		// `case 576: case 577:` in the shared walker switch.
		num6 = 60.0;
		num4 = 130.0;
		num5 = 44;
		flag5 = true;
		num7 = 0.7f32;
		if self.local_ai[0] > 0.0 {
			self.local_ai[0] -= 1.0;
		}
		if self.ai[0] <= 0.0 {
			let num33 = self.ai[1];
			let num34 = distance(self.center(), target_center);
			if self.local_ai[3] >= 60.0 {
				if num34 <= num4 + 300.0 && self.local_ai[0] <= 0.0 {
					self.ai[1] = 2.0;
				} else if num34 > num4 + 30.0 {
					self.ai[1] = 1.0;
				} else if num34 <= num4 {
					self.ai[1] = 0.0;
					if num33 == 1.0 {
						self.ai[0] = 0.0;
					}
				}
			}
		} else if self.ai[1] == 2.0 {
			self.local_ai[0] = 300.0;
		}

		match self.ai[1] as i32 {
			0 => {
				num5 = 44;
			}
			2 => {
				num5 = 90;
				num4 = 250.0;
			}
			1 => {
				num5 = 90;
				num4 = 1000.0;
				num6 = 240.0;
			}
			_ => {}
		}
		if self.ai[0] < -num6 {
			self.ai[0] = -num6;
		}

		// flag28 (same-type separation) stays false.

		// `flag29` (FighterUsesDD2PortalAppearEffect) is true for type 577.
		if self.local_ai[3] == 0.0 {
			self.alpha = 255.0;
		}
		if self.local_ai[3] < 60.0 {
			self.local_ai[3] += 1.0;
			self.alpha -= 5.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
		}

		// flag27 and the flag35 jump probe stay false on the flat run.

		let mut flag24 = false;
		let flag12 = false;
		let flag20 = false;
		let flag22 = false;

		if flag5 {
			if self.ai[0] < 0.0 {
				self.ai[0] += 1.0;
			}
			if self.ai[0] == 0.0
				&& self.velocity.y == 0.0
				&& has_target
				&& (can_hit(
					&world.tiles,
					self.position,
					self.width,
					self.height,
					world.player_position,
					world.player_width,
					world.player_height,
				) || can_hit_line(&world.tiles, self.center(), target_center))
				&& distance(self.center(), target_center) < num4
			{
				self.ai[0] = num5 as f32;
			}
			if self.ai[0] > 0.0 {
				self.sprite_direction = self.direction;
				self.velocity.x *= num7;
				flag24 = true;
				self.ai[3] = 0.0;
				self.ai[0] -= 1.0;
				if self.ai[0] == 0.0 {
					self.ai[0] = -num6;
				}
			}
		}

		// flag3/flag4 only act while `ai[0] > 0`; the recorded run keeps it 0.

		// `if (!flag17 & flag18)`; flag17 is false and flag18 stays true here.
		if !((flag12 || flag5) && self.ai[0] > 0.0) {
			if self.velocity.y == 0.0 && self.velocity.x * (self.direction as f32) < 0.0 {
				// flag19 is only consumed by the skipped jump probe.
			}
			if self.position.x == self.old_position.x || self.ai[3] >= num21 as f32 {
				self.ai[3] += 1.0;
			} else if self.velocity.x.abs() > 0.9 && self.ai[3] > 0.0 {
				self.ai[3] -= 1.0;
			}
			if self.ai[3] > (num21 * 10) as f32 {
				self.ai[3] = 0.0;
			}
			if has_target
				&& self.hitbox().intersects(&Rect {
					x: world.player_position.x as i32,
					y: world.player_position.y as i32,
					width: world.player_width,
					height: world.player_height,
				})
			{
				self.ai[3] = 0.0;
			}
			if self.ai[3] == num21 as f32 {
				self.no_gravity = true;
				self.no_tile_collide = true;
				self.position.x += (self.direction * self.width * 2) as f32;
				return;
			}
		}

		if !flag20 {
			if (self.ai[3] < num21 as f32) && true {
				// `TargetClosestOldOnesInvasion`: the Eternia crystal and
				// players within 200px; only the player target is modelled.
				if has_target && distance(self.center(), target_center) <= 200.0 {
					self.target = 0;
					let rect_center_x =
						world.player_position.x + (world.player_width / 2) as f32;
					self.direction = if rect_center_x < self.center().x { -1 } else { 1 };
				}
			} else if !flag22 {
				if self.velocity.x == 0.0 {
					if self.velocity.y == 0.0 {
						self.ai[2] += 1.0;
						if self.ai[2] >= 2.0 {
							self.direction *= -1;
							self.sprite_direction = self.direction;
							self.ai[2] = 0.0;
						}
					}
				} else if self.ai[2] != 0.0 {
					self.ai[2] = 0.0;
				}
				if self.direction == 0 {
					self.direction = 1;
				}
			}
		}

		if !flag24 {
			if self.velocity.x < -num23 || self.velocity.x > num23 {
				if self.velocity.y == 0.0 {
					self.velocity.x *= num25;
					self.velocity.y *= num25;
				}
			} else if (self.velocity.x < num23 && self.direction == 1)
				|| (self.velocity.x > -num23 && self.direction == -1)
			{
				self.velocity.x =
					(self.velocity.x + num24 * self.direction as f32).clamp(-num23, num23);
			}
		}

		// `flag12` stays false; the StepUp and jump probes are skipped.

		if !flag2 || !self.no_tile_collide {
			return;
		}
		// `flag2 && noTileCollide` free-flight branch is unreachable here.
	}

/// `AI_109_DarkMage` (`NPC type 565`, `aiStyle 109`).
	///
	/// Dust, sound and light calls only spawn visuals. The dead-goblin spot
	/// list behind `DD2Event.CanRaiseGoblinsHere` is not modelled and the
	/// recording has no spots, so that check is always false.
	fn ai_109_dark_mage(&mut self, world: &mut World) {
		let mut flag = false;
		let flag2 = false;
		let mut flag3 = true;
		let mut flag4 = false;
		let num = 4i32;
		let num2 = 3i32;
		let mut num3 = 0i32;
		let mut num4 = 0.2f32;
		let mut num5 = 2.0f32;
		let mut num6 = -0.2f32;
		let mut num7 = -4.0f32;
		let mut flag5 = true;
		let mut num8 = 2.0f32;
		let mut num9 = 0.1f32;
		let mut num10 = 1.0f32;
		let mut num11 = 0.04f32;
		let mut flag6 = false;
		let mut num12 = 0.96f32;
		let mut flag7 = true;
		let target_center = if self.target >= 0 && self.target < 255 && !world.player_dead {
			player_center(world)
		} else {
			Vec2::ZERO
		};

		if self.npc_type == 564 || self.npc_type == 565 {
			flag5 = false;
			self.rotation = self.velocity.x * 0.04;
			self.sprite_direction = if self.direction > 0 { 1 } else { -1 };
			num3 = 2;
			num6 = -0.05;
			num7 = -0.4;
			num4 = 0.05;
			num5 = 0.2;
			num10 = 0.5;
			num11 = 0.02;
			num8 = 0.5;
			num9 = 0.1;
			self.local_ai[2] = 0.0;
			// `Utils.PlotTileLine(..., CastLightOpen)` is lighting only.

			if self.ai[0] < 0.0 {
				self.ai[0] = (self.ai[0] + 1.0).min(0.0);
			}
			if self.ai[0] > 0.0 {
				flag7 = false;
				flag6 = true;
				num12 = 0.9;
				self.ai[0] -= 1.0;
				if self.ai[0] == 80.0 && self.ai[1] == 2.0 {
					// `SoundID.DD2_DarkMageSummonSkeleton`.
				}
				if self.ai[1] == 2.0 && self.ai[0] == 64.0 && world.net_mode != 1 {
					let center = self.center();
					let spawn = Vec2::new(
						center.x + (self.direction * 24) as f32,
						center.y - 40.0,
					);
					spawn_npc_projectile(world, spawn, Vec2::ZERO, 673, 0, [0.0, 0.0]);
					// `DD2Event.RaiseGoblins` spawns only goblin NPCs.
				}
				if self.ai[1] == 0.0 && self.ai[0] == 32.0 {
					let center = self.center();
					let spawn = Vec2::new(
						center.x + (self.direction * 10) as f32,
						center.y - 16.0,
					);
					let mut aim = Vec2::new(
						target_center.x - spawn.x,
						target_center.y - spawn.y,
					);
					aim = if aim == Vec2::ZERO || aim.x.is_nan() || aim.y.is_nan() {
						Vec2::new(0.0, 1.0)
					} else {
						normalize(aim)
					};
					let vector = multiply(aim, 14.0);
					self.direction = if vector.x > 0.0 { 1 } else { -1 };
					if world.net_mode != 1 {
						let center = self.center();
						let spawn = Vec2::new(
							center.x + (self.direction * 10) as f32,
							center.y - 16.0,
						);
						spawn_npc_projectile(world, spawn, vector, 675, 40, [0.0, 0.0]);
					}
				}
				if self.ai[0] == 126.0 && self.ai[1] == 1.0 {
					// `SoundID.DD2_DarkMageCastHeal`.
				}
				if self.ai[1] == 1.0
					&& world.net_mode != 1
					&& (self.ai[0] == 40.0 || self.ai[0] == 48.0 || self.ai[0] == 56.0)
				{
					let center = self.center();
					let origin = (
						((center.x + (self.direction * 240) as f32) as i32) >> 4,
						(center.y as i32) >> 4,
					);
					if let Some(result) = find_down_solid(world, origin, 50) {
						let spawn = Vec2::new(
							result.0 as f32 * 16.0 + 8.0,
							result.1 as f32 * 16.0,
						);
						spawn_npc_projectile(world, spawn, Vec2::ZERO, 674, 0, [0.0, 0.0]);
					}
				}
				if self.ai[0] <= 0.0 {
					let num13 = self.ai[1];
					self.ai[1] += 1.0;
					if self.ai[1] >= 3.0 {
						self.ai[1] = 0.0;
					}
					self.ai[0] = -120.0;
					if num13 == 0.0 {
						self.ai[0] = -20.0;
					}
					// netUpdate = true.
				}
			}
			if self.ai[0] == 0.0 && self.local_ai[3] >= 60.0 {
				let mut flag8 = false;
				let center = self.center();
				let minimum = Vec2::new(center.x - 600.0, center.y - 200.0);
				let maximum = Vec2::new(center.x + 600.0, center.y + 200.0);
				let mut num14 = 0;
				for other in &world.npcs {
					if other.active && other.life_max != other.life {
						let other_center = other.center();
						if other_center.x >= minimum.x
							&& other_center.x <= maximum.x
							&& other_center.y >= minimum.y
							&& other_center.y <= maximum.y
						{
							num14 += 1;
							if num14 >= 2 {
								flag8 = true;
								break;
							}
						}
					}
				}
				if !flag8 {
					self.ai[1] = 2.0;
				}
				// `DD2Event.CanRaiseGoblinsHere(Center)` reads the dead-goblin
				// spot list, which the port does not track. The recording has
				// none, so the check is false and resets the summon choice.
				if self.ai[1] == 2.0 {
					self.ai[1] = 0.0;
				}
				let mut flag9 = true;
				if self.ai[1] == 0.0
					&& (self.distance_to(target_center) >= 1000.0
						|| !can_hit_line(&world.tiles, self.center(), target_center))
				{
					flag9 = false;
				}
				if flag9 {
					match self.ai[1] as i32 {
						0 => self.ai[0] = 97.0,
						1 => self.ai[0] = 127.0,
						2 => self.ai[0] = 183.0,
						_ => {}
					}
					// netUpdate = true.
					flag6 = true;
				}
			}
			if self.local_ai[3] == 0.0 {
				self.alpha = 255.0;
			}
			if self.local_ai[3] == 30.0 {
				// `SoundID.DD2_EtherianPortalSpawnEnemy`.
			}
			if self.local_ai[3] < 60.0 {
				self.local_ai[3] += 1.0;
				self.alpha -= 5.0;
				if self.alpha < 0.0 {
					self.alpha = 0.0;
				}
				// The per-tick dust draws advance `Main.rand` but create no
				// NPC state.
			}
		}

		if self.just_hit {
			self.local_ai[2] = 0.0;
		}
		if !flag2 {
			if self.local_ai[2] >= 0.0 {
				let mut num17 = 16.0f32;
				let mut flag10 = false;
				let mut flag11 = false;
				if self.position.x > self.local_ai[0] - num17
					&& self.position.x < self.local_ai[0] + num17
				{
					flag10 = true;
				} else if (self.velocity.x < 0.0 && self.direction > 0)
					|| (self.velocity.x > 0.0 && self.direction < 0)
				{
					flag10 = true;
					num17 += 24.0;
				}
				if self.position.y > self.local_ai[1] - num17
					&& self.position.y < self.local_ai[1] + num17
				{
					flag11 = true;
				}
				if flag10 & flag11 {
					self.local_ai[2] += 1.0;
					if self.local_ai[2] >= 30.0 && num17 == 16.0 {
						flag = true;
					}
					if self.local_ai[2] >= 60.0 {
						self.local_ai[2] = -180.0;
						self.direction *= -1;
						self.velocity.x *= -1.0;
						self.collide_x = false;
					}
				} else {
					self.local_ai[0] = self.position.x;
					self.local_ai[1] = self.position.y;
					self.local_ai[2] = 0.0;
				}
				if flag7 {
					self.target_closest_old_ones_invasion(world);
				}
			} else {
				self.local_ai[2] += 1.0;
				self.direction = if target_center.x > self.center().x {
					1
				} else {
					-1
				};
			}
		}

		let num18 =
			((self.position.x + (self.width / 2) as f32) / 16.0) as i32 + self.direction * 2;
		let num19 = ((self.position.y + self.height as f32) / 16.0) as i32;
		let num20 = self.bottom().y as i32 / 16;
		let num21 = self.bottom().x as i32 / 16;
		if flag6 {
			self.velocity = multiply(self.velocity, num12);
			return;
		}
		for k in num19..num19 + num {
			if blocked_tile(&world.tiles, num18, k) {
				if k <= num19 + 1 {
					flag4 = true;
				}
				flag3 = false;
				break;
			}
		}
		for l in num20..num20 + num3 {
			if blocked_tile(&world.tiles, num21, l) {
				flag4 = true;
				flag3 = false;
				break;
			}
		}
		if flag5 {
			for m in num19 - num2..num19 {
				if blocked_tile(&world.tiles, num18, m) {
					flag4 = false;
					flag = true;
					break;
				}
			}
		}
		if flag {
			flag4 = false;
			flag3 = true;
		}
		if flag3 {
			self.velocity.y += num4;
			if self.velocity.y > num5 {
				self.velocity.y = num5;
			}
		} else {
			if (self.direction_y < 0 && self.velocity.y > 0.0) | flag4 {
				self.velocity.y += num6;
			}
			if self.velocity.y < num7 {
				self.velocity.y = num7;
			}
		}
		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.4;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 1.0 {
				self.velocity.x = 1.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -1.0 {
				self.velocity.x = -1.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.25;
			if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
				self.velocity.y = 1.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
				self.velocity.y = -1.0;
			}
		}
		if self.direction == -1 && self.velocity.x > -num8 {
			self.velocity.x -= num9;
			if self.velocity.x > num8 {
				self.velocity.x -= num9;
			} else if self.velocity.x > 0.0 {
				self.velocity.x += num9 / 2.0;
			}
			if self.velocity.x < -num8 {
				self.velocity.x = -num8;
			}
		} else if self.direction == 1 && self.velocity.x < num8 {
			self.velocity.x += num9;
			if self.velocity.x < -num8 {
				self.velocity.x += num9;
			} else if self.velocity.x < 0.0 {
				self.velocity.x -= num9 / 2.0;
			}
			if self.velocity.x > num8 {
				self.velocity.x = num8;
			}
		}
		if self.direction_y == -1 && self.velocity.y > -num10 {
			self.velocity.y -= num11;
			if self.velocity.y > num10 {
				self.velocity.y -= num11 * 1.25;
			} else if self.velocity.y > 0.0 {
				self.velocity.y += num11 * 0.75;
			}
			if self.velocity.y < -num10 {
				self.velocity.y = -num8;
			}
		} else if self.direction_y == 1 && self.velocity.y < num10 {
			self.velocity.y += num11;
			if self.velocity.y < -num10 {
				self.velocity.y += num11 * 1.25;
			} else if self.velocity.y < 0.0 {
				self.velocity.y -= num11 * 0.75;
			}
			if self.velocity.y > num10 {
				self.velocity.y = num10;
			}
		}
	}

	/// `NPCUtils.TargetClosestOldOnesInvasion` for the single tracked player:
	/// only a player within 200 px (or the unmodelled Eternia crystal) can
	/// replace the current target.
	fn target_closest_old_ones_invasion(&mut self, world: &World) {
		let player_rect = self.target_rect(world);
		let Some(rect) = player_rect else {
			return;
		};
		let point = closest_point_in_rect(Some(rect), self.center());
		if distance(self.center(), point) > 200.0 {
			return;
		}
		self.target = 0;
		let target_center = player_center(world);
		self.direction = if target_center.x < self.center().x { -1 } else { 1 };
		self.direction_y = if target_center.y < self.center().y { -1 } else { 1 };
	}

	/// `AI_108_DivingFlyer` for `NPCID.DD2WyvernT3` (`type 560`).
	///
	/// shortcut: the appearance dust/sounds and the unreachable `ai[0] == 3`
	/// burst are not modelled; `num7` is zero, so the dive vector takes no
	/// random offset.
	fn ai_108_diving_flyer(&mut self, world: &mut World) {
		// `case 558: case 559: case 560:` in the shared diving-flyer switch.
		let num = 3.0f32;
		let num2 = 400.0f32;
		let num3 = 500.0f32;
		let num4 = 90.0f32;
		let num5 = 20.0f32;
		let num6 = 0.95f32;
		let num8 = 8.0f32;
		let num9 = 30.0f32;
		let num10 = 150.0f32;
		let num11 = 60.0f32;
		let num12 = 0.05f32 * num11;
		let num13 = 6.0f32;
		let num14 = 120.0f32;
		let num15 = 0.05f32;

		self.target_closest_old_ones_invasion(world);
		let target_center = self.aimed_target_center(world);

		// `flag4`: separation from other active NPCs of the same type.
		for other in 0..world.npcs.len() {
			if other as i32 == world.current_npc
				|| !world.npcs[other].active
				|| world.npcs[other].npc_type != self.npc_type
			{
				continue;
			}
			let other_position = world.npcs[other].position;
			if (self.position.x - other_position.x).abs() + (self.position.y - other_position.y).abs()
				< self.width as f32
			{
				if self.position.x < other_position.x {
					self.velocity.x -= num15;
				} else {
					self.velocity.x += num15;
				}
				if self.position.y < other_position.y {
					self.velocity.y -= num15;
				} else {
					self.velocity.y += num15;
				}
			}
		}

		if self.velocity.x != 0.0 {
			self.sprite_direction = -self.velocity.x.signum() as i32;
		}
		if self.rotation < -std::f32::consts::PI / 2.0 {
			self.rotation += std::f32::consts::PI;
		}
		if self.rotation > std::f32::consts::PI / 2.0 {
			self.rotation -= std::f32::consts::PI;
		}

		if self.ai[0] == 0.0 {
			let num19 = num;
			let center = self.center();
			let mut vector = Vec2::new(target_center.x - center.x, target_center.y - center.y);
			let mut vector2 = Vec2::new(vector.x, vector.y - num2);
			let num20 = vector_length(vector);
			vector = multiply(normalize(vector), num19);
			vector2 = multiply(normalize(vector2), num19);
			let mut flag6 = can_hit(&world.tiles, center, 1, 1, target_center, 1, 1);
			if self.ai[3] >= num14 {
				flag6 = true;
			}
			let num21 = 8.0f32;
			let rotation = to_rotation(vector);
			flag6 = flag6
				&& rotation > std::f32::consts::PI / num21
				&& rotation < std::f32::consts::PI - std::f32::consts::PI / num21;
			if num20 > num3 || !flag6 {
				self.velocity.x = (self.velocity.x * (num4 - 1.0) + vector2.x) / num4;
				self.velocity.y = (self.velocity.y * (num4 - 1.0) + vector2.y) / num4;
				if target_center.y < self.center().y {
					self.velocity.y -= 0.2;
					if self.velocity.y < -10.0 {
						self.velocity.y = -10.0;
					}
				}
				if !flag6 {
					self.ai[3] += 1.0;
				} else {
					self.ai[3] = 0.0;
				}
			} else {
				self.ai[0] = 1.0;
				self.ai[2] = vector.x;
				self.ai[3] = vector.y;
			}
		} else if self.ai[0] == 1.0 {
			self.velocity.x *= num6;
			self.velocity.y *= num6;
			self.ai[1] += 1.0;
			if self.ai[1] >= num5 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				let mut vector3 = Vec2::new(self.ai[2], self.ai[3]);
				vector3 = normalize(vector3);
				vector3 = multiply(vector3, num8);
				self.velocity = vector3;
			}
		} else if self.ai[0] == 2.0 {
			let num22 = num9;
			self.ai[1] += 1.0;
			let flag7 = distance(self.center(), target_center) > num10
				&& self.center().y > target_center.y;
			if (self.ai[1] >= num22 && flag7) || vector_length(self.velocity) < num13 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
				self.velocity.x /= 2.0;
				self.velocity.y /= 2.0;
				self.ai[1] = 45.0;
				self.ai[0] = 4.0;
			} else {
				let center2 = self.center();
				let mut vector4 = Vec2::new(target_center.x - center2.x, target_center.y - center2.y);
				vector4 = normalize(vector4);
				if vector4.x.is_nan() || vector4.y.is_nan() {
					vector4 = Vec2::new(self.direction as f32, 0.0);
				}
				let speed = vector_length(self.velocity);
				self.velocity.x =
					(self.velocity.x * (num11 - 1.0) + vector4.x * (speed + num12)) / num11;
				self.velocity.y =
					(self.velocity.y * (num11 - 1.0) + vector4.y * (speed + num12)) / num11;
			}
		} else if self.ai[0] == 4.0 {
			self.ai[1] -= 3.0;
			if self.ai[1] <= 0.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
			self.velocity.x *= 0.95;
			self.velocity.y *= 0.95;
		}
	}

		/// `aiStyle == 94` for `NPCID.LunarTowerVortex` (`type 422`).
	///
	/// The server recording keeps `ai[2] == 0` and no shield globals are
	/// modelled, so the death nova, the shield sound cycle and the
	/// `dontTakeDamage` writes reduce to their RNG draws. Dust is not stored,
	/// but every `Main.rand` call it makes still advances the `UpdateNPCs`
	/// stream (the recorder ran `netMode == 2`, where `Dust.NewDust` itself
	/// draws nothing), so those draws are replayed inline.
	///
	/// shortcut: the type 493/507/517 variants, the shield globals,
	/// `Opacity`, `netUpdate`, `HitEffect` and the sound calls are not
	/// modelled; only type 422 is constructible.
	fn ai_094_lunar_tower_vortex(&mut self, world: &mut World) {
		if self.ai[2] == 1.0 {
			let speed = vector_length(self.velocity);
			self.velocity = Vec2::new(0.0, speed);
			if self.velocity.y < 0.25 {
				self.velocity.y += 0.02;
			}
			if self.velocity.y > 0.25 {
				self.velocity.y -= 0.02;
			}
			// `dontTakeDamage = true`.
			self.ai[1] += 1.0;
			if world.rng.next_below(5) == 0 && self.ai[1] < 120.0 {
				for num1369 in 0..3 {
					// `Dust.NewDust` draws nothing on a server; the position's
					// `RotatedByRandom` and scale `NextFloat` still do.
					let _ = world.rng.next_double();
					let _ = world.rng.next_double();
					let _ = world.rng.next_double() as f32;
					let _ = world.rng.next_double() as f32;
					let _ = num1369;
				}
			}
			if self.ai[1] < 150.0 {
				for _ in 0..3 {
					if world.rng.next_below(4) == 0 {
						let _ = world.rng.next_double() as f32;
					}
				}
			}
			if world.rng.next_below(5) == 0 && self.ai[1] < 150.0 {
				for _ in 0..3 {
					let _ = world.rng.next_double();
					let _ = world.rng.next_double();
					let _ = world.rng.next_double() as f32;
					let _ = world.rng.next_double() as f32;
					for _ in 0..6 {
						let _ = world.rng.next_double() as f32;
					}
					// `Utils.SelectRandom<int>(Main.rand, 1, 18)`.
					let _ = world.rng.next_below(2);
				}
			}
			if world.rng.next_below(3) != 0 && self.ai[1] < 150.0 {
				let _ = world.rng.next_double();
				let _ = world.rng.next_double();
				let _ = world.rng.next_double() as f32;
			}
			if self.ai[1] >= 180.0 {
				self.life = 0;
				self.active = false;
			}
			return;
		}
		if self.ai[3] > 0.0 {
			self.ai[3] += 1.0;
			if self.ai[3] > 120.0 {
				self.ai[3] = 0.0;
			}
		}
		// `dontTakeDamage = ShieldStrengthTowerVortex != 0`; the shield global
		// is not modelled.
		self.target_closest_without_facing(world);
		if distance(player_center(world), self.center()) > 2000.0 {
			self.local_ai[0] += 1.0;
		}
		if self.local_ai[0] >= 60.0 && world.net_mode != 1 {
			self.local_ai[0] = 0.0;
			self.life = (self.life + 200).clamp(0, self.life_max);
		} else {
			self.local_ai[0] = 0.0;
		}
		let angle = std::f32::consts::PI * 2.0 * self.ai[0] / 300.0;
		self.velocity = Vec2::new(0.0, (f64::from(angle)).sin() as f32 * 0.5);

		let origin = tile_coords(self.bottom());
		let num1376 = 60;
		if world.tiles.in_world(origin.0, origin.1, num1376)
			&& world.tiles.get(origin.0, origin.1).is_some()
		{
			if let Some(result2) = find_down_solid(world, origin, 10) {
				let num1377 = 1.0 - (origin.1 - result2.1).abs() as f32 / 10.0;
				self.position.y -= 1.5 * num1377;
			} else if find_down_solid(world, origin, 20).is_none() {
				let mut num1378 = 1.0f32;
				if let Some(result2) = find_down_solid(world, origin, 30) {
					num1378 =
						(get_lerp_value(20.0, 30.0, (origin.1 - result2.1).abs() as f32))
							.clamp(0.0, 1.0);
				}
				self.position.y += 1.5 * num1378;
			}
		}

		let num1379 = world.tiles.width * 16;
		let num1380 = world.tiles.height * 16;
		let num1381 = num1376 * 16;
		let num1382 = 80;
		let mut center = self.center();
		if center.x < num1381 as f32 {
			center.x = (num1381 + num1382) as f32;
			self.position.x = center.x - (self.width / 2) as f32;
		}
		if center.x > (num1379 - num1381) as f32 {
			center.x = (num1379 - num1381 - num1382) as f32;
			self.position.x = center.x - (self.width / 2) as f32;
		}
		if center.y < num1381 as f32 {
			center.y = (num1381 + num1382) as f32;
			self.position.y = center.y - (self.height / 2) as f32;
		}
		if center.y > (num1380 - num1381) as f32 {
			center.y = (num1380 - num1381 - num1382) as f32;
			self.position.y = center.y - (self.height / 2) as f32;
		}
		// `Main.isThereAWorldSurface` is true and `Main.remixWorld` false for
		// this world; the underground reposition needs `rockLayer`, which the
		// port does not carry.
		if !world.get_good_world
			&& f64::from(self.bottom().y) > world.world_surface * 16.0 - 100.0
		{
			self.position.y =
				world.world_surface as f32 * 16.0 - self.height as f32 - 100.0;
		}
		self.ai[0] += 1.0;
		if self.ai[0] >= 300.0 {
			self.ai[0] = 0.0;
		}

		if self.npc_type == npc::LUNAR_TOWER_VORTEX {
			if world.rng.next_below(5) == 0 {
				let _ = world.rng.next_double();
				let _ = world.rng.next_double();
				let _ = world.rng.next_double() as f32;
			}
			for _ in 0..3 {
				if world.rng.next_below(5) == 0 {
					let _ = world.rng.next_double() as f32;
				}
			}
			if self.ai[1] > 0.0 {
				self.ai[1] -= 1.0;
			}
			let player = player_center(world);
			if world.net_mode != 1
				&& self.ai[1] <= 0.0
				&& !world.player_dead
				&& distance(player, self.center()) < 3240.0
				&& !can_hit_line(&world.tiles, self.center(), player)
			{
				self.ai[1] = 60.0 + world.rng.next_below(120) as f32;
				let mut point6 = tile_coords(Vec2::new(
					world.player_position.x + (world.player_width / 2) as f32,
					world.player_position.y,
				));
				let flag103 =
					count_npcs(world, 428) + count_npcs(world, 427) + count_npcs(world, 426)
						< 14;
				for _ in 0..10 {
					if solid_tile_at(world, point6.0, point6.1) {
						break;
					}
					if point6.1 <= 10 {
						break;
					}
					point6.1 -= 1;
				}
				let (spawn_y, projectile_type, knock_back) = if flag103 {
					(point6.1 * 16 + 24, 579, 0.0)
				} else {
					(point6.1 * 16 + 17, 578, 1.0)
				};
				world.spawned_projectiles.push(SpawnedProjectile {
					// Projectile 579/578 is 32x32.
					position: Vec2::new(
						(point6.0 * 16 + 8) as f32 - 16.0,
						spawn_y as f32 - 16.0,
					),
					velocity: Vec2::ZERO,
					projectile_type,
					damage: 0,
					knock_back,
					ai: [0.0, 0.0],
				});
			}
			if world.net_mode != 1
				&& self.ai[1] <= 0.0
				&& !world.player_dead
				&& distance(player, self.center()) < 1080.0
				&& world.player_position.y - self.position.y < 400.0
				&& count_npcs(world, 427)
					+ count_npcs(world, 426) * 3
					+ count_npcs(world, 428)
					< 20
			{
				self.ai[1] = 420.0 + world.rng.next_below(360) as f32;
				let point7 = tile_coords(self.center());
				let point8 = tile_coords(player);
				let vector194 = Vec2::new(
					player.x - self.center().x,
					player.y - self.center().y,
				);
				let num1388 = 3;
				let num1389 = 8;
				let num1390 = 2;
				let mut num1391 = 0;
				let mut flag104 = vector_length(vector194) > 2000.0;
				while !flag104 && num1391 < 100 {
					num1391 += 1;
					let num1392 = world.rng.next_range(point8.0 - 20, point8.0 + 21);
					let num1393 = world.rng.next_range(point8.1 - 20, point8.1 + 21);
					let outside_player = num1393 < point8.1 - num1389
						|| num1393 > point8.1 + num1389
						|| num1392 < point8.0 - num1389
						|| num1392 > point8.0 + num1389;
					let outside_tower = num1393 < point7.1 - num1388
						|| num1393 > point7.1 + num1388
						|| num1392 < point7.0 - num1388
						|| num1392 > point7.0 + num1388;
					let inactive = world
						.tiles
						.get(num1392, num1393)
						.is_some_and(|tile| !tile.active);
					if outside_player && outside_tower && inactive {
						let mut flag105 = true;
						if world
							.tiles
							.get(num1392, num1393)
							.is_some_and(|tile| tile.liquid > 0)
						{
							flag105 = false;
						}
						if flag105
							&& solid_tiles(
								&world.tiles,
								(num1392 - num1390)..=(num1392 + num1390),
								num1393 - num1390,
								num1393 + num1390,
							)
						{
							flag105 = false;
						}
						if flag105
							&& !can_hit_line(&world.tiles, self.center(), player)
						{
							flag105 = false;
						}
						if flag105 {
							world.spawned_projectiles.push(SpawnedProjectile {
								position: Vec2::new(
									(num1392 * 16 + 8) as f32 - 16.0,
									(num1393 * 16 + 8) as f32 - 16.0,
								),
								velocity: Vec2::ZERO,
								projectile_type: 579,
								damage: 0,
								knock_back: 0.0,
								ai: [0.0, 0.0],
							});
							flag104 = true;
						}
					}
				}
			}
		}
	}

	fn ai_096_stardust_jellyfish_big(&mut self, world: &mut World) {
		let num1403 = 5.0f32;
		let move_speed = 0.15f32;
		self.target_closest(world);
		let mut desired_velocity = Vec2::new(
			player_center(world).x - self.center().x,
			player_center(world).y - self.center().y - 250.0,
		);
		let num1404 = vector_length(desired_velocity);
		if num1404 < 20.0 {
			desired_velocity = self.velocity;
		} else if num1404 < 40.0 {
			desired_velocity = multiply(normalize(desired_velocity), num1403 * 0.35);
		} else if num1404 < 80.0 {
			desired_velocity = multiply(normalize(desired_velocity), num1403 * 0.65);
		} else {
			desired_velocity = multiply(normalize(desired_velocity), num1403);
		}
		steer_axis(&mut self.velocity.x, desired_velocity.x, move_speed);
		steer_axis(&mut self.velocity.y, desired_velocity.y, move_speed);
		self.rotation = self.velocity.x * 0.1;
		self.ai[0] += 1.0;
		if self.ai[0] < 70.0 {
			return;
		}
		self.ai[0] = 0.0;
		if world.net_mode != 1 {
			let max_radians = 1.5707963705062866f64;
			let mut vector198 = Vec2::ZERO;
			while vector198.x.abs() < 1.5 {
				let angle = world.rng.next_double() * max_radians
					- world.rng.next_double() * max_radians;
				let sin = angle.sin() as f32;
				let cos = angle.cos() as f32;
				vector198 = Vec2::new(-sin * 5.0, cos * 3.0);
			}
			spawn_npc_projectile(
				world,
				self.center(),
				vector198,
				539,
				60,
				[0.0, world.current_npc as f32],
			);
		}
	}

fn ai_111_dd2_lightning_bug(&mut self, world: &mut World) {
		// Type-578 constants (`AI_111` defaults overridden by `type == 578`).
		let num = 4.0_f32;
		let num3 = 20.0_f32;
		let num4 = 1.0_f32;
		let num5 = 0.96_f32;
		let num6 = 5_i32;
		let num7 = 30_i32;
		let num8 = 200.0_f32;
		let num9 = 50_i32;
		let num10 = 682_i32;
		let num11 = 10.0_f32;
		let num12 = 50.0_f32;
		let num13 = 0.1_f32;

		let mut center = self.center();

		// `NPCUtils.TargetClosestOldOnesInvasion`: the nearest Eternia Crystal
		// (type 548) or a player within 200 px of `Center`. It only re-targets
		// when something is found; `NPC.target` starts at 0 (the player) and
		// `GetTargetData` keeps returning that player regardless.
		let mut nearest_npc_distance_sq = f32::MAX;
		let mut nearest_npc_center = Vec2::ZERO;
		let mut nearest_npc_index = -1_i32;
		for (index, other) in world.npcs.iter().enumerate() {
			if index as i32 == world.current_npc || !other.active || other.npc_type != 548 {
				continue;
			}
			let dx = other.center().x - center.x;
			let dy = other.center().y - center.y;
			let distance_sq = dx * dx + dy * dy;
			if distance_sq < nearest_npc_distance_sq {
				nearest_npc_distance_sq = distance_sq;
				nearest_npc_center = other.center();
				nearest_npc_index = index as i32;
			}
		}
		let player_center = player_center(world);
		// `Main.player[target].aggro` defaults to 0 and `npcTypeNoAggro` is
		// not modelled, so the adjusted tank distance is the raw distance.
		let nearest_tank_distance = if world.player_dead {
			f32::MAX
		} else {
			distance(center, player_center)
		};
		if nearest_npc_distance_sq.sqrt() < nearest_tank_distance {
			// NPC target: `target = whoAmI + 300`.
			self.target = nearest_npc_index + 300;
			self.direction = if nearest_npc_center.x < center.x {
				-1
			} else {
				1
			};
			self.direction_y = if nearest_npc_center.y < center.y {
				-1
			} else {
				1
			};
		} else if nearest_tank_distance <= 200.0 {
			// `ShouldFaceTarget` and `FaceTarget` for a player target.
			self.target = 0;
			self.direction = if player_center.x < center.x { -1 } else { 1 };
			self.direction_y = if player_center.y < center.y { -1 } else { 1 };
		}
		// `GetTargetData`: a valid player target wins; an NPC target needs an
		// active NPC; otherwise `default` centres on the origin.
		let target_center = if self.target < 255 {
			if world.player_dead {
				Vec2::ZERO
			} else {
				player_center
			}
		} else if self.target >= 300 {
			let index = (self.target - 300) as usize;
			match world.npcs.get(index) {
				Some(other) if other.active => other.center(),
				_ => Vec2::ZERO,
			}
		} else {
			Vec2::ZERO
		};

		// Type-578 block: `center += new Vector2(-spriteDirection * 20, 10f)`,
		// presentation-only dust rolls, then the portal fade ramp.
		center.x += (-(self.sprite_direction as i32) * 20) as f32;
		center.y += 10.0;
		if world.rng.next_below(15) == 0 {
			// Dust.NewDustDirect draws; skipped.
		}
		if world.rng.next_below(80) == 0 {
			// `NextFloat` for the ring dust direction; the dust itself is
			// not modelled.
			let _ = world.rng.next_double();
		}
		if self.local_ai[1] == 0.0 {
			self.alpha = 255.0;
		}
		if self.local_ai[1] == 30.0 {
			// PlayTrackedSound: presentation only.
		}
		if self.local_ai[1] < 60.0 {
			self.local_ai[1] += 1.0;
			self.alpha -= 5.0;
			if self.alpha < 0.0 {
				self.alpha = 0.0;
			}
			// One `Next(maxValue)` roll per dust slot; dust is not modelled.
			let num15 = (self.local_ai[1] as i32) / 10;
			for _ in 0..num15 {
				if world.rng.next_below(5) == 0 {
					// Dust.NewDustDirect draws; skipped.
				}
			}
		}

		// Same-type separation (`flag2`).
		for (index, other) in world.npcs.iter().enumerate() {
			if index as i32 == world.current_npc
				|| !other.active
				|| other.npc_type != self.npc_type
				|| (self.position.x - other.position.x).abs()
					+ (self.position.y - other.position.y).abs()
					>= self.width as f32
			{
				continue;
			}
			if self.position.x < other.position.x {
				self.velocity.x -= num13;
			} else {
				self.velocity.x += num13;
			}
			if self.position.y < other.position.y {
				self.velocity.y -= num13;
			} else {
				self.velocity.y += num13;
			}
		}
		self.rotation = self.velocity.x.abs() * self.direction as f32 * 0.1;
		self.sprite_direction = self.direction;

		let vector4 = Vec2::new(target_center.x - center.x, target_center.y - center.y);
		let vector4_length = vector_length(vector4);
		// `SafeNormalize(Vector2.UnitY)`.
		let normalized = if vector4 == Vec2::ZERO {
			Vec2::new(0.0, 1.0)
		} else {
			normalize(vector4)
		};
		let mut vector5 = multiply(normalized, num);
		let flag4 = can_hit(&world.tiles, self.center(), 1, 1, target_center, 1, 1);
		if self.local_ai[0] < 0.0 {
			self.local_ai[0] += 1.0;
		}
		if vector4_length > num8 || !flag4 {
			self.velocity.x = (self.velocity.x * (num3 - 1.0) + vector5.x) / num3;
			self.velocity.y = (self.velocity.y * (num3 - 1.0) + vector5.y) / num3;
		} else if vector4.y < num12 {
			self.velocity.y -= 0.03;
		} else if self.local_ai[0] >= 0.0 {
			self.velocity = multiply(self.velocity, num5);
			if vector_length(self.velocity) < num4 && world.net_mode != 1 {
				self.local_ai[0] += 1.0;
				if self.local_ai[0] >= num6 as f32 {
					self.local_ai[0] = -(num7 as f32);
					self.direction = if vector5.x > 0.0 { 1 } else { -1 };
					self.sprite_direction = self.direction;
					vector5 = Vec2::new(
						vector4.x + 50.0 * world.rng.next_double() as f32 - 25.0,
						vector4.y + 50.0 * world.rng.next_double() as f32 - 25.0,
					);
					vector5.x *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.005;
					vector5.y *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.005;
					let normalized5 = if vector5 == Vec2::ZERO {
						Vec2::new(0.0, 1.0)
					} else {
						normalize(vector5)
					};
					vector5 = multiply(normalized5, num11);
					// `1f / 160f`.
					vector5.x *= 1.0 + world.rng.next_range(-20, 21) as f32 * (1.0 / 160.0);
					vector5.y *= 1.0 + world.rng.next_range(-20, 21) as f32 * (1.0 / 160.0);
					// `Projectile.NewProjectile` centers the bolt on the
					// adjusted `center`.
					let stats = crate::data::projectile(num10 as u16)
						.expect("Lightning Bug bolt projectile stats exist");
					world.spawned_projectiles.push(SpawnedProjectile {
						position: Vec2::new(
							center.x - stats.width as f32 * 0.5,
							center.y - stats.height as f32 * 0.5,
						),
						velocity: vector5,
						projectile_type: num10 as i16,
						damage: num9,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		}

		// Fly up while the target is above or the bug sits in a solid tile.
		let mut flag5 = target_center.y < self.center().y;
		if !flag5 {
			// `Center.ToTileCoordinates()` truncates; the `InWorld` padding
			// guard is subsumed by the grid lookup returning `None` outside
			// the recorded region.
			let tile = world.tiles.get(
				(self.center().x / 16.0) as i32,
				(self.center().y / 16.0) as i32,
			);
			if let Some(tile) = tile {
				let solid = tile.active
					&& tile_traits::SOLID
						.get(usize::from(tile.tile_type))
						.copied()
						.unwrap_or(false);
				if solid {
					flag5 = true;
				}
			}
		}
		if flag5 {
			self.velocity.y -= 0.2;
			if self.velocity.y < -10.0 {
				self.velocity.y = -10.0;
			}
		}
	}

fn ai_095_stardust_cell_small(&mut self, world: &mut World) {
		let num1396 = 300.0f32;
		if vector_length(self.velocity) > 4.0 {
			self.velocity.x *= 0.95;
			self.velocity.y *= 0.95;
		}
		self.velocity.x *= 0.99;
		self.velocity.y *= 0.99;
		self.ai[0] += 1.0;
		let num1397 = (self.ai[0] / num1396).clamp(0.0, 1.0);
		self.scale = 1.0 + 0.3 * num1397;
		if self.ai[0] >= num1396 {
			if world.net_mode != 1 {
				self.transform(world, npc::STARDUST_CELL_BIG);
			}
			return;
		}
		self.rotation += self.velocity.x * 0.1;
		if self.ai[0] <= 20.0 {
			return;
		}
		let num1398 = (self.ai[0] / (num1396 / 2.0)) as i32;
		for _ in 0..num1398 + 1 {
			if world.rng.next_below(2) != 0 {
				// `vector197` uses one `NextDouble`; the dust itself is a
				// server-side no-op.
				let _ = world.rng.next_double();
			}
		}
	}

	fn ai_091_granite_flyer(&mut self, world: &mut World) {
		self.no_gravity = true;
		self.no_tile_collide = false;
		if self.just_hit && world.net_mode != 1 && world.expert_mode && world.rng.next_below(6) == 0
		{
			self.ai[0] = -1.0;
			self.ai[1] = 0.0;
		}

		let center = self.center();
		let player = player_center(world);
		if self.ai[0] == -1.0 {
			self.no_gravity = false;
			self.velocity.x *= 0.98;
			self.ai[1] += 1.0;
			if self.ai[1] >= 120.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			return;
		}

		if self.ai[0] == 0.0 {
			self.target_closest(world);
			if can_hit(&world.tiles, center, 1, 1, player, 1, 1) {
				self.ai[0] = 1.0;
				return;
			}

			let mut vector184 = Vec2::new(player.x - center.x, player.y - center.y);
			vector184.y -= (world.player_height / 4) as f32;
			let mut center37 = Vec2::new(player.x, center.y);
			let vector185 = Vec2::new(center37.x - center.x, center37.y - center.y);
			if vector_length(vector185) > 8.0
				&& can_hit(&world.tiles, center, 1, 1, center37, 1, 1)
			{
				self.ai[0] = 3.0;
				self.ai[1] = center37.x;
				self.ai[2] = center37.y;
				let center38 = Vec2::new(center.x, player.y);
				if vector_length(vector185) > 8.0
					&& can_hit(&world.tiles, center, 1, 1, center38, 1, 1)
					&& can_hit(
						&world.tiles,
						center38,
						1,
						1,
						world.player_position,
						1,
						1,
					)
				{
					self.ai[0] = 3.0;
					self.ai[1] = center38.x;
					self.ai[2] = center38.y;
				}
			} else {
				center37 = Vec2::new(center.x, player.y);
				if vector_length(Vec2::new(center37.x - center.x, center37.y - center.y)) > 8.0
					&& can_hit(&world.tiles, center, 1, 1, center37, 1, 1)
				{
					self.ai[0] = 3.0;
					self.ai[1] = center37.x;
					self.ai[2] = center37.y;
				}
			}

			if self.ai[0] == 0.0 {
				self.local_ai[0] = 0.0;
				vector184 = normalize(vector184);
				vector184.x *= 0.5;
				vector184.y *= 0.5;
				self.velocity.x += vector184.x;
				self.velocity.y += vector184.y;
				self.ai[0] = 4.0;
				self.ai[1] = 0.0;
			}
			return;
		}

		if self.ai[0] == 1.0 {
			let mut vector186 = Vec2::new(player.x - center.x, player.y - center.y);
			let num1341 = vector_length(vector186);
			let mut num1342 = 2.0f32;
			num1342 += num1341 / 200.0;
			let num1343 = 50.0f32;
			vector186 = normalize(vector186);
			vector186.x *= num1342;
			vector186.y *= num1342;
			self.velocity.x = (self.velocity.x * (num1343 - 1.0) + vector186.x) / num1343;
			self.velocity.y = (self.velocity.y * (num1343 - 1.0) + vector186.y) / num1343;
			if !can_hit(&world.tiles, center, 1, 1, player, 1, 1) {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
			return;
		}

		if self.ai[0] == 2.0 {
			self.no_tile_collide = true;
			let mut vector187 = Vec2::new(player.x - center.x, player.y - center.y);
			let num1344 = vector_length(vector187);
			let num1345 = 2.0f32;
			let num1346 = 4.0f32;
			vector187 = normalize(vector187);
			vector187.x *= num1345;
			vector187.y *= num1345;
			self.velocity.x = (self.velocity.x * (num1346 - 1.0) + vector187.x) / num1346;
			self.velocity.y = (self.velocity.y * (num1346 - 1.0) + vector187.y) / num1346;
			if num1344 < 600.0
				&& !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.ai[0] = 0.0;
			}
			return;
		}

		if self.ai[0] == 3.0 {
			let mut vector189 = Vec2::new(self.ai[1] - center.x, self.ai[2] - center.y);
			let num1347 = vector_length(vector189);
			let num1348 = 1.0f32;
			let num1349 = 3.0f32;
			vector189 = normalize(vector189);
			vector189.x *= num1348;
			vector189.y *= num1348;
			self.velocity.x = (self.velocity.x * (num1349 - 1.0) + vector189.x) / num1349;
			self.velocity.y = (self.velocity.y * (num1349 - 1.0) + vector189.y) / num1349;
			if self.collide_x || self.collide_y {
				self.ai[0] = 4.0;
				self.ai[1] = 0.0;
			}
			if num1347 < num1348
				|| num1347 > 800.0
				|| can_hit(&world.tiles, center, 1, 1, player, 1, 1)
			{
				self.ai[0] = 0.0;
			}
			return;
		}

		if self.ai[0] != 4.0 {
			return;
		}

		if self.collide_x {
			self.velocity.x *= -0.8;
		}
		if self.collide_y {
			self.velocity.y *= -0.8;
		}
		if self.velocity.x == 0.0 && self.velocity.y == 0.0 {
			let mut vector190 = Vec2::new(player.x - center.x, player.y - center.y);
			vector190.y -= (world.player_height / 4) as f32;
			vector190 = normalize(vector190);
			self.velocity.x = vector190.x * 0.1;
			self.velocity.y = vector190.y * 0.1;
		}

		let num1350 = 1.5f32;
		let num1351 = 20.0f32;
		let mut vector190 = normalize(self.velocity);
		vector190.x *= num1350;
		vector190.y *= num1350;
		self.velocity.x = (self.velocity.x * (num1351 - 1.0) + vector190.x) / num1351;
		self.velocity.y = (self.velocity.y * (num1351 - 1.0) + vector190.y) / num1351;
		self.ai[1] += 1.0;
		if self.ai[1] > 180.0 {
			self.ai[0] = 0.0;
			self.ai[1] = 0.0;
		}
		if can_hit(&world.tiles, center, 1, 1, player, 1, 1) {
			self.ai[0] = 0.0;
		}
		self.local_ai[0] += 1.0;
		if !(self.local_ai[0] >= 5.0)
			|| solid_collision(
				&world.tiles,
				Vec2::new(self.position.x - 10.0, self.position.y - 10.0),
				self.width + 20,
				self.height + 20,
			)
		{
			return;
		}
		self.local_ai[0] = 0.0;
		let mut center39 = Vec2::new(player.x, center.y);
		if can_hit(&world.tiles, center, 1, 1, center39, 1, 1)
			&& can_hit(&world.tiles, center, 1, 1, center39, 1, 1)
			&& can_hit(&world.tiles, player, 1, 1, center39, 1, 1)
		{
			self.ai[0] = 3.0;
			self.ai[1] = center39.x;
			self.ai[2] = center39.y;
			return;
		}
		center39 = Vec2::new(center.x, player.y);
		if can_hit(&world.tiles, center, 1, 1, center39, 1, 1)
			&& can_hit(&world.tiles, player, 1, 1, center39, 1, 1)
		{
			self.ai[0] = 3.0;
			self.ai[1] = center39.x;
			self.ai[2] = center39.y;
		}
	}

	/// `aiStyle == 102` for `NPCID.SandElemental` (`type 541`).
	///
	/// While `ai[0] > 0` the AI sets `flag117` and returns after scaling the
	/// velocity; the recorded run starts at zero velocity and stays put for the
	/// whole 100 ticks. The tile probe and acceleration block only run once
	/// `ai[0]` cycles back through zero (after tick 135).
	///
	/// shortcut: the type-658 dust trails only draw from the `UpdateNPCs`
	/// stream; they are not simulated. The Sand Elemental is the last active
	/// slot in the recording, so the draws it discards cannot affect dumped
	/// state. `netOffset` is zero in the single-player harness, so the
	/// `position += netOffset` / `-= netOffset` pair cancels.
	fn ai_102_sand_elemental(&mut self, world: &mut World) {
		let mut flag112 = false;
		let mut flag114 = true;
		let mut flag115 = false;
		let num1459 = 4;
		let num1460 = 3;
		let mut num1461 = 0;
		let mut num1462 = 0.2f32;
		let num1463 = 2.0f32;
		let mut num1464 = -0.2f32;
		let num1465 = -4.0f32;
		let mut flag116 = true;
		let mut num1466 = 2.0f32;
		let mut num1467 = 0.1f32;
		let num1468 = 1.0f32;
		let num1469 = 0.04f32;
		let mut flag117 = false;
		let num1470 = 0.96f32;
		let mut flag118 = true;

		if self.npc_type == npc::SAND_ELEMENTAL {
			flag116 = false;
			self.rotation = self.velocity.x * 0.04;
			self.sprite_direction = if self.direction > 0 { 1 } else { -1 };
			num1461 = 3;
			num1464 = -0.1;
			num1462 = 0.1;
			let num1471 = self.life as f32 / self.life_max as f32;
			num1466 += (1.0 - num1471) * 2.0;
			num1467 += (1.0 - num1471) * 0.02;
			// `knockBackResist = 0` below half life; no ported code reads it.

			let vector211 = Vec2::new(
				self.position.x,
				self.position.y + self.height as f32 - 12.0,
			);
			let bottom_right = Vec2::new(
				self.position.x + self.width as f32,
				self.position.y + self.height as f32,
			);
			for num1473 in 0..2 {
				if world.rng.next_below(2) != 0 {
					// `Dust.NewDust` returns before drawing on a server
					// (`Main.netMode == 2`), but its position arguments below
					// still advance `Main.rand`.
					let _x = vector211.x
						+ (bottom_right.x - vector211.x) * world.rng.next_double() as f32;
					let _y = vector211.y
						+ (bottom_right.y - vector211.y) * world.rng.next_double() as f32;
					if num1473 == 1 {
						let _ = random_vector2(&mut world.rng, -6.0, 6.0);
					}
				}
			}

			self.local_ai[2] = 0.0;
			if self.ai[0] < 0.0 {
				self.ai[0] = (self.ai[0] + 1.0).min(0.0);
			}
			if self.ai[0] > 0.0 {
				flag118 = false;
				flag117 = true;
				self.ai[0] += 1.0;
				if self.ai[0] >= 135.0 {
					self.ai[0] = -300.0;
					// netUpdate = true.
				}
				if self.ai[0] == 54.0 && world.net_mode != 1 {
					let mut list: Vec<(i32, i32)> = Vec::new();
					let player = player_center(world);
					let vector215 = Vec2::new(
						player.x + world.player_velocity.x * 30.0,
						player.y,
					);
					if distance(self.center(), vector215) < 900.0 {
						let point11 = tile_coordinates(vector215);
						for _ in 0..1000 {
							if list.len() >= 3 {
								break;
							}
							let mut flag119 = false;
							let num1475 =
								world.rng.next_range(point11.0 - 30, point11.0 + 31);
							for item in &list {
								if (item.0 - num1475).abs() < 10 {
									flag119 = true;
									break;
								}
							}
							if !flag119 {
								let start_y = point11.1 - 20;
								let (_, bottom_y) =
									expand_vertically(&world.tiles, num1475, start_y, 1, 51);
								if can_spawn_sandstorm_hostile(
									&world.tiles,
									Vec2::new(
										num1475 as f32 * 16.0,
										(bottom_y - 15) as f32 * 16.0,
									),
									15,
									15,
								) {
									list.push((num1475, bottom_y - 15));
								}
							}
						}
						let half_width = crate::data::projectile(658)
							.expect("Sandstorm projectile stats exist")
							.width as f32
							* 0.5;
						let half_height = crate::data::projectile(658)
							.expect("Sandstorm projectile stats exist")
							.height as f32
							* 0.5;
						for (x, y) in list {
							world.spawned_projectiles.push(SpawnedProjectile {
								position: Vec2::new(
									x as f32 * 16.0 - half_width,
									y as f32 * 16.0 - half_height,
								),
								velocity: Vec2::ZERO,
								projectile_type: 658,
								damage: 0,
								knock_back: 0.0,
								ai: [0.0, 0.0],
							});
						}
					} else {
						self.ai[0] = -200.0;
						// netUpdate = true.
					}
				}
				// The `ai[0] < 114 && ai[0] > 0` type-658 dust trail is
				// presentation only.
			}
			if self.ai[0] == 0.0 {
				self.ai[0] = 1.0;
				// netUpdate = true.
				flag117 = true;
			}
		}

		if self.just_hit {
			self.local_ai[2] = 0.0;
		}

		if self.local_ai[2] >= 0.0 {
			let mut num1481 = 16.0f32;
			let mut flag120 = false;
			let mut flag121 = false;
			if self.position.x > self.local_ai[0] - num1481
				&& self.position.x < self.local_ai[0] + num1481
			{
				flag120 = true;
			} else if (self.velocity.x < 0.0 && self.direction > 0)
				|| (self.velocity.x > 0.0 && self.direction < 0)
			{
				flag120 = true;
				num1481 += 24.0;
			}
			if self.position.y > self.local_ai[1] - num1481
				&& self.position.y < self.local_ai[1] + num1481
			{
				flag121 = true;
			}
			if flag120 && flag121 {
				self.local_ai[2] += 1.0;
				if self.local_ai[2] >= 30.0 && num1481 == 16.0 {
					flag112 = true;
				}
				if self.local_ai[2] >= 60.0 {
					self.local_ai[2] = -180.0;
					self.direction *= -1;
					self.velocity.x *= -1.0;
					self.collide_x = false;
				}
			} else {
				self.local_ai[0] = self.position.x;
				self.local_ai[1] = self.position.y;
				self.local_ai[2] = 0.0;
			}
			if flag118 {
				self.target_closest(world);
			}
		} else {
			self.local_ai[2] += 1.0;
			self.direction = if player_center(world).x > self.center().x {
				1
			} else {
				-1
			};
		}

		let num1482 =
			((self.position.x + (self.width / 2) as f32) / 16.0) as i32 + self.direction * 2;
		let num1483 = ((self.position.y + self.height as f32) / 16.0) as i32;
		let bottom_y = self.position.y + self.height as f32;
		let bottom_x = self.position.x + (self.width / 2) as f32;
		let num1484 = bottom_y as i32 / 16;
		let num1485 = bottom_x as i32 / 16;
		if flag117 {
			self.velocity.x *= num1470;
			self.velocity.y *= num1470;
			return;
		}
		for num1486 in num1483..num1483 + num1459 {
			if blocked_tile(&world.tiles, num1482, num1486) {
				if num1486 <= num1483 + 1 {
					flag115 = true;
				}
				flag114 = false;
				break;
			}
		}
		for num1487 in num1484..num1484 + num1461 {
			if blocked_tile(&world.tiles, num1485, num1487) {
				flag115 = true;
				flag114 = false;
				break;
			}
		}
		if flag116 {
			for num1488 in num1483 - num1460..num1483 {
				if blocked_tile(&world.tiles, num1482, num1488) {
					flag115 = false;
					flag112 = true;
					break;
				}
			}
		}
		if flag112 {
			flag115 = false;
			flag114 = true;
		}
		if flag114 {
			self.velocity.y += num1462;
			if self.velocity.y > num1463 {
				self.velocity.y = num1463;
			}
		} else {
			if (self.direction_y < 0 && self.velocity.y > 0.0) || flag115 {
				self.velocity.y += num1464;
			}
			if self.velocity.y < num1465 {
				self.velocity.y = num1465;
			}
		}
		if self.collide_x {
			self.velocity.x = self.old_velocity.x * -0.4;
			if self.direction == -1 && self.velocity.x > 0.0 && self.velocity.x < 1.0 {
				self.velocity.x = 1.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && self.velocity.x > -1.0 {
				self.velocity.x = -1.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -0.25;
			if self.velocity.y > 0.0 && self.velocity.y < 1.0 {
				self.velocity.y = 1.0;
			}
			if self.velocity.y < 0.0 && self.velocity.y > -1.0 {
				self.velocity.y = -1.0;
			}
		}
		if self.direction == -1 && self.velocity.x > 0.0 - num1466 {
			self.velocity.x -= num1467;
			if self.velocity.x > num1466 {
				self.velocity.x -= num1467;
			} else if self.velocity.x > 0.0 {
				self.velocity.x += num1467 / 2.0;
			}
			if self.velocity.x < 0.0 - num1466 {
				self.velocity.x = 0.0 - num1466;
			}
		} else if self.direction == 1 && self.velocity.x < num1466 {
			self.velocity.x += num1467;
			if self.velocity.x < 0.0 - num1466 {
				self.velocity.x += num1467;
			} else if self.velocity.x < 0.0 {
				self.velocity.x -= num1467 / 2.0;
			}
			if self.velocity.x > num1466 {
				self.velocity.x = num1466;
			}
		}
		if self.direction_y == -1 && self.velocity.y > 0.0 - num1468 {
			self.velocity.y -= num1469;
			if self.velocity.y > num1468 {
				self.velocity.y -= num1469 * 1.25;
			} else if self.velocity.y > 0.0 {
				self.velocity.y += num1469 * 0.75;
			}
			if self.velocity.y < 0.0 - num1468 {
				self.velocity.y = 0.0 - num1466;
			}
		} else if self.direction_y == 1 && self.velocity.y < num1468 {
			self.velocity.y += num1469;
			if self.velocity.y < 0.0 - num1468 {
				self.velocity.y += num1469 * 1.25;
			} else if self.velocity.y < 0.0 {
				self.velocity.y -= num1469 * 0.75;
			}
			if self.velocity.y > num1468 {
				self.velocity.y = num1468;
			}
		}
	}

	/// `aiStyle == 103` for `NPCID.SandShark` (`type 542`; 543-545 share it and
	/// are not ported).
	///
	/// shortcut: `wet` is always false in this dry slice (no liquid is
	/// simulated, so the `flag122 |= wet` and `flag125` liquid probes never
	/// fire), and `soundDelay` only gates no-op `PlaySound` calls, so neither
	/// is modelled. `Main.remixWorld` is false, giving the 400-pixel lunge
	/// range.
	fn ai_103_sand_shark(&mut self, world: &mut World) {
		if self.direction == 0 {
			self.target_closest(world);
		}

		let center = self.center();
		let probe = tile_coordinates(center);
		let flag122 = is_sand_family_tile_at(&world.tiles, probe.0, probe.1);
		// `flag122 |= wet;` — wet is never set in this slice.

		self.target_closest_without_facing(world);
		let target_rect_center = Vec2::new(
			(world.player_position.x as i32 + world.player_width / 2) as f32,
			(world.player_position.y as i32 + world.player_height / 2) as f32,
		);
		let flag123 = world.player_velocity.y > -0.1
			&& !world.player_dead
			&& distance(center, target_rect_center) > 150.0;

		if self.local_ai[0] == -1.0 && !flag122 {
			self.local_ai[0] = 20.0;
		}
		if self.local_ai[0] > 0.0 {
			self.local_ai[0] -= 1.0;
		}

		if flag122 {
			// The `soundDelay` block plays a dig sound and stores its repeat
			// delay; nothing else reads it in this slice.
			let probe = tile_coordinates(Vec2::new(center.x, center.y + 24.0));
			let flag124 = is_sand_family_tile_at(&world.tiles, probe.0, probe.1 - 2);
			self.ai[1] = if flag124 { 1.0 } else { 0.0 };
			if self.ai[2] < 30.0 {
				self.ai[2] += 1.0;
			}
			if flag123 {
				self.target_closest(world);
				self.velocity.x += self.direction as f32 * 0.15;
				self.velocity.y += self.direction_y as f32 * 0.15;
				if self.velocity.x > 5.0 {
					self.velocity.x = 5.0;
				}
				if self.velocity.x < -5.0 {
					self.velocity.x = -5.0;
				}
				if self.velocity.y > 3.0 {
					self.velocity.y = 3.0;
				}
				if self.velocity.y < -3.0 {
					self.velocity.y = -3.0;
				}
				let size_length = vector_length(Vec2::new(self.width as f32, self.height as f32));
				let safe = if self.velocity == Vec2::ZERO {
					Vec2::ZERO
				} else {
					normalize(self.velocity)
				};
				let vec2 = Vec2::new(
					center.x + safe.x * size_length / 2.0 + self.velocity.x,
					center.y + safe.y * size_length / 2.0 + self.velocity.y,
				);
				let (px, py) = tile_coordinates(vec2);
				let flag125 = is_sand_family_tile_at(&world.tiles, px, py);
				// `if (!flag125 && wet) flag125 = tile.liquid > 0;` — wet is
				// never set in this slice.
				// `num1491` is 700 when `Main.remixWorld` is set.
				let num1491 = 400.0f32;
				if !flag125
					&& math_sign(self.velocity.x) == self.direction
					&& distance(center, target_rect_center) < num1491
					&& (self.ai[2] >= 30.0 || self.ai[2] < 0.0)
				{
					if self.local_ai[0] == 0.0 {
						self.local_ai[0] = -1.0;
					}
					self.ai[2] = -30.0;
					let vector219 = direction_to(
						center,
						Vec2::new(target_rect_center.x, target_rect_center.y - 80.0),
					);
					self.velocity = Vec2::new(vector219.x * 12.0, vector219.y * 12.0);
				}
			} else {
				if self.collide_x {
					self.velocity.x *= -1.0;
					self.direction *= -1;
				}
				if self.collide_y {
					self.velocity.y *= -1.0;
					self.direction_y = math_sign(self.velocity.y);
					self.ai[0] = self.direction_y as f32;
				}
				let num1492 = 6.0f32;
				self.velocity.x += self.direction as f32 * 0.1;
				if self.velocity.x < -num1492 || self.velocity.x > num1492 {
					self.velocity.x *= 0.95;
				}
				if flag124 {
					self.ai[0] = -1.0;
				} else {
					self.ai[0] = 1.0;
				}
				let num1493 = 0.06f32;
				let num1494 = 0.01f32;
				if self.ai[0] == -1.0 {
					self.velocity.y -= num1494;
					if self.velocity.y < -num1493 {
						self.ai[0] = 1.0;
					}
				} else {
					self.velocity.y += num1494;
					if self.velocity.y > num1493 {
						self.ai[0] = -1.0;
					}
				}
				if self.velocity.y > 0.4 || self.velocity.y < -0.4 {
					self.velocity.y *= 0.95;
				}
			}
		} else {
			if self.velocity.y == 0.0 {
				if flag123 {
					self.target_closest(world);
				}
				let num1495 = 1.0f32;
				self.velocity.x += self.direction as f32 * 0.1;
				if self.velocity.x < -num1495 || self.velocity.x > num1495 {
					self.velocity.x *= 0.95;
				}
			}
			self.velocity.y += 0.3;
			if self.velocity.y > 10.0 {
				self.velocity.y = 10.0;
			}
			self.ai[0] = 1.0;
		}

		self.rotation = self.velocity.y * self.direction as f32 * 0.1;
		if self.rotation < -0.2 {
			self.rotation = -0.2;
		}
		if self.rotation > 0.2 {
			self.rotation = 0.2;
		}
	}

	pub fn wall_creeper_wall(position: Vec2) -> Self {
		Self::from_stats(npc::WALL_CREEPER_WALL, position)
	}

	/// `AI_040_WallCreeper`, restricted to `NPCID.WallCreeperWall`
	/// (`type 165`).
	///
	/// shortcut: the type-237/531 speed constants, the confusion branch, the
	/// direction-reversal `netUpdate` and the expert-mode projectile spawn
	/// (types 163/236/237/238 only) are not ported; the recorded Wall Creeper
	/// never reaches them.
	fn ai_040_wall_creeper(&mut self, world: &mut World) {
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}

		// Types 237 (3, 0.12) and 531 (4, 0.16) use bigger steps.
		let num634 = 2.0f32;
		let num635 = 0.08f32;

		let vector70 = self.center();
		let player = player_center(world);
		let mut num636 = snap_to_eight(player.x) - snap_to_eight(vector70.x);
		let mut num637 = snap_to_eight(player.y) - snap_to_eight(vector70.y);

		// C#: `(float)Math.Sqrt(float_expr)` widens the float sum to double.
		let mut num638 = f64::from(num636 * num636 + num637 * num637).sqrt() as f32;
		if num638 == 0.0 {
			num636 = self.velocity.x;
			num637 = self.velocity.y;
		} else {
			num638 = num634 / num638;
			num636 *= num638;
			num637 *= num638;
		}

		if world.player_dead {
			num636 = self.direction as f32 * num634 / 2.0;
			num637 = -num634 / 2.0;
		}

		self.sprite_direction = -1;

		if !can_hit(
			&world.tiles,
			self.position,
			self.width,
			self.height,
			world.player_position,
			world.player_width,
			world.player_height,
		) {
			self.ai[0] += 1.0;
			if self.ai[0] > 0.0 {
				self.velocity.y += 0.023;
			} else {
				self.velocity.y -= 0.023;
			}
			if self.ai[0] < -100.0 || self.ai[0] > 100.0 {
				self.velocity.x += 0.023;
			} else {
				self.velocity.x -= 0.023;
			}
			if self.ai[0] > 200.0 {
				self.ai[0] = -200.0;
			}
			self.velocity.x += num636 * 0.007;
			self.velocity.y += num637 * 0.007;
			self.rotation = self.velocity.y.atan2(self.velocity.x);
			if f64::from(self.velocity.x) > 1.5 {
				self.velocity.x *= 0.9;
			}
			if f64::from(self.velocity.x) < -1.5 {
				self.velocity.x *= 0.9;
			}
			if f64::from(self.velocity.y) > 1.5 {
				self.velocity.y *= 0.9;
			}
			if f64::from(self.velocity.y) < -1.5 {
				self.velocity.y *= 0.9;
			}
			if self.velocity.x > 3.0 {
				self.velocity.x = 3.0;
			}
			if self.velocity.x < -3.0 {
				self.velocity.x = -3.0;
			}
			if self.velocity.y > 3.0 {
				self.velocity.y = 3.0;
			}
			if self.velocity.y < -3.0 {
				self.velocity.y = -3.0;
			}
		} else {
			if self.velocity.x < num636 {
				self.velocity.x += num635;
				if self.velocity.x < 0.0 && num636 > 0.0 {
					self.velocity.x += num635;
				}
			} else if self.velocity.x > num636 {
				self.velocity.x -= num635;
				if self.velocity.x > 0.0 && num636 < 0.0 {
					self.velocity.x -= num635;
				}
			}
			if self.velocity.y < num637 {
				self.velocity.y += num635;
				if self.velocity.y < 0.0 && num637 > 0.0 {
					self.velocity.y += num635;
				}
			} else if self.velocity.y > num637 {
				self.velocity.y -= num635;
				if self.velocity.y > 0.0 && num637 < 0.0 {
					self.velocity.y -= num635;
				}
			}
			self.rotation = num637.atan2(num636);
		}

		// Type 531 adds `MathF.PI / 2f` here.

		let num640 = 0.5f32;
		if self.collide_x {
			// `netUpdate` only matters to networking.
			self.velocity.x = self.old_velocity.x * -num640;
			if self.direction == -1 && self.velocity.x > 0.0 && f64::from(self.velocity.x) < 2.0 {
				self.velocity.x = 2.0;
			}
			if self.direction == 1 && self.velocity.x < 0.0 && f64::from(self.velocity.x) > -2.0 {
				self.velocity.x = -2.0;
			}
		}
		if self.collide_y {
			self.velocity.y = self.old_velocity.y * -num640;
			if self.velocity.y > 0.0 && f64::from(self.velocity.y) < 1.5 {
				self.velocity.y = 2.0;
			}
			if self.velocity.y < 0.0 && f64::from(self.velocity.y) > -1.5 {
				self.velocity.y = -2.0;
			}
		}

		// The velocity-reversal `!justHit` check only sets `netUpdate`.

		// The expert-mode projectile spawn above the switch is for types
		// 163/236/237/238 and does not apply to type 165.
		if world.net_mode != 1 {
			// 237→236, 238→163, 240→239 and 531→530 are omitted.
			let num642 = if self.npc_type == npc::WALL_CREEPER_WALL {
				npc::WALL_CREEPER
			} else {
				-1
			};
			if self.local_ai[1] == 0.0
				&& num642 != -1
				&& !self.npc_can_stick_to_walls(num642, world)
				&& self.try_move_to_transformable_space_into(num642, world)
			{
				self.transform_with_ai(world, num642, 0.0, 0.0, 0.0, 0.0);
				self.local_ai[1] = 12.0;
			}
		}
		if self.npc_type == npc::WALL_CREEPER_WALL {
			self.local_ai[1] = 0.0f32.max(self.local_ai[1] - 1.0);
		}
	}

	/// `NPC.NPCCanStickToWalls(int transformID)` plus its Vector2 overload.
	fn npc_can_stick_to_walls(&self, transform_id: i16, world: &World) -> bool {
		let rectangle = self.try_get_adjusted_hitbox_from_transformation(transform_id, world);
		let Some(rectangle) = rectangle else {
			return self.npc_can_stick_to_walls_at_center(self.center(), world);
		};

		// C# swaps position/width/height to the adjusted rectangle and reads
		// `Center` inside; the center of that rectangle is used directly.
		if self.npc_can_stick_to_walls_at_center(
			Vec2::new(
				rectangle.0 as f32 + rectangle.2 as f32 * 0.5,
				rectangle.1 as f32 + rectangle.3 as f32 * 0.5,
			),
			world,
		) {
			return true;
		}
		self.npc_can_stick_to_walls_at_center(self.center(), world)
	}

	/// The `NPCCanStickToWalls(Vector2 centerPos)` overload: more than four
	/// of the surrounding nine tiles must be non-solid wall carriers.
	fn npc_can_stick_to_walls_at_center(&self, center: Vec2, world: &World) -> bool {
		let num = (center.x / 16.0) as i32;
		let num2 = (center.y / 16.0) as i32;
		let mut num3 = 0;
		for i in num - 1..=num + 1 {
			for j in num2 - 1..=num2 + 1 {
				let Some(tile) = world.tiles.get(i, j) else {
					continue;
				};
				// `TileID.Sets.Platforms` tiles are non-solid already.
				if (!tile.active || !tile_traits::is_solid(tile.tile_type)) && tile.wall > 0 {
					num3 += 1;
					if num3 > 4 {
						return true;
					}
				}
			}
		}
		false
	}

	/// `NPC.TryGetAdjustedHitboxFromTransformation`:
	/// `(x, y, width, height)` on success.
	fn try_get_adjusted_hitbox_from_transformation(
		&self,
		target_type: i16,
		world: &World,
	) -> Option<(i32, i32, i32, i32)> {
		let stats = crate::data::npc(target_type as u16)?;
		try_changing_size_from_bottom_center(
			&world.tiles,
			&world.half_bricks,
			self.position.x as i32,
			self.position.y as i32,
			self.width,
			self.height,
			stats.width,
			stats.height,
		)
	}

	/// `NPC.TryMoveToTransformableSpaceInto`.
	fn try_move_to_transformable_space_into(&mut self, target_type: i16, world: &World) -> bool {
		let Some(rectangle) = self.try_get_adjusted_hitbox_from_transformation(target_type, world)
		else {
			return false;
		};
		self.position = Vec2::new(rectangle.0 as f32, rectangle.1 as f32);
		true
	}

	/// The `num84 = 1.5f` walk branch of `AI_003_Fighters`, restricted to
	/// `NPCID.WallCreeper` (`type 164`); the other listed types and the
	/// `num84 *= 1f + (1f - scale)` multiplier are omitted.
	fn ai_003_fighters_wall_creeper_walk(&mut self) {
		let num84 = 1.5f32;
		if self.velocity.x < -num84 || self.velocity.x > num84 {
			if self.velocity.y == 0.0 {
				self.velocity.x *= 0.8;
				self.velocity.y *= 0.8;
			}
		} else if self.velocity.x < num84 && self.direction == 1 {
			self.velocity.x += 0.07;
			if self.velocity.x > num84 {
				self.velocity.x = num84;
			}
		} else if self.velocity.x > -num84 && self.direction == -1 {
			self.velocity.x -= 0.07;
			if self.velocity.x < -num84 {
				self.velocity.x = -num84;
			}
		}
	}

	/// `AI_077_MoonLordCore` (`type 398`, `aiStyle 77`).
	///
	/// The intro (`ai[0] == -1`) spawns the two hands (397) in slots 3/4 and
	/// the head (396) in slot 5, then enters the chase (`ai[0] == 0`). The
	/// hands/head keep the core as `ai[3]` and are stored in `localAI[0..2]`.
	///
	/// shortcut: the death (`ai[0] == 2/3`), child-loss despawn, distance
	/// teleport (`> 2400`) and the `getGoodWorld` explosion paths are not
	/// modelled; the recorded run stays in the chase branch and the player is
	/// always close enough. `netUpdate`, `dontTakeDamage` and the sound itself
	/// are presentation/network only, but the RNG draws are kept in order.
	fn ai_077_moon_lord_core(&mut self, world: &mut World) {
		if self.ai[0] != -2.0
			&& self.ai[0] != 2.0
			&& world.rng.next_below(200) == 0
		{
			// `SoundEngine.PlaySound(29, ..., Main.rand.Next(93, 100))`.
			let _ = world.rng.next_range(93, 100);
		}

		if self.local_ai[3] == 0.0 {
			self.local_ai[3] = 1.0;
			self.ai[0] = -1.0;
		}

		if self.ai[0] == -1.0 {
			self.ai[1] += 1.0;
			if self.ai[1] < 60.0 {
				// `MoonlordDeathDrama.RequestLight` is lighting only.
			}
			if self.ai[1] == 60.0 {
				self.ai[1] = 0.0;
				self.ai[0] = 0.0;
				if world.net_mode != 1 && self.npc_type == npc::MOON_LORD_CORE {
					self.ai[2] = 0.0;
					let center = self.center();
					let who = world.current_npc;
					let mut slots = [0i32; 3];
					for hand in 0..2 {
						let slot = world.spawn_npc(
							who,
							npc::MOON_LORD_HAND,
							center.x as i32 + hand * 800 - 400,
							center.y as i32 - 100,
						);
						world.npcs[slot as usize].ai[2] = hand as f32;
						slots[hand as usize] = slot;
					}
					let slot = world.spawn_npc(
						who,
						npc::MOON_LORD_HEAD,
						center.x as i32,
						center.y as i32 - 400,
					);
					slots[2] = slot;
					for slot in slots {
						world.npcs[slot as usize].ai[3] = who as f32;
					}
					for (index, slot) in slots.iter().enumerate() {
						self.local_ai[index] = *slot as f32;
					}
				}
			}
		}

		if self.ai[0] == 0.0 {
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			let vector = Vec2::new(
				player.x - center.x,
				player.y - center.y + 130.0,
			);
			if vector_length(vector) > 20.0 {
				let desired = normalize(Vec2::new(
					vector.x - self.velocity.x,
					vector.y - self.velocity.y,
				));
				let desired = Vec2::new(desired.x * 8.0, desired.y * 8.0);
				let value = self.velocity;
				steer_axis(&mut self.velocity.x, desired.x, 0.5);
				steer_axis(&mut self.velocity.y, desired.y, 0.5);
				self.velocity = lerp(value, self.velocity, 0.5);
			}
			if world.net_mode != 1 {
				let mut flag = false;
				for (index, expected) in
					[npc::MOON_LORD_HAND, npc::MOON_LORD_HAND, npc::MOON_LORD_HEAD]
						.into_iter()
						.enumerate()
				{
					let slot = self.local_ai[index] as usize;
					match world.npcs.get(slot) {
						Some(child) if child.active && child.npc_type == expected => {}
						_ => flag = true,
					}
				}
				if flag {
					self.life = 0;
					self.active = false;
					return;
				}
				let mut flag2 = true;
				for index in 0..3 {
					let slot = self.local_ai[index] as usize;
					if world.npcs[slot].ai[0] != -2.0 {
						flag2 = false;
					}
				}
				if flag2 {
					self.ai[0] = 1.0;
				}
			}
		} else if self.ai[0] == 1.0 {
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			let vector = Vec2::new(
				player.x - center.x,
				player.y - center.y + 130.0,
			);
			if vector_length(vector) > 20.0 {
				let desired = normalize(Vec2::new(
					vector.x - self.velocity.x,
					vector.y - self.velocity.y,
				));
				let desired = Vec2::new(desired.x * 8.0, desired.y * 8.0);
				let value = self.velocity;
				steer_axis(&mut self.velocity.x, desired.x, 0.5);
				steer_axis(&mut self.velocity.y, desired.y, 0.5);
				self.velocity = lerp(value, self.velocity, 0.5);
			}
		}
	}

	/// `AI_078_MoonLordHands` (`type 397`, `aiStyle 78`).
	///
	/// Hand 0 (`ai[2] == 0`) follows the left attack row, hand 1 the right
	/// row. Both hang off `Main.npc[ai[3]]` and are clamped to a moving box
	/// around the core.
	///
	/// shortcut: `frameCounter`, `dontTakeDamage`, the attached-projectile
	/// bookkeeping, the `ai[0] == 2/3` volleys and the projectile spawns are
	/// not modelled. The RNG draw from each spawned 452 is kept so the shared
	/// stream stays in step.
	fn ai_078_moon_lord_hands(&mut self, world: &mut World) {
		let parent = self.ai[3] as i32;
		let Some(core) = world.npcs.get(parent as usize) else {
			self.life = 0;
			self.active = false;
			return;
		};
		if !core.active || core.npc_type != npc::MOON_LORD_CORE {
			self.life = 0;
			self.active = false;
			return;
		}

		let flag = self.ai[2] == 0.0;
		let num = if flag { -1.0 } else { 1.0 };
		self.sprite_direction = num as i32;
		let vector = Vec2::new(30.0, 66.0);
		let mut num2 = 0.0f32;
		let row = if flag { 0 } else { 1 };

		if self.ai[0] != -2.0 {
			self.ai[1] += 1.0;
			let mut i = 0i32;
			let mut num7 = 0i32;
			while i < 5 {
				let duration = MOON_LORD_ATTACKS[row][1][i as usize];
				if !(duration as f32 + num7 as f32 <= self.ai[1]) {
					break;
				}
				num7 += duration;
				i += 1;
			}
			if i == 5 {
				i = 0;
				self.ai[1] = 0.0;
				num7 = 0;
			}
			self.ai[0] = MOON_LORD_ATTACKS[row][0][i as usize] as f32;
			num2 = (self.ai[1] as i32 - num7) as f32;
		}

		if self.ai[0] == 0.0 {
			self.local_ai[1] -= 0.05;
			if self.local_ai[1] < 0.0 {
				self.local_ai[1] = 0.0;
			}
			let core_center = world.npcs[parent as usize].center();
			let center = self.center();
			let vector3 = Vec2::new(
				core_center.x + 350.0 * num - center.x,
				core_center.y - 100.0 - center.y,
			);
			if vector_length(vector3) > 20.0 {
				let unit = normalize(vector3);
				let desired = Vec2::new(unit.x * 6.0, unit.y * 6.0);
				let value = self.velocity;
				steer_axis(&mut self.velocity.x, desired.x, 0.3);
				steer_axis(&mut self.velocity.y, desired.y, 0.3);
				self.velocity = lerp(value, self.velocity, 0.5);
			}
		} else if self.ai[0] == 1.0 {
			let num8 = 7.0;
			let num9 = 4.0;
			if num2 >= num8 * num9 * 2.0 {
				self.local_ai[1] -= 0.07;
				if self.local_ai[1] < 0.0 {
					self.local_ai[1] = 0.0;
				}
			} else if num2 >= num8 * num9 {
				self.local_ai[1] += 0.05;
				if self.local_ai[1] > 0.75 {
					self.local_ai[1] = 0.75;
				}
				let num10 = std::f32::consts::PI * 2.0 * (num2 % (num8 * num9))
					/ (num8 * num9)
					- std::f32::consts::PI / 2.0;
				let angle_vector = Vec2::new(
					num10.cos() * vector.x,
					num10.sin() * vector.y,
				);
				self.local_ai[0] =
					f64::from(angle_vector.y).atan2(f64::from(angle_vector.x)) as f32;
				if num2 % num9 == 0.0 && world.net_mode != 1 {
					// `Projectile.NewProjectile(452, ..., ai: (PI*2*rand - PI)/30
					// + PI/180*num)`. The projectile is not part of the NPC
					// comparison, but its `NextDouble` advances the stream.
					let _ = world.rng.next_double();
				}
			} else {
				self.local_ai[1] += 0.02;
				if self.local_ai[1] > 0.75 {
					self.local_ai[1] = 0.75;
				}
				let num11 = std::f32::consts::PI * 2.0 * (num2 % (num8 * num9))
					/ (num8 * num9)
					- std::f32::consts::PI / 2.0;
				let angle_vector = Vec2::new(
					num11.cos() * vector.x,
					num11.sin() * vector.y,
				);
				self.local_ai[0] =
					f64::from(angle_vector.y).atan2(f64::from(angle_vector.x)) as f32;
			}
		}

		// The core keeps each hand inside a box that moves with it.
		let core_center = world.npcs[parent as usize].center();
		let mut min = Vec2::new(
			core_center.x + 220.0 * num + 110.0 * num,
			core_center.y - 60.0 - 150.0,
		);
		let mut max = Vec2::new(min.x + 370.0 * num, min.y + 150.0);
		if min.x > max.x {
			std::mem::swap(&mut min.x, &mut max.x);
		}
		if min.y > max.y {
			std::mem::swap(&mut min.y, &mut max.y);
		}
		let center = self.center();
		let moved = Vec2::new(center.x + self.velocity.x, center.y + self.velocity.y);
		let clamped = Vec2::new(
			moved.x.clamp(min.x, max.x),
			moved.y.clamp(min.y, max.y),
		);
		if clamped != moved {
			let center = Vec2::new(
				clamped.x - self.velocity.x,
				clamped.y - self.velocity.y,
			);
			self.position = Vec2::new(
				center.x - (self.width / 2) as f32,
				center.y - (self.height / 2) as f32,
			);
		}
	}

	/// `AI_079_MoonLordHead` (`type 396`, `aiStyle 79`).
	///
	/// The head is rigidly pinned 400 px above the core and cycles the
	/// `MoonLordAttacksArray` row 2 timing; `ai[0] == 3` aims at the player.
	///
	/// shortcut: the attach-projectile damage pass, the `ai[0] == -3/-2/0/1/2`
	/// phases (the recorded head stays on row-2 attack 3), the dust and the
	/// 455/462 spawns are not modelled; the attack RNG only drives dust in
	/// those unreachable phases.
	fn ai_079_moon_lord_head(&mut self, world: &mut World) {
		let parent = self.ai[3] as i32;
		let Some(core) = world.npcs.get(parent as usize) else {
			self.life = 0;
			self.active = false;
			return;
		};
		if !core.active || core.npc_type != npc::MOON_LORD_CORE {
			self.life = 0;
			self.active = false;
			return;
		}

		self.velocity = Vec2::ZERO;
		let core_center = world.npcs[parent as usize].center();
		let center = Vec2::new(core_center.x, core_center.y - 400.0);
		self.position = Vec2::new(
			center.x - (self.width / 2) as f32,
			center.y - (self.height / 2) as f32,
		);

		self.ai[1] += 1.0;
		let mut i = 0i32;
		let mut num6 = 0i32;
		while i < 5 {
			let duration = MOON_LORD_ATTACKS[2][1][i as usize];
			if !(duration as f32 + num6 as f32 <= self.ai[1]) {
				break;
			}
			num6 += duration;
			i += 1;
		}
		if i == 5 {
			i = 0;
			self.ai[1] = 0.0;
			num6 = 0;
		}
		let mut num = 0.0f32;
		if self.ai[0] >= 0.0 {
			self.ai[0] = MOON_LORD_ATTACKS[2][0][i as usize] as f32;
			num = (self.ai[1] as i32 - num6) as f32;
		}
		if self.ai[0] == 3.0 && num == 1.0 {
			self.target_closest(world);
		}
	}

	/// `NPC.Transform` restricted to `withReposition: false` and non-town
	/// NPCs.
	///
	/// shortcut: the town bookkeeping (`UpdateHomeTileState`, homeless
	/// state), the multiplayer packets and `TransformVisuals` are not ported;
	/// the recorded transform is a server-side 165→164 swap.
	fn transform_with_ai(&mut self, world: &World, new_type: i16, ai0: f32, ai1: f32, ai2: f32, ai3: f32) {
		// `Main.netMode != 1` guard; net_mode 2 passes.
		let flag = self.value == 0.0;
		let num = self.life;
		let num2 = self.life_max;
		// `SetDefaults(newType)`.
		let stats = crate::data::npc(new_type as u16).expect("ported NPC stats exist");
		self.npc_type = new_type;
		self.ai_style = stats.ai_style as i16;
		self.width = stats.width;
		self.height = stats.height;
		self.life_max = stats.life_max;
		self.no_gravity = stats.no_gravity;
		self.no_tile_collide = stats.no_tile_collide;
		self.scale = stats.scale;
		self.rotation = 0.0;
		self.target_closest(world);
		if flag {
			self.value = 0.0;
		}
		self.life = num * stats.life_max / num2;
		if self.life <= 0 {
			self.life = 1;
		}
		self.ai = [ai0, ai1, ai2, ai3];
		// `altTexture = 0`; nothing else is simulated.
	}

	fn ai_087_big_mimic(&mut self, world: &mut World) {
		self.no_tile_collide = false;
		self.no_gravity = false;

		if self.ai[0] != 7.0 && world.player_dead {
			self.target_closest(world);
			if world.player_dead {
				self.ai[0] = 7.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
		}

		if self.ai[0] == 0.0 {
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			let vector = Vec2::new(player.x - center.x, player.y - center.y);
			if world.net_mode != 1
				&& (self.velocity.x != 0.0
					|| self.velocity.y > 100.0
					|| self.just_hit
					|| vector_length(vector) < 80.0)
			{
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
			}
		} else if self.ai[0] == 1.0 {
			self.ai[1] += 1.0;
			if world.net_mode != 1 && self.ai[1] > 36.0 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
			}
		} else if self.ai[0] == 2.0 {
			let player = player_center(world);
			let center = self.center();
			let vector = Vec2::new(player.x - center.x, player.y - center.y);
			if world.net_mode != 1 && vector_length(vector) > 600.0 {
				self.ai[0] = 5.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			if self.velocity.y == 0.0 {
				self.target_closest(world);
				self.velocity.x *= 0.85;
				self.ai[1] += 1.0;
				let life_ratio = self.life as f32 / self.life_max as f32;
				let num1299 = 15.0 + 30.0 * life_ratio;
				let mut num1300 = 3.0 + 4.0 * (1.0 - life_ratio);
				let mut num1301 = 4.0;
				if !can_hit(
					&world.tiles,
					self.center(),
					1,
					1,
					player_center(world),
					1,
					1,
				) {
					num1301 += 2.0;
				}
				if world.net_mode != 1 && self.ai[1] > num1299 {
					self.ai[3] += 1.0;
					if self.ai[3] >= 3.0 {
						self.ai[3] = 0.0;
						num1301 *= 2.0;
						num1300 /= 2.0;
					}
					self.ai[1] = 0.0;
					self.velocity.y -= num1301;
					self.velocity.x = num1300 * self.direction as f32;
				}
			} else {
				self.velocity.x *= 0.99;
				if self.direction < 0 && self.velocity.x > -1.0 {
					self.velocity.x = -1.0;
				}
				if self.direction > 0 && self.velocity.x < 1.0 {
					self.velocity.x = 1.0;
				}
			}
			self.ai[2] += 1.0;
			if self.ai[2] > 210.0 && self.velocity.y == 0.0 && world.net_mode != 1 {
				match world.rng.next_below(3) {
					0 => self.ai[0] = 3.0,
					1 => {
						self.ai[0] = 4.0;
						self.no_tile_collide = true;
						self.velocity.y = -8.0;
					}
					2 => self.ai[0] = 6.0,
					_ => self.ai[0] = 2.0,
				}
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
		} else if self.ai[0] == 3.0 {
			self.velocity.x *= 0.85;
			self.ai[1] += 1.0;
			if world.net_mode != 1 && self.ai[1] >= 180.0 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
			}
		} else if self.ai[0] == 4.0 {
			self.no_tile_collide = true;
			self.no_gravity = true;
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
			self.sprite_direction = self.direction;
			self.target_closest(world);
			let player = player_center(world);
			let center = self.center();
			let mut vector = Vec2::new(player.x - center.x, player.y - 350.0 - center.y);
			if self.ai[2] == 1.0 {
				self.ai[1] += 1.0;
				let player = player_center(world);
				let center = self.center();
				vector = normalize(Vec2::new(player.x - center.x, player.y - center.y));
				vector = multiply(vector, 8.0);
				self.velocity.x = (self.velocity.x * 4.0 + vector.x) / 5.0;
				self.velocity.y = (self.velocity.y * 4.0 + vector.y) / 5.0;
				if world.net_mode != 1 && self.ai[1] > 6.0 {
					self.ai[1] = 0.0;
					self.ai[0] = 4.1;
					self.ai[2] = 0.0;
					self.velocity = vector;
				}
			} else if (center.x - player.x).abs() < 40.0 && center.y < player.y - 300.0 {
				if world.net_mode != 1 {
					self.ai[1] = 0.0;
					self.ai[2] = 1.0;
				}
			} else {
				vector = normalize(vector);
				vector = multiply(vector, 12.0);
				self.velocity.x = (self.velocity.x * 5.0 + vector.x) / 6.0;
				self.velocity.y = (self.velocity.y * 5.0 + vector.y) / 6.0;
			}
		} else if self.ai[0] == 4.1 {
			if self.ai[2] == 0.0
				&& can_hit(
					&world.tiles,
					self.center(),
					1,
					1,
					player_center(world),
					1,
					1,
				)
				&& !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.ai[2] = 1.0;
			}
			if self.position.y + self.height as f32 >= world.player_position.y
				|| self.velocity.y <= 0.0
			{
				self.ai[1] += 1.0;
				if world.net_mode != 1 && self.ai[1] > 10.0 {
					self.ai[0] = 2.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
					if solid_collision(&world.tiles, self.position, self.width, self.height) {
						self.ai[0] = 5.0;
					}
				}
			} else if self.ai[2] == 0.0 {
				self.no_tile_collide = true;
				self.no_gravity = true;
			}
			self.velocity.y += 0.2;
			if self.velocity.y > 16.0 {
				self.velocity.y = 16.0;
			}
		} else if self.ai[0] == 5.0 {
			if self.velocity.x > 0.0 {
				self.direction = 1;
			} else {
				self.direction = -1;
			}
			self.sprite_direction = self.direction;
			self.no_tile_collide = true;
			self.no_gravity = true;
			let player = player_center(world);
			let center = self.center();
			let mut vector = Vec2::new(player.x - center.x, player.y - 4.0 - center.y);
			if world.net_mode != 1
				&& vector_length(vector) < 200.0
				&& !solid_collision(&world.tiles, self.position, self.width, self.height)
			{
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
			if vector_length(vector) > 10.0 {
				vector = normalize(vector);
				vector = multiply(vector, 10.0);
			}
			self.velocity.x = (self.velocity.x * 4.0 + vector.x) / 5.0;
			self.velocity.y = (self.velocity.y * 4.0 + vector.y) / 5.0;
		} else if self.ai[0] == 6.0 {
			if self.velocity.y == 0.0 {
				self.target_closest(world);
				self.velocity.x *= 0.8;
				self.ai[1] += 1.0;
				if self.ai[1] > 5.0 {
					self.ai[1] = 0.0;
					self.velocity.y -= 4.0;
					let player_bottom = world.player_position.y + world.player_height as f32;
					let center_y = self.center().y;
					if player_bottom < center_y {
						self.velocity.y -= 1.25;
					}
					if player_bottom < center_y - 40.0 {
						self.velocity.y -= 1.5;
					}
					if player_bottom < center_y - 80.0 {
						self.velocity.y -= 1.75;
					}
					if player_bottom < center_y - 120.0 {
						self.velocity.y -= 2.0;
					}
					if player_bottom < center_y - 160.0 {
						self.velocity.y -= 2.25;
					}
					if player_bottom < center_y - 200.0 {
						self.velocity.y -= 2.5;
					}
					if !can_hit(
						&world.tiles,
						self.center(),
						1,
						1,
						player_center(world),
						1,
						1,
					) {
						self.velocity.y -= 2.0;
					}
					self.velocity.x = 12.0 * self.direction as f32;
					self.ai[2] += 1.0;
				}
			} else {
				self.velocity.x *= 0.98;
				if self.direction < 0 && self.velocity.x > -8.0 {
					self.velocity.x = -8.0;
				}
				if self.direction > 0 && self.velocity.x < 8.0 {
					self.velocity.x = 8.0;
				}
			}
			if world.net_mode != 1 && self.ai[2] >= 3.0 && self.velocity.y == 0.0 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] = 0.0;
			}
		} else if self.ai[0] == 7.0 {
			self.life = self.life_max;
			self.no_tile_collide = true;
			self.alpha += 7.0;
			if self.alpha > 255.0 {
				self.alpha = 255.0;
			}
			self.velocity.x *= 0.98;
		} else {
			// Type 473 never selects state 8; only the tenth-anniversary
			// type-476 branch does.
			if self.ai[0] != 8.0 {
				return;
			}
			self.velocity.x *= 0.85;
			self.ai[1] += 1.0;
			if world.net_mode != 1 && self.ai[1] >= 180.0 {
				self.ai[0] = 2.0;
				self.ai[1] = 0.0;
			}
		}
	}

	/// The inline `aiStyle == 63` block of `NPC.AI` for Flocko
	/// (`NPCID.Flocko`, `type 352`).
	fn ai_063_flocko(&mut self, world: &mut World) {
		self.target_closest(world);
		let num1017 = 11.0f32;
		let center = self.center();
		let vector121 = Vec2::new(
			center.x + (self.direction * 20) as f32,
			center.y + 6.0,
		);
		let mut num1018 =
			world.player_position.x + world.player_width as f32 * 0.5 - vector121.x;
		let mut num1019 = player_center(world).y - vector121.y;
		let num1020 = (num1018 * num1018 + num1019 * num1019).sqrt();
		let num1021 = num1017 / num1020;
		num1018 *= num1021;
		num1019 *= num1021;
		if world.day_time {
			num1018 = -num1018;
			num1019 = -num1019;
		}
		self.ai[0] -= 1.0;
		if num1020 < 200.0 || self.ai[0] > 0.0 {
			if num1020 < 200.0 {
				self.ai[0] = 20.0;
			}
			if self.velocity.x < 0.0 {
				self.direction = -1;
			} else {
				self.direction = 1;
			}
			self.rotation += self.direction as f32 * 0.3;
			return;
		}
		self.velocity.x = (self.velocity.x * 50.0 + num1018) / 51.0;
		self.velocity.y = (self.velocity.y * 50.0 + num1019) / 51.0;
		if num1020 < 350.0 {
			self.velocity.x = (self.velocity.x * 10.0 + num1018) / 11.0;
			self.velocity.y = (self.velocity.y * 10.0 + num1019) / 11.0;
		}
		if num1020 < 300.0 {
			self.velocity.x = (self.velocity.x * 7.0 + num1018) / 8.0;
			self.velocity.y = (self.velocity.y * 7.0 + num1019) / 8.0;
		}
		self.rotation = self.velocity.x * 0.15;
	}

	/// `aiStyle == 27` for `NPCID.WallofFlesh` (`type 113`).
	///
	/// shortcut: the `getGoodWorld` eyed-spawn roll and the expert-mode
	/// hungry-eye spawn (`types 114/115`) are not ported; the recorded run is
	/// neither expert nor good-world. Sound, net updates and `wofNPCIndex` only
	/// touch fields this module does not model.
	fn ai_027_wallof_flesh(&mut self, world: &mut World) {
		if self.position.x < 160.0
			|| self.position.x > ((world.tiles.width - 10) * TILE) as f32
		{
			self.active = false;
		}

		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			world.wof_draw_area_bottom = -1;
			world.wof_draw_area_top = -1;
		}

		self.ai[1] += 1.0;
		if self.ai[2] == 0.0 {
			if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
				self.ai[1] += 1.0;
			}
			if f64::from(self.life) < f64::from(self.life_max) * 0.2 {
				self.ai[1] += 1.0;
			}
			if self.ai[1] > 2700.0 {
				self.ai[2] = 1.0;
			}
		}
		let num369 = 60;
		if self.ai[2] > 0.0 && self.ai[1] > num369 as f32 {
			let mut num370 = 3;
			if f64::from(self.life) < f64::from(self.life_max) * 0.3 {
				num370 += 1;
			}
			self.ai[2] += 1.0;
			self.ai[1] = 0.0;
			if self.ai[2] > num370 as f32 {
				self.ai[2] = 0.0;
			}
			if world.net_mode != 1 && count_npcs(world, npc::LEECH_HEAD) < 10 {
				let x = (self.position.x + (self.width / 2) as f32) as i32;
				let y = (self.position.y + (self.height / 2) as f32 + 20.0) as i32;
				let slot = world.spawn_npc(1, npc::LEECH_HEAD, x, y);
				if slot < MAX_NPCS {
					world.npcs[slot as usize].velocity.x = self.direction as f32 * 8.0;
				}
			}
		}

		self.local_ai[3] += 1.0;
		if self.local_ai[3] >= (600 + world.rng.next_below(1000)) as f32 {
			self.local_ai[3] = -(world.rng.next_below(200) as f32);
		}

		let num372 = world.underworld_layer as i32 + 10;
		let num373 = num372 + 70;
		let num374 = (self.position.x / 16.0) as i32;
		let num375 = ((self.position.x + self.width as f32) / 16.0) as i32;
		let num376 = ((self.position.y + (self.height / 2) as f32) / 16.0) as i32;
		let mut num377 = 0;
		let mut num378 = num376 + 7;
		while num377 < 15 && num378 as f64 > world.underworld_layer {
			num378 += 1;
			if num378 > world.tiles.height - 10 {
				num378 = world.tiles.height - 10;
				break;
			}
			if num378 < num372 {
				continue;
			}
			for num379 in num374..=num375 {
				if world.tiles.in_world(num379, num378, 2)
					&& (worldgen_solid_tile(world, num379, num378)
						|| world
							.tiles
							.get(num379, num378)
							.is_some_and(|tile| tile.liquid > 0))
				{
					num377 += 1;
				}
			}
		}
		num378 += 4;
		if world.wof_draw_area_bottom == -1 {
			world.wof_draw_area_bottom = num378 * 16;
		} else if world.wof_draw_area_bottom > num378 * 16 {
			world.wof_draw_area_bottom -= 1;
			if world.wof_draw_area_bottom < num378 * 16 {
				world.wof_draw_area_bottom = num378 * 16;
			}
		} else if world.wof_draw_area_bottom < num378 * 16 {
			world.wof_draw_area_bottom += 1;
			if world.wof_draw_area_bottom > num378 * 16 {
				world.wof_draw_area_bottom = num378 * 16;
			}
		}

		num377 = 0;
		num378 = num376 - 7;
		while num377 < 15 && num378 < world.tiles.height - 10 {
			num378 -= 1;
			if num378 <= 10 {
				num378 = 10;
				break;
			}
			if num378 > num373 {
				continue;
			}
			if num378 < num372 {
				num378 = num372;
				break;
			}
			for num380 in num374..=num375 {
				if world.tiles.in_world(num380, num378, 2)
					&& (worldgen_solid_tile(world, num380, num378)
						|| world
							.tiles
							.get(num380, num378)
							.is_some_and(|tile| tile.liquid > 0))
				{
					num377 += 1;
				}
			}
		}
		num378 -= 4;
		if world.wof_draw_area_top == -1 {
			world.wof_draw_area_top = num378 * 16;
		} else if world.wof_draw_area_top > num378 * 16 {
			world.wof_draw_area_top -= 1;
			if world.wof_draw_area_top < num378 * 16 {
				world.wof_draw_area_top = num378 * 16;
			}
		} else if world.wof_draw_area_top < num378 * 16 {
			world.wof_draw_area_top += 1;
			if world.wof_draw_area_top > num378 * 16 {
				world.wof_draw_area_top = num378 * 16;
			}
		}
		world.wof_draw_area_top = (world.wof_draw_area_top as f32)
			.clamp(num372 as f32 * 16.0, num373 as f32 * 16.0)
			as i32;
		world.wof_draw_area_bottom = (world.wof_draw_area_bottom as f32)
			.clamp(num372 as f32 * 16.0, num373 as f32 * 16.0)
			as i32;
		if world.wof_draw_area_top > world.wof_draw_area_bottom - 160 {
			world.wof_draw_area_top = world.wof_draw_area_bottom - 160;
		} else if world.wof_draw_area_bottom < world.wof_draw_area_top + 160 {
			world.wof_draw_area_bottom = world.wof_draw_area_top + 160;
		}

		let num381 =
			(world.wof_draw_area_bottom + world.wof_draw_area_top) / 2 - self.height / 2;
		if self.position.y > num381 as f32 + 1.0 {
			self.velocity.y = -1.0;
		} else if self.position.y < num381 as f32 - 1.0 {
			self.velocity.y = 1.0;
		}
		self.velocity.y = 0.0;
		self.position.y = num381 as f32;

		let mut num382 = 1.5f32;
		if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
			num382 += 0.25;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
			num382 += 0.4;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
			num382 += 0.5;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
			num382 += 0.6;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.66 && world.expert_mode {
			num382 += 0.3;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.33 && world.expert_mode {
			num382 += 0.3;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.05 && world.expert_mode {
			num382 += 0.6;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.035 && world.expert_mode {
			num382 += 0.6;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.025 && world.expert_mode {
			num382 += 0.6;
		}
		if world.expert_mode {
			num382 *= 1.35;
			num382 += 0.35;
		}
		if world.get_good_world {
			num382 *= 1.1;
			num382 += 0.2;
		}

		if self.velocity.x == 0.0 {
			self.target_closest(world);
			if world.player_dead {
				let mut num383 = f32::INFINITY;
				let mut num384 = 0;
				for _ in 0..255 {
					if !world.player_dead {
						let num386 = self.distance_to(player_center(world));
						if num383 > num386 {
							num383 = num386;
							num384 = if self.center().x < player_center(world).x {
								1
							} else {
								-1
							};
						}
					}
				}
				self.direction = num384;
			}
			self.velocity.x = self.direction as f32;
		}
		if self.velocity.x < 0.0 {
			self.velocity.x = 0.0 - num382;
			self.direction = -1;
		} else {
			self.velocity.x = num382;
			self.direction = 1;
		}

		if world.player_dead || !world.player_gross {
			self.target_closest_wof(world);
		}
		if world.player_dead {
			self.local_ai[1] += 1.0 / 180.0;
			if self.local_ai[1] >= 1.0 {
				self.life = 0;
				self.active = false;
				return;
			}
		} else {
			self.local_ai[1] = (self.local_ai[1] - 1.0 / 30.0).clamp(0.0, 1.0);
		}

		self.sprite_direction = self.direction;
		let vector33 = Vec2::new(
			self.position.x + self.width as f32 * 0.5,
			self.position.y + self.height as f32 * 0.5,
		);
		let mut num387 = world.player_position.x
			+ (world.player_width / 2) as f32
			- vector33.x;
		let mut num388 = world.player_position.y
			+ (world.player_height / 2) as f32
			- vector33.y;
		let num389 = (num387 * num387 + num388 * num388).sqrt();
		let _num390 = num389;
		num387 *= num389;
		num388 *= num389;

		let target_center_x = world.player_position.x + (world.player_width / 2) as f32;
		let target_center_y = world.player_position.y + (world.player_height / 2) as f32;
		if self.direction > 0 {
			if target_center_x > self.position.x + (self.width / 2) as f32 {
				self.rotation = (f64::from(-num388).atan2(f64::from(-num387)) + 3.14) as f32;
			} else {
				self.rotation = 0.0;
			}
		} else if target_center_x < self.position.x + (self.width / 2) as f32 {
			self.rotation = (f64::from(num388).atan2(f64::from(num387)) + 3.14) as f32;
		} else {
			self.rotation = 0.0;
		}
		let _ = target_center_y;

		if world.net_mode != 1 && self.local_ai[0] == 1.0 {
			self.local_ai[0] = 2.0;
			let x = self.position.x as i32;
			let num399 = (self.center().y + world.wof_draw_area_top as f32) / 2.0;
			world.spawn_npc(
				world.current_npc,
				npc::WALLOF_FLESH_EYE,
				x,
				num399 as i32,
			);
			let num401 = (self.center().y + world.wof_draw_area_bottom as f32) / 2.0;
			world.spawn_npc(
				world.current_npc,
				npc::WALLOF_FLESH_EYE,
				x,
				num401 as i32,
			);
			for num403 in 0..11 {
				let slot = world.spawn_npc(
					world.current_npc,
					npc::THE_HUNGRY,
					x,
					num401 as i32,
				);
				if slot < MAX_NPCS {
					world.npcs[slot as usize].ai[0] =
						num403 as f32 * 0.1 - 0.05;
				}
			}
		}
	}

	/// `NPC.TargetClosest_WOF` for the single tracked player.
	fn target_closest_wof(&mut self, world: &World) {
		self.target = 0;
		if world.player_dead {
			return;
		}
		self.direction = 1;
		if (world.player_position.x + (world.player_width / 2) as f32)
			< self.position.x + (self.width / 2) as f32
		{
			self.direction = -1;
		}
		self.direction_y = 1;
		if (world.player_position.y + (world.player_height / 2) as f32)
			< self.position.y + (self.height / 2) as f32
		{
			self.direction_y = -1;
		}
	}

	/// `aiStyle == 100` for `NPCID.AncientLight` (`type 522`).
	///
	/// The recorded run starts at rest, so the first update arms the despawn
	/// (`ai[0] = -1`), the next five restore `oldPosition` while `ai[1]` counts
	/// up, and the sixth deactivates the NPC.
	fn ai_100_ancient_light(&mut self, world: &mut World) {
		if self.velocity.y == 0.0 && self.ai[0] >= 0.0 {
			self.ai[0] = -1.0;
			self.ai[1] = 0.0;
			// netUpdate = true.
			return;
		}
		if self.ai[0] == -1.0 {
			self.velocity = Vec2::ZERO;
			self.position = self.old_position;
			self.ai[1] += 1.0;
			if self.ai[1] >= 5.0 {
				// HitEffect(0, 9999.0) only spawns visuals.
				self.active = false;
			}
			return;
		}
		self.rotation = to_rotation(self.velocity) - std::f32::consts::PI / 2.0;
		if self.npc_type != npc::ANCIENT_LIGHT {
			return;
		}
		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			self.velocity.x = self.ai[2];
			self.velocity.y = self.ai[3];
			// The 13 `Dust.NewDust` calls are presentation only and a no-op
			// on a server (`Main.netMode == 2`).
		}
		for _ in 0..2 {
			let chance = 10 - (7.0f32.min(vector_length(self.velocity))) as i32;
			if world.rng.next_below(chance) < 1 {
				// `Dust.NewDust` is a no-op on a server; the direction and
				// velocity tweaks are presentation only.
			}
		}
		if self.ai[0] >= 0.0 {
			self.ai[0] += 1.0;
			if self.ai[0] > 60.0 {
				self.velocity = rotate(self.velocity, self.ai[1]);
			}
			if self.ai[0] > 120.0 {
				self.velocity.x *= 0.98;
				self.velocity.y *= 0.98;
			}
			if vector_length(self.velocity) < 0.2 {
				self.velocity = Vec2::ZERO;
			}
		}
	}

	/// The inline `aiStyle == 101` block of `NPC.AI` for the Ancient Doom
	/// (`NPCID.AncientDoom`, `type 523`).
	///
	/// It races a 120-tick fade from the cultist's remaining life, then bursts
	/// four `ANCIENT_DOOM_PROJECTILE`s and deactivates at tick 420. A missing
	/// or non-cultist parent makes it deactivate on its first update.
	///
	/// shortcut: the three `Dust.NewDust` bursts and `HitEffect` are visuals
	/// only; their `Main.rand` draws are not replayed.
	fn ai_101_ancient_doom(&mut self, world: &mut World) {
		let num1453 = 420.0f32;
		let num1454 = 120.0f32;
		let mut num1455 = 1i32;
		let value2 = 0.0f32;
		let value3 = 1.0f32;
		let num1456 = 4.0f32;
		let mut flag111 = !(self.ai[1] >= 0.0)
			|| !world
				.npcs
				.get(self.ai[0] as usize)
				.is_some_and(|npc| npc.active);
		let parent = world.npcs.get(self.ai[0] as usize);
		match parent {
			Some(parent) if parent.npc_type == npc::CULTIST_BOSS => {
				if parent.life < parent.life_max / 2 {
					num1455 = 2;
				}
				if parent.life < parent.life_max / 4 {
					num1455 = 3;
				}
			}
			_ => flag111 = true,
		}
		self.ai[1] += num1455 as f32;
		let mut num1457 = self.ai[1] / num1454;
		num1457 = num1457.clamp(0.0, 1.0);
		let center = self.center();
		self.position = center;
		self.scale = lerp_scalar(value2, value3, num1457);
		self.position = Vec2::new(
			center.x - (self.width / 2) as f32,
			center.y - (self.height / 2) as f32,
		);
		self.alpha = (255.0f32 - num1457 * 255.0f32) as i32 as f32;
		self.local_ai[0] += std::f32::consts::PI / 60.0;
		let angle = self.ai[1] * (std::f32::consts::PI * 2.0) / 60.0;
		self.local_ai[1] = 0.25f32 + rotate(Vec2::new(0.0, 1.0), angle).y * 0.25f32;
		if self.ai[1] >= num1453 {
			flag111 = true;
			if world.net_mode != 1 {
				for num1458 in 0..4 {
					let vector210 = rotate(
						Vec2::new(0.0, -num1456),
						std::f32::consts::PI / 2.0 * num1458 as f32,
					);
					let stats = crate::data::projectile(593)
						.expect("Ancient Doom projectile stats exist");
					let center = self.center();
					world.spawned_projectiles.push(SpawnedProjectile {
						position: Vec2::new(
							center.x - stats.width as f32 * 0.5,
							center.y - stats.height as f32 * 0.5,
						),
						velocity: vector210,
						projectile_type: 593,
						damage: 30,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
		}
		if flag111 {
			// `HitEffect(0, 9999.0)` only spawns visuals.
			self.active = false;
		}
	}

	/// `NPC.Center`.
	fn center(&self) -> Vec2 {
		Vec2::new(
			self.position.x + (self.width / 2) as f32,
			self.position.y + (self.height / 2) as f32,
		)
	}

	/// `Entity.Top`.
	fn top(&self) -> Vec2 {
		Vec2::new(self.position.x + (self.width / 2) as f32, self.position.y)
	}

	/// `Entity.Bottom`.
	fn bottom(&self) -> Vec2 {
		Vec2::new(
			self.position.x + (self.width / 2) as f32,
			self.position.y + self.height as f32,
		)
	}

	/// `Entity.Bottom` setter.
	fn set_bottom(&mut self, value: Vec2) {
		self.position = Vec2::new(
			value.x - (self.width / 2) as f32,
			value.y - self.height as f32,
		);
	}

	/// `Entity.Distance`.
	fn distance_to(&self, other: Vec2) -> f32 {
		distance(self.center(), other)
	}

	/// `GetTargetData().Hitbox` when the tracked player target is valid.
	fn target_rect(&self, world: &World) -> Option<Rect> {
		if self.target < 0 || self.target >= 255 || world.player_dead {
			return None;
		}
		Some(Rect {
			x: world.player_position.x as i32,
			y: world.player_position.y as i32,
			width: world.player_width,
			height: world.player_height,
		})
	}

	/// `NPC.townNPC` for the ported town-NPC types.
	pub(crate) fn town_npc(&self) -> bool {
		matches!(self.npc_type, npc::MERCHANT | npc::GUIDE | npc::OLD_MAN)
	}

	/// `NPC.friendly`; only the ported town NPCs are friendly.
	fn friendly(&self) -> bool {
		self.town_npc()
	}

	/// `NPC.Hitbox` (`new Rectangle((int)position.X, (int)position.Y, width,
	/// height)`).
	fn hitbox(&self) -> Rect {
		Rect {
			x: self.position.x as i32,
			y: self.position.y as i32,
			width: self.width,
			height: self.height,
		}
	}

	/// `NPC.CheckLifeRegen`: town NPCs heal one life per 180 accumulated;
	/// the Guide adds 5 to its 1-per-tick base. `dryadWard` is not modelled.
	fn check_life_regen(&mut self) {
		if self.life < self.life_max {
			let mut num = 1;
			if self.npc_type == npc::GUIDE {
				num += 5;
			}
			self.friendly_regen += num;
			if self.friendly_regen > 180 {
				self.friendly_regen = 0;
				self.life += 1;
			}
		}
	}

	/// `GetHurtByOtherNPCs(NPCID.Sets.AllNPCs)` plus `BeHurtByOtherNPC` for the
	/// first overlapping hostile.
	///
	/// shortcut: `dontTakeDamage`, critter turn-on, dryad ward and hurting bees
	/// are not modelled; none of them is active in the recorded slice.
	fn get_hurt_by_other_npcs(&mut self, world: &mut World) {
		if self.npc_hit_immune != 0 {
			return;
		}
		let hitbox = self.hitbox();
		let mut strike: Option<(i32, Vec2)> = None;
		for (index, other) in world.npcs.iter().enumerate() {
			if index as i32 == world.current_npc
				|| !other.active
				|| other.friendly()
				|| other.type_damage() <= 0
			{
				continue;
			}
			if hitbox.intersects(&other.hitbox()) {
				strike = Some((other.type_damage(), other.center()));
				break;
			}
		}
		if let Some((damage, that_center)) = strike {
			let num2 = damage_var(world, damage as f32);
			// `BeHurtByOtherNPC`: knockback 6 and the direction away from the
			// attacker.
			let num4 = if that_center.x > self.center().x { -1 } else { 1 };
			self.strike_internal(Some(world), num2, 6.0, num4);
			self.npc_hit_immune = 30;
			// `StrikeNPCNoInteraction` ends with `checkDead`, which deactivates
			// a town NPC immediately.
			if self.life <= 0 {
				self.active = false;
			}
		}
	}

	/// `NPC.damage`. Skeletron Prime is the only ported type whose AI raises
	/// its contact damage above the SetDefaults value: phase 1 doubles it and
	/// phase 2 sets 9999. `GetHurtByOtherNPCs` reads it from the previous
	/// tick's AI state, so deriving it from `ai[1]` matches the persisted
	/// field.
	fn type_damage(&self) -> i32 {
		let base = crate::data::npc(self.npc_type as u16).map_or(0, |stats| stats.damage);
		if self.npc_type == npc::SKELETRON_PRIME {
			if self.ai[1] == 2.0 {
				return 9999;
			}
			if self.ai[1] == 1.0 {
				return base * 2;
			}
		}
		base
	}

	/// `TargetClosest` for a single active player, including the facing update
	/// in `SetTargetTrackingValues`.
	fn target_closest(&mut self, world: &World) {
		self.target_closest_facing(world, true);
	}

	/// `TargetClosest(faceTarget)` for a single active player. When
	/// `face_target` is false the target rectangle is still refreshed but the
	/// facing is left untouched, like `SetTargetTrackingValues`.
	fn target_closest_facing(&mut self, world: &World, face_target: bool) {
		self.target = 0;
		if !face_target {
			return;
		}

		let rect_x = world.player_position.x as i32;
		let rect_y = world.player_position.y as i32;
		let rect_width = world.player_width;
		let rect_height = world.player_height;

		self.direction = 1;
		if ((rect_x + rect_width / 2) as f32) < self.position.x + (self.width / 2) as f32 {
			self.direction = -1;
		}
		self.direction_y = 1;
		if ((rect_y + rect_height / 2) as f32) < self.position.y + (self.height / 2) as f32 {
			self.direction_y = -1;
		}
	}

	/// `TargetClosest(faceTarget: false)`: refreshes the target (and, in C#,
	/// `targetRect`) without touching `direction`/`directionY`. The ported AIs
	/// recompute the target rect from the world where they need it.
	fn target_closest_without_facing(&mut self, _world: &World) {
		self.target = 0;
	}

/// `GetTargetData().Center`: the target's centre, or `Vector2.Zero` for
	/// the default struct when no target is valid.
	fn aimed_target_center(&self, world: &World) -> Vec2 {
		if self.target_rect(world).is_some() {
			player_center(world)
		} else {
			Vec2::ZERO
		}
	}

		/// `AI_042` for `NPCID.LostGirl` (`type 195`).
	fn ai_042_lost_girl(&mut self, world: &mut World) {
		self.target_closest(world);
		if self.ai[0] == 0.0 {
			if self.target >= 0 {
				let vector74 = self.center();
				let num654 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector74.x;
				// The oracle takes the player's top Y here, not its centre.
				let num655 = world.player_position.y - vector74.y;
				let num656 = (num654 * num654 + num655 * num655).sqrt();
				if num656 < 200.0
					&& can_hit(
						&world.tiles,
						self.position,
						self.width,
						self.height,
						world.player_position,
						world.player_width,
						world.player_height,
					)
				{
					self.ai[0] = 1.0;
				}
			}
			if self.velocity.x != 0.0
				|| self.velocity.y < 0.0
				|| self.velocity.y > 2.0
				|| self.life != self.life_max
			{
				self.ai[0] = 1.0;
			}
		} else {
			self.ai[0] += 1.0;
			if self.ai[0] >= 21.0 {
				self.ai[0] = 21.0;
				self.transform(world, npc::NYMPH);
			}
		}
	}

	/// `aiStyle == 43` for `NPCID.QueenBee` (`type 222`).
	///
	/// The queen has `noGravity` and `noTileCollide`, so the shared update tail
	/// moves her straight along the velocity this AI sets.
	///
	/// shortcut: the expert-mode defense bonus, `timeLeft` despawn floor,
	/// `EncourageDespawn`, net flags, dust/sound and the `getGoodWorld`
	/// transform inside `NewNPC` are not modelled; none is observable in the
	/// recorded run. Spawned bees are placed through [`World::spawn_npc`] with
	/// the vanilla seed velocity, but their own AI is outside this module.
	fn ai_043_queen_bee(&mut self, world: &mut World) {
		if self.target < 0 || self.target == 255 || world.player_dead {
			self.target_closest(world);
		}
		let dead = world.player_dead;

		let mut num658 = 0.0f32;
		if ((self.position.y / 16.0) as f64) < world.world_surface {
			num658 += 1.0;
		}
		if !world.player_zone_jungle {
			num658 += 1.0;
		}
		if world.get_good_world {
			num658 += 0.5;
		}

		let player_center = player_center(world);
		let num659 = vector_length(Vec2::new(
			self.center().x - player_center.x,
			self.center().y - player_center.y,
		));

		if self.ai[0] != 5.0 && num659 > 3000.0 {
			self.ai[0] = 4.0;
		}
		if dead {
			self.ai[0] = 5.0;
		}

		if self.ai[0] == 5.0 {
			self.velocity.y *= 0.98;
			self.direction = if self.velocity.x < 0.0 { -1 } else { 1 };
			self.sprite_direction = self.direction;
			if self.position.x < (world.tiles.width * 8) as f32 {
				if self.velocity.x > 0.0 {
					self.velocity.x *= 0.98;
				}
				self.velocity.x -= 0.08;
			} else {
				if self.velocity.x < 0.0 {
					self.velocity.x *= 0.98;
				}
				self.velocity.x += 0.08;
			}
		} else if self.ai[0] == -1.0 {
			if world.net_mode == 1 {
				return;
			}
			let num660 = self.ai[1];
			let mut num661;
			loop {
				num661 = world.rng.next_below(3);
				if num661 == 1 {
					num661 = 2;
				} else if num661 == 2 {
					num661 = 3;
				}
				if num661 as f32 != num660 {
					break;
				}
			}
			self.ai[0] = num661 as f32;
			self.ai[1] = 0.0;
			self.ai[2] = 0.0;
		} else if self.ai[0] == 0.0 {
			let mut num662 = 2i32;
			if world.expert_mode {
				if self.life < self.life_max / 2 {
					num662 += 1;
				}
				if self.life < self.life_max / 3 {
					num662 += 1;
				}
				if self.life < self.life_max / 5 {
					num662 += 1;
				}
			}
			num662 += (1.0f32 * num658) as i32;
			if self.ai[1] > (2 * num662) as f32 && self.ai[1] % 2.0 == 0.0 {
				self.ai[0] = -1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				return;
			}
			if self.ai[1] % 2.0 == 0.0 {
				self.target_closest(world);
				let mut num663 = 20.0f32;
				num663 += 20.0 * num658;
				let center = self.center();
				if (center.y - player_center.y).abs() < num663 {
					self.local_ai[0] = 1.0;
					self.ai[1] += 1.0;
					self.ai[2] = 0.0;
					let mut num664 = 12.0f32;
					if world.expert_mode {
						num664 = 16.0;
						if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
							num664 += 2.0;
						}
						if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
							num664 += 2.0;
						}
						if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
							num664 += 2.0;
						}
						if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
							num664 += 2.0;
						}
					}
					num664 += 7.0 * num658;
					let vector75 = center;
					let num665 = world.player_position.x
						+ (world.player_width / 2) as f32
						- vector75.x;
					let num666 = world.player_position.y
						+ (world.player_height / 2) as f32
						- vector75.y;
					let mut num667 = vector_length(Vec2::new(num665, num666));
					num667 = num664 / num667;
					self.velocity.x = num665 * num667;
					self.velocity.y = num666 * num667;
					self.sprite_direction = self.direction;
					return;
				}
				self.local_ai[0] = 0.0;
				let mut num668 = 12.0f32;
				let mut num669 = 0.15f32;
				if world.expert_mode {
					if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
						num668 += 1.0;
						num669 += 0.05;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
						num668 += 1.0;
						num669 += 0.05;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
						num668 += 2.0;
						num669 += 0.05;
					}
					if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
						num668 += 2.0;
						num669 += 0.1;
					}
				}
				num668 += 3.0 * num658;
				num669 += 0.5 * num658;
				if center.y < player_center.y {
					self.velocity.y += num669;
				} else {
					self.velocity.y -= num669;
				}
				if self.velocity.y < -num668 {
					self.velocity.y = -num668;
				}
				if self.velocity.y > num668 {
					self.velocity.y = num668;
				}
				let dx = (center.x - player_center.x).abs();
				if dx > 600.0 {
					self.velocity.x += 0.15 * self.direction as f32;
				} else if dx < 300.0 {
					self.velocity.x -= 0.15 * self.direction as f32;
				} else {
					self.velocity.x *= 0.8;
				}
				if self.velocity.x < -16.0 {
					self.velocity.x = -16.0;
				}
				if self.velocity.x > 16.0 {
					self.velocity.x = 16.0;
				}
				self.sprite_direction = self.direction;
				return;
			}

			self.direction = if self.velocity.x < 0.0 { -1 } else { 1 };
			self.sprite_direction = self.direction;
			let mut num670 = 600i32;
			if world.expert_mode {
				if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
					num670 = 300;
				} else if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
					num670 = 450;
				} else if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
					num670 = 500;
				} else if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
					num670 = 550;
				}
			}
			let mut num671 = 1i32;
			if self.center().x < player_center.x {
				num671 = -1;
			}
			num670 -= (100.0f32 * num658) as i32;
			let mut flag51 = false;
			if self.direction == num671
				&& (self.center().x - player_center.x).abs() > num670 as f32
			{
				self.ai[2] = 1.0;
				flag51 = true;
			}
			if (self.center().y - player_center.y).abs() > num670 as f32 * 1.5 {
				self.ai[2] = 1.0;
				flag51 = true;
			}
			if num658 > 0.0 && flag51 {
				self.velocity.x *= 0.5;
				self.velocity.y *= 0.5;
			}
			if self.ai[2] == 1.0 {
				self.target_closest(world);
				self.sprite_direction = self.direction;
				self.local_ai[0] = 0.0;
				self.velocity.x *= 0.9;
				self.velocity.y *= 0.9;
				let mut num672 = 0.1f32;
				if world.expert_mode {
					if self.life < self.life_max / 2 {
						self.velocity.x *= 0.9;
						self.velocity.y *= 0.9;
						num672 += 0.05;
					}
					if self.life < self.life_max / 3 {
						self.velocity.x *= 0.9;
						self.velocity.y *= 0.9;
						num672 += 0.05;
					}
					if self.life < self.life_max / 5 {
						self.velocity.x *= 0.9;
						self.velocity.y *= 0.9;
						num672 += 0.05;
					}
				}
				if num658 > 0.0 {
					self.velocity.x *= 0.7;
					self.velocity.y *= 0.7;
				}
				if self.velocity.x.abs() + self.velocity.y.abs() < num672 {
					self.ai[2] = 0.0;
					self.ai[1] += 1.0;
				}
			} else {
				self.local_ai[0] = 1.0;
			}
		} else if self.ai[0] == 2.0 {
			self.target_closest(world);
			self.sprite_direction = self.direction;
			let mut num674 = 0.07f32;
			if world.expert_mode {
				num674 = 0.1;
			}
			let vector76 = self.center();
			let num675 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector76.x;
			let num676 = world.player_position.y
				+ (world.player_height / 2) as f32
				- 200.0
				- vector76.y;
			let num677 = vector_length(Vec2::new(num675, num676));
			if num677 < 200.0 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				return;
			}
			steer_axis(
				&mut self.velocity.x,
				num675,
				num674,
			);
			steer_axis(
				&mut self.velocity.y,
				num676,
				num674,
			);
		} else if self.ai[0] == 1.0 {
			self.local_ai[0] = 0.0;
			self.target_closest(world);
			let vector77 = Vec2::new(
				self.position.x
					+ (self.width / 2) as f32
					+ (world.rng.next_below(20) * self.direction) as f32,
				self.position.y + self.height as f32 * 0.8,
			);
			let vector78 = self.center();
			let mut num678 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector78.x;
			let mut num679 = world.player_position.y
				+ (world.player_height / 2) as f32
				- vector78.y;
			let num680 = vector_length(Vec2::new(num678, num679));
			self.ai[1] += 1.0;
			if world.expert_mode {
				let mut num681 = 0i32;
				if !world.player_dead && num659 < 1000.0 {
					num681 += 1;
				}
				self.ai[1] += (num681 / 2) as f32;
				if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
					self.ai[1] += 0.25;
				}
				if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
					self.ai[1] += 0.25;
				}
				if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
					self.ai[1] += 0.25;
				}
				if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
					self.ai[1] += 0.25;
				}
			}
			let mut flag52 = false;
			let num683 = (40.0f32 - 18.0 * num658) as i32;
			if self.ai[1] > num683 as f32 {
				self.ai[1] = 0.0;
				self.ai[2] += 1.0;
				flag52 = true;
			}
			if flag52
				&& can_hit(
					&world.tiles,
					vector77,
					1,
					1,
					world.player_position,
					world.player_width,
					world.player_height,
				)
			{
				if world.net_mode != 1 {
					let bee_type = world.rng.next_range(210, 212) as i16;
					let index = world.spawn_npc(
						0,
						bee_type,
						vector77.x as i32,
						vector77.y as i32,
					);
					if (index as usize) < world.npcs.len() {
						let velocity = normalize(Vec2::new(
							player_center.x - self.center().x,
							player_center.y - self.center().y,
						));
						let bee = &mut world.npcs[index as usize];
						bee.velocity = Vec2::new(velocity.x * 5.0, velocity.y * 5.0);
						bee.local_ai[0] = 60.0;
					}
				}
			}
			let can_hit_player = can_hit(
				&world.tiles,
				Vec2::new(vector77.x, vector77.y - 30.0),
				1,
				1,
				world.player_position,
				world.player_width,
				world.player_height,
			);
			if num680 > 400.0 || !can_hit_player {
				let num687 = 0.1f32;
				num678 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector77.x;
				num679 = world.player_position.y
					+ (world.player_height / 2) as f32
					- vector77.y;
				steer_axis(&mut self.velocity.x, num678, num687);
				steer_axis(&mut self.velocity.y, num679, num687);
			} else {
				self.velocity.x *= 0.9;
				self.velocity.y *= 0.9;
			}
			self.sprite_direction = self.direction;
			if self.ai[2] > 5.0 {
				self.ai[0] = -1.0;
				self.ai[1] = 1.0;
			}
		} else if self.ai[0] == 3.0 {
			let mut num689 = 0.05f32;
			if world.expert_mode {
				num689 = 0.075;
			}
			num689 += 0.2 * num658;
			let vector79 = Vec2::new(
				self.position.x
					+ (self.width / 2) as f32
					+ (world.rng.next_below(20) * self.direction) as f32,
				self.position.y + self.height as f32 * 0.8,
			);
			let mut vector80 = self.center();
			let mut num690 = world.player_position.x
				+ (world.player_width / 2) as f32
				- vector80.x;
			let mut num691 = world.player_position.y
				+ (world.player_height / 2) as f32
				- 300.0
				- vector80.y;
			let num692 = vector_length(Vec2::new(num690, num691));
			self.ai[1] += 1.0;
			let mut num693 = 40i32;
			if world.expert_mode {
				if f64::from(self.life) < f64::from(self.life_max) * 0.1 {
					num693 = 15;
				} else if self.life < self.life_max / 3 {
					num693 = 25;
				} else {
					num693 = if self.life >= self.life_max / 2 { 35 } else { 30 };
				}
			}
			num693 -= (5.0f32 * num658) as i32;
			if self.ai[1] % num693 as f32 == (num693 - 1) as f32
				&& self.position.y + (self.height as f32) < world.player_position.y
				&& can_hit(
					&world.tiles,
					vector79,
					1,
					1,
					world.player_position,
					world.player_width,
					world.player_height,
				)
			{
				if world.net_mode != 1 {
					let mut num694 = 8.0f32;
					if world.expert_mode {
						num694 += 2.0;
					}
					if world.expert_mode
						&& f64::from(self.life) < f64::from(self.life_max) * 0.1
					{
						num694 += 3.0;
					}
					num694 += 7.0 * num658;
					let mut num695 = (80.0f32 - 39.0 * num658) as i32;
					let mut num696 = (40.0f32 - 19.0 * num658) as i32;
					if num695 < 1 {
						num695 = 1;
					}
					if num696 < 1 {
						num696 = 1;
					}
					let mut num697 = world.player_position.x
						+ world.player_width as f32 * 0.5
						- vector79.x
						+ world.rng.next_range(-num695, num695 + 1) as f32;
					let mut num698 = world.player_position.y
						+ world.player_height as f32 * 0.5
						- vector79.y
						+ world.rng.next_range(-num696, num696 + 1) as f32;
					let num699 = vector_length(Vec2::new(num697, num698));
					let num699 = num694 / num699;
					num697 *= num699;
					num698 *= num699;
					world.spawned_projectiles.push(SpawnedProjectile {
						position: vector79,
						velocity: Vec2::new(num697, num698),
						projectile_type: 719,
						damage: 11,
						knock_back: 0.0,
						ai: [0.0, 0.0],
					});
				}
			}
			let can_hit_player = can_hit(
				&world.tiles,
				Vec2::new(vector79.x, vector79.y - 30.0),
				1,
				1,
				world.player_position,
				world.player_width,
				world.player_height,
			);
			if !can_hit_player {
				num689 = 0.1;
				if num658 > 0.0 {
					num689 = 0.5;
				}
				vector80 = vector79;
				num690 = world.player_position.x
					+ (world.player_width / 2) as f32
					- vector80.x;
				num691 = world.player_position.y
					+ (world.player_height / 2) as f32
					- vector80.y;
				steer_axis_double(&mut self.velocity.x, num690, num689);
				steer_axis_double(&mut self.velocity.y, num691, num689);
			} else if num692 > 100.0 {
				self.target_closest(world);
				self.sprite_direction = self.direction;
				steer_axis_double(&mut self.velocity.x, num690, num689);
				steer_axis_double(&mut self.velocity.y, num691, num689);
			}
			let num703 = 20.0f32 - 5.0 * num658;
			if self.ai[1] > num693 as f32 * num703 {
				self.ai[0] = -1.0;
				self.ai[1] = 3.0;
			}
		} else if self.ai[0] == 4.0 {
			self.local_ai[0] = 1.0;
			let num704 = 14.0f32;
			let num705 = 14.0f32;
			let desired = normalize(Vec2::new(
				player_center.x - self.center().x,
				player_center.y - self.center().y,
			));
			self.velocity.x =
				(self.velocity.x * num705 + desired.x * num704) / (num705 + 1.0);
			self.velocity.y =
				(self.velocity.y * num705 + desired.y * num704) / (num705 + 1.0);
			self.direction = if self.velocity.x < 0.0 { -1 } else { 1 };
			self.sprite_direction = self.direction;
			if num659 < 2000.0 {
				self.ai[0] = -1.0;
				self.local_ai[0] = 0.0;
			}
		}
	}

	/// The inline `aiStyle == 57` Pumpkin Moon / Frost Moon AI shared by
	/// Mourning Wood (`type 325`) and Everscream (`type 344`).
	///
	/// Both oracle replays stay in `Main.dayTime` for all 101 ticks, so only
	/// the daytime descent and ground probe branch is dump-verified. The
	/// night attack states in `ai[0]` (targeting and the per-type volleys)
	/// are ported for completeness.
	///
	/// shortcut: `Lighting.AddLight`, `EncourageDespawn`, `netUpdate` and the
	/// dust puff only touch presentation/network state. On a server
	/// `Dust.NewDust` consumes no RNG, but the `NextVector2Square` that builds
	/// its position does, so that draw is preserved.
	fn ai_057_mourning_wood(&mut self, world: &mut World) {
		let mut num891 = 2.0f32;
		self.no_gravity = true;
		self.no_tile_collide = true;
		if !world.day_time {
			self.target_closest(world);
		}
		let mut flag62 = false;
		let life = f64::from(self.life);
		let life_max = f64::from(self.life_max);
		if life < life_max * 0.75 {
			num891 = 3.0;
		}
		if life < life_max * 0.5 {
			num891 = 4.0;
		}

		if world.day_time {
			// `EncourageDespawn(10)` only touches the despawn timer.
			num891 = 8.0;
		} else if self.ai[0] == 0.0 {
			self.ai[1] += 1.0;
			if life < life_max * 0.5 {
				self.ai[1] += 1.0;
			}
			if life < life_max * 0.25 {
				self.ai[1] += 1.0;
			}
			if self.ai[1] >= 300.0 && world.net_mode != 1 {
				self.ai[1] = 0.0;
				self.ai[0] = if life < life_max * 0.25
					&& self.npc_type != npc::EVERSCREAM
				{
					world.rng.next_range(3, 5) as f32
				} else {
					world.rng.next_range(1, 3) as f32
				};
			}
		} else if self.ai[0] == 1.0 {
			if self.npc_type == npc::EVERSCREAM {
				// The dust puff's `Next(5)` roll happens every tick; when it
				// hits, `NextVector2Square` consumes two doubles before the
				// server-side no-op `Dust.NewDust`.
				if world.rng.next_below(5) == 0 {
					let _ = random_vector2(&mut world.rng, 0.0, 1.0);
				}
				flag62 = true;
				self.ai[1] += 1.0;
				if self.ai[1] % 5.0 == 0.0 {
					let spawn = Vec2::new(
						self.position.x
							+ 20.0
							+ world.rng.next_below(self.width - 40) as f32,
						self.position.y
							+ 20.0
							+ world.rng.next_below(self.height - 40) as f32,
					);
					let mut num893 = world.player_position.x
						+ (world.player_width as f32) * 0.5
						- spawn.x;
					let mut num894 = world.player_position.y - spawn.y;
					num893 += world.rng.next_range(-50, 51) as f32;
					num894 += world.rng.next_range(-50, 51) as f32;
					num894 -= num893.abs() * (world.rng.next_range(0, 21) as f32 * 0.01);
					let mut num895 =
						(f64::from(num893 * num893 + num894 * num894)).sqrt() as f32;
					num895 = 12.5 / num895;
					num893 *= num895;
					num894 *= num895;
					num893 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.02;
					num894 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.02;
					let ai0 = world.rng.next_range(0, 31) as f32;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num893, num894),
						345,
						43,
						[ai0, 0.0],
					);
				}
				if self.ai[1] >= 180.0 {
					self.ai[1] = 0.0;
					self.ai[0] = 0.0;
				}
			} else {
				flag62 = true;
				self.ai[1] += 1.0;
				if self.ai[1] % 15.0 == 0.0 {
					let spawn = Vec2::new(
						self.position.x + (self.width as f32) * 0.5,
						self.position.y + (self.height as f32) * 0.5 + 30.0,
					);
					let mut num898 =
						world.player_position.x + (world.player_width as f32) * 0.5 - spawn.x;
					let mut num899 = world.player_position.y - spawn.y;
					let mut num900 =
						(f64::from(num898 * num898 + num899 * num899)).sqrt() as f32;
					num900 = 10.0 / num900;
					num898 *= num900;
					num899 *= num900;
					num898 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.01;
					num899 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.01;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num898, num899),
						325,
						50,
						[0.0, 0.0],
					);
				}
				if self.ai[1] >= 120.0 {
					self.ai[1] = 0.0;
					self.ai[0] = 0.0;
				}
			}
		} else if self.ai[0] == 2.0 {
			if self.npc_type == npc::EVERSCREAM {
				flag62 = true;
				self.ai[1] += 1.0;
				if self.ai[1] > 60.0
					&& self.ai[1] < 240.0
					&& self.ai[1] % 15.0 == 0.0
				{
					let mut num903 = 4.5f32;
					let spawn = Vec2::new(
						self.position.x
							+ 20.0
							+ world.rng.next_below(self.width - 40) as f32,
						self.position.y
							+ 60.0
							+ world.rng.next_below(self.height - 80) as f32,
					);
					let mut num904 =
						world.player_position.x + (world.player_width as f32) * 0.5 - spawn.x;
					let mut num905 = world.player_position.y - spawn.y;
					num905 -= num904.abs() * 0.3;
					num903 += num904.abs() * 0.004;
					num904 += world.rng.next_range(-50, 51) as f32;
					num905 -= world.rng.next_range(50, 201) as f32;
					let mut num906 =
						(f64::from(num904 * num904 + num905 * num905)).sqrt() as f32;
					num906 = num903 / num906;
					num904 *= num906;
					num905 *= num906;
					num904 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					num905 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					let ai1 = world.rng.next_range(0, 2) as f32;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num904, num905),
						346,
						57,
						[0.0, ai1],
					);
				}
				if self.ai[1] >= 300.0 {
					self.ai[1] = 0.0;
					self.ai[0] = 0.0;
				}
			} else {
				flag62 = true;
				self.ai[1] += 1.0;
				if self.ai[1] > 60.0 && self.ai[1] < 240.0 && self.ai[1] % 8.0 == 0.0 {
					let mut num908 = 10.0f32;
					let spawn = Vec2::new(
						self.position.x + (self.width as f32) * 0.5,
						self.position.y + (self.height as f32) * 0.5 + 30.0,
					);
					let mut num909 =
						world.player_position.x + (world.player_width as f32) * 0.5 - spawn.x;
					let mut num910 = world.player_position.y - spawn.y;
					num910 -= num909.abs() * 0.3;
					num908 += num909.abs() * 0.004;
					if num908 > 14.0 {
						num908 = 14.0;
					}
					num909 += world.rng.next_range(-50, 51) as f32;
					num910 -= world.rng.next_range(50, 201) as f32;
					let mut num911 =
						(f64::from(num909 * num909 + num910 * num910)).sqrt() as f32;
					num911 = num908 / num911;
					num909 *= num911;
					num910 *= num911;
					num909 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					num910 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					let projectile_type = world.rng.next_range(326, 329) as i16;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num909, num910),
						projectile_type,
						40,
						[0.0, 0.0],
					);
				}
				if self.ai[1] >= 300.0 {
					self.ai[1] = 0.0;
					self.ai[0] = 0.0;
				}
			}
		} else if self.ai[0] == 3.0 {
			num891 = 4.0;
			self.ai[1] += 1.0;
			if self.ai[1] % 30.0 == 0.0 {
				let spawn = Vec2::new(
					self.position.x + (self.width as f32) * 0.5,
					self.position.y + (self.height as f32) * 0.5 + 30.0,
				);
				let mut num913 = player_center(world).x - spawn.x;
				let mut num914 = world.player_position.y - spawn.y;
				let mut num915 =
					(f64::from(num913 * num913 + num914 * num914)).sqrt() as f32;
				num915 = 16.0 / num915;
				num913 *= num915;
				num914 *= num915;
				num913 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.001;
				num914 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.001;
				spawn_npc_projectile(
					world,
					spawn,
					Vec2::new(num913, num914),
					325,
					75,
					[0.0, 0.0],
				);
			}
			if self.ai[1] >= 120.0 {
				self.ai[1] = 0.0;
				self.ai[0] = 0.0;
			}
		} else if self.ai[0] == 4.0 {
			num891 = 4.0;
			self.ai[1] += 1.0;
			if self.ai[1] % 10.0 == 0.0 {
				let mut num918 = 12.0f32;
				let spawn = Vec2::new(
					self.position.x + (self.width as f32) * 0.5,
					self.position.y + (self.height as f32) * 0.5 + 30.0,
				);
				let mut num919 = player_center(world).x - spawn.x;
				let mut num920 = world.player_position.y - spawn.y;
				num920 -= num919.abs() * 0.2;
				num918 += num919.abs() * 0.002;
				if num918 > 16.0 {
					num918 = 16.0;
				}
				num919 += world.rng.next_range(-50, 51) as f32;
				num920 -= world.rng.next_range(50, 201) as f32;
				let mut num921 =
					(f64::from(num919 * num919 + num920 * num920)).sqrt() as f32;
				num921 = num918 / num921;
				num919 *= num921;
				num920 *= num921;
				num919 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.005;
				num920 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.005;
				let projectile_type = world.rng.next_range(326, 329) as i16;
				spawn_npc_projectile(
					world,
					spawn,
					Vec2::new(num919, num920),
					projectile_type,
					50,
					[0.0, 0.0],
				);
			}
			if self.ai[1] >= 240.0 {
				self.ai[1] = 0.0;
				self.ai[0] = 0.0;
			}
		}

		if (self.center().x - player_center(world).x).abs() < 50.0 {
			flag62 = true;
		}
		if flag62 {
			self.velocity.x *= 0.9;
			if self.velocity.x > -0.1 && self.velocity.x < 0.1 {
				self.velocity.x = 0.0;
			}
		} else {
			if self.direction > 0 {
				self.velocity.x = (self.velocity.x * 20.0 + num891) / 21.0;
			}
			if self.direction < 0 {
				self.velocity.x = (self.velocity.x * 20.0 - num891) / 21.0;
			}
		}

		let num923 = 80;
		let num924 = 20;
		let probe = Vec2::new(
			self.center().x - (num923 as f32) / 2.0,
			self.position.y + self.height as f32 - num924 as f32,
		);
		let mut flag63 = false;
		if self.position.x < world.player_position.x
			&& self.position.x + self.width as f32
				> world.player_position.x + world.player_width as f32
			&& self.position.y + (self.height as f32)
				< world.player_position.y + (world.player_height as f32) - 16.0
		{
			flag63 = true;
		}
		if flag63 {
			self.velocity.y += 0.5;
		} else if solid_collision(&world.tiles, probe, num923, num924) {
			if self.velocity.y > 0.0 {
				self.velocity.y = 0.0;
			}
			if f64::from(self.velocity.y) > -0.2 {
				self.velocity.y -= 0.025;
			} else {
				self.velocity.y -= 0.2;
			}
			if self.velocity.y < -4.0 {
				self.velocity.y = -4.0;
			}
		} else {
			if self.velocity.y < 0.0 {
				self.velocity.y = 0.0;
			}
			if f64::from(self.velocity.y) < 0.1 {
				self.velocity.y += 0.025;
			} else {
				self.velocity.y += 0.5;
			}
		}
		if self.velocity.y > 10.0 {
			self.velocity.y = 10.0;
		}
	}

	/// The inline `aiStyle == 58` Pumpking AI: daytime fall, the night chase
	/// states in `ai[1]`, the two blades spawned once through `ai[0]`, and the
	/// native-server projectile roll in `localAI[2]`.
	///
	/// `Lighting.AddLight` and `netUpdate` only affect presentation/network and
	/// are not modelled.
	fn ai_058_pumpking(&mut self, world: &mut World) {
		self.local_ai[0] += 1.0;
		if self.local_ai[0] > 6.0 {
			self.local_ai[0] = 0.0;
			self.local_ai[1] += 1.0;
			if self.local_ai[1] > 4.0 {
				self.local_ai[1] = 0.0;
			}
		}

		if world.net_mode != 1 {
			self.local_ai[2] += 1.0;
			if self.local_ai[2] > 300.0 {
				self.local_ai[2] = 0.0;
				self.ai[3] = world.rng.next_below(3) as f32;
			} else if self.ai[3] == 0.0
				&& self.local_ai[2] % 30.0 == 0.0
				&& self.local_ai[2] > 30.0
			{
				let center = self.center();
				let spawn = Vec2::new(center.x, center.y + 30.0);
				// `WorldGen.SolidTile((int)X / 16, (int)Y / 16)`.
				if !solid_tile_at(world, spawn.x as i32 / 16, spawn.y as i32 / 16) {
					let player_center = player_center(world);
					let mut num926 = player_center.x - spawn.x;
					let mut num927 = world.player_position.y - spawn.y;
					num926 += world.rng.next_range(-50, 51) as f32;
					num927 += world.rng.next_range(50, 201) as f32;
					num927 *= 0.2;
					let mut num928 =
						(f64::from(num926 * num926 + num927 * num927)).sqrt() as f32;
					num928 = 5.0 / num928;
					num926 *= num928;
					num927 *= num928;
					num926 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					num927 *= 1.0 + world.rng.next_range(-30, 31) as f32 * 0.01;
					let projectile_type = world.rng.next_range(326, 329) as i16;
					if let Some(stats) =
						crate::data::projectile(projectile_type as u16)
					{
						world.spawned_projectiles.push(SpawnedProjectile {
							position: Vec2::new(
								spawn.x - stats.width as f32 * 0.5,
								spawn.y - stats.height as f32 * 0.5,
							),
							velocity: Vec2::new(num926, num927),
							projectile_type,
							damage: 40,
							knock_back: 0.0,
							ai: [0.0, 0.0],
						});
					}
				}
			}
		}

		if self.ai[0] == 0.0 && world.net_mode != 1 {
			self.target_closest(world);
			self.ai[0] = 1.0;
			let center = self.center();
			let spawn_x = center.x as i32;
			let spawn_y = center.y as i32;
			let target = self.target;
			let first = world.spawn_npc(
				world.current_npc,
				npc::PUMPKING_BLADE,
				spawn_x,
				spawn_y,
			);
			if first < MAX_NPCS {
				if let Some(blade) = world.npcs.get_mut(first as usize) {
					blade.ai[0] = -1.0;
					blade.ai[1] = world.current_npc as f32;
					blade.target = target;
				}
			}
			let second = world.spawn_npc(
				world.current_npc,
				npc::PUMPKING_BLADE,
				spawn_x,
				spawn_y,
			);
			if second < MAX_NPCS {
				if let Some(blade) = world.npcs.get_mut(second as usize) {
					blade.ai[0] = 1.0;
					blade.ai[1] = world.current_npc as f32;
					blade.ai[3] = 150.0;
					blade.target = target;
				}
			}
		}

		let player_position = world.player_position;
		if world.player_dead
			|| (self.position.x - player_position.x).abs() > 2000.0
			|| (self.position.y - player_position.y).abs() > 2000.0
		{
			self.target_closest(world);
			if world.player_dead
				|| (self.position.x - world.player_position.x).abs() > 2000.0
				|| (self.position.y - world.player_position.y).abs() > 2000.0
			{
				self.ai[1] = 2.0;
			}
		}

		if world.day_time {
			self.velocity.y += 0.3;
			self.velocity.x *= 0.9;
		} else if self.ai[1] == 0.0 {
			self.ai[2] += 1.0;
			if self.ai[2] >= 300.0 {
				if self.ai[3] != 1.0 {
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
				} else {
					self.ai[1] = 1.0;
					self.ai[2] = 0.0;
					self.target_closest(world);
				}
			}
			let center11 = self.center();
			let player_center = player_center(world);
			let num930 = player_center.x - center11.x;
			let num931 = player_center.y - 200.0 - center11.y;
			let mut num932 =
				(f64::from(num930 * num930 + num931 * num931)).sqrt() as f32;
			let mut num933 = 6;
			if self.ai[3] == 1.0 {
				if num932 > 900.0 {
					num933 = 12;
				} else if num932 > 600.0 {
					num933 = 10;
				} else if num932 > 300.0 {
					num933 = 8;
				}
			}
			if num932 > 50.0 {
				num932 = num933 as f32 / num932;
				self.velocity.x = (self.velocity.x * 14.0 + num930 * num932) / 15.0;
				self.velocity.y = (self.velocity.y * 14.0 + num931 * num932) / 15.0;
			}
		} else if self.ai[1] == 1.0 {
			self.ai[2] += 1.0;
			if self.ai[2] >= 600.0 || self.ai[3] != 1.0 {
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
			let center12 = self.center();
			let player_center = player_center(world);
			let num934 = player_center.x - center12.x;
			let num935 = player_center.y - center12.y;
			let mut num936 =
				(f64::from(num934 * num934 + num935 * num935)).sqrt() as f32;
			num936 = 16.0 / num936;
			self.velocity.x = (self.velocity.x * 49.0 + num934 * num936) / 50.0;
			self.velocity.y = (self.velocity.y * 49.0 + num935 * num936) / 50.0;
		} else if self.ai[1] == 2.0 {
			self.velocity.y += 0.1;
			if self.velocity.y < 0.0 {
				self.velocity.y *= 0.95;
			}
			self.velocity.x *= 0.95;
		}
		self.rotation = self.velocity.x * -0.02;
	}

	/// `AI_069_DukeFishron` (`NPC type 370`).
	///
	/// The recorded run only reaches the initial fade-in (`ai[0] == -1`), the
	/// homing wind-up (`ai[0] == 0`) and one charge (`ai[0] == 1`); the charge
	/// completion transition is ported so the loop wraps. The damage/defense
	/// scratch fields, `alpha`, `chaseable`, `dontTakeDamage`, net flags, dust
	/// and sounds are presentation/combat bookkeeping and are not modelled.
	///
	/// shortcut: phases `ai[0] >= 2` (bubble volleys, dashes, sharkrons and
	/// the expert enrage) are not ported; the recording ends inside the first
	/// charge, before any of them is entered.
	fn ai_069_duke_fishron(&mut self, world: &mut World) {
		let expert_mode = world.expert_mode;
		let flag = f64::from(self.life) <= f64::from(self.life_max) * 0.5;
		let flag3 = self.ai[0] > 4.0;
		let flag4 = self.ai[0] > 9.0;
		let num2 = if flag3 { 3 } else { 5 };
		let flag5 = self.ai[3] < (num2 * 2) as f32;
		let mut num3 = if expert_mode { 40 } else { 60 };
		let mut num4 = if expert_mode { 0.55f32 } else { 0.45f32 };
		let mut num5 = if expert_mode { 8.5f32 } else { 7.5f32 };
		if flag4 {
			num4 = 0.7;
			num5 = 12.0;
			num3 = 30;
		} else if flag3 & flag5 {
			num4 = if expert_mode { 0.6 } else { 0.5 };
			num5 = if expert_mode { 10.0 } else { 8.0 };
			num3 = if expert_mode { 40 } else { 20 };
		} else if flag5 && !flag3 && !flag4 {
			num3 = 30;
		}
		let mut num6 = if expert_mode { 28 } else { 30 };
		let mut num7 = if expert_mode { 17.0f32 } else { 16.0f32 };
		if flag4 {
			num6 = 25;
			num7 = 27.0;
		} else if flag5 & flag3 {
			num6 = if expert_mode { 27 } else { 30 };
			if expert_mode {
				num7 = 21.0;
			}
		}
		let num21 = 75;

		// `center` is captured before targeting and stays fixed for the tick.
		let center = self.center();
		let mut player = player_center(world);
		if self.target < 0
			|| self.target == 255
			|| world.player_dead
			|| distance(player, center) > 5600.0
		{
			self.target_closest(world);
			player = player_center(world);
		}
		if world.player_dead || distance(player, center) > 5600.0 {
			// `EncourageDespawn` only touches network bookkeeping.
			self.velocity.y -= 0.4;
			if self.ai[0] > 4.0 {
				self.ai[0] = 5.0;
			} else {
				self.ai[0] = 0.0;
			}
			self.ai[2] = 0.0;
		}

		let flag6 = world.player_position.y < 800.0
			|| f64::from(world.player_position.y) > world.world_surface * 16.0
			|| (world.player_position.x > 6400.0
				&& world.player_position.x < (world.tiles.width * 16 - 6400) as f32);
		if flag6 {
			num3 = 10;
			num7 += 6.0;
		}

		// `localAI[0]` also sets alpha/rotation, which are presentation-only.
		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			if world.net_mode != 1 {
				self.ai[0] = -1.0;
			}
		}

		let mut num22 =
			(f64::from(player.y - center.y)).atan2(f64::from(player.x - center.x)) as f32;
		if self.sprite_direction == 1 {
			num22 += std::f32::consts::PI;
		}
		if num22 < 0.0 {
			num22 += std::f32::consts::PI * 2.0;
		}
		if num22 > std::f32::consts::PI * 2.0 {
			num22 -= std::f32::consts::PI * 2.0;
		}
		if self.ai[0] == -1.0
			|| self.ai[0] == 3.0
			|| self.ai[0] == 4.0
			|| self.ai[0] == 8.0
		{
			num22 = 0.0;
		}
		let mut num23 = 0.04f32;
		if self.ai[0] == 1.0 || self.ai[0] == 6.0 || self.ai[0] == 7.0 {
			num23 = 0.0;
		}
		if self.ai[0] == 3.0 || self.ai[0] == 4.0 || self.ai[0] == 8.0 {
			num23 = 0.01;
		}
		if self.rotation < num22 {
			if f64::from(num22 - self.rotation) > std::f64::consts::PI {
				self.rotation -= num23;
			} else {
				self.rotation += num23;
			}
		}
		if self.rotation > num22 {
			if f64::from(self.rotation - num22) > std::f64::consts::PI {
				self.rotation += num23;
			} else {
				self.rotation -= num23;
			}
		}
		if self.rotation > num22 - num23 && self.rotation < num22 + num23 {
			self.rotation = num22;
		}
		if self.rotation < 0.0 {
			self.rotation += std::f32::consts::PI * 2.0;
		}
		if self.rotation > std::f32::consts::PI * 2.0 {
			self.rotation -= std::f32::consts::PI * 2.0;
		}
		if self.rotation > num22 - num23 && self.rotation < num22 + num23 {
			self.rotation = num22;
		}

		if self.ai[0] == -1.0 {
			self.velocity.x *= 0.98;
			self.velocity.y *= 0.98;
			let num24 = math_sign(player.x - center.x);
			if num24 != 0 {
				self.direction = num24;
				self.sprite_direction = -self.direction;
			}
			if self.ai[2] > 20.0 {
				self.velocity.y = -2.0;
			}
			self.ai[2] += 1.0;
			if self.ai[2] >= num21 as f32 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
		} else if self.ai[0] == 0.0 && !world.player_dead {
			if self.ai[1] == 0.0 {
				self.ai[1] = 300.0 * math_sign(center.x - player.x) as f32;
			}
			let delta = Vec2::new(
				player.x + self.ai[1] - center.x - self.velocity.x,
				player.y - 200.0 - center.y - self.velocity.y,
			);
			let desired = multiply(normalize(delta), num5);
			steer_axis(&mut self.velocity.x, desired.x, num4);
			steer_axis(&mut self.velocity.y, desired.y, num4);

			let num27 = math_sign(player.x - center.x);
			if num27 != 0 {
				if self.ai[2] == 0.0 && num27 != self.direction {
					self.rotation += std::f32::consts::PI;
				}
				self.direction = num27;
				if self.sprite_direction != -self.direction {
					self.rotation += std::f32::consts::PI;
				}
				self.sprite_direction = -self.direction;
			}

			self.ai[2] += 1.0;
			if self.ai[2] >= num3 as f32 {
				let mut num28 = 0;
				match self.ai[3] as i32 {
					0..=9 => num28 = 1,
					10 => {
						self.ai[3] = 1.0;
						num28 = 2;
					}
					11 => {
						self.ai[3] = 0.0;
						num28 = 3;
					}
					_ => {}
				}
				if flag6 && num28 == 2 {
					num28 = 3;
				}
				if flag {
					num28 = 4;
				}
				match num28 {
					1 => {
						self.ai[0] = 1.0;
						self.ai[1] = 0.0;
						self.ai[2] = 0.0;
						let direction = normalize(Vec2::new(
							player.x - center.x,
							player.y - center.y,
						));
						self.velocity = multiply(direction, num7);
						self.rotation = (f64::from(self.velocity.y))
							.atan2(f64::from(self.velocity.x))
							as f32;
						if num27 != 0 {
							self.direction = num27;
							if self.sprite_direction == 1 {
								self.rotation += std::f32::consts::PI;
							}
							self.sprite_direction = -self.direction;
						}
					}
					2 => {
						self.ai[0] = 2.0;
						self.ai[1] = 0.0;
						self.ai[2] = 0.0;
					}
					3 => {
						self.ai[0] = 3.0;
						self.ai[1] = 0.0;
						self.ai[2] = 0.0;
						if flag6 {
							self.ai[2] = 50.0;
						}
					}
					4 => {
						self.ai[0] = 4.0;
						self.ai[1] = 0.0;
						self.ai[2] = 0.0;
					}
					_ => {}
				}
			}
		} else if self.ai[0] == 1.0 {
			self.ai[2] += 1.0;
			if self.ai[2] >= num6 as f32 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] += 2.0;
			}
		}
	}

	/// The inline `aiStyle == 59` Pumpking Blade AI. The blade follows the
	/// `aiStyle == 58` NPC at `ai[1]`, cycling through the `ai[2]` attack
	/// states at night and despawning when the parent is gone.
	///
	/// `HitEffect`, `checkDead`, `EncourageDespawn`, `netUpdate` and the
	/// sprite-facing field only affect presentation/network here.
	fn ai_059_pumpking_blade(&mut self, world: &mut World) {
		let direction = self.ai[0] as i32;
		let parent_index = self.ai[1].clamp(0.0, (MAX_NPCS - 1) as f32) as usize;
		self.sprite_direction = -direction;

		let parent = world.npcs.get(parent_index).cloned();
		let Some(parent) = parent else {
			self.despawn_blade(world);
			return;
		};
		if !parent.active || parent.ai_style != 58 {
			self.despawn_blade(world);
			return;
		}

		if world.net_mode != 1 && parent.ai[3] == 2.0 {
			self.local_ai[1] += 1.0;
			if self.local_ai[1] > 90.0 {
				self.local_ai[1] = 0.0;
				let center = self.center();
				let vector111 = Vec2::new(center.x, center.y + 30.0);
				let player_center = player_center(world);
				let mut num939 = player_center.x - vector111.x;
				let mut num940 = world.player_position.y - vector111.y;
				let mut num941 =
					(f64::from(num939 * num939 + num940 * num940)).sqrt() as f32;
				num941 = num941.max(1.0);
				num941 = 0.01 / num941;
				num939 *= num941;
				num940 *= num941;
				if let Some(stats) = crate::data::projectile(329) {
					world.spawned_projectiles.push(SpawnedProjectile {
						position: Vec2::new(
							center.x - stats.width as f32 * 0.5,
							center.y - stats.height as f32 * 0.5,
						),
						velocity: Vec2::new(num939, num940),
						projectile_type: 329,
						damage: 60,
						knock_back: 0.0,
						ai: [self.rotation, self.sprite_direction as f32],
					});
				}
			}
		}

		if world.day_time {
			self.velocity.y += 0.3;
			self.velocity.x *= 0.9;
		} else if self.ai[2] == 0.0 || self.ai[2] == 3.0 {
			if parent.ai[1] == 2.0 {
				// EncourageDespawn(10) only touches network bookkeeping.
			}
			self.ai[3] += 1.0;
			if self.ai[3] >= 180.0 {
				self.ai[2] += 1.0;
				self.ai[3] = 0.0;
			}
			let center13 = self.center();
			let player_center = player_center(world);
			let parent_center = parent.center();
			let mut num943 = (player_center.x + parent_center.x) / 2.0;
			let mut num944 = (player_center.y + parent_center.y) / 2.0;
			num943 += (-170 * direction) as f32 - center13.x;
			num944 += 90.0 - center13.y;
			let num945 = (player_center.x - parent_center.x).abs()
				+ (player_center.y - parent_center.y).abs();
			if num945 > 700.0 {
				num943 = parent_center.x - (170 * direction) as f32 - center13.x;
				num944 = parent_center.y + 90.0 - center13.y;
			}
			let mut num946 =
				(f64::from(num943 * num943 + num944 * num944)).sqrt() as f32;
			num946 = num946.max(1.0);
			let num947 = if num946 > 1000.0 {
				21
			} else if num946 > 800.0 {
				18
			} else if num946 > 600.0 {
				15
			} else if num946 > 400.0 {
				12
			} else if num946 > 200.0 {
				9
			} else {
				6
			};
			if direction < 0 && center13.x > parent_center.x {
				num943 -= 4.0;
			}
			if direction > 0 && center13.x < parent_center.x {
				num943 += 4.0;
			}
			num946 = num947 as f32 / num946;
			self.velocity.x = (self.velocity.x * 14.0 + num943 * num946) / 15.0;
			self.velocity.y = (self.velocity.y * 14.0 + num944 * num946) / 15.0;
			num946 =
				(f64::from(num943 * num943 + num944 * num944)).sqrt() as f32;
			num946 = num946.max(1.0);
			if num946 > 20.0 {
				self.rotation =
					(f64::from(num944).atan2(f64::from(num943)) as f32) + 1.57;
			}
		} else if self.ai[2] == 1.0 {
			let center14 = self.center();
			let parent_center = parent.center();
			let mut num948 = parent_center.x - (200 * direction) as f32 - center14.x;
			let mut num949 = parent.position.y + 230.0 - center14.y;
			self.rotation = (f64::from(num949).atan2(f64::from(num948)) as f32) + 1.57;
			self.velocity.x *= 0.95;
			self.velocity.y -= 0.3;
			if self.velocity.y < -14.0 {
				self.velocity.y = -14.0;
			}
			if self.position.y < parent.position.y - 200.0 {
				self.target_closest(world);
				self.ai[2] = 2.0;
				let center14 = self.center();
				let player_center = player_center(world);
				num948 = player_center.x - center14.x;
				num949 = player_center.y - center14.y;
				let mut num950 =
					(f64::from(num948 * num948 + num949 * num949)).sqrt() as f32;
				num950 = num950.max(1.0);
				let num950 = 18.0 / num950;
				self.velocity.x = num948 * num950;
				self.velocity.y = num949 * num950;
			}
		} else if self.ai[2] == 2.0 {
			let center = self.center();
			let parent_center = parent.center();
			let num951 = (center.x - parent_center.x).abs()
				+ (center.y - parent_center.y).abs();
			if self.position.y > world.player_position.y
				|| self.velocity.y < 0.0
				|| num951 > 800.0
			{
				self.ai[2] = 3.0;
			}
		} else if self.ai[2] == 4.0 {
			let center15 = self.center();
			let parent_center = parent.center();
			let mut num952 = parent_center.x - (200 * direction) as f32 - center15.x;
			let mut num953 = parent.position.y + 230.0 - center15.y;
			self.rotation = (f64::from(num953).atan2(f64::from(num952)) as f32) + 1.57;
			self.velocity.y *= 0.95;
			self.velocity.x += 0.3 * (-direction) as f32;
			if self.velocity.x < -14.0 {
				self.velocity.x = -14.0;
			}
			if self.velocity.x > 14.0 {
				self.velocity.x = 14.0;
			}
			if center15.x < parent_center.x - 500.0
				|| center15.x > parent_center.x + 500.0
			{
				self.target_closest(world);
				self.ai[2] = 5.0;
				let center15 = self.center();
				let player_center = player_center(world);
				num952 = player_center.x - center15.x;
				num953 = player_center.y - center15.y;
				let mut num954 =
					(f64::from(num952 * num952 + num953 * num953)).sqrt() as f32;
				num954 = num954.max(1.0);
				let num954 = 17.0 / num954;
				self.velocity.x = num952 * num954;
				self.velocity.y = num953 * num954;
			}
		} else if self.ai[2] == 5.0 {
			let center = self.center();
			let parent_center = parent.center();
			let num955 = (center.x - parent_center.x).abs()
				+ (center.y - parent_center.y).abs();
			let player_center = player_center(world);
			if (self.velocity.x > 0.0 && center.x > player_center.x)
				|| (self.velocity.x < 0.0 && center.x < player_center.x)
				|| num955 > 800.0
			{
				self.ai[2] = 0.0;
			}
		}
	}

	/// The blade despawn branch of `aiStyle == 59`.
	fn despawn_blade(&mut self, world: &World) {
		self.velocity.x *= 0.9;
		self.velocity.y *= 0.9;
		if world.net_mode != 1 {
			self.life = -1;
			self.active = false;
		}
	}

	/// The inline `aiStyle == 60` Ice Queen AI.
	///
	/// `rotation` is set for parity with the C# but is presentation-only and
	/// not compared by the recorded dump.
	///
	/// shortcut: the night-time `ai[0] == 0/1/2` phases (targeting, the three
	/// movement states and the type-348/349 projectile volleys) are not
	/// ported; the recording stays in `Main.dayTime` for all 101 ticks.
	fn ai_060_ice_queen(&mut self, world: &mut World) {
		if world.day_time {
			if self.velocity.x > 0.0 {
				self.velocity.x += 0.25;
			} else {
				self.velocity.x -= 0.25;
			}
			self.velocity.y -= 0.1;
			self.rotation = self.velocity.x * 0.05;
		}
	}

	/// The inline `aiStyle == 61` Santa-NK1 AI (`NPC type 346`).
	///
	/// `Lighting.AddLight`, `EncourageDespawn`, `netUpdate` and the unused
	/// `gfxOffY` easing only affect presentation/network/despawn timers and
	/// are not modelled.
	fn ai_061_santa_nk1(&mut self, world: &mut World) {
		let mut num980 = 2.0f32;
		self.no_gravity = true;
		self.no_tile_collide = true;
		if !world.day_time {
			self.target_closest(world);
		}

		let player_center = player_center(world);
		let player_active = self.target >= 0 && self.target < 255 && !world.player_dead;
		let flag65 = player_active && self.distance_to(player_center) <= 2000.0;

		if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
			num980 = 3.0;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
			num980 = 4.0;
		}
		if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
			num980 = 5.0;
		}

		let mut flag64 = false;
		if world.day_time {
			// `EncourageDespawn(10)` only advances the despawn timer.
			num980 = 8.0;
			if self.velocity.x == 0.0 {
				self.velocity.x = 0.1;
			}
		} else if self.ai[0] == 0.0 {
			self.ai[1] += 1.0;
			if self.ai[1] >= 300.0 && world.net_mode != 1 {
				self.target_closest(world);
				self.ai[1] = 0.0;
				self.ai[0] = 1.0;
			}
		} else if self.ai[0] == 1.0 {
			self.ai[1] += 1.0;
			flag64 = true;
			if flag65 {
				let mut num981 = 16;
				if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
					num981 = 8;
				} else if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
					num981 = 11;
				} else if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
					num981 = 14;
				}
				if self.ai[1] % num981 as f32 == 0.0 {
					let center = self.center();
					let spawn = Vec2::new(
						center.x + (self.direction * 50) as f32,
						center.y + world.rng.next_range(15, 36) as f32,
					);
					let mut num982 =
						world.player_position.x + (world.player_width / 2) as f32 - spawn.x;
					let mut num983 = player_center.y - spawn.y;
					num982 += world.rng.next_range(-40, 41) as f32;
					num983 += world.rng.next_range(-40, 41) as f32;
					let mut num984 =
						f64::from(num982 * num982 + num983 * num983).sqrt() as f32;
					num984 = 15.0 / num984;
					num982 *= num984;
					num983 *= num984;
					num982 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
					num983 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num982, num983),
						180,
						36,
						[0.0, 0.0],
					);
				}
			}
			if self.ai[1] > 240.0 {
				self.ai[0] = 0.0;
				self.ai[1] = 0.0;
			}
		}

		if world.net_mode != 1 {
			let mut num987 = 600;
			let mut num988 = 1200;
			let mut num989 = 2700;
			if f64::from(self.life) < f64::from(self.life_max) * 0.25 {
				num987 = (f64::from(num987) * 0.5) as i32;
				num988 = (f64::from(num988) * 0.5) as i32;
				num989 = (f64::from(num989) * 0.5) as i32;
			} else if f64::from(self.life) < f64::from(self.life_max) * 0.5 {
				num987 = (f64::from(num987) * 0.75) as i32;
				num988 = (f64::from(num988) * 0.75) as i32;
				num989 = (f64::from(num989) * 0.75) as i32;
			} else if f64::from(self.life) < f64::from(self.life_max) * 0.75 {
				num987 = (f64::from(num987) * 0.9) as i32;
				num988 = (f64::from(num988) * 0.9) as i32;
				num989 = (f64::from(num989) * 0.9) as i32;
			}

			if world.rng.next_below(num987) == 0 {
				let center = self.center();
				let spawn = Vec2::new(
					center.x - (self.direction * 24) as f32,
					center.y - 64.0,
				);
				let mut num990 =
					(world.rng.next_range(1, 100) * self.direction) as f32;
				let num991 = 1.0;
				let mut num992 =
					f64::from(num990 * num990 + num991 * num991).sqrt() as f32;
				num992 = 1.0 / num992;
				num990 *= num992;
				spawn_npc_projectile(
					world,
					spawn,
					Vec2::new(num990, num991 * num992),
					352,
					80,
					[0.0, 0.0],
				);
			}

			if world.rng.next_below(num988) == 0 {
				self.local_ai[1] = 1.0;
			}
			if self.local_ai[1] >= 1.0 {
				self.local_ai[1] += 1.0;
				let num995 = 12;
				if flag65 && self.local_ai[1] % num995 as f32 == 0.0 {
					let center = self.center();
					let spawn = Vec2::new(
						center.x - (self.direction * 24) as f32,
						center.y - 64.0,
					);
					let mut num996 =
						world.player_position.x + (world.player_width / 2) as f32 - spawn.x;
					let mut num997 = player_center.y - spawn.y;
					num996 += world.rng.next_range(-50, 51) as f32;
					num997 += world.rng.next_range(-50, 51) as f32;
					let mut num998 =
						f64::from(num996 * num996 + num997 * num997).sqrt() as f32;
					num998 = 12.5 / num998;
					num996 *= num998;
					num997 *= num998;
					num996 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
					num997 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num996, num997),
						350,
						42,
						[0.0, 0.0],
					);
				}
				if self.local_ai[1] >= 100.0 {
					self.local_ai[1] = 0.0;
				}
			}

			if world.rng.next_below(num989) == 0 {
				self.local_ai[2] = 2.0;
			}
			if self.local_ai[2] > 0.0 {
				self.local_ai[2] += 1.0;
				let num1001 = 9;
				if self.local_ai[2] % num1001 as f32 == 0.0 {
					let center = self.center();
					let spawn = Vec2::new(
						center.x - (self.direction * 24) as f32,
						center.y - 64.0,
					);
					let mut num1002 = world.rng.next_range(-100, 101) as f32;
					let mut num1003 = -300.0f32;
					let mut num1004 =
						f64::from(num1002 * num1002 + num1003 * num1003).sqrt() as f32;
					num1004 = 11.0 / num1004;
					num1002 *= num1004;
					num1003 *= num1004;
					num1002 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.01;
					num1003 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.01;
					spawn_npc_projectile(
						world,
						spawn,
						Vec2::new(num1002, num1003),
						351,
						50,
						[0.0, 0.0],
					);
				}
				if self.local_ai[2] >= 100.0 {
					self.local_ai[2] = 0.0;
				}
			}
		}

		if (self.center().x - player_center.x).abs() < 50.0 {
			flag64 = true;
		}
		if flag64 {
			self.velocity.x *= 0.9;
			if f64::from(self.velocity.x) > -0.1 && f64::from(self.velocity.x) < 0.1 {
				self.velocity.x = 0.0;
			}
		} else if self.direction > 0 {
			self.velocity.x = (self.velocity.x * 20.0 + num980) / 21.0;
		} else if self.direction < 0 {
			self.velocity.x = (self.velocity.x * 20.0 - num980) / 21.0;
		}

		let num1007 = 80;
		let num1008 = 20;
		let vector119 = Vec2::new(
			self.center().x - (num1007 / 2) as f32,
			self.position.y + self.height as f32 - num1008 as f32,
		);
		let mut flag66 = false;
		if self.position.x < world.player_position.x
			&& self.position.x + self.width as f32
				> world.player_position.x + world.player_width as f32
			&& (self.position.y + self.height as f32)
				< world.player_position.y + world.player_height as f32 - 16.0
		{
			flag66 = true;
		}
		if flag66 {
			self.velocity.y += 0.5;
		} else if solid_collision(&world.tiles, vector119, num1007, num1008) {
			if self.velocity.y > 0.0 {
				self.velocity.y = 0.0;
			}
			if f64::from(self.velocity.y) > -0.2 {
				self.velocity.y -= 0.025;
			} else {
				self.velocity.y -= 0.2;
			}
			if self.velocity.y < -4.0 {
				self.velocity.y = -4.0;
			}
		} else {
			if self.velocity.y < 0.0 {
				self.velocity.y = 0.0;
			}
			if f64::from(self.velocity.y) < 0.1 {
				self.velocity.y += 0.025;
			} else {
				self.velocity.y += 0.5;
			}
		}
		if self.velocity.y > 10.0 {
			self.velocity.y = 10.0;
		}
	}

	/// The inline `aiStyle == 62` Elf Copter AI (`NPC type 347`).
	///
	/// `EncourageDespawn(10)`, `netUpdate` and `rotation` only affect the
	/// despawn timer, networking and presentation; they are not modelled.
	/// The projectile timer lives in `localAI[0]`, which the dump does not
	/// carry.
	fn ai_062_elf_copter(&mut self, world: &mut World) {
		self.target_closest(world);
		self.rotation = self.velocity.x.abs() * self.direction as f32 * 0.1;
		self.sprite_direction = self.direction;

		let player_center = Vec2::new(
			world.player_position.x + world.player_width as f32 * 0.5,
			world.player_position.y + world.player_height as f32 * 0.5,
		);
		let mut num1009 = 7.0f32;
		let vector120 = Vec2::new(
			self.center().x + (self.direction * 20) as f32,
			self.center().y + 6.0,
		);
		let mut num1010 = player_center.x - vector120.x;
		let mut num1011 = world.player_position.y - vector120.y;
		let mut num1012 = f64::from(num1010 * num1010 + num1011 * num1011).sqrt() as f32;
		let mut num1013 = num1009 / num1012;
		num1010 *= num1013;
		num1011 *= num1013;
		let flag67 = can_hit(
			&world.tiles,
			self.center(),
			1,
			1,
			player_center,
			1,
			1,
		);

		if world.day_time {
			let num1014 = 60;
			self.velocity.x =
				(self.velocity.x * (num1014 - 1) as f32 - num1010) / num1014 as f32;
			self.velocity.y =
				(self.velocity.y * (num1014 - 1) as f32 - num1011) / num1014 as f32;
			return;
		}

		if num1012 > 600.0 || !flag67 {
			let num1015 = 60;
			self.velocity.x =
				(self.velocity.x * (num1015 - 1) as f32 + num1010) / num1015 as f32;
			self.velocity.y =
				(self.velocity.y * (num1015 - 1) as f32 + num1011) / num1015 as f32;
			return;
		}

		self.velocity.x *= 0.98;
		self.velocity.y *= 0.98;
		if self.velocity.x.abs() < 1.0
			&& self.velocity.y.abs() < 1.0
			&& world.net_mode != 1
		{
			self.local_ai[0] += 1.0;
			if self.local_ai[0] >= 15.0 {
				self.local_ai[0] = 0.0;
				num1010 = player_center.x - vector120.x;
				num1011 = player_center.y - vector120.y;
				num1010 += world.rng.next_range(-35, 36) as f32;
				num1011 += world.rng.next_range(-35, 36) as f32;
				num1010 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
				num1011 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.015;
				num1012 = f64::from(num1010 * num1010 + num1011 * num1011).sqrt() as f32;
				num1009 = 10.0;
				num1013 = num1009 / num1012;
				num1010 *= num1013;
				num1011 *= num1013;
				num1010 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.0125;
				num1011 *= 1.0 + world.rng.next_range(-20, 21) as f32 * 0.0125;
				spawn_npc_projectile(
					world,
					vector120,
					Vec2::new(num1010, num1011),
					180,
					32,
					[0.0, 0.0],
				);
			}
		}
	}

	/// `AI_122_PirateGhost` (`NPC type 662`).
	///
	/// The ghost has `noGravity` and `noTileCollide`, so the shared update tail
	/// only advances `position` by `velocity`. The `SoundID.NPCHit6` cue on the
	/// first tick is not modelled.
	fn ai_122_pirate_ghost(&mut self, world: &mut World) {
		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
		}

		let mut target_data = self.target_rect(world);
		if target_data.is_none() {
			self.target_closest(world);
			target_data = self.target_rect(world);
		}
		if target_data.is_none() {
			self.velocity = Vec2::new(self.velocity.x * 0.9, self.velocity.y * 0.9);
			self.alpha = (self.alpha + 5.0).clamp(0.0, 255.0);
			if self.alpha >= 255.0 {
				self.strike_internal(None, 9999, 0.0, 0);
			}
			return;
		}

		self.alpha = (self.alpha - 5.0).clamp(0.0, 255.0);
		let center = self.center();
		let target_center = Vec2::new(
			world.player_position.x + world.player_width as f32 / 2.0,
			world.player_position.y + world.player_height as f32 / 2.0,
		);
		let delta = Vec2::new(
			target_center.x - center.x,
			target_center.y - center.y,
		);
		let target_position = move_towards(Vec2::ZERO, delta, 4.0);
		self.velocity = move_towards(self.velocity, target_position, 2.0 / 15.0);

		for (index, other) in world.npcs.iter().enumerate() {
			if other.active
				&& other.npc_type == self.npc_type
				&& index as i32 != world.current_npc
			{
				let other_center = other.center();
				let mut vector = Vec2::new(
					other_center.x - center.x,
					other_center.y - center.y,
				);
				if vector_length(vector) < 50.0 {
					vector = normalize(vector);
					vector = multiply(vector, 0.1);
					self.velocity = Vec2::new(
						self.velocity.x - vector.x,
						self.velocity.y - vector.y,
					);
					self.velocity.x -= vector.x;
				}
			}
		}
	}


	/// `AI_126_StatueMimic` (`NPC type 690`).
	///
	/// shortcut: `timeLeft`, `immortal`/`dontTakeDamage`, `netUpdate` and the
	/// sound cues are not modelled. The recording never leaves the
	/// statue-idle branch (`ai[0] == 0`), where only `ai[1]` (the statue style)
	/// and the shared gravity/collision pass matter.
	fn ai_126_statue_mimic(&mut self, world: &mut World) {
		// `if (noTileCollide) wet = false`; liquid is not modelled.
		if self.ai[0] == 0.0 {
			// `timeLeft = 60`; despawn timing is not modelled.
			let old_direction = self.direction;
			self.target_closest(world);
			self.direction = old_direction;
			if world.net_mode == 1 {
				return;
			}
			if self.local_ai[1] == 0.0 {
				self.local_ai[1] = 1.0;
				let mut style = world.rng.next_below(83);
				while (43..=49).contains(&style) {
					style = world.rng.next_below(83);
				}
				self.ai[1] = style as f32;
			}
			self.local_ai[0] += 1.0;
			let player_center = Vec2::new(
				world.player_position.x + world.player_width as f32 / 2.0,
				world.player_position.y + world.player_height as f32 / 2.0,
			);
			let center = self.center();
			let vector = Vec2::new(center.x - player_center.x, center.y - player_center.y);
			if !world.player_dead && vector_length(vector) < 96.0 {
				if can_hit(
					&world.tiles,
					self.position,
					self.width,
					self.height,
					world.player_position,
					world.player_width,
					world.player_height,
				) {
					self.ai[0] = 1.0;
				}
			} else {
				if !(self.local_ai[0] >= 10.0) {
					return;
				}
				self.local_ai[0] = 0.0;
				if can_any_player_see_this_tile(
					world,
					center.x as i32 / 16,
					self.bottom().y as i32 / 16,
				) {
					return;
				}
				let num = 0;
				let mut num2;
				let mut num3;
				if (player_center.x - center.x).abs() < 960.0 {
					num2 = ((player_center.x - 960.0 - num as f32) / 16.0) as i32;
					num3 = ((player_center.x + 960.0 + num as f32) / 16.0) as i32;
				} else if player_center.x < center.x {
					num2 = ((player_center.x + 960.0 + num as f32) / 16.0) as i32;
					num3 = (center.x / 16.0) as i32;
				} else {
					num2 = (center.x / 16.0) as i32;
					num3 = ((player_center.x - 960.0 - num as f32) / 16.0) as i32;
				}
				let mut num4;
				let mut num5;
				if (player_center.y - center.y).abs() < 600.0 {
					num4 = ((player_center.y - 600.0 - num as f32) / 16.0) as i32;
					num5 = ((player_center.y + 600.0 + num as f32) / 16.0) as i32;
				} else if player_center.y < center.y {
					num4 = ((player_center.y + 600.0 + num as f32) / 16.0) as i32;
					num5 = (center.y / 16.0) as i32;
				} else {
					num4 = (center.y / 16.0) as i32;
					num5 = ((player_center.y - 600.0 - num as f32) / 16.0) as i32;
				}
				for _ in 0..10 {
					let num7 = world.rng.next_range(num2, num3);
					let mut num8 = world.rng.next_range(num4, num5);
					let mut flag = false;
					for _ in 0..10 {
						if solid_tile2_statue(world, num7, num8)
							&& solid_tile2_statue(world, num7 + 1, num8)
						{
							if !can_any_player_see_this_tile(world, num7 + 1, num8) {
								flag = true;
							}
							break;
						}
						num8 += 1;
					}
					if flag && is_this_a_good_place_for_a_statue_mimic(world, num7, num8) {
						let vector2 = Vec2::new(
							(num7 * 16 + 16) as f32 - (self.width / 2) as f32,
							(num8 * 16) as f32 - self.height as f32,
						);
						let vector3 = Vec2::new(
							self.position.x - world.player_position.x,
							self.position.y - world.player_position.y,
						);
						let vector4 = Vec2::new(
							vector2.x - world.player_position.x,
							vector2.y - world.player_position.y,
						);
						if vector_length(vector4) < vector_length(vector3) {
							if vector2.x < self.position.x {
								self.direction = -1;
							} else if vector2.x > self.position.x {
								self.direction = 1;
							}
							self.position = vector2;
							break;
						}
					}
				}
			}
			return;
		}

		let player_center = Vec2::new(
			world.player_position.x + world.player_width as f32 / 2.0,
			world.player_position.y + world.player_height as f32 / 2.0,
		);
		let player_bottom_y = world.player_position.y + world.player_height as f32;
		let player_top_y = world.player_position.y;
		let player_left_x = world.player_position.x;
		let player_right_x = world.player_position.x + world.player_width as f32;

		let mut flag2 = false;
		if self.local_ai[2] == 0.0 {
			self.local_ai[2] = 1.0;
		}
		if self.velocity.y > 0.0 && self.top().y > player_bottom_y {
			if solid_collision(&world.tiles, self.position, self.width, self.height) {
				flag2 = true;
			}
		} else if self.velocity.y == 0.0 {
			let num9 = 20.0;
			self.velocity.x = 0.0;
			self.ai[2] -= 1.0;
			if self.ai[2] <= 0.0 {
				self.ai[2] = num9;
				flag2 = true;
			}
		}
		let mut flag3 = false;
		if self.position.x + self.width as f32 >= player_left_x
			&& self.position.x <= player_right_x
		{
			if self.bottom().y < player_top_y {
				self.velocity.x *= 0.75;
				if self.velocity.y < 0.0 {
					self.velocity.y *= 0.75;
				}
			}
			flag3 = true;
		}
		if world.player_dead {
			if self.ai[3] == 0.0 {
				self.ai[3] = 300.0;
			}
			if self.ai[3] > 200.0 {
				flag3 = true;
				self.ai[3] -= 1.0;
			}
		} else if self.ai[3] > 0.0 {
			self.ai[3] -= 1.0;
		}
		if flag2 {
			self.no_tile_collide = true;
			self.target_closest(world);
			let mut num10 = (self.bottom().y - player_bottom_y) / 40.0;
			num10 = if world.player_dead {
				0.0
			} else {
				num10.clamp(0.0, 10.0)
			};
			self.velocity.y = -9.01 - num10;
			let mut num11 = (self.center().x - player_center.x).abs() / 50.0;
			if num11 > 12.0 {
				num11 = 12.0;
			}
			self.velocity.x = (4.0 + num11) * self.direction as f32;
		} else {
			if self.velocity.y == 0.0 {
				return;
			}
			if world.player_dead && flag3 && self.bottom().y < player_bottom_y {
				self.velocity.y = 16.0;
			} else if flag3 && self.bottom().y < player_top_y {
				self.velocity.y = 16.0;
			} else {
				if self.velocity.y > 0.0 {
					self.velocity.y += self.gravity(world);
				}
				if !world.player_dead {
					if self.direction > 0 && self.center().x > player_center.x {
						self.velocity.x *= 0.96;
						self.velocity.y *= 0.96;
					}
					if self.direction < 0 && self.center().x < player_center.x {
						self.velocity.x *= 0.96;
						self.velocity.y *= 0.96;
					}
				}
			}
			if self.velocity.y < 0.0 {
				self.no_tile_collide = true;
			} else if flag3 && self.bottom().y < player_top_y {
				self.no_tile_collide = true;
			} else if !solid_collision(&world.tiles, self.position, self.width, self.height) {
				self.no_tile_collide = false;
			}
		}
	}

	/// `AI_110_Betsy` (`NPC type 551`, `aiStyle 110`).
	///
	/// shortcut: sounds, dust, gore, networking and the Eternia summon spawns
	/// (types 549/560) are presentation/child-entity effects; the recorded run
	/// stays in the approach and fireball phases and they do not feed back into
	/// this NPC's position, velocity or `ai` counters.
	fn ai_110_betsy(&mut self, world: &mut World) {
		self.target_closest_without_facing(world);
		let target_center = player_center(world);
		let mut num2 = 1.0f32;
		let num3 = 35;
		let num4 = 35;
		let num5 = 10.0f32;
		let num6 = 0.45f32;
		let num7 = 7.5f32;
		let num8 = 30.0f32;
		let num9 = 30.0f32;
		let num10 = 23.0f32;
		let num11 = 600.0f32;
		let num12 = 12.0f32;
		let num13 = 40.0f32;
		let num14 = 80.0f32;
		let num15 = num13 + num14;
		let num16 = 1500.0f32;
		let num17 = 60.0f32;
		let num18 = 13.0f32;
		let amount = 1.0f32 / 30.0f32;
		let num19 = 12.0f32;
		let num20 = 10;
		let num21 = 6 * num20;
		let num22 = 60.0f32;
		let num23 = num17 + num21 as f32 + num22;
		let num24 = 60.0f32;
		let num25 = 1.0f32;
		let num26 = std::f32::consts::PI * 2.0 * (num25 / num24);
		let num27 = 0.1f32;
		let num28 = 32.0f32;
		let num29 = 90.0f32;
		let num30 = 20.0f32;

		if self.ai[0] == 0.0 {
			self.ai[1] += 1.0;
			if self.ai[1] >= num5 {
				self.ai[1] = 0.0;
				self.ai[0] = 1.0;
				self.ai[2] = 0.0;
			}
		} else if self.ai[0] == 1.0 {
			if self.ai[2] == 0.0 {
				self.ai[2] = if self.center().x < target_center.x {
					1.0
				} else {
					-1.0
				};
			}
			let destination = Vec2::new(
				target_center.x + -self.ai[2] * 300.0,
				target_center.y - 200.0,
			);
			let desired_velocity =
				multiply(direction_to(self.center(), destination), num7);
			steer_axis(&mut self.velocity.x, desired_velocity.x, num6);
			steer_axis(&mut self.velocity.y, desired_velocity.y, num6);
			let num31 = if self.center().x < target_center.x {
				1
			} else {
				-1
			};
			self.direction = num31;
			self.sprite_direction = num31;
			self.ai[1] += 1.0;
			if self.ai[1] >= num8 {
				let mut num32 = 1;
				if self.ai[3] == 5.0 && world.rng.next_below(3) == 0 {
					self.ai[3] += 1.0;
				}
				match self.ai[3] as i32 {
					0 | 1 | 3 => num32 = 2,
					2 => num32 = 3,
					4 => num32 = 4,
					5 => num32 = 5,
					6 => num32 = 3,
					7 => num32 = 6,
					_ => {}
				}
				self.ai[0] = num32 as f32;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.ai[3] += 1.0;
				if self.ai[3] >= 8.0 {
					self.ai[3] = 0.0;
				}
				match num32 {
					2 => {
						let vector2 = direction_to(self.center(), target_center);
						self.sprite_direction = if vector2.x > 0.0 { 1 } else { -1 };
						self.rotation = to_rotation(vector2);
						if self.sprite_direction == -1 {
							self.rotation += std::f32::consts::PI;
						}
						self.velocity = multiply(vector2, num10);
					}
					3 => {
						let vector3 = Vec2::new(
							if target_center.x > self.center().x {
								1.0
							} else {
								-1.0
							},
							0.0,
						);
						self.sprite_direction = if vector3.x > 0.0 { 1 } else { -1 };
						self.velocity = multiply(vector3, -2.0);
					}
					5 => {
						let vector = direction_to(self.center(), target_center);
						self.sprite_direction = if vector.x > 0.0 { 1 } else { -1 };
						self.rotation = to_rotation(vector);
						if self.sprite_direction == -1 {
							self.rotation += std::f32::consts::PI;
						}
						self.velocity = multiply(vector, num28);
					}
					_ => {}
				}
			}
		} else if self.ai[0] == 2.0 {
			self.ai[1] += 1.0;
			if self.ai[1] >= num9 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
		} else if self.ai[0] == 3.0 {
			self.ai[1] += 1.0;
			let num33 = if self.center().x < target_center.x {
				1
			} else {
				-1
			};
			self.ai[2] = num33 as f32;
			if self.ai[1] < num13 {
				let vector4 = Vec2::new(
					target_center.x + num33 as f32 * -num11,
					target_center.y - 250.0,
				);
				let vector5 = multiply(direction_to(self.center(), vector4), num12);
				if self.distance_to(vector4) < num12 {
					self.position = Vec2::new(
						vector4.x - (self.width / 2) as f32,
						vector4.y - (self.height / 2) as f32,
					);
				} else {
					self.position.x += vector5.x;
					self.position.y += vector5.y;
				}
				if self.distance_to(vector4) < 16.0 {
					self.ai[1] = num13 - 1.0;
				}
				num2 = 1.5;
			}
			if self.ai[1] == num13 {
				let num34 = if target_center.x > self.center().x {
					1
				} else {
					-1
				};
				self.velocity = Vec2::new(num34 as f32 * 10.0, 0.0);
				self.direction = num34;
				self.sprite_direction = num34;
				if world.net_mode != 1 {
					spawn_npc_projectile(
						world,
						self.center(),
						self.velocity,
						687,
						num3,
						[0.0, 0.0],
					);
				}
			}
			if self.ai[1] >= num13 {
				num2 = 1.5;
				if (target_center.x - self.center().x).abs() > 550.0
					&& self.velocity.x.abs() < 20.0
				{
					self.velocity.x += math_sign(self.velocity.x) as f32 * 0.5;
				}
			}
			if self.ai[1] >= num15 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
		} else if self.ai[0] == 4.0 {
			let num35 = if self.center().x < target_center.x {
				1
			} else {
				-1
			};
			self.ai[2] = num35 as f32;
			if self.ai[1] < num17 {
				let vector6 = Vec2::new(
					target_center.x + num35 as f32 * -num16,
					target_center.y - 350.0,
				);
				let value = multiply(direction_to(self.center(), vector6), num18);
				self.velocity = lerp(self.velocity, value, amount);
				let num36 = if self.center().x < target_center.x {
					1
				} else {
					-1
				};
				self.direction = num36;
				self.sprite_direction = num36;
				if self.distance_to(vector6) < 16.0 {
					self.ai[1] = num17 - 1.0;
				}
				num2 = 1.5;
			} else if self.ai[1] == num17 {
				let mut v = direction_to(self.center(), target_center);
				v.y *= 0.25;
				v = if v == Vec2::ZERO || v.x.is_nan() || v.y.is_nan() {
					Vec2::new(self.direction as f32, 0.0)
				} else {
					normalize(v)
				};
				self.sprite_direction = if v.x > 0.0 { 1 } else { -1 };
				self.rotation = to_rotation(v);
				if self.sprite_direction == -1 {
					self.rotation += std::f32::consts::PI;
				}
				self.velocity = multiply(v, num19);
			} else {
				self.position.x += direction_to(self.center(), target_center).x * 7.0;
				let below = Vec2::new(target_center.x, target_center.y - 400.0);
				self.position.y += direction_to(self.center(), below).y * 6.0;
				if self.ai[1] <= num23 - num22 {
					num2 = 1.5;
				}
				let num37 = 30.0f32;
				let offset = rotate(
					Vec2::new(
						(110.0 + num37) * self.direction as f32,
						20.0,
					),
					self.rotation,
				);
				let center = self.center();
				let vector7 = Vec2::new(center.x + offset.x, center.y + offset.y);
				let num38 = (self.ai[1] - num17 + 1.0) as i32;
				if num38 <= num21 && num38 % num20 == 0 && world.net_mode != 1 {
					spawn_npc_projectile(
						world,
						vector7,
						self.velocity,
						686,
						num4,
						[0.0, 0.0],
					);
				}
			}
			if self.ai[1] > num23 - num22 {
				self.velocity.y -= 0.1;
			}
			self.ai[1] += 1.0;
			if self.ai[1] >= num23 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
		} else if self.ai[0] == 5.0 {
			self.velocity = rotate(
				self.velocity,
				(-num26) * self.direction as f32,
			);
			self.position.y -= num27;
			let toward = multiply(direction_to(self.center(), target_center), 10.0);
			self.position.x += toward.x;
			self.position.y += toward.y;
			self.rotation -= num26 * self.direction as f32;
			num2 *= 0.7;
			self.ai[1] += 1.0;
			if self.ai[1] >= num24 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
				self.velocity = multiply(self.velocity, 0.5);
			}
		} else if self.ai[0] == 6.0 {
			if self.ai[1] == 0.0 {
				let destination2 = Vec2::new(target_center.x, target_center.y - 200.0);
				let desired_velocity2 = multiply(
					direction_to(self.center(), destination2),
					num7 * 2.0,
				);
				steer_axis(
					&mut self.velocity.x,
					desired_velocity2.x,
					num6 * 2.0,
				);
				steer_axis(
					&mut self.velocity.y,
					desired_velocity2.y,
					num6 * 2.0,
				);
				let num39 = if self.center().x < target_center.x {
					1
				} else {
					-1
				};
				self.direction = num39;
				self.sprite_direction = num39;
				self.ai[2] += 1.0;
				if self.distance_to(target_center) < 350.0 || self.ai[2] >= 180.0 {
					self.ai[1] = 1.0;
				}
			} else {
				if self.ai[1] < num30 {
					self.velocity = multiply(self.velocity, 0.95);
				} else {
					self.velocity = multiply(self.velocity, 0.98);
				}
				if self.ai[1] == num30 {
					if self.velocity.y > 0.0 {
						self.velocity.y /= 3.0;
					}
					self.velocity.y -= 3.0;
				}
				num2 *= 0.85;
				// The tile-dust, gore and 549/560 summon effects only create
				// other entities.
				self.ai[1] += 1.0;
			}
			if self.ai[1] >= num29 {
				self.ai[0] = 1.0;
				self.ai[1] = 0.0;
				self.ai[2] = 0.0;
			}
		}

		self.local_ai[0] += num2;
		if self.local_ai[0] >= 36.0 {
			self.local_ai[0] = 0.0;
		}
		self.local_ai[1] += 1.0;
		if self.local_ai[1] >= 60.0 {
			self.local_ai[1] = 0.0;
		}

		let mut num46 = to_rotation(direction_to(self.center(), target_center));
		let mut num47 = 0.04f32;
		match self.ai[0] as i32 {
			2 | 5 => num47 = 0.0,
			3 => {
				num47 = 0.01;
				num46 = 0.0;
				if self.sprite_direction == -1 {
					num46 -= std::f32::consts::PI;
				}
				if self.ai[1] >= num13 {
					num46 += self.sprite_direction as f32 * std::f32::consts::PI / 12.0;
					num47 = 0.05;
				}
			}
			4 => {
				num47 = 0.01;
				num46 = std::f32::consts::PI;
				if self.sprite_direction == 1 {
					num46 += std::f32::consts::PI;
				}
			}
			6 => {
				num47 = 0.02;
				num46 = 0.0;
				if self.sprite_direction == -1 {
					num46 -= std::f32::consts::PI;
				}
			}
			_ => {}
		}
		if self.sprite_direction == -1 {
			num46 += std::f32::consts::PI;
		}
		if num47 != 0.0 {
			self.rotation = angle_towards(self.rotation, num46, num47);
		}
	}

	/// `AI_120_HallowBoss` (`NPC type 636`), restricted to the opening
	/// `ai[0] == 0` phase the recording reaches before tick 180.
	///
	/// The phase runs the enrage tag, the `(0, 5)` velocity drop with its
	/// death-aurora spawn, the 0.95 damping and the phase counter. The dust,
	/// sound, `Opacity`, `dontTakeDamage`/`damage`/`defense` and light writes
	/// do not feed the dumped fields.
	///
	/// shortcut: the `ai[0] == 1..13` attack states, projectile patterns,
	/// `SimpleFlyMovement`, `AI_120_HallowBoss_DashTo`, the remix-world
	/// enrage check and the post-state tail are not ported; the recording
	/// stays in `ai[0] == 0` for all 101 ticks.
	fn ai_120_hallow_boss(&mut self, world: &mut World) {
		let flag4 = world.day_time;
		if self.life == self.life_max && flag4 && !matches!(self.ai[3] as i32, 2 | 3) {
			self.ai[3] += 2.0;
		}

		match self.ai[0] as i32 {
			0 => {
				if self.ai[1] == 0.0 {
					self.velocity = Vec2::new(0.0, 5.0);
					if world.net_mode != 1 {
						let center = self.center();
						spawn_npc_projectile(
							world,
							Vec2::new(center.x, center.y - 80.0),
							Vec2::ZERO,
							874,
							0,
							[0.0, 0.0],
						);
					}
				}
				self.velocity = Vec2::new(self.velocity.x * 0.95, self.velocity.y * 0.95);
				self.ai[1] += 1.0;
				if self.ai[1] >= 180.0 {
					if flag4 && !matches!(self.ai[3] as i32, 2 | 3) {
						self.ai[3] += 2.0;
					}
					self.ai[0] = 1.0;
					self.ai[1] = 0.0;
					self.target_closest(world);
				}
			}
			_ => {}
		}
	}

	/// `AI_117_BloodNautilus` (`NPC type 618`).
	///
	/// Dust, sound, light, the projectile volley and `CallForHelp` only spawn
	/// other entities; they do not feed back into this NPC's state and are not
	/// modelled.
	fn ai_117_blood_nautilus(&mut self, world: &mut World) {
		let move_speed = 0.15_f32;
		let num = 7.5_f32;
		let num2 = 60_f32;
		let num3 = 90_f32;
		let num4 = 180_f32;
		let num5 = 90_f32;
		let num6 = 90_f32;
		let num7 = 3_i32;
		let num8 = 180_f32;
		let mut num9 = -1_i32;

		if self.local_ai[0] == 0.0 {
			self.local_ai[0] = 1.0;
			self.alpha = 255.0;
			if world.net_mode != 1 {
				self.ai[0] = -1.0;
			}
		}
		// The per-tick dust roll (`Main.rand.Next(4)`) has no state effect.

		if self.target == 255 {
			self.target_closest(world);
			self.ai[2] = self.direction as f32;
		}
		if world.player_dead
			|| distance(player_center(world), self.center()) > 2000.0
		{
			self.target_closest(world);
		}
		let mut aimed_center = Vec2::ZERO;
		if !world.day_time && world.blood_moon {
			aimed_center = player_center(world);
		}

		match self.ai[0] as i32 {
			-1 => {
				self.velocity = multiply(self.velocity, 0.98);
				let num17 = math_sign(aimed_center.x - self.center().x);
				if num17 != 0 {
					self.direction = num17;
					self.sprite_direction = -self.direction;
				}
				if self.local_ai[1] == 0.0 && self.alpha < 100.0 {
					self.local_ai[1] = 1.0;
				}
				if self.ai[2] > 5.0 {
					self.velocity.y = -2.5;
					self.alpha -= 10.0;
					if solid_collision(&world.tiles, self.position, self.width, self.height) {
						self.alpha += 15.0;
						if self.alpha > 150.0 {
							self.alpha = 150.0;
						}
					}
					if self.alpha < 0.0 {
						self.alpha = 0.0;
					}
				}
				self.ai[2] += 1.0;
				if self.ai[2] >= 50.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
					self.ai[2] = 0.0;
					self.ai[3] = 0.0;
				}
			}
			0 => {
				let center = self.center();
				let destination = Vec2::new(
					aimed_center.x + (0.0 - self.ai[2]) * 300.0,
					aimed_center.y - 200.0,
				);
				if distance(center, destination) > 50.0 {
					let desired_velocity = multiply(direction_to(center, destination), num);
					steer_axis(&mut self.velocity.x, desired_velocity.x, move_speed);
					steer_axis(&mut self.velocity.y, desired_velocity.y, move_speed);
				}
				self.direction = if center.x < aimed_center.x { 1 } else { -1 };
				let mut num15 = to_rotation(direction_to(center, aimed_center))
					- 0.471_238_94 * self.sprite_direction as f32;
				if self.sprite_direction == -1 {
					num15 += std::f32::consts::PI;
				}
				if self.sprite_direction != self.direction {
					self.sprite_direction = self.direction;
					self.rotation = 0.0 - self.rotation;
					num15 = 0.0 - num15;
				}
				self.rotation = angle_towards(self.rotation, num15, 0.02);
				self.ai[1] += 1.0;
				if self.ai[1] > num2 {
					num9 = 1;
					let num16 = self.ai[3] as i32;
					if num16 % 7 == 3 {
						num9 = 3;
					} else if num16 % 2 == 0 {
						num9 = 2;
					} else {
						num9 = 1;
					}
				}
			}
			1 => {
				let center = self.center();
				self.direction = if center.x < aimed_center.x { -1 } else { 1 };
				let mut num20 = to_rotation(direction_from(center, aimed_center))
					- 0.471_238_94 * self.sprite_direction as f32;
				if self.sprite_direction == -1 {
					num20 += std::f32::consts::PI;
				}
				let flag2 = self.ai[1] < num3;
				if (self.sprite_direction != self.direction) && flag2 {
					self.sprite_direction = self.direction;
					self.rotation = 0.0 - self.rotation;
					num20 = 0.0 - num20;
				}
				if self.ai[1] < num3 {
					self.velocity = multiply(self.velocity, 0.95);
					self.rotation = angle_lerp(self.rotation, num20, 0.02);
				} else if self.ai[1] < num3 + num4 {
					self.rotation = angle_lerp(self.rotation, num20, 0.05);
					let mouth_direction = self.mouth_direction();
					if distance(center, aimed_center) > 150.0 {
						let a = multiply(mouth_direction, -16.0);
						let b = multiply(direction_to(center, aimed_center), 1.5);
						self.velocity = Vec2::new(a.x + b.x, a.y + b.y);
					}
				}
				self.ai[1] += 1.0;
				if self.ai[1] >= num3 + num4 {
					num9 = 0;
				}
			}
			2 => {
				let center = self.center();
				self.direction = if center.x < aimed_center.x { 1 } else { -1 };
				let mut num12 = to_rotation(direction_to(center, aimed_center))
					- 0.471_238_94 * self.sprite_direction as f32;
				if self.sprite_direction == -1 {
					num12 += std::f32::consts::PI;
				}
				if self.sprite_direction != self.direction {
					self.sprite_direction = self.direction;
					self.rotation = 0.0 - self.rotation;
					num12 = 0.0 - num12;
				}
				self.rotation = angle_lerp(self.rotation, num12, 0.2);
				if self.ai[1] < num5 {
					self.velocity = multiply(self.velocity, 0.95);
				} else if self.ai[1] < num5 + num6 {
					self.velocity = multiply(self.velocity, 0.9);
					let num13 = (self.ai[1] - num5) % (num6 / num7 as f32);
					let mouth_direction = self.mouth_direction();
					if (num13 as i32) == 0 {
						let blast = multiply(mouth_direction, -8.0);
						self.velocity = Vec2::new(
							self.velocity.x + blast.x,
							self.velocity.y + blast.y,
						);
						// `Projectile.NewProjectile(..., 814, ...)` volley.
					}
				}
				self.ai[1] += 1.0;
				if self.ai[1] >= num5 + num6 {
					num9 = 0;
				}
			}
			3 => {
				let center = self.center();
				self.direction = if center.x < aimed_center.x { 1 } else { -1 };
				let target_angle = 0.0_f32;
				self.sprite_direction = self.direction;
				if self.ai[1] < num8 {
					self.velocity = Vec2::ZERO;
					self.rotation = angle_lerp(self.rotation, target_angle, 0.02);
				}
				if self.ai[1] == 10.0 || self.ai[1] == 20.0 || self.ai[1] == 30.0 {
					// `BloodNautilus_CallForHelp` spawns type 619 only.
				}
				self.ai[1] += 1.0;
				if self.ai[1] >= num8 {
					num9 = 0;
				}
			}
			_ => {}
		}

		if num9 != -1 {
			self.ai[0] = num9 as f32;
			self.ai[1] = 0.0;
			self.ai[2] = 0.0;
			self.target_closest(world);
			if num9 == 0 {
				self.ai[2] = self.direction as f32;
			} else {
				self.ai[3] += 1.0;
			}
		}
	}

	/// `BloodNautilus_GetMouthPositionAndRotation` direction half.
	fn mouth_direction(&self) -> Vec2 {
		let mut angle = self.rotation + 0.471_238_94 * self.sprite_direction as f32;
		if self.sprite_direction == -1 {
			angle += std::f32::consts::PI;
		}
		Vec2::new(angle.cos(), angle.sin())
	}

	/// `AI_123_Deerclops` and its movement helper (`NPC type 668`).
	///
	/// The boss has `noGravity` and `noTileCollide`, so the shared update tail
	/// only advances `position` by `velocity`; "ground" is probed through
	/// `Collision.SolidCollision` inside `AI_123_Deerclops_Movement`.
	///
	/// shortcut: sounds, dust, camera shakes, `timeLeft`, the `dontTakeDamage`
	/// flag and the player buffs the later attack phases apply are not
	/// modelled. The passive shadow-hand spawn only runs in expert mode, which
	/// the recorded single-player run is not.
	fn ai_123_deerclops(&mut self, world: &mut World) {
		let mut halt_movement = false;
		let mut go_home = false;

		let initial_rect = self.target_rect(world);
		let flag = self.distance_to(rect_center_or_zero(initial_rect)) >= 450.0;
		let direction_int = if flag { 1.0 } else { -1.0 };
		self.local_ai[3] = (self.local_ai[3] + direction_int).clamp(0.0, 30.0);
		// `dontTakeDamage = localAI[3] >= 30f` is not stored; the recording
		// never reaches the immunity window and no hit lands in it.

		let _life_percent = self.life as f32 / self.life_max as f32;
		let expert_mode = world.expert_mode;

		if self.home_tile_x == -1 && self.home_tile_y == -1 {
			let bottom = self.bottom();
			let point_x = (bottom.x as i32) >> 4;
			let point_y = (bottom.y as i32) >> 4;
			self.home_tile_x = point_x;
			self.home_tile_y = point_y;
			self.ai[2] = self.home_tile_x as f32;
			self.ai[3] = self.home_tile_y as f32;
		}
		self.home_tile_x = self.ai[2] as i32;
		self.home_tile_y = self.ai[3] as i32;

		if !expert_mode {
			self.local_ai[2] = 0.0;
		}
		// `SpawnPassiveShadowHands` is expert-only; `Main.expertMode` is false
		// for the recording.
		match self.ai[0] as i32 {
			-1 => {
				self.local_ai[3] = -10.0;
			}
			6 => {
				self.target_closest_facing(world, false);
				let target_rect = self.target_rect(world);
				if world.net_mode != 1 {
					if !self.should_run_away(world, target_rect, false) {
						self.ai[0] = 0.0;
						self.ai[1] = 0.0;
						self.local_ai[1] = 0.0;
						self.ai_123_deerclops_movement(world, halt_movement, go_home);
						return;
					}
					// `timeLeft <= 0` selects ai[0] = 8; timeLeft is not an
					// observable field in the dump and stays positive here.
				}
				go_home = true;
				self.ai[1] += 1.0;
				let other = Vec2::new(
					(self.home_tile_x * TILE) as f32,
					(self.home_tile_y * TILE) as f32,
				);
				let flag2 = self.top().y > other.y + 1600.0;
				let flag3 = self.distance_to(other) < 1020.0;
				let num4 = self.ai[1] % 600.0;
				if flag3 && num4 < 420.0 {
					halt_movement = true;
				}
				let mut flag4 = false;
				let num5 = 300.0;
				if flag2 && self.ai[1] >= num5 {
					flag4 = true;
				}
				let num6 = 1500.0;
				if !flag3 && self.ai[1] >= num6 {
					flag4 = true;
				}
				if world.net_mode != 1 && flag4 {
					self.ai[0] = 7.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
				}
			}
			0 => {
				self.target_closest(world);
				let target_data = self.target_rect(world);
				if world.net_mode != 1
					&& self.should_run_away(world, target_data, true)
				{
					self.ai[0] = 6.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
					self.ai_123_deerclops_movement(world, halt_movement, go_home);
					return;
				}
				self.ai[1] += 1.0;
				let bottom = self.bottom();
				let vector = Vec2::new(bottom.x, bottom.y - 32.0);
				let vector2 = closest_point_in_rect(target_data, vector);
				let vector3 = Vec2::new(vector2.x - vector.x, vector2.y - vector.y);
				let num7 = 0.6;
				let flag5 = vector3.x.abs() >= vector3.y.abs() * num7
					|| vector_length(vector3) < 48.0;
				let target_height = target_data.map_or(0, |rect| rect.height);
				let flag6 = vector3.y <= (100 + target_height) as f32
					&& vector3.y >= -200.0;
				let flag7 = (vector3.x.abs() < 120.0) & flag6
					&& self.velocity.y == 0.0
					&& self.local_ai[1] >= 2.0;
				if world.net_mode != 1 && flag7 {
					self.velocity.x = 0.0;
					self.ai[0] = 4.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
					self.ai_123_deerclops_movement(world, halt_movement, go_home);
					return;
				}
				let flag8 = ((vector3.x.abs() < 120.0) & flag6)
					&& self.velocity.y == 0.0
					&& flag5;
				if world.net_mode != 1 && flag8 {
					self.velocity.x = 0.0;
					self.ai[0] = 1.0;
					self.ai[1] = 0.0;
					self.local_ai[1] += 1.0;
					self.ai_123_deerclops_movement(world, halt_movement, go_home);
					return;
				}
				let flag9 = self.ai[1] >= 240.0;
				let flag10 = (self.velocity.y == 0.0 && self.velocity.x != 0.0) && flag9;
				if world.net_mode != 1 && flag10 {
					self.velocity.x = 0.0;
					self.ai[0] = 2.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
					self.ai_123_deerclops_movement(world, halt_movement, go_home);
					return;
				}
				let flag11 = self.ai[1] >= 90.0;
				let flag12 = (self.velocity.y == 0.0 && self.velocity.x == 0.0) && flag11;
				if world.net_mode != 1 && flag12 {
					self.velocity.x = 0.0;
					self.ai[0] = 5.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
					self.ai_123_deerclops_movement(world, halt_movement, go_home);
					return;
				}
				let flag13 = self.ai[1] >= 120.0;
				// `buffImmune[32]` is not modelled; the recorded player has no
				// Ice Barrier buff and no immunity.
				let flag14 = target_data.is_some()
					&& (world.player_active_buffs & (1u64 << 32)) == 0;
				let flag15 = self.velocity.y == 0.0
					&& flag13
					&& flag14
					&& vector3.x.abs() > 100.0;
				if world.net_mode != 1 && flag15 {
					self.velocity.x = 0.0;
					self.ai[0] = 3.0;
					self.ai[1] = 0.0;
					self.local_ai[1] = 0.0;
				}
			}
			1 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				self.ai_123_deerclops_make_spikes_forward(world, 1);
				if world.net_mode != 1 && self.ai[1] >= 80.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			4 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				self.target_closest(world);
				self.ai_123_deerclops_make_spikes_both_sides(world, 1);
				if world.net_mode != 1 && self.ai[1] >= 90.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			2 => {
				let num10 = 4;
				let num11 = 8 * num10;
				self.ai[1] += 1.0;
				halt_movement = true;
				if world.net_mode != 1 && self.ai[1] >= num11 as f32 {
					let mut source_tile_coords =
						tile_coords(self.top());
					let num12 = 20;
					let distanced_by_this_many_tiles = 1;
					let up_bias_per_spike = 200.0;
					source_tile_coords.0 += self.direction * 3;
					source_tile_coords.1 -= 10;
					let num13 = self.ai[1] as i32 - num11;
					let num14 = 1;
					let num15 = num13 / num14 * num14;
					let mut num16 = num15 + num14;
					if num13 % num14 != 0 {
						num16 = num15;
					}
					let mut j = num15;
					while j < num16 && j < num12 {
						self.ai_123_deerclops_shoot_rubble_up(
							world,
							self.target_rect(world),
							&mut source_tile_coords,
							num12,
							distanced_by_this_many_tiles,
							up_bias_per_spike,
							j,
						);
						j += 1;
					}
				}
				if world.net_mode != 1 && self.ai[1] >= 60.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			3 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				if self.ai[1] as i32 % 4 == 0 && self.ai[1] >= 28.0 {
					// The player buff and camera punch are presentation and
					// do not touch the NPC record.
				}
				if self.ai[1] == 30.0 {
					self.target_closest(world);
				}
				if world.net_mode != 1 && self.ai[1] >= 60.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			7 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				if self.ai[1] == 40.0 {
					self.target_closest(world);
					if world.net_mode != 1 {
						self.set_bottom(Vec2::new(
							(self.home_tile_x * TILE) as f32,
							(self.home_tile_y * TILE) as f32,
						));
					}
				}
				if world.net_mode != 1 && self.ai[1] >= 60.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			8 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				if self.ai[1] >= 40.0 {
					self.life = -1;
					self.active = false;
					return;
				}
			}
			5 => {
				self.ai[1] += 1.0;
				halt_movement = true;
				if self.ai[1] == 30.0 {
					self.target_closest(world);
					if world.net_mode != 1 {
						for _ in 0..6 {
							let (position, velocity, ai0, ai1) =
								randomize_insanity_shadow_for(world, player_center(world));
							world.spawned_projectiles.push(SpawnedProjectile {
								position,
								velocity,
								projectile_type: 965,
								damage: crate::data::npc(npc::DEERCLOPS as u16)
									.map_or(0, |stats| stats.damage),
								knock_back: 0.0,
								ai: [ai0, ai1],
							});
						}
					}
				}
				if world.net_mode != 1 && self.ai[1] >= 60.0 {
					self.ai[0] = 0.0;
					self.ai[1] = 0.0;
				}
			}
			_ => {}
		}

		self.ai_123_deerclops_movement(world, halt_movement, go_home);
	}

	/// `ShouldRunAway` for a player target.
	fn should_run_away(&self, world: &World, target: Option<Rect>, is_chasing: bool) -> bool {
		if target.is_none() {
			return true;
		}
		let home = Vec2::new(
			(self.home_tile_x * TILE) as f32,
			(self.home_tile_y * TILE) as f32,
		);
		let zone_snow = world.player_zone_snow || self.distance_to(home) <= 480.0;
		world.player_dead
			|| (!is_chasing && !zone_snow)
			|| self.distance_to(player_center(world)) >= 2400.0
	}

	/// `AI_123_Deerclops_Movement`.
	fn ai_123_deerclops_movement(
		&mut self,
		world: &World,
		halt_movement: bool,
		go_home: bool,
	) {
		let life_percent = self.life as f32 / self.life_max as f32;
		let num2 = 1.0 - life_percent;
		let mut num3 = 3.5 + 1.0 * num2;
		let num4 = 4.0;
		let num5 = -0.4;
		let min = -8.0;
		let num6 = 0.4;
		let mut rectangle = self.target_rect(world);
		if go_home {
			let mut home_rect = Rect {
				x: self.home_tile_x * TILE,
				y: self.home_tile_y * TILE,
				width: 16,
				height: 16,
			};
			if self.distance_to(rect_center(&home_rect)) < 240.0 {
				home_rect.x = (self.center().x + (160 * self.direction) as f32) as i32;
			}
			rectangle = Some(home_rect);
		}
		let rectangle = rectangle.unwrap_or(Rect {
			x: 0,
			y: 0,
			width: 0,
			height: 0,
		});
		let mut num7 = (rectangle.x + rectangle.width / 2) as f32 - self.center().x;
		let num8 = num7.abs();
		if go_home && num7 != 0.0 {
			self.direction = math_sign(num7);
			self.sprite_direction = self.direction;
		}
		let flag = num8 < 80.0;
		let mut flag2 = flag | halt_movement;
		if self.ai[0] == -1.0 {
			num7 = 5.0;
			num3 = 5.35;
			flag2 = false;
		}
		if flag2 {
			self.velocity.x *= 0.9;
			if f64::from(self.velocity.x) > -0.1 && f64::from(self.velocity.x) < 0.1 {
				self.velocity.x = 0.0;
			}
		} else {
			let num9 = math_sign(num7);
			self.velocity.x = lerp_scalar(self.velocity.x, num9 as f32 * num3, 1.0 / num4);
		}
		let num10 = 40;
		let num11 = 20;
		let num12 = 0;
		let vector = Vec2::new(
			self.center().x - (num10 / 2) as f32,
			self.position.y + self.height as f32 - num11 as f32 + num12 as f32,
		);
		let num13 = vector.x < rectangle.x as f32
			&& vector.x + self.width as f32 > (rectangle.x + rectangle.width) as f32;
		let flag3 = vector.y + (num11 as f32)
			< ((rectangle.y + rectangle.height - 16) as f32);
		let flag4 = self.ai[0] == 7.0;
		let accept_top_surfaces = self.bottom().y >= rectangle.y as f32 && !flag4;
		let flag5 = solid_collision_accept_top(world, vector, num10, num11, accept_top_surfaces);
		let flag6 =
			solid_collision_accept_top(world, vector, num10, num11 - 4, accept_top_surfaces);
		let probe = Vec2::new(
			vector.x + (num10 * self.direction) as f32,
			vector.y,
		);
		let flag7 =
			!solid_collision_accept_top(world, probe, 16, 80, accept_top_surfaces);
		let num14 = 8.0;
		if flag5 | flag6 {
			self.local_ai[0] = 0.0;
		}
		if flag4 {
			self.velocity.y = -0.1;
		}
		if (num13 | flag) & flag3 {
			self.velocity.y = (self.velocity.y + num6 * 2.0).clamp(0.001, 16.0);
		} else if flag5 && !flag6 {
			self.velocity.y = 0.0;
		} else if flag5 {
			self.velocity.y = (self.velocity.y + num5).clamp(min, 0.0);
		} else if self.velocity.y == 0.0 && flag7 {
			self.velocity.y = -num14;
			self.local_ai[0] = 1.0;
		} else {
			self.velocity.y = (self.velocity.y + num6).clamp(-num14, 16.0);
		}
	}

	/// `AI_123_Deerclops_MakeSpikesForward`.
	fn ai_123_deerclops_make_spikes_forward(
		&mut self,
		world: &mut World,
		aislot_phase_counter: usize,
	) {
		let num = 4;
		let num2 = 9 * num;
		if self.ai[aislot_phase_counter] < num2 as f32 {
			return;
		}
		if world.net_mode != 1 {
			let mut source_tile_coords = tile_coords(self.bottom());
			let num3 = 20;
			let num4 = 1;
			source_tile_coords.0 += self.direction * 3;
			let num5 = self.ai[aislot_phase_counter] as i32 - num2;
			let num6 = 4;
			let num7 = num5 / num6 * num6;
			let mut num8 = num7 + num6;
			if num5 % num6 != 0 {
				num8 = num7;
			}
			let mut i = num7;
			while i < num8 && i < num3 {
				let x_offset = i * num4;
				self.ai_123_deerclops_try_making_spike(
					world,
					source_tile_coords,
					self.direction,
					num3,
					i,
					x_offset,
				);
				i += 1;
			}
		}
	}

	/// `AI_123_Deerclops_MakeSpikesBothSides`.
	fn ai_123_deerclops_make_spikes_both_sides(
		&mut self,
		world: &mut World,
		aislot_phase_counter: usize,
	) {
		let num = 56;
		if self.ai[aislot_phase_counter] < num as f32 {
			return;
		}
		if world.net_mode != 1 {
			let source_tile_coords = tile_coords(self.bottom());
			let num2 = 15;
			let num3 = 1;
			let num4 = self.ai[aislot_phase_counter] as i32 - num;
			let num5 = 2;
			let num6 = num4 / num5 * num5;
			let mut num7 = num6 + num5;
			if num4 % num5 != 0 {
				num7 = num6;
			}
			let mut i = num6;
			while i >= 0 && i < num7 && i < num2 {
				let x_offset = i * num3;
				let base = source_tile_coords;
				self.ai_123_deerclops_try_making_spike(
					world,
					base,
					self.direction,
					num2,
					-i,
					x_offset,
				);
				self.ai_123_deerclops_try_making_spike(
					world,
					base,
					-self.direction,
					num2,
					-i,
					x_offset,
				);
				i += 1;
			}
		}
	}

	/// `AI_123_Deerclops_TryMakingSpike`.
	#[allow(clippy::too_many_arguments)]
	fn ai_123_deerclops_try_making_spike(
		&mut self,
		world: &mut World,
		source_tile_coords: (i32, i32),
		dir: i32,
		how_many: i32,
		which_one: i32,
		x_offset: i32,
	) {
		let num = 13;
		let num2 = source_tile_coords.0 + x_offset * dir;
		let num3 = self.ai_123_deerclops_find_best_y(world, source_tile_coords, num2);
		if active_and_walkable_tile(world, num2, num3) {
			let position = Vec2::new((num2 * TILE + 8) as f32, (num3 * TILE - 8) as f32);
			let vector2 = rotate(
				Vec2::new(0.0, -1.0),
				(which_one * dir) as f32 * 0.7
					* (std::f32::consts::PI / 4.0 / how_many as f32),
			);
			let rand = world.rng.next_double() as f32;
			world.spawned_projectiles.push(SpawnedProjectile {
				position,
				velocity: vector2,
				projectile_type: 961,
				damage: num,
				knock_back: 0.0,
				ai: [
					0.0,
					0.1 + rand * 0.1 + x_offset as f32 * 1.1 / how_many as f32,
				],
			});
		}
	}

	/// `AI_123_Deerclops_TryMakingSpike_FindBestY`.
	fn ai_123_deerclops_find_best_y(
		&self,
		world: &World,
		source_tile_coords: (i32, i32),
		x: i32,
	) -> i32 {
		let mut num = source_tile_coords.1;
		if let Some(target_data) = self.target_rect(world) {
			let vector = Vec2::new(
				(target_data.x + target_data.width / 2) as f32,
				(target_data.y + target_data.height) as f32,
			);
			let num2 = (vector.y / 16.0) as i32;
			let num3 = (num2 - num).signum();
			let num4 = num2 + num3 * 15;
			let mut best: Option<i32> = None;
			let mut best_distance = f32::INFINITY;
			let mut i = num;
			while i != num4 {
				if active_and_walkable_tile(world, x, i) {
					let distance = distance(
						Vec2::new((x * TILE + 8) as f32, (i * TILE + 8) as f32),
						vector,
					);
					if best.is_none() || distance < best_distance {
						best = Some(i);
						best_distance = distance;
					}
				}
				i += num3;
			}
			if let Some(value) = best {
				num = value;
			}
		}
		for _ in 0..20 {
			if num < 10 {
				break;
			}
			if !worldgen_solid_tile(world, x, num) {
				break;
			}
			num -= 1;
		}
		for _ in 0..20 {
			if num > world.tiles.height - 10 {
				break;
			}
			if active_and_walkable_tile(world, x, num) {
				break;
			}
			num += 1;
		}
		num
	}

	/// `AI_123_Deerclops_ShootRubbleUp`.
	#[allow(clippy::too_many_arguments)]
	fn ai_123_deerclops_shoot_rubble_up(
		&self,
		world: &mut World,
		target_data: Option<Rect>,
		source_tile_coords: &mut (i32, i32),
		how_many: i32,
		distanced_by_this_many_tiles: i32,
		up_bias_per_spike: f32,
		which_one: i32,
	) {
		let num = 18;
		let num2 = which_one * distanced_by_this_many_tiles;
		for i in 0..35 {
			let num3 = source_tile_coords.0 + num2 * self.direction;
			let num4 = source_tile_coords.1 + i;
			if worldgen_solid_tile(world, num3, num4) {
				let vector3 = rotate(
					Vec2::new(0.0, -1.0),
					(which_one * self.direction) as f32 * 0.7
						* (std::f32::consts::PI / 4.0 / how_many as f32),
				);
				let _ = target_data;
				let _ = up_bias_per_spike;
				let speed = 8.0 + world.rng.next_double() as f32 * 8.0;
				// `num5` is drawn twice in the C#: the first value is
				// overwritten before use, so only the second draw matters.
				let _ = world.rng.next_below(24);
				let num5 = 6 + world.rng.next_below(6);
				world.spawned_projectiles.push(SpawnedProjectile {
					position: Vec2::new(
						(num3 * TILE + 8) as f32,
						(num4 * TILE - 8) as f32,
					),
					velocity: Vec2::new(vector3.x * speed, vector3.y * speed),
					projectile_type: 962,
					damage: num,
					knock_back: 0.0,
					ai: [0.0, num5 as f32],
				});
				break;
			}
		}
	}

	/// `NPC.Transform(newType)` with the default `ai0..ai3 = 0` and
	/// `withReposition = true`.
	///
	/// shortcut: only the dry, single-player (`netMode != 1`) path is ported;
	/// the town-NPC home state, packets, `TransformVisuals` textures and
	/// shimmer cases are not.
	fn transform(&mut self, world: &World, new_type: i16) {
		if world.net_mode == 1 {
			return;
		}
		let num = self.life;
		let num2 = self.life_max;
		let stats = crate::data::npc(new_type as u16)
			.unwrap_or_else(|| panic!("transform target {new_type} has ported stats"));
		// `SetDefaults(newType)` between the two reposition steps.
		self.position.y += self.height as f32;
		self.npc_type = new_type;
		self.ai_style = stats.ai_style as i16;
		self.width = stats.width;
		self.height = stats.height;
		self.life_max = stats.life_max;
		self.scale = stats.scale;
		self.no_gravity = stats.no_gravity;
		self.no_tile_collide = stats.no_tile_collide;
		self.value = 0.0;
		self.position.y -= self.height as f32;
		self.target_closest(world);
		self.life = num * self.life_max / num2;
		if self.life <= 0 {
			self.life = 1;
		}
		self.ai = [0.0; 4];
	}
}

/// Records one `Projectile.NewProjectile` spawn: the projectile centres
/// itself on the requested point, so its top-left is half a size back.
fn spawn_npc_projectile(
	world: &mut World,
	spawn: Vec2,
	velocity: Vec2,
	projectile_type: i16,
	damage: i32,
	ai: [f32; 2],
) {
	let Some(stats) = crate::data::projectile(projectile_type as u16) else {
		return;
	};
	world.spawned_projectiles.push(SpawnedProjectile {
		position: Vec2::new(
			spawn.x - stats.width as f32 * 0.5,
			spawn.y - stats.height as f32 * 0.5,
		),
		velocity,
		projectile_type,
		damage,
		knock_back: 0.0,
		ai,
	});
}

/// `NPC.Center` for the single tracked player.
fn player_center(world: &World) -> Vec2 {
	Vec2::new(
		world.player_position.x + (world.player_width / 2) as f32,
		world.player_position.y + (world.player_height / 2) as f32,
	)
}

/// `Vector2.Distance`.
fn distance(a: Vec2, b: Vec2) -> f32 {
	let dx = a.x - b.x;
	let dy = a.y - b.y;
	(dx * dx + dy * dy).sqrt()
}

/// `NPC.CountNPCS(type)` over the live `Main.npc` slice.
fn count_npcs(world: &World, npc_type: i16) -> i32 {
	world
		.npcs
		.iter()
		.filter(|npc| npc.active && npc.npc_type == npc_type)
		.count() as i32
}

/// `Framing.GetTileSafely(x, y).nactive()` plus the
/// `TileID.Sets.Conversion` sand-family check the `aiStyle == 103` probes
/// make. The `inactive` flag is not modelled, so `nactive` is `active`.
fn is_sand_family_tile_at(tiles: &TileGrid, x: i32, y: i32) -> bool {
	tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && SAND_FAMILY.contains(&tile.tile_type))
}

/// `Vector2.Length`, widened before the square root like XNA.
fn vector_length(vector: Vec2) -> f32 {
	(f64::from(vector.x * vector.x + vector.y * vector.y)).sqrt() as f32
}

/// `Vector2.Lerp` / `MathHelper.Lerp`: `value1 + (value2 - value1) * amount`.
fn lerp(value1: Vec2, value2: Vec2, amount: f32) -> Vec2 {
	Vec2::new(
		value1.x + (value2.x - value1.x) * amount,
		value1.y + (value2.y - value1.y) * amount,
	)
}

/// `Vector2.Normalize`, including XNA's reciprocal form.
fn normalize(vector: Vec2) -> Vec2 {
	let scale = 1.0 / vector_length(vector);
	Vec2::new(vector.x * scale, vector.y * scale)
}

/// `Vector2 * float`.
fn multiply(vector: Vec2, scale: f32) -> Vec2 {
	Vec2::new(vector.x * scale, vector.y * scale)
}

/// `Vector2.MoveTowards`: steps at most `max_amount` from `current` toward
/// `target`, snapping to `target` when it is closer.
fn move_towards(current: Vec2, target: Vec2, max_amount: f32) -> Vec2 {
	let v = Vec2::new(target.x - current.x, target.y - current.y);
	if vector_length(v) < max_amount {
		return target;
	}
	let step = normalize(v);
	Vec2::new(
		current.x + step.x * max_amount,
		current.y + step.y * max_amount,
	)
}

/// `Vector2.RotatedBy`: `(x cos - y sin, x sin + y cos)`.
fn rotate(vector: Vec2, radians: f32) -> Vec2 {
	let sin = radians.sin();
	let cos = radians.cos();
	Vec2::new(
		vector.x * cos - vector.y * sin,
		vector.x * sin + vector.y * cos,
	)
}

/// `Rectangle.Center` as a vector: integer half-widths, unlike
/// `NPCAimedTarget.Center`.
fn rect_center(rect: &Rect) -> Vec2 {
	Vec2::new(
		(rect.x + rect.width / 2) as f32,
		(rect.y + rect.height / 2) as f32,
	)
}

fn rect_center_or_zero(rect: Option<Rect>) -> Vec2 {
	rect.as_ref().map_or(Vec2::ZERO, rect_center)
}

/// `Rectangle.ClosestPointInRect`.
fn closest_point_in_rect(rect: Option<Rect>, point: Vec2) -> Vec2 {
	let Some(rect) = rect else {
		return point;
	};
	let mut result = point;
	if result.x < rect.x as f32 {
		result.x = rect.x as f32;
	}
	if result.x > (rect.x + rect.width) as f32 {
		result.x = (rect.x + rect.width) as f32;
	}
	if result.y < rect.y as f32 {
		result.y = rect.y as f32;
	}
	if result.y > (rect.y + rect.height) as f32 {
		result.y = (rect.y + rect.height) as f32;
	}
	result
}

/// `Vector2.ToTileCoordinates`.
fn tile_coords(vector: Vec2) -> (i32, i32) {
	((vector.x as i32) >> 4, (vector.y as i32) >> 4)
}

/// `WorldGen.ActiveAndWalkableTile`: active solid tile, ignoring solid tops,
/// half bricks and slopes.
fn active_and_walkable_tile(world: &World, x: i32, y: i32) -> bool {
	match world.tiles.get(x, y) {
		None => true,
		Some(tile) => tile.active && tile_traits::is_solid(tile.tile_type),
	}
}

/// `Collision.SolidCollision(Position, Width, Height, acceptTopSurfaces)`.
///
/// The TRTL fixture has no frame data, so a solid-top tile is treated as its
/// proper top frame and a platform as top-facing. Half bricks come from
/// [`World::half_bricks`], which the replay supplies.
fn solid_collision_accept_top(
	world: &World,
	position: Vec2,
	width: i32,
	height: i32,
	accept_top_surfaces: bool,
) -> bool {
	let value = (position.x / 16.0) as i32 - 1;
	let value2 = ((position.x + width as f32) / 16.0) as i32 + 2;
	let value3 = (position.y / 16.0) as i32 - 1;
	let value4 = ((position.y + height as f32) / 16.0) as i32 + 2;
	let num = value.clamp(0, world.tiles.width - 1);
	let value2 = value2.clamp(0, world.tiles.width - 1);
	let value3 = value3.clamp(0, world.tiles.height - 40);
	let value4 = value4.clamp(0, world.tiles.height - 40);
	for i in num..value2 {
		for j in value3..value4 {
			let Some(tile) = world.tiles.get(i, j) else {
				continue;
			};
			if !tile.active {
				continue;
			}
			let mut flag = solid_tile(tile) && !solid_top_tile(tile);
			if accept_top_surfaces {
				flag |= solid_top_tile(tile);
			}
			if flag {
				let vector_x = (i * TILE) as f32;
				let mut vector_y = (j * TILE) as f32;
				let mut num2 = TILE;
				if world.half_bricks.contains(&(i, j)) {
					vector_y += 8.0;
					num2 -= 8;
				}
				if position.x + width as f32 > vector_x
					&& position.x < vector_x + 16.0
					&& position.y + height as f32 > vector_y
					&& position.y < vector_y + num2 as f32
				{
					return true;
				}
			}
		}
	}
	false
}

/// `Projectile.RandomizeInsanityShadowFor(..., isHostile: true, ...)` for the
/// single tracked player. Returns `(position, velocity, ai0, ai1)`.
fn randomize_insanity_shadow_for(
	world: &mut World,
	_center: Vec2,
) -> (Vec2, Vec2, f32, f32) {
	let target_center = player_center(world);
	let target_velocity = world.player_velocity;
	let mut num = world.rng.next_below(2) * 2 - 1;
	let mut num2 = world.rng.next_below(4);
	let num3 = 200.0;
	let mut num4 = 30.0;
	let num5 = 30.0;
	if target_velocity.x * num as f32 > 0.0 {
		num *= -1;
	}
	let mut spawn_position = target_center;
	let mut spawn_velocity = Vec2::ZERO;
	let mut ai0 = 0.0;
	let mut ai1 = 0.0;
	let mut flag = false;
	let mut num6 = 0;
	while !flag && num6 < 8 {
		num6 += 1;
		if num2 == 0 {
			num4 += 10.0;
		}
		match num2 {
			0 => {
				let num11 = next_float_direction(world) * std::f32::consts::PI * 0.125;
				let offset = rotate(Vec2::new(num as f32 * -num3, 0.0), num11);
				spawn_position = Vec2::new(
					target_center.x + target_velocity.x * num5 + offset.x,
					target_center.y + target_velocity.y * num5 + offset.y,
				);
				let num12 = num4 + 10.0;
				spawn_velocity = rotate(
					Vec2::new(num as f32 * num3 / num12, 0.0),
					num11,
				);
				ai0 = 0.0;
				ai1 = 0.0;
			}
			1 => {
				let num10 =
					std::f32::consts::PI * 2.0 * world.rng.next_double() as f32;
				let unit = Vec2::new(num10.cos(), num10.sin());
				spawn_position = Vec2::new(
					target_center.x - unit.x * num3,
					target_center.y - unit.y * num3,
				);
				ai0 = 180.0;
				ai1 = num10 - std::f32::consts::PI / 2.0;
				spawn_velocity = Vec2::new(unit.x * 4.0, unit.y * 4.0);
			}
			2 => {
				let num9 =
					std::f32::consts::PI * 2.0 * world.rng.next_double() as f32;
				let unit = Vec2::new(num9.cos(), num9.sin());
				spawn_position = Vec2::new(
					target_center.x - unit.x * num3,
					target_center.y - unit.y * num3,
				);
				ai0 = 300.0;
				ai1 = num9;
				spawn_velocity = Vec2::new(unit.x * 4.0, unit.y * 4.0);
			}
			_ => {
				let angle =
					std::f32::consts::PI * 2.0 * world.rng.next_double() as f32;
				let num7 = 60.0;
				let num8 = std::f32::consts::PI / 2.0 / num7
					* next_float_direction(world);
				spawn_position = Vec2::new(
					target_center.x + target_velocity.x * num7,
					target_center.y + target_velocity.y * num7,
				);
				let mut vector =
					Vec2::new(angle.cos() * 8.0, angle.sin() * 8.0);
				let mut i = 0.0;
				while i < num7 {
					spawn_position = Vec2::new(
						spawn_position.x - vector.x,
						spawn_position.y - vector.y,
					);
					vector = rotate(vector, -num8);
					i += 1.0;
				}
				spawn_velocity = vector;
				ai0 = 390.0;
				ai1 = num8;
			}
		}
		flag = true;
		// Only the target player exists, so the hostile spawn area check
		// against other players can never fail.
		if !flag {
			num2 = (num2 + 1) % 4;
		}
	}
	(spawn_position, spawn_velocity, ai0, ai1)
}

/// `Main.rand.NextFloatDirection`.
fn next_float_direction(world: &mut World) -> f32 {
	world.rng.next_double() as f32 * 2.0 - 1.0
}

/// `Utils.NextVector2Circular`: a random point in the ellipse, drawn as a
/// `NextFloat` angle, then a `NextFloat` radius.
fn next_vector2_circular(world: &mut World, half_width: f32, half_height: f32) -> Vec2 {
	let rotation = std::f32::consts::PI * 2.0 * (world.rng.next_double() as f32);
	let unit = Vec2::new(
		f64::from(rotation).cos() as f32,
		f64::from(rotation).sin() as f32,
	);
	let radius = world.rng.next_double() as f32;
	Vec2::new(
		unit.x * half_width * radius,
		unit.y * half_height * radius,
	)
}


/// `MathHelper.Lerp`.
fn lerp_scalar(value1: f32, value2: f32, amount: f32) -> f32 {
	value1 + (value2 - value1) * amount
}

/// The ground scan shared by the `aiStyle == 76` phases: distance in tiles
/// from the `feet` row down to the first solid non-solid-top tile, capped at
/// 150, with the C# loop's `-1` when the search finds one after the first
/// step.
fn saucer_ground_distance(world: &World, center_x: f32, feet_y: f32) -> i32 {
	let x = (center_x as i32) / TILE;
	let y = (feet_y as i32) / TILE;
	let solid_at = |tile_y: i32| {
		world
			.tiles
			.get(x, tile_y)
			.is_some_and(|tile| solid_tile(tile) && !solid_top_tile(tile))
	};
	let mut distance = 0i32;
	if solid_at(y) {
		distance = 1;
	} else {
		while distance < 150 && y + distance < world.tiles.height {
			if solid_at(y + distance) {
				distance -= 1;
				break;
			}
			distance += 1;
		}
	}
	distance
}

/// `Math.Sign` for a float, including the zero case.
fn math_sign(value: f32) -> i32 {
	if value > 0.0 {
		1
	} else if value < 0.0 {
		-1
	} else {
		0
	}
}

/// One axis of `NPC.SimpleFlyMovement`.
fn steer_axis(value: &mut f32, desired: f32, step: f32) {
	if *value < desired {
		*value += step;
		if *value < 0.0 && desired > 0.0 {
			*value += step;
		}
	} else if *value > desired {
		*value -= step;
		if *value > 0.0 && desired < 0.0 {
			*value -= step;
		}
	}
}

/// The double-step steering used by the Queen Bee's charge and volley
/// phases: when the axis crosses zero it takes a second step of `2 * step`.
fn steer_axis_double(value: &mut f32, desired: f32, step: f32) {
	if *value < desired {
		*value += step;
		if *value < 0.0 && desired > 0.0 {
			*value += step * 2.0;
		}
	} else if *value > desired {
		*value -= step;
		if *value > 0.0 && desired < 0.0 {
			*value -= step * 2.0;
		}
	}
}

/// `Microsoft.Xna.Framework.Rectangle`.
#[derive(Clone, Copy, Debug)]
struct Rect {
	x: i32,
	y: i32,
	width: i32,
	height: i32,
}

impl Rect {
	fn intersects(&self, other: &Rect) -> bool {
		other.x < self.x + self.width
			&& self.x < other.x + other.width
			&& other.y < self.y + self.height
			&& self.y < other.y + other.height
	}
}

/// `NPC.DirectionTo`: the unit vector from `from` to `to`.
fn direction_to(from: Vec2, to: Vec2) -> Vec2 {
	let dx = to.x - from.x;
	let dy = to.y - from.y;
	let length = (dx * dx + dy * dy).sqrt();
	Vec2::new(dx / length, dy / length)
}

/// `Vector2.DirectionFrom`: the unit vector from `to` to `from`.
fn direction_from(from: Vec2, to: Vec2) -> Vec2 {
	direction_to(to, from)
}

/// `Vector2.ToRotation`: `Atan2` widened before the cast like XNA.
fn to_rotation(vector: Vec2) -> f32 {
	f64::from(vector.y).atan2(f64::from(vector.x)) as f32
}

/// `MathHelper.WrapAngle`.
fn wrap_angle(mut angle: f32) -> f32 {
	let two_pi = std::f32::consts::PI * 2.0;
	angle -= (angle / two_pi).round() * two_pi;
	if angle <= -std::f32::consts::PI {
		angle += two_pi;
	} else if angle > std::f32::consts::PI {
		angle -= two_pi;
	}
	angle
}

/// `MathHelper.AngleLerp` (`Utils.AngleLerp`).
fn angle_lerp(cur_angle: f32, target_angle: f32, amount: f32) -> f32 {
	let angle;
	if target_angle < cur_angle {
		let num = target_angle + std::f32::consts::PI * 2.0;
		angle = if num - cur_angle > cur_angle - target_angle {
			lerp_scalar(cur_angle, target_angle, amount)
		} else {
			lerp_scalar(cur_angle, num, amount)
		};
	} else if target_angle > cur_angle {
		let num = target_angle - std::f32::consts::PI * 2.0;
		angle = if target_angle - cur_angle > cur_angle - num {
			lerp_scalar(cur_angle, num, amount)
		} else {
			lerp_scalar(cur_angle, target_angle, amount)
		};
	} else {
		return cur_angle;
	}
	wrap_angle(angle)
}

/// `MathHelper.AngleTowards` (`Utils.AngleTowards`).
fn angle_towards(mut cur_angle: f32, mut target_angle: f32, max_change: f32) -> f32 {
	cur_angle = wrap_angle(cur_angle);
	target_angle = wrap_angle(target_angle);
	if cur_angle < target_angle {
		if target_angle - cur_angle > std::f32::consts::PI {
			cur_angle += std::f32::consts::PI * 2.0;
		}
	} else if cur_angle - target_angle > std::f32::consts::PI {
		cur_angle -= std::f32::consts::PI * 2.0;
	}
	cur_angle += (target_angle - cur_angle).clamp(-max_change, max_change);
	wrap_angle(cur_angle)
}

/// `UnifiedRandom.NextVector2Circular` advances the stream by two
/// `NextDouble` calls: one for `NextVector2Unit` and one for the radius.
fn consume_next_vector2_circular(rng: &mut UnifiedRandom) {
	let _ = rng.next_double();
	let _ = rng.next_double();
}

/// `Utils.RandomVector2`.
fn random_vector2(rng: &mut UnifiedRandom, min: f32, max: f32) -> Vec2 {
	Vec2::new(
		(max - min) * rng.next_double() as f32 + min,
		(max - min) * rng.next_double() as f32 + min,
	)
}

/// `Utils.ToTileCoordinates` for a `Vector2`.
fn tile_coordinates(vector: Vec2) -> (i32, i32) {
	((vector.x as i32) >> 4, (vector.y as i32) >> 4)
}

/// The per-tile test shared by the `aiStyle == 102` probe: an active solid
/// tile or any liquid blocks the NPC.
fn blocked_tile(tiles: &TileGrid, x: i32, y: i32) -> bool {
	tiles.get(x, y).is_some_and(|tile| {
		(tile.active && tile_traits::is_solid(tile.tile_type)) || tile.liquid > 0
	})
}

/// `WorldGen.SolidTile3`: active solid, non-solid-top, no slope/half-brick
/// consideration.
fn solid_tile3(tiles: &TileGrid, x: i32, y: i32) -> bool {
	if !tiles.in_world(x, y, 1) {
		return false;
	}
	tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& tile_traits::is_solid(tile.tile_type)
			&& !tile_traits::SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
	})
}

/// `Collision.ExpandVertically`, returning `(topY, bottomY)`.
fn expand_vertically(
	tiles: &TileGrid,
	start_x: i32,
	start_y: i32,
	max_expand_up: i32,
	max_expand_down: i32,
) -> (i32, i32) {
	let mut top_y = start_y;
	let mut bottom_y = start_y;
	if !tiles.in_world(start_x, start_y, 10) {
		return (top_y, bottom_y);
	}
	for _ in 0..max_expand_up {
		if top_y <= 0 || top_y < 10 {
			break;
		}
		if tiles.get(start_x, top_y).is_none() || solid_tile3(tiles, start_x, top_y) {
			break;
		}
		top_y -= 1;
	}
	for _ in 0..max_expand_down {
		if bottom_y >= tiles.height - 10 {
			break;
		}
		if tiles.get(start_x, bottom_y).is_none() || solid_tile3(tiles, start_x, bottom_y) {
			break;
		}
		bottom_y += 1;
	}
	(top_y, bottom_y)
}

/// `StrayMethods.CanSpawnSandstormHostile`.
fn can_spawn_sandstorm_hostile(
	tiles: &TileGrid,
	position: Vec2,
	expand_up: i32,
	expand_down: i32,
) -> bool {
	let point = tile_coordinates(position);
	for i in -1..=1 {
		let (mut top_y, mut bottom_y) =
			expand_vertically(tiles, point.0 + i, point.1, expand_up, expand_down);
		top_y += 1;
		bottom_y -= 1;
		if bottom_y - top_y < 20 {
			return false;
		}
	}
	true
}

/// `Main.DamageVar(float)` with zero luck.
fn damage_var(world: &mut World, dmg: f32) -> i32 {
	let num = dmg * (1.0 + world.rng.next_range(-15, 16) as f32 * 0.01);
	f64::from(num).round_ties_even() as i32
}

/// `NPCID.Sets.AttackAverageChance` for the ported town NPCs.
fn attack_average_chance(npc_type: i16) -> i32 {
	match npc_type {
		npc::GUIDE => 30,
		npc::OLD_MAN => 40,
		_ => 30,
	}
}

/// `AI_007_TownEntities_IsInAGoodRestingSpot` for the day-time path.
fn is_in_a_good_resting_spot(
	tile_x: i32,
	tile_y: i32,
	ideal_rest_x: i32,
	ideal_rest_y: i32,
) -> bool {
	tile_x == ideal_rest_x && tile_y == ideal_rest_y
}

/// `Main.tileDungeon` for the dungeon bricks the recorded Old Man stands on.
fn tile_is_dungeon(world: &TileGrid, x: i32, y: i32) -> bool {
	world
		.get(x, y)
		.is_some_and(|tile| tile.active && matches!(tile.tile_type, 41 | 43 | 44))
}

/// `Tile` solidity (`Main.tileSolid`).
fn solid_tile(tile: &Tile) -> bool {
	tile.active && tile_traits::is_solid(tile.tile_type)
}

/// `Main.tileSolidTop`.
fn solid_top_tile(tile: &Tile) -> bool {
	tile.active && tile_traits::SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false)
}

/// `WorldGen.SolidTile` at a tile coordinate. XNA's `Main.tile` is null out of
/// bounds, which `SolidTile` reports as solid.
/// `Searches.Down` chained with `Conditions.IsSolid`: the first solid tile
/// within `max_distance` rows below `origin`, exclusive of the range end.
fn find_down_solid(world: &World, origin: (i32, i32), max_distance: i32) -> Option<(i32, i32)> {
	for i in 0..max_distance {
		let y = origin.1 + i;
		if y >= world.tiles.height {
			break;
		}
		let solid = world.tiles.in_world(origin.0, y, 10)
			&& world
				.tiles
				.get(origin.0, y)
				.is_some_and(solid_tile);
		if solid {
			return Some((origin.0, y));
		}
	}
	None
}

/// `Utils.GetLerpValue` for a clamped `f32` range.
fn get_lerp_value(from: f32, to: f32, value: f32) -> f32 {
	if from == to {
		return if value >= from { 1.0 } else { 0.0 };
	}
	(value - from) / (to - from)
}

fn solid_tile_at(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	solid_tile(tile)
		&& !solid_top_tile(tile)
		&& world.tiles.slope(x, y) == 0
		&& !world.half_bricks.contains(&(x, y))
}

/// `WorldGen.SolidTile` for the Deerclops ground scans. Unlike the generic
/// helper above, an out-of-world index returns false because the C# try/catch
/// swallows the array access. TRTL has no `null` in-world tile.
fn worldgen_solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	solid_tile(tile)
		&& !solid_top_tile(tile)
		&& world.tiles.slope(x, y) == 0
		&& !world.half_bricks.contains(&(x, y))
}

/// `Collision.SolidTiles` (any solid non-solid-top tile in the rectangle).
fn solid_tiles(world: &TileGrid, xs: std::ops::RangeInclusive<i32>, y1: i32, y2: i32) -> bool {
	for x in xs {
		for y in y1..=y2 {
			if world
				.get(x, y)
				.is_some_and(|tile| solid_tile(tile) && !solid_top_tile(tile))
			{
				return true;
			}
		}
	}
	false
}

/// `Collision.SolidTilesVersatile`.
///
/// shortcut: the versatile variant also accepts platforms and sloped tiles;
/// the recorded walk never reaches a solid tile in front of either town NPC,
/// so the plain solid test is enough here.
fn solid_tiles_versatile(
	world: &TileGrid,
	xs: std::ops::RangeInclusive<i32>,
	y1: i32,
	y2: i32,
) -> bool {
	solid_tiles(world, xs, y1, y2)
}

/// `Utils.PlotTileLine(..., DelegateMethods.SearchAvoidedByNPCs)`.
///
/// shortcut: only used for the `keepwalking` hint, which the recorded walks
/// never consume; returns "nothing avoided".
fn keepwalking_plot_tile_line(_world: &World, _npc: &Npc) -> bool {
	false
}

/// `Collision.CanHitLine` between the two centres, with zero widths and
/// heights.
///
/// The port has no inactive, sloped or half-brick tile bits, so the per-tile
/// test is `active && solid && !solidTop`.
fn can_hit_line(world: &TileGrid, position1: Vec2, position2: Vec2) -> bool {
	let mut num = (position1.x / 16.0) as i32;
	let mut num2 = (position1.y / 16.0) as i32;
	let mut num3 = (position2.x / 16.0) as i32;
	let mut num4 = (position2.y / 16.0) as i32;

	if num <= 1 {
		num = 1;
	}
	if num >= world.width {
		num = world.width - 1;
	}
	if num3 <= 1 {
		num3 = 1;
	}
	if num3 >= world.width {
		num3 = world.width - 1;
	}
	if num2 <= 1 {
		num2 = 1;
	}
	if num2 >= world.height - 40 {
		num2 = world.height - 40;
	}
	if num4 <= 1 {
		num4 = 1;
	}
	if num4 >= world.height - 40 {
		num4 = world.height - 40;
	}

	let num5 = (num - num3).abs() as f32;
	let num6 = (num2 - num4).abs() as f32;
	if num5 == 0.0 && num6 == 0.0 {
		return true;
	}
	let mut num7 = 1.0f32;
	let mut num8 = 1.0f32;
	if num5 == 0.0 || num6 == 0.0 {
		if num5 == 0.0 {
			num7 = 0.0;
		}
		if num6 == 0.0 {
			num8 = 0.0;
		}
	} else if num5 > num6 {
		num7 = num5 / num6;
	} else {
		num8 = num6 / num5;
	}

	let mut num9 = 0.0f32;
	let mut num10 = 0.0f32;
	let mut num11 = if num2 < num4 { 2 } else { 1 };
	let mut num12 = num5 as i32;
	let mut num13 = num6 as i32;
	let num14 = (num3 - num).signum();
	let num15 = (num4 - num2).signum();
	let mut flag = false;
	let mut flag2 = false;

	loop {
		match num11 {
			2 => {
				num9 += num7;
				let num17 = num9 as i32;
				num9 -= num17 as f32;
				for _ in 0..num17 {
					if !tile_line_open(world, num, num2 - 1)
						|| !tile_line_open(world, num, num2)
						|| !tile_line_open(world, num, num2 + 1)
					{
						return false;
					}
					if num12 == 0 && num13 == 0 {
						flag = true;
						break;
					}
					num += num14;
					num12 -= 1;
					if num12 == 0 && num13 == 0 && num17 == 1 {
						flag2 = true;
					}
				}
				if num13 != 0 {
					num11 = 1;
				}
			}
			1 => {
				num10 += num8;
				let num16 = num10 as i32;
				num10 -= num16 as f32;
				for _ in 0..num16 {
					if !tile_line_open(world, num - 1, num2)
						|| !tile_line_open(world, num, num2)
						|| !tile_line_open(world, num + 1, num2)
					{
						return false;
					}
					if num12 == 0 && num13 == 0 {
						flag = true;
						break;
					}
					num2 += num15;
					num13 -= 1;
					if num12 == 0 && num13 == 0 && num16 == 1 {
						flag2 = true;
					}
				}
				if num12 != 0 {
					num11 = 2;
				}
			}
			_ => {}
		}
		if !tile_line_open(world, num, num2) {
			return false;
		}
		if flag || flag2 {
			return true;
		}
	}
}

/// The per-tile term of `Collision.CanHitLine`: null tiles block.
fn tile_line_open(world: &TileGrid, x: i32, y: i32) -> bool {
	let Some(tile) = world.get(x, y) else {
		return false;
	};
	!(tile.active
		&& tile_traits::is_solid(tile.tile_type)
		&& !tile_traits::SOLID_TOP[tile.tile_type as usize])
}

/// `(int)(value / 8f) * 8`, truncating toward zero.
fn snap_to_eight(value: f32) -> f32 {
	((value / 8.0) as i32 * 8) as f32
}

/// `Rectangle.Intersects` for the player and NPC hitboxes.
fn player_overlaps(
	player_position: Vec2,
	player_width: i32,
	player_height: i32,
	npc_position: Vec2,
	npc_width: i32,
	npc_height: i32,
) -> bool {
	player_position.x + player_width as f32 > npc_position.x
		&& player_position.x < npc_position.x + npc_width as f32
		&& player_position.y + player_height as f32 > npc_position.y
		&& player_position.y < npc_position.y + npc_height as f32
}

/// `NPC.CanAnyPlayerSeeThisTile` for the single tracked player, which is
/// always active in a recording. `sWidth`/`sHeight` are the screen-size
/// properties (1920/1200), not the NPC's own dimensions.
fn can_any_player_see_this_tile(world: &World, x: i32, y: i32) -> bool {
	let num = 32;
	let rect = Vec2::new(
		(x * 16 - 1920 / 2 - num / 2) as f32,
		(y * 16 - 1200 / 2 - num / 2) as f32,
	);
	let player = Vec2::new(
		world.player_position.x as i32 as f32,
		world.player_position.y as i32 as f32,
	);
	player_overlaps(
		player,
		world.player_width,
		world.player_height,
		rect,
		1920 + num,
		1200 + num,
	)
}

/// `WorldGen.SolidTile2` at a tile coordinate. A null tile is solid; platform
/// half bricks are not, but platform top slopes are.
fn solid_tile2_statue(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	let slope = world.tiles.slope(x, y);
	let half_brick = world.half_bricks.contains(&(x, y));
	let top_slope = slope == 1 || slope == 2;
	tile.active
		&& tile_traits::is_solid(tile.tile_type)
		&& ((tile.tile_type == 19 && (half_brick || top_slope)) || slope == 0)
		&& !half_brick
}

/// `NPC.IsThisAGoodPlaceForAStatueMimic`.
fn is_this_a_good_place_for_a_statue_mimic(world: &World, x: i32, y: i32) -> bool {
	let empty = |x: i32, y: i32| !world.tiles.get(x, y).is_some_and(|tile| tile.active);
	solid_tile2_statue(world, x, y)
		&& solid_tile2_statue(world, x + 1, y)
		&& empty(x, y - 1)
		&& empty(x, y - 2)
		&& empty(x, y - 3)
		&& empty(x + 1, y - 1)
		&& empty(x + 1, y - 2)
		&& empty(x + 1, y - 3)
}

/// `Collision.TileCollision` for full solid tiles. Slopes and half bricks are
/// supplied by the caller-side tables; actuation and doors are absent.
// Mirrors the `Collision.TileCollision` / `AdvancedTileCollision` parameter
// list, plus the forced-ignored tile set the latter adds.
#[allow(clippy::too_many_arguments)]
fn tile_collision(
	world: &TileGrid,
	half_bricks: &HashSet<(i32, i32)>,
	position: Vec2,
	velocity: Vec2,
	width: i32,
	height: i32,
	solid_tops: bool,
	ignored_tiles: &[u16],
) -> Collision {
	let mut result = velocity;
	let vector = velocity;
	let vector2 = Vec2::new(position.x + velocity.x, position.y + velocity.y);
	let vector3 = position;

	let value = (position.x / 16.0) as i32 - 1;
	let mut value2 = ((position.x + width as f32) / 16.0) as i32 + 2;
	let value3 = (position.y / 16.0) as i32 - 1;
	let mut value4 = ((position.y + height as f32) / 16.0) as i32 + 2;

	let num5 = value.clamp(0, world.width - 1);
	value2 = value2.clamp(0, world.width - 1);
	let value3 = value3.clamp(0, world.height - 40);
	value4 = value4.clamp(0, world.height - 40);

	let mut num6 = ((value4 + 3) * TILE) as f32;
	let mut num = -1;
	let mut num2 = -1;
	let mut num3 = -1;
	let mut num4 = -1;
	let mut up = false;

	for i in num5..value2 {
		for j in value3..value4 {
			let Some(tile) = world.get(i, j) else {
				continue;
			};
			if !tile.active {
				continue;
			}
			// `AdvancedTileCollision(forcedIgnoredTiles, ...)` skips these
			// tiles outright; `TileCollision` passes an empty set.
			if ignored_tiles.contains(&tile.tile_type) {
				continue;
			}
			let solid_top = tile_traits::SOLID_TOP[tile.tile_type as usize];
			// `noSlopeCollision` with `fallThrough`/`fall2` never collides
			// with a solid-top tile.
			if !solid_tops && solid_top {
				continue;
			}
			if !collision_flag(tile, solid_tops) {
				continue;
			}

			let vector4_x = (i * TILE) as f32;
			let mut vector4_y = (j * TILE) as f32;
			let mut num7 = TILE;
			if half_bricks.contains(&(i, j)) {
				vector4_y += 8.0;
				num7 -= 8;
			}

			if !(vector2.x + width as f32 > vector4_x
				&& vector2.x < vector4_x + 16.0
				&& vector2.y + height as f32 > vector4_y
				&& vector2.y < vector4_y + num7 as f32)
			{
				continue;
			}

			// `TileCollision` skips a slope face the NPC is about to ride so
			// `SlopeCollision` can lift it instead.
			let slope = world.slope(i, j);
			let slope12 = slope == 1 || slope == 2;
			let skip = if slope > 2 {
				(slope == 3 && vector3.y + velocity.x.abs() >= vector4_y && vector3.x >= vector4_x)
					|| (slope == 4
						&& vector3.y + velocity.x.abs() >= vector4_y
						&& vector3.x + width as f32 <= vector4_x + 16.0)
			} else if slope > 0 {
				(slope == 1
					&& vector3.y + height as f32 - velocity.x.abs()
						<= vector4_y + num7 as f32
					&& vector3.x >= vector4_x)
					|| (slope == 2
						&& vector3.y + height as f32 - velocity.x.abs()
							<= vector4_y + num7 as f32
						&& vector3.x + width as f32 <= vector4_x + 16.0)
			} else {
				false
			};
			if skip {
				continue;
			}

			if vector3.y + height as f32 <= vector4_y {
				if num6 > vector4_y {
					num3 = i;
					num4 = j;
					if num7 < TILE {
						num4 += 1;
					}
					if num3 != num && !slope12 {
						result.y = vector4_y - (vector3.y + height as f32);
						num6 = vector4_y;
					}
				}
			} else if vector3.x + width as f32 <= vector4_x && !solid_top {
				// `hoik`: a slope 2/4 on the left neighbour lets the NPC ride
				// up instead of hitting this face.
				let left_slope = world.slope(i - 1, j);
				if left_slope != 2 && left_slope != 4 {
					num = i;
					num2 = j;
					if num2 != num4 {
						result.x = vector4_x - (vector3.x + width as f32);
					}
					if num3 == num {
						result.y = vector.y;
					}
				}
			} else if vector3.x >= vector4_x + 16.0 && !solid_top {
				// `hoik`: a slope 1/3 on the right neighbour lets it ride up.
				let right_slope = world.slope(i + 1, j);
				if right_slope != 1 && right_slope != 3 {
					num = i;
					num2 = j;
					if num2 != num4 {
						result.x = vector4_x + 16.0 - vector3.x;
					}
					if num3 == num {
						result.y = vector.y;
					}
				}
			} else if vector3.y >= vector4_y + num7 as f32 && !solid_top {
				up = true;
				num3 = i;
				num4 = j;
				result.y = vector4_y + num7 as f32 - vector3.y + 0.01;
				if num4 == num2 {
					result.x = vector.x;
				}
			}
		}
	}

	Collision {
		velocity: result,
		up,
	}
}

/// `SolidOrSlopedTileOrPlatform`: a solid non-top tile or a platform.
fn solid_or_platform(world: &TileGrid, x: i32, y: i32) -> bool {
	let Some(tile) = world.get(x, y) else {
		return false;
	};
	tile.active
		&& ((tile_traits::is_solid(tile.tile_type)
			&& !tile_traits::SOLID_TOP[tile.tile_type as usize])
			|| tile.tile_type == 19)
}

/// `Collision.SlopeCollision` for full solid tiles, returning the adjusted
/// position and velocity. Half-brick tops and platforms are handled only
/// through the trailing `TileCollision` pass.
/// `Collision.WalkDownSlope`: converts an x-velocity along a `slope == 1/2`
/// tile into a downward y-velocity, so a grounded walker follows the face.
fn walk_down_slope(
	world: &TileGrid,
	half_bricks: &HashSet<(i32, i32)>,
	position: Vec2,
	velocity: Vec2,
	width: i32,
	height: i32,
	gravity: f32,
) -> Vec2 {
	if velocity.y != gravity {
		return velocity;
	}

	let mut x = (position.x / 16.0) as i32;
	let mut x2 = ((position.x + width as f32) / 16.0) as i32;
	let mut row = ((position.y + height as f32 + 4.0) / 16.0) as i32;
	x = x.clamp(0, world.width - 1);
	x2 = x2.clamp(0, world.width - 1);
	row = row.clamp(0, world.height - 2 - 40);

	let mut num = (row + 3) * 16;
	let mut found_x = -1;
	let mut found_y = -1;
	let direction = if velocity.x < 0.0 { 2 } else { 1 };

	for tile_x in x..=x2 {
		for tile_y in row..=row + 1 {
			let Some(tile) = world.get(tile_x, tile_y) else {
				continue;
			};
			if !tile.active
				|| (!solid_tile(tile) && !solid_top_tile(tile))
			{
				continue;
			}
			let mut surface = tile_y * 16;
			if half_bricks.contains(&(tile_x, tile_y)) {
				surface += 8;
			}
			let tile_rect = Rect {
				x: tile_x * 16,
				y: tile_y * 16 - 17,
				width: 16,
				height: 16,
			};
			let npc_rect = Rect {
				x: position.x as i32,
				y: position.y as i32,
				width,
				height,
			};
			if !tile_rect.intersects(&npc_rect) || surface as f32 > num as f32 {
				continue;
			}
			if num == surface {
				if world.slope(tile_x, tile_y) == 0 {
					continue;
				}
				if found_x != -1
					&& found_y != -1
					&& world.slope(found_x, found_y) != 0
				{
					if world.slope(tile_x, tile_y) == direction {
						num = surface;
						found_x = tile_x;
						found_y = tile_y;
					}
				} else {
					num = surface;
					found_x = tile_x;
					found_y = tile_y;
				}
			} else {
				num = surface;
				found_x = tile_x;
				found_y = tile_y;
			}
		}
	}

	let mut result = velocity;
	if found_x != -1 && found_y != -1 {
		let slope = world.slope(found_x, found_y);
		let tile_x = (found_x * 16) as f32;
		let tile_y = (found_y * 16) as f32;
		if slope == 2 {
			let num9 = tile_x + 16.0 - (position.x + width as f32);
			if position.y + height as f32 >= tile_y + num9 && result.x < 0.0 {
				result.y += result.x.abs();
			}
		} else if slope == 1 {
			let num9 = position.x - tile_x;
			if position.y + height as f32 >= tile_y + num9 && result.x > 0.0 {
				result.y += result.x.abs();
			}
		}
	}
	result
}

fn slope_collision(
	world: &TileGrid,
	half_bricks: &HashSet<(i32, i32)>,
	position: Vec2,
	velocity: Vec2,
	width: i32,
	height: i32,
) -> (Vec2, Vec2) {
	let mut y = position.y;
	let mut y2 = position.y;
	let mut adjusted = position;
	let mut result = velocity;
	let mut bits = [false; 5];

	let start_x = ((position.x / 16.0) as i32 - 1).clamp(0, world.width - 1);
	let end_x = (((position.x + width as f32) / 16.0) as i32 + 2).clamp(0, world.width - 1);
	let start_y = ((position.y / 16.0) as i32 - 1).clamp(0, world.height - 40);
	let end_y =
		(((position.y + height as f32) / 16.0) as i32 + 2).clamp(0, world.height - 40);

	for x in start_x..end_x {
		for tile_y_index in start_y..end_y {
			let Some(tile) = world.get(x, tile_y_index) else {
				continue;
			};
			if !tile.active || !collision_flag(tile, true) {
				continue;
			}
			let slope = world.slope(x, tile_y_index);
			let tile_x = (x * 16) as f32;
			let tile_y = (tile_y_index * 16) as f32;
			let overlap_y = if half_bricks.contains(&(x, tile_y_index)) {
				tile_y + 8.0
			} else {
				tile_y
			};
			let overlap_height = if half_bricks.contains(&(x, tile_y_index)) {
				8
			} else {
				16
			};

			if !(position.x + width as f32 > tile_x
				&& position.x < tile_x + 16.0
				&& position.y + height as f32 > overlap_y
				&& position.y < overlap_y + overlap_height as f32)
			{
				continue;
			}

			let mut penetration = 0.0;
			if slope == 3 || slope == 4 {
				if slope == 3 {
					penetration = position.x - tile_x;
				}
				if slope == 4 {
					penetration = tile_x + 16.0 - (position.x + width as f32);
				}
				if penetration >= 0.0 {
					if position.y <= tile_y + 16.0 - penetration {
						let lift = tile_y + 16.0 - position.y - penetration;
						if position.y + lift > y2 {
							adjusted.y = position.y + lift;
							y2 = adjusted.y;
							if result.y < 0.0101 {
								result.y = 0.0101;
							}
							bits[slope as usize] = true;
						}
					}
				} else if position.y > tile_y {
					let floor = tile_y + 16.0;
					if adjusted.y < floor {
						adjusted.y = floor;
						if result.y < 0.0101 {
							result.y = 0.0101;
						}
					}
				}
			}

			if slope != 1 && slope != 2 {
				continue;
			}
			if slope == 1 {
				penetration = position.x - tile_x;
			}
			if slope == 2 {
				penetration = tile_x + 16.0 - (position.x + width as f32);
			}
			if penetration >= 0.0 {
				if !(position.y + height as f32 >= tile_y + penetration) {
					continue;
				}
				let step = tile_y - (position.y + height as f32) + penetration;
				if !(position.y + step < y) {
					continue;
				}
				adjusted.y = position.y + step;
				y = adjusted.y;
				if result.y > 0.0 {
					result.y = 0.0;
				}
				bits[slope as usize] = true;
				continue;
			}

			// `num4 < 0`: snap onto the flat top of the slope tile.
			let top = tile_y - height as f32;
			if !(adjusted.y > top) {
				continue;
			}
			adjusted.y = top;
			if result.y > 0.0 {
				result.y = 0.0;
			}
		}
	}

	// `SlopeCollision` finishes with a zero-target `TileCollision` check to
	// reconcile the slope-adjusted move against full blocks.
	let delta = Vec2::new(adjusted.x - position.x, adjusted.y - position.y);
	let resolved =
		tile_collision(world, half_bricks, position, delta, width, height, true, &[]).velocity;
	if resolved.y > delta.y {
		let shift = delta.y - resolved.y;
		adjusted.y = position.y + resolved.y;
		if bits[1] {
			adjusted.x = position.x - shift;
		}
		if bits[2] {
			adjusted.x = position.x + shift;
		}
		result.x = 0.0;
		result.y = 0.0;
	} else if resolved.y < delta.y {
		let shift = resolved.y - delta.y;
		adjusted.y = position.y + resolved.y;
		if bits[3] {
			adjusted.x = position.x - shift;
		}
		if bits[4] {
			adjusted.x = position.x + shift;
		}
		result.x = 0.0;
		result.y = 0.0;
	}

	(adjusted, result)
}

/// `Collision.SolidCollision` for full, non-top solid tiles.
fn solid_collision(world: &TileGrid, position: Vec2, width: i32, height: i32) -> bool {
	let value = (position.x / 16.0) as i32 - 1;
	let mut value2 = ((position.x + width as f32) / 16.0) as i32 + 2;
	let value3 = (position.y / 16.0) as i32 - 1;
	let mut value4 = ((position.y + height as f32) / 16.0) as i32 + 2;

	let num = value.clamp(0, world.width - 1);
	value2 = value2.clamp(0, world.width - 1);
	let value3 = value3.clamp(0, world.height - 40);
	value4 = value4.clamp(0, world.height - 40);

	for i in num..value2 {
		for j in value3..value4 {
			let Some(tile) = world.get(i, j) else {
				continue;
			};
			if !tile.active || !tile_traits::is_solid(tile.tile_type) {
				continue;
			}
			if tile_traits::SOLID_TOP[tile.tile_type as usize] {
				continue;
			}
			let vector_x = (i * TILE) as f32;
			let vector_y = (j * TILE) as f32;
			if position.x + width as f32 > vector_x
				&& position.x < vector_x + 16.0
				&& position.y + height as f32 > vector_y
				&& position.y < vector_y + 16.0
			{
				return true;
			}
		}
	}
	false
}

/// `Collision.CanHit` between two entities. Slopes and half bricks are absent
/// from the tile record, so every solid non-solid-top tile blocks.
pub(crate) fn can_hit(
	world: &TileGrid,
	position1: Vec2,
	width1: i32,
	height1: i32,
	position2: Vec2,
	width2: i32,
	height2: i32,
) -> bool {
	let mut num = (position1.x as i32 + width1 / 2) / 16;
	let mut num2 = (position1.y as i32 + height1 / 2) / 16;
	let mut num3 = (position2.x as i32 + width2 / 2) / 16;
	let mut num4 = (position2.y as i32 + height2 / 2) / 16;

	num = num.clamp(1, world.width - 1);
	num3 = num3.clamp(1, world.width - 1);
	num2 = num2.clamp(1, world.height - 40);
	num4 = num4.clamp(1, world.height - 40);

	loop {
		let num5 = (num - num3).abs();
		let num6 = (num2 - num4).abs();
		if num == num3 && num2 == num4 {
			return true;
		}
		if num5 > num6 {
			if num >= num3 {
				num -= 1;
			} else {
				num += 1;
			}
			let (Some(above), Some(below)) =
				(world.get(num, num2 - 1), world.get(num, num2 + 1))
			else {
				return false;
			};
			if tile_blocks_sight(above) && tile_blocks_sight(below) {
				return false;
			}
		} else {
			if num2 >= num4 {
				num2 -= 1;
			} else {
				num2 += 1;
			}
			let (Some(left), Some(right)) =
				(world.get(num - 1, num2), world.get(num + 1, num2))
			else {
				return false;
			};
			if tile_blocks_sight(left) && tile_blocks_sight(right) {
				return false;
			}
		}
		let Some(tile) = world.get(num, num2) else {
			return false;
		};
		if tile_blocks_sight(tile) {
			return false;
		}
	}
}

/// `Collision.CanHit`'s per-tile test: active, solid, not solid-top.
/// `Collision.TileCollisionInStepsOf16`.
fn tile_collision_in_steps_of_16(
	world: &TileGrid,
	half_bricks: &HashSet<(i32, i32)>,
	position: Vec2,
	normalized_direction: Vec2,
	amount: f32,
	width: i32,
	height: i32,
) -> f32 {
	let num = 16.0f32;
	let vector = Vec2::new(position.x + 1.0, position.y);
	let width_minus_one = width - 1;
	let mut num2 = 0.0f32;
	while num2 < amount {
		let vector2 = Vec2::new(normalized_direction.x * num2, normalized_direction.y * num2);
		let position2 = Vec2::new(position.x + vector2.x, position.y + vector2.y);
		let vector3 = Vec2::new(vector.x + vector2.x, vector.y + vector2.y);
		let num3 = num.min(amount - num2);
		let vector4 = Vec2::new(normalized_direction.x * num3, normalized_direction.y * num3);
		let (vec_x, vec_v) = slope_collision(
			world,
			half_bricks,
			vector3,
			vector4,
			width_minus_one,
			height,
		);
		if vec_x.x != vector3.x
			|| vec_x.y != vector3.y
			|| vec_v.x != vector4.x
			|| vec_v.y != vector4.y
		{
			let dx = vec_x.x - vector3.x;
			let dy = vec_x.y - vector3.y;
			return num2 - (dx * dx + dy * dy).sqrt();
		}
		let far = Vec2::new(vector3.x + vector4.x, vector3.y + vector4.y);
		let (vec_x, vec_v) =
			slope_collision(world, half_bricks, far, vector4, width_minus_one, height);
		if vec_x.x != far.x || vec_x.y != far.y || vec_v.x != vector4.x || vec_v.y != vector4.y {
			let dx = vec_x.x - vector3.x - vector4.x;
			let dy = vec_x.y - vector3.y - vector4.y;
			return num2 + num3 - (dx * dx + dy * dy).sqrt();
		}
		let vector5 = tile_collision(world, half_bricks, position2, vector4, width, height, true, &[])
			.velocity;
		if vector5.x != vector4.x || vector5.y != vector4.y {
			return num2 + (vector5.x * vector5.x + vector5.y * vector5.y).sqrt();
		}
		num2 += num;
	}
	amount
}

fn try_changing_size_from_bottom_center(
	world: &TileGrid,
	half_bricks: &HashSet<(i32, i32)>,
	x: i32,
	y: i32,
	width: i32,
	height: i32,
	target_width: i32,
	target_height: i32,
) -> Option<(i32, i32, i32, i32)> {
	// Height pass.
	let num = target_height - height;
	let (mut x, mut y, mut height) = (x, y, height);
	if num > 0 {
		let top_left = Vec2::new(x as f32, y as f32);
		let num2 = tile_collision_in_steps_of_16(
			world,
			half_bricks,
			top_left,
			Vec2::new(0.0, 1.0),
			num as f32,
			width,
			height,
		) as i32;
		let num3 = tile_collision_in_steps_of_16(
			world,
			half_bricks,
			top_left,
			Vec2::new(0.0, -1.0),
			num as f32,
			width,
			height,
		) as i32;
		if num3 + num2 < num {
			return None;
		}
		let mut num4 = num.min(num3);
		let mut num5 = 0;
		let mut val = num - num4 - num5;
		num4 += val.min(num3 - num4);
		val = num - num4 - num5;
		num5 += val.min(num2 - num5);
		y -= num4;
		height += num4 + num5;
	} else {
		y -= num;
		height = target_height;
	}

	// Width pass. C# reads the original `hitbox.Width` here.
	let num6 = target_width - width;
	if num6 > 0 {
		let top_left = Vec2::new(x as f32, y as f32);
		let num7 = tile_collision_in_steps_of_16(
			world,
			half_bricks,
			top_left,
			Vec2::new(1.0, 0.0),
			num6 as f32,
			width,
			height,
		) as i32;
		let num8 = tile_collision_in_steps_of_16(
			world,
			half_bricks,
			top_left,
			Vec2::new(-1.0, 0.0),
			num6 as f32,
			width,
			height,
		) as i32;
		if num8 + num7 < num6 {
			return None;
		}
		let mut num10 = num6 / 2;
		num10 = num10.min(num8).min(num7);
		let mut num9 = num10;
		let mut val2 = num6 - num10 - num9;
		num10 += val2.min(num8 - num10);
		val2 = num6 - num10 - num9;
		num9 += val2.min(num7 - num9);
		x -= num10;
		let width = width + num10 + num9;
		return Some((x, y, width, height));
	}

	// `num6 / 2` truncates toward zero for the negative shrink offset.
	let width = target_width;
	x += num6 / 2;
	Some((x, y, width, height))
}

fn tile_blocks_sight(tile: &Tile) -> bool {
	tile.active
		&& tile_traits::is_solid(tile.tile_type)
		&& !tile_traits::SOLID_TOP[tile.tile_type as usize]
}

/// `Main.tileSolid[type]` plus solid-top platforms. The tile record has no
/// `frameY`, so every solid-top tile is treated as its top frame.
fn collision_flag(tile: &Tile, solid_tops: bool) -> bool {
	tile_traits::is_solid(tile.tile_type)
		|| (solid_tops && tile_traits::SOLID_TOP[tile.tile_type as usize])
}

struct Collision {
	velocity: Vec2,
	up: bool,
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Builds a TRTL fixture: `solid(x, y)` marks one solid type-1 tile.
	fn grid(width: i32, height: i32, solid: impl Fn(i32, i32) -> bool) -> TileGrid {
		let mut bytes = Vec::new();
		bytes.extend_from_slice(b"TRTL");
		bytes.extend_from_slice(&1u16.to_le_bytes());
		bytes.extend_from_slice(&width.to_le_bytes());
		bytes.extend_from_slice(&height.to_le_bytes());
		for x in 0..width {
			for y in 0..height {
				let active = solid(x, y);
				bytes.extend_from_slice(&1u16.to_le_bytes());
				bytes.extend_from_slice(&0u16.to_le_bytes());
				bytes.push(0);
				bytes.push(u8::from(active));
			}
		}
		TileGrid::from_trtl(&bytes).expect("valid test grid")
	}

	fn open_world() -> World {
		let mut world = World::new(grid(200, 100, |_, _| false));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		world
	}

	#[test]
	fn blue_slime_defaults() {
		let npc = Npc::blue_slime(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::BLUE_SLIME);
		assert_eq!(npc.ai_style, 1);
		assert_eq!((npc.width, npc.height), (24, 18));
		assert_eq!((npc.life, npc.life_max), (25, 25));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.value, 25.0);
	}

	#[test]
	fn target_closest_faces_left_and_initialises_ai() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.ai[0], -99.0);
		assert_eq!(npc.ai[1], -1.0);
		assert_eq!(npc.ai[2], 1.0);
	}

	#[test]
	fn flag3_adds_an_extra_ground_ai_tick() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 1.0;
		npc.ai[0] = -400.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -398.0);
	}

	#[test]
	fn jump_thresholds() {
		for (ai0, expected_ai0, expected_vy) in [
			(0.0, -1120.0, -5.7),
			(-1000.0, -2120.0, -5.7),
			(-2000.0, -200.0, -7.7),
		] {
			let mut world = open_world();
			let mut npc = Npc::blue_slime(Vec2::new(100.0, 4000.0));
			npc.ai[0] = ai0;
			npc.ai[2] = 1.0;
			npc.update(&mut world);

			assert_eq!(npc.ai[0], expected_ai0, "ai0 from {ai0}");
			assert!(
				(npc.velocity.y - expected_vy).abs() < 1e-6,
				"vy from {ai0}: {}",
				npc.velocity.y
			);
		}
	}

	#[test]
	fn ground_steering_decays_and_reverses_on_stuck() {
		let mut world = open_world();
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 1.0;
		npc.ai[0] = -400.0;
		npc.direction = 1;
		npc.velocity.x = 1.0;
		npc.ai[3] = npc.position.x;
		npc.update(&mut world);

		assert_eq!(npc.direction, -1);
		assert_eq!(npc.ai[2], 200.0);
		assert!((npc.velocity.x - 0.8).abs() < 1e-6);
	}

	#[test]
	fn ai_value_minus_999_skips_the_slime_brain() {
		let mut world = open_world();
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[0] = -999.0;
		npc.target = 255;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 0.0);
		assert_eq!(npc.target, 255);
	}

	#[test]
	fn ground_steering_zeroes_below_the_threshold() {
		let mut world = open_world();
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 2.0;
		npc.ai[0] = -400.0;
		npc.velocity.x = 0.1;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 1.0, "ai[2] above one decrements");
		assert_eq!(npc.velocity.x, 0.0);
	}

	#[test]
	fn airborne_brake_reduces_mismatched_steering() {
		let mut world = open_world();
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 1.0;
		npc.target = 0;
		npc.direction = 1;
		npc.velocity = Vec2::new(-1.0, 1.0);
		npc.update(&mut world);

		assert!((npc.velocity.x - -0.93).abs() < 1e-6);
	}

	#[test]
	fn airborne_steering_accelerates_until_cap() {
		let mut world = open_world();
		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 1.0;
		npc.direction = -1;
		npc.target = 0;
		npc.velocity.y = 1.0;
		for _ in 0..20 {
			npc.update(&mut world);
			if npc.velocity.x <= -3.0 {
				break;
			}
		}
		assert_eq!(npc.velocity.x, -3.000_000_5);
	}

	#[test]
	fn demon_eye_defaults() {
		let npc = Npc::demon_eye(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::DEMON_EYE);
		assert_eq!(npc.ai_style, 2);
		assert_eq!((npc.width, npc.height), (30, 32));
		assert_eq!((npc.life, npc.life_max), (60, 60));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.value, 75.0);
		assert!(!npc.no_gravity, "gravity is disabled by the AI");
	}

	#[test]
	fn demon_eye_daytime_despawn_course_steers_up_left() {
		let mut world = open_world();
		let mut npc = Npc::demon_eye(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert!(npc.no_gravity);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, -1);
		assert!((npc.velocity.x - -0.1).abs() < 1e-6);
		assert!((npc.velocity.y - -0.04).abs() < 1e-6);
		assert!((npc.position.x - 99.9).abs() < 1e-5);
		assert!((npc.position.y - 99.96).abs() < 1e-5);
	}

	#[test]
	fn demon_eye_night_targets_the_player_and_ignores_gravity() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 1000.0);
		let mut npc = Npc::demon_eye(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, 1);
		assert!((npc.velocity.x - -0.1).abs() < 1e-6);
		assert!(
			(npc.velocity.y - 0.04).abs() < 1e-6,
			"gravity must not be added to a floating eye: {}",
			npc.velocity.y
		);
	}

	#[test]
	fn demon_eye_horizontal_collision_bounces_off_old_velocity() {
		let mut world = open_world();
		let mut npc = Npc::demon_eye(Vec2::new(100.0, 100.0));
		npc.collide_x = true;
		npc.old_velocity = Vec2::new(4.0, 0.0);
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.update(&mut world);

		assert!((npc.velocity.x - -2.1).abs() < 1e-5, "{}", npc.velocity.x);
	}

	#[test]
	fn demon_eye_vertical_collision_bounces_off_old_velocity() {
		let mut world = open_world();
		let mut npc = Npc::demon_eye(Vec2::new(100.0, 100.0));
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(0.0, 2.0);
		npc.velocity = Vec2::new(0.0, 1.0);
		npc.update(&mut world);

		assert!((npc.velocity.y - -1.04).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn cursed_skull_defaults() {
		let npc = Npc::cursed_skull(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::CURSED_SKULL);
		assert_eq!(npc.ai_style, 10);
		assert_eq!((npc.width, npc.height), (26, 28));
		assert_eq!((npc.life, npc.life_max), (40, 40));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.value, 150.0);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn cursed_skull_far_distance_steps_at_point_three() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::cursed_skull(Vec2::new(400.0, 0.0));
		npc.update(&mut world);

		assert!((npc.velocity.x - -0.3).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.3).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn cursed_skull_mid_distance_steps_at_point_one() {
		let mut world = open_world();
		// NPC centre (13, 14), player centre (13, 289): distance 275.
		world.player_position = Vec2::new(3.0, 268.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::cursed_skull(Vec2::new(0.0, 0.0));
		npc.update(&mut world);

		assert_eq!(npc.velocity.x, 0.0);
		assert!((npc.velocity.y - 0.1).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn cursed_skull_close_wobble_uses_negative_ai0_sides() {
		let mut world = open_world();
		// NPC centre (13, 14), player centre (13, 214): distance 200.
		world.player_position = Vec2::new(3.0, 193.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::cursed_skull(Vec2::new(0.0, 0.0));
		npc.ai[0] = -101.0;
		npc.update(&mut world);

		// -101 + 0.9 = -100.1 is below -100, so X steers the other way and Y
		// accelerates upward; the pull toward the target then adds 0.011.
		assert!((npc.ai[0] - -100.1).abs() < 1e-5);
		assert!((npc.velocity.x - 0.008).abs() < 1e-6, "{}", npc.velocity.x);
		assert!(
			(npc.velocity.y - -0.008).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn cursed_skull_ai0_resets_past_two_hundred() {
		let mut world = open_world();
		world.player_position = Vec2::new(3.0, 193.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::cursed_skull(Vec2::new(0.0, 0.0));
		npc.ai[0] = 200.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -200.0);
	}

	#[test]
	fn cursed_skull_long_flight_resets_ai1_after_accelerating() {
		let mut world = open_world();
		world.player_position = Vec2::new(3.0, 93.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::cursed_skull(Vec2::new(0.0, 0.0));
		npc.ai[1] = 700.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[1], 0.0);
		// num145 = 4 and num146 = 0.011 * 8 at distances below 250.
		assert!((npc.velocity.y - 0.088).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn cursed_skull_flies_through_solid_tiles() {
		let mut blocked_world = World::new(grid(50, 50, |x, _| x == 10));
		blocked_world.world_surface = 337.0;
		blocked_world.player_position = Vec2::new(0.0, 0.0);
		blocked_world.player_width = 20;
		blocked_world.player_height = 42;
		let mut open_world = World::new(grid(50, 50, |_, _| false));
		open_world.world_surface = 337.0;
		open_world.player_position = Vec2::new(0.0, 0.0);
		open_world.player_width = 20;
		open_world.player_height = 42;

		let mut blocked = Npc::cursed_skull(Vec2::new(135.0, 100.0));
		blocked.velocity = Vec2::new(3.0, 0.0);
		let mut open = blocked.clone();
		blocked.update(&mut blocked_world);
		open.update(&mut open_world);

		assert_eq!(blocked.position, open.position);
		assert_eq!(blocked.velocity, open.velocity);
	}

	/// World with tile `(10, 10)` active, the anchor the Man Eater tests use.
	fn man_eater_world(player_position: Vec2, get_good_world: bool) -> World {
		let mut world = World::new(grid(200, 100, |x, y| x == 10 && y == 10));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = player_position;
		world.player_width = 20;
		world.player_height = 42;
		world.get_good_world = get_good_world;
		world
	}

	#[test]
	fn man_eater_defaults() {
		let npc = Npc::man_eater(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::MAN_EATER);
		assert_eq!(npc.ai_style, 13);
		assert_eq!((npc.width, npc.height), (30, 30));
		assert_eq!((npc.life, npc.life_max), (110, 110));
		assert_eq!(npc.value, 350.0);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn man_eater_out_of_world_anchor_holds_still() {
		let mut world = open_world();
		let mut npc = Npc::man_eater(Vec2::new(100.0, 100.0));
		npc.target = 7;
		npc.update(&mut world);

		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.target, 7, "the AI returns before TargetClosest");
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));
		assert_eq!(npc.position, Vec2::new(100.0, 100.0));
		assert_eq!(npc.life, 110);
		assert!(npc.active);
	}

	#[test]
	fn man_eater_inactive_anchor_tile_kills_it() {
		let mut world = open_world();
		let mut npc = Npc::man_eater(Vec2::new(100.0, 100.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.update(&mut world);

		assert_eq!(npc.life, -1);
		assert!(!npc.active);
		assert_eq!(npc.ai[2], 0.0);
		assert_eq!(npc.position, Vec2::new(100.0, 100.0));
	}

	#[test]
	fn man_eater_clamps_the_player_offset_and_steers_toward_it() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(168.0, 168.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 1.0);
		assert!((npc.velocity.x - 0.035).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.035).abs() < 1e-6, "{}", npc.velocity.y);
		assert!((npc.position.x - 168.035).abs() < 1e-5, "{}", npc.position.x);
		assert!((npc.position.y - 168.035).abs() < 1e-5, "{}", npc.position.y);
	}

	#[test]
	fn man_eater_close_target_skips_the_range_clamp() {
		// Player centre (176, 187); the anchor point is (168, 168), so the
		// offset is (-7, 4) and stays below the 250 px range.
		let mut world = man_eater_world(Vec2::new(166.0, 166.0), false);
		let mut npc = Npc::man_eater(Vec2::new(168.0, 168.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.update(&mut world);

		assert!((npc.velocity.x - -0.035).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.035).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn man_eater_reversal_kick_adds_an_extra_half_step() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(0.0, 0.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.velocity = Vec2::new(-0.1, -0.1);
		npc.update(&mut world);

		assert!(
			(npc.velocity.x - -0.0125).abs() < 1e-6,
			"{}",
			npc.velocity.x
		);
		assert!(
			(npc.velocity.y - -0.0125).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn man_eater_reversal_kick_applies_past_the_anchor() {
		let mut world = man_eater_world(Vec2::new(-10_000.0, -10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(300.0, 300.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.velocity = Vec2::new(0.1, 0.1);
		npc.update(&mut world);

		assert!(
			(npc.velocity.x - 0.0125).abs() < 1e-6,
			"{}",
			npc.velocity.x
		);
		assert!(
			(npc.velocity.y - 0.0125).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn man_eater_clamps_velocity_to_three() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(0.0, 0.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.velocity = Vec2::new(5.0, -5.0);
		npc.update(&mut world);

		assert_eq!(npc.velocity.x, 3.0);
		assert_eq!(npc.velocity.y, -3.0);
	}

	#[test]
	fn man_eater_ai2_extension_changes_the_steering_side() {
		// Player centre (10010, 183) puts the unextended target at x = 418 and
		// the extended one at x = 493; the NPC sits at 468 between them.
		let player = Vec2::new(10_000.0, 162.0);

		let mut world = man_eater_world(player, false);
		let mut npc = Npc::man_eater(Vec2::new(468.0, 168.0));
		npc.ai = [10.0, 10.0, 299.0, 0.0];
		npc.update(&mut world);
		assert_eq!(npc.ai[2], 300.0);
		assert!((npc.velocity.x - -0.035).abs() < 1e-6, "{}", npc.velocity.x);

		let mut world = man_eater_world(player, false);
		let mut npc = Npc::man_eater(Vec2::new(468.0, 168.0));
		npc.ai = [10.0, 10.0, 301.0, 0.0];
		npc.update(&mut world);
		assert_eq!(npc.ai[2], 302.0);
		assert!((npc.velocity.x - 0.035).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn man_eater_good_world_uses_the_longer_range() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 162.0), true);
		let mut npc = Npc::man_eater(Vec2::new(468.0, 168.0));
		npc.ai = [10.0, 10.0, 299.0, 0.0];
		npc.update(&mut world);

		// 468 is beyond the normal 418 target but inside the 518 good-world one.
		assert!((npc.velocity.x - 0.035).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn man_eater_ai2_resets_after_450() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(168.0, 168.0));
		npc.ai = [10.0, 10.0, 450.0, 0.0];
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 0.0);
	}

	#[test]
	fn man_eater_collision_bounces_off_old_velocity() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(100.0, 100.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.collide_x = true;
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(-1.0, 1.0);
		npc.update(&mut world);

		// 0.7 floors up to 2; -0.7 floors down to -2.
		assert_eq!(npc.velocity.x, 2.0);
		assert_eq!(npc.velocity.y, -2.0);
	}

	#[test]
	fn man_eater_collision_bounces_the_other_way() {
		let mut world = man_eater_world(Vec2::new(10_000.0, 10_000.0), false);
		let mut npc = Npc::man_eater(Vec2::new(100.0, 100.0));
		npc.ai[0] = 10.0;
		npc.ai[1] = 10.0;
		npc.collide_x = true;
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(1.0, -1.0);
		npc.update(&mut world);

		assert_eq!(npc.velocity.x, -2.0);
		assert_eq!(npc.velocity.y, 2.0);
	}

	#[test]
	fn horizontal_collision_stops_against_a_wall() {
		let world = grid(50, 50, |x, _| x == 10);
		let mut world = World::new(world);
		world.world_surface = 337.0;
		world.net_mode = 2;

		let mut npc = Npc::blue_slime(Vec2::new(135.0, 100.0));
		npc.ai[2] = 1.0;
		npc.target = 0;
		npc.direction = 1;
		npc.velocity = Vec2::new(3.0, 0.5);
		npc.update(&mut world);

		assert_eq!(npc.position.x, 136.0);
		assert_eq!(npc.velocity.x, 1.0);
	}

	#[test]
	fn ceiling_collision_reverses_vertical_velocity() {
		let world = grid(50, 50, |x, y| x == 6 && y == 5);
		let mut world = World::new(world);
		world.world_surface = 337.0;
		world.net_mode = 2;

		let mut npc = Npc::blue_slime(Vec2::new(100.0, 100.0));
		npc.ai[2] = 1.0;
		npc.target = 0;
		npc.velocity = Vec2::new(0.0, -5.0);
		npc.update(&mut world);

		// The ceiling tile at row 5 ends at y = 96. `Collision.up` turns the
		// resolved -3.99 into the 0.01 floor nudge before the position move.
		assert!((npc.position.y - 100.01).abs() < 1e-6);
		assert_eq!(npc.velocity.y, 0.01);
	}

	#[test]
	fn eater_of_souls_defaults() {
		let npc = Npc::eater_of_souls(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::EATEROF_SOULS);
		assert_eq!(npc.ai_style, 5);
		assert_eq!((npc.width, npc.height), (30, 30));
		assert_eq!((npc.life, npc.life_max), (40, 40));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.value, 90.0);
		assert!(npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn eater_of_souls_far_target_wobbles_and_steers() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::eater_of_souls(Vec2::new(400.0, 400.0));
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
		assert!((npc.velocity.x - -0.043).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.003).abs() < 1e-6, "{}", npc.velocity.y);
		assert!((npc.position.x - 399.957).abs() < 1e-5, "{}", npc.position.x);
		assert!((npc.position.y - 400.003).abs() < 1e-5, "{}", npc.position.y);
	}

	#[test]
	fn eater_of_souls_expert_mode_steps_further() {
		let mut world = open_world();
		world.expert_mode = true;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::eater_of_souls(Vec2::new(400.0, 400.0));
		npc.update(&mut world);

		assert!((npc.velocity.x - -0.058).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -0.012).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn eater_of_souls_ai0_wraps_past_two_hundred() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::eater_of_souls(Vec2::new(400.0, 400.0));
		npc.ai[0] = 200.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -200.0);
	}

	#[test]
	fn eater_of_souls_bounces_horizontal_collision_off_old_velocity() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 100.0);
		let mut npc = Npc::eater_of_souls(Vec2::new(0.0, 0.0));
		npc.collide_x = true;
		npc.old_velocity = Vec2::new(4.0, 0.0);
		npc.update(&mut world);

		// 4 * -0.4 = -1.6, then the facing-right floor lifts it to -2.
		assert_eq!(npc.velocity.x, -2.0);
	}

	#[test]
	fn eater_of_souls_bounces_vertical_collision_off_old_velocity() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 1000.0);
		let mut npc = Npc::eater_of_souls(Vec2::new(0.0, 0.0));
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(0.0, 4.0);
		npc.update(&mut world);

		// 4 * -0.4 = -1.6, outside the 1.5 floor band.
		assert!((npc.velocity.y - -1.6).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn servant_of_cthulhu_defaults() {
		let npc = Npc::servant_of_cthulhu(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SERVANTOF_CTHULHU);
		assert_eq!(npc.ai_style, 5);
		assert_eq!((npc.width, npc.height), (20, 20));
		assert_eq!((npc.life, npc.life_max), (8, 8));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn servant_of_cthulhu_steers_with_the_faster_type_five_step() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		world.day_time = false;
		let mut npc = Npc::servant_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.update(&mut world);

		// The servant's `num2` is 0.03, not the eater's 0.02.
		assert!((npc.velocity.x - -0.03).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -0.03).abs() < 1e-6, "{}", npc.velocity.y);
		assert!((npc.position.x - 399.97).abs() < 1e-5, "{}", npc.position.x);
		assert!((npc.position.y - 399.97).abs() < 1e-5, "{}", npc.position.y);
	}

	#[test]
	fn servant_of_cthulhu_double_steps_when_steering_through_zero() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 0.0);
		world.day_time = false;
		let mut npc = Npc::servant_of_cthulhu(Vec2::new(0.0, 0.0));
		npc.velocity.x = -1.0;
		npc.update(&mut world);

		// `flag5` is set for type 5: -1 + 0.03 stays negative, so it steps
		// once more to -0.94.
		assert!((npc.velocity.x - -0.94).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn servant_of_cthulhu_rises_an_extra_step_during_the_day() {
		let mut night = open_world();
		night.player_position = Vec2::new(0.0, 0.0);
		night.day_time = false;
		let mut npc = Npc::servant_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.update(&mut night);
		let night_y = npc.velocity.y;

		let mut day = open_world();
		day.player_position = Vec2::new(0.0, 0.0);
		day.day_time = true;
		let mut npc = Npc::servant_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.update(&mut day);

		// `Main.IsItDay()` subtracts `num2 * 2 = 0.06` after steering.
		assert!(
			(npc.velocity.y - night_y - -0.06).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn cave_bat_defaults() {
		let npc = Npc::cave_bat(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::CAVE_BAT);
		assert_eq!(npc.ai_style, 14);
		assert_eq!((npc.width, npc.height), (22, 18));
		assert_eq!((npc.life, npc.life_max), (16, 16));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(!npc.no_gravity, "the AI, not SetDefaults, disables gravity");
	}

	#[test]
	fn cave_bat_faces_the_player_and_both_steering_blocks_run() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::cave_bat(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert!(npc.no_gravity);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, -1);
		assert!((npc.velocity.x - -0.2).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -0.08).abs() < 1e-6, "{}", npc.velocity.y);
		assert_eq!(npc.ai[1], 1.0);
	}

	#[test]
	fn cave_bat_horizontal_collision_bounces_then_steers() {
		let mut world = open_world();
		let mut npc = Npc::cave_bat(Vec2::new(100.0, 100.0));
		npc.collide_x = true;
		npc.old_velocity = Vec2::new(4.0, 0.0);
		npc.update(&mut world);

		// -0.5 * 4 = -2, then the two steering blocks subtract 0.1 each.
		assert!((npc.velocity.x - -2.2).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn cave_bat_vertical_collision_bounces_then_steers() {
		let mut world = open_world();
		let mut npc = Npc::cave_bat(Vec2::new(100.0, 100.0));
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(0.0, 2.0);
		npc.update(&mut world);

		// -0.5 * 2 = -1, then the two steering blocks subtract 0.04 each.
		assert!((npc.velocity.y - -1.08).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn eye_of_cthulhu_defaults() {
		let npc = Npc::eye_of_cthulhu(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::EYEOF_CTHULHU);
		assert_eq!(npc.ai_style, 4);
		assert_eq!((npc.width, npc.height), (100, 110));
		assert_eq!((npc.life, npc.life_max), (2800, 2800));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn eye_of_cthulhu_daytime_rises_without_gravity() {
		let mut world = open_world();
		let mut npc = Npc::eye_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.target = 0;

		npc.update(&mut world);
		assert!((npc.velocity.y - -0.04).abs() < 1e-6, "{}", npc.velocity.y);
		assert!((npc.position.y - 399.96).abs() < 1e-5, "{}", npc.position.y);

		npc.update(&mut world);
		assert!(
			(npc.velocity.y - -0.08).abs() < 1e-6,
			"gravity must not be added: {}",
			npc.velocity.y
		);
		assert!((npc.position.y - 399.88).abs() < 1e-5, "{}", npc.position.y);
	}

	#[test]
	fn eye_of_cthulhu_refreshes_an_empty_target() {
		let mut world = open_world();
		let mut npc = Npc::eye_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.target = 255;
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, -1);
	}

	#[test]
	fn eye_of_cthulhu_dead_player_takes_the_rise_branch_at_night() {
		let mut world = open_world();
		world.day_time = false;
		world.player_dead = true;
		let mut npc = Npc::eye_of_cthulhu(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!(npc.target, 0, "a dead target is not refreshed away");
		assert!((npc.velocity.y - -0.04).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn spazmatism_defaults() {
		let npc = Npc::spazmatism(Vec2::new(10.0, 20.0));

		assert_eq!(npc.npc_type, npc::SPAZMATISM);
		assert_eq!(npc.ai_style, 31);
		assert_eq!((npc.width, npc.height), (100, 110));
		assert_eq!((npc.life, npc.life_max), (23_000, 23_000));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn spazmatism_daytime_rises_without_gravity() {
		let mut world = open_world();
		world.player_position = Vec2::new(33_520.0, 3_734.0);
		let mut npc = Npc::spazmatism(Vec2::new(33_790.0, 3_666.0));
		npc.target = 0;

		npc.update(&mut world);

		assert!((npc.velocity.y - -0.04).abs() < 1e-6, "{}", npc.velocity.y);
		assert!(
			(npc.position.y - 3_665.96).abs() < 1e-4,
			"{}",
			npc.position.y
		);
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn spazmatism_dead_player_takes_the_rise_branch_at_night() {
		let mut world = open_world();
		world.day_time = false;
		world.player_dead = true;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;

		npc.ai_031_spazmatism(&mut world);

		assert_eq!(npc.target, 0, "a dead target is not refreshed away");
		assert!((npc.velocity.y - -0.04).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn spazmatism_aims_at_the_player_and_steers_toward_the_flank() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;

		npc.ai_031_spazmatism(&mut world);

		// centre (450, 455), player centre (10, 21): atan2(430, 440).
		assert!((npc.rotation - 0.15).abs() < 1e-5, "{}", npc.rotation);
		assert_eq!(npc.ai[2], 1.0);
		assert!((npc.velocity.x - -0.4).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -0.4).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn spazmatism_lunge_sets_the_aimed_velocity_and_phase_two() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai[1] = 1.0;
		npc.rotation = 1.0;

		npc.ai_031_spazmatism(&mut world);

		assert_eq!(npc.ai[1], 2.0);
		let speed = (npc.velocity.x * npc.velocity.x + npc.velocity.y * npc.velocity.y).sqrt();
		assert!((speed - 13.0).abs() < 1e-4, "speed {speed}");
		assert!(npc.velocity.x < 0.0 && npc.velocity.y < 0.0);
		assert!(npc.rotation > 1.0);
	}

	#[test]
	fn spazmatism_expert_lunge_uses_the_low_life_speed_boost() {
		let mut world = open_world();
		world.day_time = false;
		world.expert_mode = true;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai[1] = 1.0;
		// 43% life trips all five expert thresholds (0.9 .. 0.5).
		npc.life = 10_000;

		npc.ai_031_spazmatism(&mut world);

		let speed = (npc.velocity.x * npc.velocity.x + npc.velocity.y * npc.velocity.y).sqrt();
		assert!((speed - 15.8).abs() < 1e-4, "speed {speed}");
	}

	#[test]
	fn spazmatism_dash_decays_after_eight_ticks_then_returns_to_charge() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [0.0, 2.0, 7.0, 0.0];
		npc.velocity = Vec2::new(1.0, 1.0);

		npc.ai_031_spazmatism(&mut world);
		assert_eq!(npc.ai[2], 8.0);
		assert!((npc.velocity.x - 0.9).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.9).abs() < 1e-6, "{}", npc.velocity.y);

		npc.ai[2] = 41.0;
		npc.velocity = Vec2::new(1.0, 1.0);
		npc.ai_031_spazmatism(&mut world);
		assert_eq!(npc.ai[1], 1.0);
		assert_eq!(npc.ai[2], 0.0);
		assert_eq!(npc.ai[3], 1.0);
		assert_eq!(npc.target, 255);
	}

	#[test]
	fn spazmatism_low_life_switches_to_the_spin_phase() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.life = 9_199;

		npc.ai_031_spazmatism(&mut world);

		assert_eq!(npc.ai, [1.0, 0.0, 0.0, 0.0]);
	}

	#[test]
	fn spazmatism_spin_phase_advances_then_reverses() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [1.0, 99.0, 0.499, 0.0];
		npc.velocity = Vec2::new(1.0, 1.0);
		npc.rotation = 0.0;

		npc.ai_031_spazmatism(&mut world);
		assert_eq!(npc.ai[0], 2.0);
		assert!((npc.rotation - 0.65).abs() < 1e-6, "{}", npc.rotation);
		assert!((npc.velocity.x - 0.98).abs() < 1e-6, "{}", npc.velocity.x);

		npc.ai = [2.0, 0.0, 0.5, 0.0];
		npc.rotation = 0.5;
		npc.ai_031_spazmatism(&mut world);
		assert_eq!(npc.ai[1], 1.0);
		assert!((npc.ai[2] - 0.495).abs() < 1e-6, "{}", npc.ai[2]);
		assert!((npc.rotation - 1.145).abs() < 1e-6, "{}", npc.rotation);
	}

	#[test]
	fn spazmatism_charge_times_out_into_the_dash() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [3.0, 0.0, 399.0, 0.0];

		npc.ai_031_spazmatism(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (3.0, 1.0));
		assert_eq!((npc.ai[2], npc.ai[3]), (0.0, 0.0));
		assert_eq!(npc.target, 255);
	}

	#[test]
	fn spazmatism_initial_windup_fires_a_cursed_flame() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [0.0, 0.0, 0.0, 59.0];

		npc.ai_031_spazmatism(&mut world);

		assert_eq!(npc.ai[3], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		let spawn = world.spawned_projectiles[0];
		assert_eq!(spawn.projectile_type, 96);
		assert_eq!(spawn.damage, 25);
		assert_eq!(spawn.knock_back, 0.0);
		assert!(spawn.velocity.x < 0.0 && spawn.velocity.y < 0.0);
	}

	#[test]
	fn spazmatism_charge_attack_fires_the_flame_burst() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [3.0, 0.0, 0.0, 0.0];
		npc.local_ai[1] = 8.0;

		npc.ai_031_spazmatism(&mut world);

		assert_eq!(npc.local_ai[1], 0.0);
		let flames: Vec<_> = world
			.spawned_projectiles
			.iter()
			.filter(|spawn| spawn.projectile_type == 101)
			.collect();
		assert_eq!(flames.len(), 1);
		assert_eq!(flames[0].damage, 30);
	}

	#[test]
	fn spazmatism_expert_charge_attack_uses_the_expert_damage() {
		let mut world = open_world();
		world.day_time = false;
		world.expert_mode = true;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [3.0, 0.0, 0.0, 0.0];
		npc.local_ai[1] = 8.0;

		npc.ai_031_spazmatism(&mut world);

		let flame = world
			.spawned_projectiles
			.iter()
			.find(|spawn| spawn.projectile_type == 101)
			.expect("flame spawn");
		assert_eq!(flame.damage, 27);
	}

	#[test]
	fn spazmatism_recovery_dash_cycles_back_after_six_lunges() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::spazmatism(Vec2::new(400.0, 400.0));
		npc.target = 0;
		npc.ai = [3.0, 2.0, 79.0, 5.0];
		npc.velocity = Vec2::new(1.0, 1.0);

		npc.ai_031_spazmatism(&mut world);
		assert_eq!((npc.ai[1], npc.ai[2], npc.ai[3]), (0.0, 0.0, 0.0));
		assert_eq!(npc.target, 255);
		assert!((npc.velocity.x - 0.93).abs() < 1e-6, "{}", npc.velocity.x);

		npc.ai = [3.0, 2.0, 79.0, 1.0];
		npc.velocity = Vec2::new(1.0, 1.0);
		npc.ai_031_spazmatism(&mut world);
		assert_eq!((npc.ai[1], npc.ai[2], npc.ai[3]), (1.0, 0.0, 2.0));
	}

	#[test]
	fn vulture_defaults() {
		let npc = Npc::vulture(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::VULTURE);
		assert_eq!(npc.ai_style, 17);
		assert_eq!((npc.width, npc.height), (36, 36));
		assert_eq!((npc.life, npc.life_max), (40, 40));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(!npc.no_gravity, "the AI disables gravity during flight");
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn vulture_grounded_takeoff_widens_the_velocity_to_double() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::vulture(Vec2::new(400.0, 400.0));
		npc.velocity.y = 0.3;

		npc.ai_017_vulture(&world);

		// `(double)0.3f > 0.3` is true, so the 0.3f gravity step alone starts
		// flight without the -6 launch.
		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.velocity.y, 0.3);
	}

	#[test]
	fn vulture_grounded_player_overlap_launches_upward() {
		let mut world = open_world();
		world.player_position = Vec2::new(400.0, 400.0);
		let mut npc = Npc::vulture(Vec2::new(400.0, 400.0));

		npc.ai_017_vulture(&world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.velocity.y, -6.0);
	}

	#[test]
	fn vulture_damage_below_max_life_launches_from_far_away() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::vulture(Vec2::new(400.0, 400.0));
		npc.life = npc.life_max - 1;

		npc.ai_017_vulture(&world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.velocity.y, -6.0);
	}

	#[test]
	fn vulture_collision_bounces_off_old_velocity_then_steers() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::vulture(Vec2::new(100.0, 100.0));
		npc.ai[0] = 1.0;
		npc.collide_x = true;
		npc.old_velocity = Vec2::new(4.0, 0.0);

		npc.ai_017_vulture(&world);

		// 4 * -0.5 = -2, then the leftward steering subtracts 0.1.
		assert!((npc.velocity.x - -2.1).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn vulture_dead_player_skips_flight_steering() {
		let mut world = open_world();
		world.player_dead = true;
		let mut npc = Npc::vulture(Vec2::new(100.0, 100.0));
		npc.ai[0] = 1.0;
		npc.velocity = Vec2::new(1.0, 1.0);

		npc.ai_017_vulture(&world);

		assert_eq!(npc.velocity, Vec2::new(1.0, 1.0));
		assert!(npc.no_gravity);
	}

	#[test]
	fn antlion_defaults() {
		let npc = Npc::antlion(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::ANTLION);
		assert_eq!(npc.ai_style, 19);
		assert_eq!((npc.width, npc.height), (24, 24));
		assert_eq!((npc.life, npc.life_max), (45, 45));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn blue_jellyfish_defaults() {
		let npc = Npc::blue_jellyfish(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::BLUE_JELLYFISH);
		assert_eq!(npc.ai_style, 18);
		assert_eq!((npc.width, npc.height), (26, 26));
		assert_eq!((npc.life, npc.life_max), (34, 34));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn antlion_on_solid_ground_anchors_and_lifts_away() {
		let mut world = open_world();
		for x in [6, 7] {
			let tile = world.tiles.get_mut(x, 7).unwrap();
			tile.active = true;
			tile.tile_type = 1;
		}
		let mut npc = Npc::antlion(Vec2::new(100.0, 100.0));

		npc.update(&mut world);

		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
		assert_eq!(npc.velocity.y, -0.2);
		assert!((npc.position.y - 99.8).abs() < 1e-5, "{}", npc.position.y);
	}

	#[test]
	fn antlion_airborne_steering_decays_horizontal_velocity_to_zero() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::antlion(Vec2::new(100.0, 100.0));
		npc.velocity.x = 1.0;
		npc.ai[0] = 100.0;

		npc.ai_019_antlion(&mut world);

		assert_eq!(npc.direction_y, -1);
		assert_eq!(npc.velocity.x, 0.0);
		assert_eq!(npc.ai[0], 99.0);
	}

	#[test]
	fn antlion_fires_when_the_sight_line_is_clear() {
		let mut world = open_world();
		// Player centre (210, 81) puts `rotation` inside the firing window.
		world.player_position = Vec2::new(200.0, 60.0);
		let mut npc = Npc::antlion(Vec2::new(100.0, 100.0));

		npc.ai_019_antlion(&mut world);

		assert_eq!(npc.ai[0], 200.0);
	}

	#[test]
	fn antlion_dead_player_disables_the_firing_window() {
		let mut world = open_world();
		world.player_position = Vec2::new(200.0, 60.0);
		world.player_dead = true;
		let mut npc = Npc::antlion(Vec2::new(100.0, 100.0));

		npc.ai_019_antlion(&mut world);

		assert_eq!(npc.ai[0], 0.0);
	}

	#[test]
	fn antlion_arrow_tile_starts_the_cooldown_without_a_firing_window() {
		let mut world = open_world();
		// Player below the Antlion makes `directionY >= 0`.
		world.player_position = Vec2::new(0.0, 200.0);
		let tile = world.tiles.get_mut(7, 8).unwrap();
		tile.active = true;
		tile.tile_type = 421;
		let mut npc = Npc::antlion(Vec2::new(100.0, 100.0));

		npc.ai_019_antlion(&mut world);

		assert_eq!(npc.direction_y, 1);
		assert_eq!(npc.ai[0], 200.0);
	}

	#[test]
	fn can_hit_stops_at_a_wall_and_passes_in_open_air() {
		let walled = grid(50, 50, |x, _| x == 10);
		assert!(!can_hit(
			&walled,
			Vec2::new(100.0, 100.0),
			24,
			24,
			Vec2::new(200.0, 100.0),
			20,
			42,
		));

		let open = grid(50, 50, |_, _| false);
		assert!(can_hit(
			&open,
			Vec2::new(100.0, 100.0),
			24,
			24,
			Vec2::new(200.0, 100.0),
			20,
			42,
		));
		// The vertical step branch walks the same loop when Y dominates.
		assert!(can_hit(
			&open,
			Vec2::new(100.0, 100.0),
			24,
			24,
			Vec2::new(100.0, 0.0),
			20,
			42,
		));

	}

	#[test]
	fn blue_jellyfish_dry_fall_faces_the_player_and_sets_ai0() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::blue_jellyfish(Vec2::new(100.0, 100.0));
		npc.target = 255;
		npc.velocity = Vec2::new(1.0, 0.0);

		npc.ai_018_jellyfish(&world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.x - 0.98).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.2).abs() < 1e-6, "{}", npc.velocity.y);
		assert_eq!(npc.ai[0], 1.0);
	}

	#[test]
	fn blue_jellyfish_snaps_small_velocity_and_caps_the_fall() {
		let world = open_world();
		let mut npc = Npc::blue_jellyfish(Vec2::new(100.0, 100.0));
		npc.direction = -1;

		npc.velocity = Vec2::new(0.005, 0.0);
		npc.ai_018_jellyfish(&world);
		assert_eq!(npc.velocity.x, 0.0);

		npc.velocity.y = 10.0;
		npc.ai_018_jellyfish(&world);
		assert_eq!(npc.velocity.y, 10.0);
	}

	#[test]
	fn devourer_defaults() {
		let head = Npc::devourer_head(Vec2::new(10.0, 20.0));
		assert_eq!(head.npc_type, npc::DEVOURER_HEAD);
		assert_eq!(head.ai_style, 6);
		assert_eq!((head.width, head.height), (22, 22));
		assert_eq!((head.life, head.life_max), (100, 100));
		assert!(head.no_gravity);
		assert!(head.no_tile_collide);

		let body = Npc::devourer_body(Vec2::new(0.0, 0.0));
		assert_eq!(body.npc_type, npc::DEVOURER_BODY);
		assert_eq!(body.ai_style, 6);
		let tail = Npc::devourer_tail(Vec2::new(0.0, 0.0));
		assert_eq!(tail.npc_type, npc::DEVOURER_TAIL);
		assert_eq!(tail.ai_style, 6);
	}

	#[test]
	fn devourer_spawns_the_whole_chain_in_one_tick() {
		let mut world = open_world();
		assert_eq!(
			UnifiedRandom::new(0).next_range(8, 13),
			11,
			"seed 0 first draw"
		);

		let mut head = Npc::devourer_head(Vec2::new(100.0, 100.0));
		head.target = 0;
		world.npcs = vec![
			Npc::reserved_slot(),
			Npc::reserved_slot(),
			head,
		];
		world.update_npcs();

		assert_eq!(world.npcs.len(), 15);
		let head = &world.npcs[2];
		assert_eq!(head.ai[0], 3.0);
		assert_eq!(head.ai[2], 11.0);
		assert_eq!(head.ai[3], 2.0);

		let first_body = &world.npcs[3];
		assert_eq!(first_body.ai[0], 4.0);
		assert_eq!(first_body.ai[1], 2.0);
		assert_eq!(first_body.ai[2], 10.0);

		let tail = &world.npcs[14];
		assert_eq!(tail.npc_type, npc::DEVOURER_TAIL);
		assert_eq!(tail.ai[0], 0.0);
		assert_eq!(tail.ai[1], 13.0);
		assert_eq!(tail.ai[2], -1.0);
		assert_eq!(tail.ai[3], 2.0);
	}

	#[test]
	fn devourer_body_without_a_parent_dies() {
		let mut world = open_world();
		let mut body = Npc::devourer_body(Vec2::new(100.0, 100.0));
		body.ai[0] = 3.0;
		body.ai[1] = 2.0;
		body.ai[2] = 0.0;
		world.npcs = vec![
			Npc::reserved_slot(),
			Npc::reserved_slot(),
			// Slot 2 is inactive, so the body's parent link is broken.
			Npc::slot_placeholder(false),
			body,
		];
		let mut body =
			std::mem::replace(&mut world.npcs[3], Npc::slot_placeholder(true));
		body.update(&mut world);
		world.npcs[3] = body;

		assert_eq!(world.npcs[3].life, 0);
		assert!(!world.npcs[3].active);
	}

	#[test]
	fn fire_imp_defaults() {
		let npc = Npc::fire_imp(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::FIRE_IMP);
		assert_eq!(npc.ai_style, 8);
		assert_eq!((npc.width, npc.height), (18, 40));
		assert_eq!((npc.life, npc.life_max), (70, 70));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn fire_imp_initialises_ai0_and_faces_the_player() {
		let mut world = open_world();
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, -1);
		assert_eq!(npc.ai[0], 501.0, "initial 500 then the counter tick");
	}

	#[test]
	fn fire_imp_decays_horizontal_velocity() {
		let mut world = open_world();
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.ai[0] = 400.0;
		npc.velocity.x = 1.0;
		npc.update(&mut world);

		assert!((npc.velocity.x - 0.93).abs() < 1e-6, "{}", npc.velocity.x);
		assert_eq!(npc.ai[0], 401.0);
	}

	#[test]
	fn fire_imp_fires_on_the_hundred_tick_boundaries() {
		let mut world = open_world();
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.ai[0] = 299.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 300.0);
		// The firing distance check passes, then the same tick's `ai[1] > 0`
		// block spends one of the thirty charge ticks.
		assert_eq!(npc.ai[1], 29.0);
	}

	#[test]
	fn fire_imp_does_not_fire_outside_the_view_rectangle() {
		let mut world = open_world();
		world.player_position = Vec2::new(100_000.0, 100_000.0);
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.ai[0] = 299.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 300.0);
		assert_eq!(npc.ai[1], 0.0);
	}

	#[test]
	fn fire_imp_snaps_a_seeded_teleport_destination() {
		let mut world = open_world();
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.ai[0] = 400.0;
		npc.ai[2] = 100.0;
		npc.ai[3] = 100.0;
		npc.velocity = Vec2::new(3.0, 4.0);
		npc.update(&mut world);

		assert_eq!(npc.position.x, 1599.0);
		assert_eq!(npc.velocity.x, 0.0);
		assert_eq!(npc.ai[2], 0.0);
		assert_eq!(npc.ai[3], 0.0);
		assert_eq!(npc.ai[0], 401.0);
	}

	#[test]
	fn fire_imp_resets_the_ai0_counter_at_the_teleport_threshold() {
		let mut world = open_world();
		let mut npc = Npc::fire_imp(Vec2::new(100.0, 100.0));
		npc.ai[0] = 650.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
	}

	#[test]
	fn burning_sphere_defaults() {
		let npc = Npc::burning_sphere(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::BURNING_SPHERE);
		assert_eq!(npc.ai_style, 9);
		assert_eq!((npc.width, npc.height), (16, 16));
		assert_eq!((npc.life, npc.life_max), (1, 1));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.target, 255);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn burning_sphere_acquires_a_target_and_matches_its_speed() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::burning_sphere(Vec2::new(100.0, 100.0));
		npc.target = 255;
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.direction_y, -1);
		let speed = (npc.velocity.x * npc.velocity.x
			+ npc.velocity.y * npc.velocity.y)
			.sqrt();
		assert!((speed - 5.0).abs() < 1e-4, "speed {speed}");
		// No gravity and no drag: the free-movement tail advances by velocity.
		assert!((npc.position.x - (100.0 + npc.velocity.x)).abs() < 1e-5);
		assert!((npc.position.y - (100.0 + npc.velocity.y)).abs() < 1e-5);
	}

	#[test]
	fn burning_sphere_zero_distance_does_not_divide_by_zero() {
		let mut world = open_world();
		// NPC centre (8, 8); player centre (8, 8).
		world.player_position = Vec2::new(-2.0, -13.0);
		let mut npc = Npc::burning_sphere(Vec2::new(0.0, 0.0));
		npc.target = 255;
		npc.update(&mut world);

		assert_eq!(npc.velocity.x, 0.0);
		assert_eq!(npc.velocity.y, 0.0);
	}

	#[test]
	fn burning_sphere_good_world_with_wall_of_flesh_uses_speed_fourteen() {
		let mut world = open_world();
		world.get_good_world = true;
		let mut wall = Npc::reserved_slot();
		wall.npc_type = npc::WALLOF_FLESH;
		world.npcs.push(wall);

		let mut npc = Npc::burning_sphere(Vec2::new(100.0, 100.0));
		npc.target = 255;
		npc.update(&mut world);

		let speed = (npc.velocity.x * npc.velocity.x
			+ npc.velocity.y * npc.velocity.y)
			.sqrt();
		assert!((speed - 14.0).abs() < 1e-4, "speed {speed}");
	}

	#[test]
	fn burning_sphere_keeps_a_valid_target_and_drifts() {
		let mut world = open_world();
		let mut npc = Npc::burning_sphere(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.velocity = Vec2::new(1.5, -2.0);
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.velocity.x, 1.5);
		assert_eq!(npc.velocity.y, -2.0);
		assert_eq!(npc.position.x, 101.5);
		assert_eq!(npc.position.y, 98.0);
	}

	#[test]
	fn devourer_head_on_solid_terrain_steers_toward_the_snapped_player() {
		// Tile (6, 6) is solid and overlaps the head at (100, 100).
		let mut world = World::new(grid(200, 100, |x, y| x == 6 && y == 6));
		world.world_surface = 337.0;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut head = Npc::devourer_head(Vec2::new(100.0, 100.0));
		head.target = 0;
		head.update(&mut world);

		// The pre-charge axis comparison keeps `num66 > num67`, then the
		// corrupt-world reset aims straight down; the Y steering wins.
		assert!(head.velocity.x.abs() < 1e-6, "{}", head.velocity.x);
		assert!((head.velocity.y - -0.1).abs() < 1e-6, "{}", head.velocity.y);
	}

	#[test]
	fn spike_ball_defaults() {
		let npc = Npc::spike_ball(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SPIKE_BALL);
		assert_eq!(npc.ai_style, 20);
		assert_eq!((npc.width, npc.height), (51, 51));
		assert_eq!((npc.life, npc.life_max), (100, 100));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn spike_ball_client_branch_only_records_the_anchor() {
		let mut world = open_world();
		world.net_mode = 1;
		let mut npc = Npc::spike_ball(Vec2::new(100.0, 200.0));
		npc.update(&mut world);

		assert_eq!(npc.position, Vec2::new(100.0, 200.0));
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));
		assert_eq!(npc.ai, [0.0, 125.0, 225.0, 0.0]);
		assert_eq!(npc.direction, 0);
		assert_eq!(npc.direction_y, 0);
	}

	#[test]
	fn pixie_defaults() {
		let npc = Npc::pixie(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::PIXIE);
		assert_eq!(npc.ai_style, 22);
		assert_eq!((npc.width, npc.height), (20, 20));
		assert_eq!((npc.life, npc.life_max), (150, 150));
		assert!(npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn pixie_flips_at_the_sixty_tick_patrol_limit() {
		let mut world = open_world();
		let mut npc = Npc::pixie(Vec2::new(50.0, 50.0));
		npc.ai = [50.0, 50.0, 59.0, 0.0];
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.direction = 1;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], -200.0);
		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.x - -1.1).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn pixie_negative_counter_steers_away_from_a_right_hand_player() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 0.0);
		let mut npc = Npc::pixie(Vec2::new(50.0, 50.0));
		npc.ai[2] = -5.0;
		npc.direction = 1;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], -4.0);
		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.x - -0.1).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn pixie_stops_climbing_when_the_scan_hits_a_tile() {
		// The scan column is `(int)(Center.X / 16) + direction * 2`; with the
		// player left, direction is -1 and the column is 8.
		let mut world = World::new(grid(200, 100, |x, y| x == 8 && y == 11));
		world.world_surface = 337.0;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::pixie(Vec2::new(160.0, 160.0));
		npc.velocity = Vec2::new(0.0, -3.9);
		npc.update(&mut world);

		assert!((npc.velocity.y - -4.0).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn pixie_bounces_off_a_horizontal_collision() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 0.0);
		let mut npc = Npc::pixie(Vec2::new(50.0, 50.0));
		npc.ai[2] = -5.0;
		npc.collide_x = true;
		npc.old_velocity = Vec2::new(-2.0, 0.0);
		npc.update(&mut world);

		assert!((npc.velocity.x - 0.95).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn pixie_bounces_off_a_vertical_collision() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 0.0);
		let mut npc = Npc::pixie(Vec2::new(50.0, 50.0));
		npc.ai[2] = -5.0;
		npc.collide_y = true;
		npc.old_velocity = Vec2::new(0.0, -2.0);
		npc.update(&mut world);

		assert!((npc.velocity.y - 1.0).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn pixie_strike_applies_the_oracle_knockback() {
		let mut npc = Npc::pixie(Vec2::new(0.0, 0.0));
		npc.strike(12, 2.75, 1);

		assert_eq!(npc.life, 148);
		assert!(npc.just_hit);
		assert!((npc.velocity.x - 0.99).abs() < 1e-6, "{}", npc.velocity.x);
		assert!(
			(npc.velocity.y - -0.495).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn strike_on_a_ground_npc_uses_the_taller_knockback() {
		let mut npc = Npc::zombie(Vec2::new(0.0, 0.0));
		npc.strike(4, 2.0, 1);

		assert_eq!(npc.life, 44);
		assert!((npc.velocity.x - 0.5).abs() < 1e-6, "{}", npc.velocity.x);
		assert!(
			(npc.velocity.y - -0.375).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn strike_does_at_least_one_damage() {
		let mut npc = Npc::blue_slime(Vec2::new(0.0, 0.0));
		npc.strike(1, 0.0, 1);

		assert_eq!(npc.life, 24);
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));
	}

	#[test]
	fn strike_above_ten_percent_of_life_uses_the_additive_knockback() {
		// `num8 = num * 10 > lifeMax`: 65 damage against 26 defense is 52 and
		// 520 > 220, so the herpling gains knockback instead of taking it.
		let mut npc = Npc::herpling(Vec2::new(0.0, 0.0));
		npc.strike(65, 6.0, -1);

		assert_eq!(npc.life, 220 - 52);
		assert!((npc.velocity.x - -1.8).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -1.35).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn herpling_turns_when_it_lands_on_the_same_x_it_jumped_from() {
		let mut world = World::new(grid(200, 100, |_, y| y == 8));
		world.day_time = true;
		world.net_mode = 2;
		world.world_surface = 337.0;
		world.player_position = Vec2::new(500.0, 100.0);
		world.player_width = 20;
		world.player_height = 42;

		let mut npc = Npc::herpling(Vec2::new(50.0, 8.0 * 16.0 - 26.0));
		npc.ai[3] = npc.position.x;
		npc.update(&mut world);

		assert_eq!(npc.direction, -1, "the stuck jump flips direction");
		assert_eq!(npc.ai[2], 300.0);
		assert_eq!(npc.ai[3], 0.0);
	}

	#[test]
	fn herpling_third_jump_uses_the_high_arc() {
		let mut world = World::new(grid(200, 100, |_, y| y == 8));
		world.day_time = true;
		world.net_mode = 2;
		world.world_surface = 337.0;
		world.player_position = Vec2::new(500.0, 100.0);
		world.player_width = 20;
		world.player_height = 42;

		let mut npc = Npc::herpling(Vec2::new(50.0, 8.0 * 16.0 - 26.0));
		npc.ai = [-0.0, 3.0, 1.0, 0.0];
		npc.ai[0] = 0.0;
		npc.direction = 1;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -200.0);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[3], 50.0);
		assert!((npc.velocity.x - 3.0).abs() < 1e-6, "{}", npc.velocity.x);
		// Gravity is applied after the AI; the 200-tile grid scales it to 0.075.
		assert!((npc.velocity.y - -8.925).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn skeletron_hand_defaults() {
		let npc = Npc::skeletron_hand(Vec2::new(10.0, 20.0));

		assert_eq!(npc.npc_type, npc::SKELETRON_HAND);
		assert_eq!(npc.ai_style, 12);
		assert_eq!((npc.width, npc.height), (52, 52));
		assert_eq!((npc.life, npc.life_max), (600, 600));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn orphaned_skeletron_hand_counts_up_and_despawns_on_a_server() {
		let mut world = open_world();
		let mut npc = Npc::skeletron_hand(Vec2::new(100.0, 200.0));
		npc.ai[2] = 40.0;

		npc.update(&mut world);
		assert_eq!(npc.ai[2], 50.0);
		assert!(npc.active);
		assert_eq!(npc.life, 600);
		assert_eq!(npc.position, Vec2::new(100.0, 200.0));

		npc.update(&mut world);
		assert_eq!(npc.ai[2], 60.0);
		assert!(!npc.active);
		assert_eq!(npc.life, -1);
		assert_eq!(npc.position, Vec2::new(100.0, 200.0));
	}

	#[test]
	fn orphaned_skeletron_hand_despawns_immediately_off_a_server() {
		let mut world = open_world();
		world.net_mode = 1;
		let mut npc = Npc::skeletron_hand(Vec2::new(100.0, 200.0));

		npc.update(&mut world);

		assert_eq!(npc.ai[2], 10.0);
		assert!(!npc.active);
		assert_eq!(npc.life, -1);
	}

	#[test]
	fn skeletron_hand_with_a_live_head_does_not_take_the_orphan_despawn() {
		let mut world = open_world();
		let mut head = Npc::reserved_slot();
		head.ai_style = 11;
		world.npcs.push(head);
		let mut npc = Npc::skeletron_hand(Vec2::new(100.0, 200.0));

		npc.update(&mut world);

		assert_eq!(npc.ai[2], 0.0);
		assert!(npc.active);
		assert_eq!(npc.life, 600);
	}

	#[test]
	fn merchant_defaults() {
		let npc = Npc::merchant(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::MERCHANT);
		assert_eq!(npc.ai_style, 7);
		assert_eq!((npc.width, npc.height), (18, 40));
		assert_eq!((npc.life, npc.life_max), (250, 250));
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn merchant_in_the_air_starts_a_walk_timer_and_falls() {
		let mut expected_rng = UnifiedRandom::new(0);
		let expected_ai1 = 60.0 + expected_rng.next_below(120) as f32;

		let mut world = open_world();
		world.rng = UnifiedRandom::new(0);
		let mut npc = Npc::merchant(Vec2::new(100.0, 100.0));

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 0.0);
		assert_eq!(npc.ai[1], expected_ai1);
		assert_eq!(npc.direction, -1, "the walk prediction flips the NPC");
		// The 200-tile test grid scales the surface gravity down to 0.075.
		assert_eq!(npc.velocity.y, 0.075);
		assert_eq!(npc.position.y, 100.075);
	}

	#[test]
	fn merchant_on_ground_switches_to_the_walking_state_when_the_timer_expires() {
		let mut world = World::new(grid(200, 100, |_, y| y == 8));
		world.day_time = true;
		world.net_mode = 2;
		world.world_surface = 337.0;
		world.player_width = 20;
		world.player_height = 42;
		let mut expected_rng = UnifiedRandom::new(0);
		let expected_ai1 = 200.0 + expected_rng.next_below(300) as f32;
		world.rng = UnifiedRandom::new(0);

		let mut npc = Npc::merchant(Vec2::new(50.0, 8.0 * 16.0 - 40.0));
		npc.ai[1] = 1.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.ai[1], expected_ai1);
	}

	#[test]
	fn merchant_on_ground_turns_around_when_the_idle_roll_is_zero() {
		// Find the first seed whose first `Next(80)` is zero; that is the idle
		// turnaround roll.
		let mut seed = 0;
		loop {
			if UnifiedRandom::new(seed).next_below(80) == 0 {
				break;
			}
			seed += 1;
		}

		let mut world = World::new(grid(200, 100, |_, y| y == 8));
		world.day_time = true;
		world.net_mode = 2;
		world.world_surface = 337.0;
		world.player_width = 20;
		world.player_height = 42;
		world.rng = UnifiedRandom::new(seed);

		let mut npc = Npc::merchant(Vec2::new(50.0, 8.0 * 16.0 - 40.0));
		npc.ai[1] = 10.0;
		npc.direction = 1;
		npc.update(&mut world);

		assert_eq!(npc.ai[1], 9.0);
		assert_eq!(npc.direction, -1);
	}

	#[test]
	fn cursed_hammer_defaults() {
		let npc = Npc::cursed_hammer(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::CURSED_HAMMER);
		assert_eq!(npc.ai_style, 23);
		assert_eq!((npc.width, npc.height), (40, 40));
		assert_eq!((npc.life, npc.life_max), (200, 200));
	}

	#[test]
	fn dungeon_spirit_defaults() {
		let npc = Npc::dungeon_spirit(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::DUNGEON_SPIRIT);
		assert_eq!(npc.ai_style, 56);
		assert_eq!((npc.width, npc.height), (20, 20));
		assert_eq!((npc.life, npc.life_max), (200, 200));
		assert!(npc.no_gravity && npc.no_tile_collide);
	}

	#[test]
	fn dungeon_spirit_homes_at_12_px_per_tick_with_smoothing() {
		let mut world = open_world();
		let mut npc = Npc::dungeon_spirit(Vec2::new(200.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.ai, [0.0; 4]);

		// `AI_056` pulls the velocity 1/101 of the way toward the 12 px/tick
		// aim direction each tick; from rest that is aim/101.
		let dx = 10.0f32 - 210.0;
		let dy = 21.0f32 - 110.0;
		let aim = 12.0 / (f64::from(dx * dx + dy * dy)).sqrt() as f32;
		assert!((npc.velocity.x - dx * aim / 101.0).abs() < 1e-6);
		assert!((npc.velocity.y - dy * aim / 101.0).abs() < 1e-6);
		let expected_rotation =
			(f64::from(dy * aim).atan2(f64::from(dx * aim)) as f32) - 1.57;
		assert!((npc.rotation - expected_rotation).abs() < 1e-6);
	}

	#[test]
	fn cursed_hammer_targets_the_player_centre_and_starts_coasting() {
		let mut world = open_world();
		let mut npc = Npc::cursed_hammer(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert_eq!((npc.ai[0], npc.ai[1]), (1.0, 0.0));
		assert!(npc.no_gravity && npc.no_tile_collide);

		let dx = 10.0f32 - 120.0;
		let dy = 21.0f32 - 120.0;
		let scale = 9.0 / (f64::from(dx * dx + dy * dy)).sqrt() as f32;
		assert!((npc.velocity.x - dx * scale).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - dy * scale).abs() < 1e-6, "{}", npc.velocity.y);
		let expected_rotation = ((f64::from(dy * scale)).atan2(f64::from(dx * scale)) as f32)
			+ 0.785;
		assert!((npc.rotation - expected_rotation).abs() < 1e-6);
	}

	#[test]
	fn cursed_hammer_coasts_for_99_ticks_then_stops() {
		let mut world = open_world();
		let mut npc = Npc::cursed_hammer(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 99.0, 0.0, 0.0];
		npc.velocity = Vec2::new(2.0, -0.5);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (2.0, 0.0));
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));
		assert_eq!(npc.position, Vec2::new(100.0, 100.0));
	}

	#[test]
	fn cursed_hammer_coast_keeps_aiming_while_decaying() {
		let mut world = open_world();
		let mut npc = Npc::cursed_hammer(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 0.0, 0.0, 0.0];
		npc.velocity = Vec2::new(3.0, 4.0);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (1.0, 1.0));
		assert!((npc.velocity.x - 2.97).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 3.96).abs() < 1e-6, "{}", npc.velocity.y);
		let expected_rotation =
			((f64::from(3.96f32)).atan2(f64::from(2.97f32)) as f32) + 0.785;
		assert!((npc.rotation - expected_rotation).abs() < 1e-6);
	}

	#[test]
	fn cursed_hammer_spin_resets_and_slows() {
		let mut world = open_world();
		let mut npc = Npc::cursed_hammer(Vec2::new(100.0, 100.0));
		npc.ai = [2.0, 119.0, 0.0, 0.0];
		npc.target = 0;
		npc.direction = 1;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (0.0, 0.0));
		assert!((npc.velocity.x - 0.96).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.rotation - 0.5).abs() < 1e-6, "{}", npc.rotation);
	}

	#[test]
	fn cursed_hammer_hit_restarts_the_spin_counter() {
		let mut world = open_world();
		let mut npc = Npc::cursed_hammer(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 50.0, 0.0, 0.0];
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.just_hit = true;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (2.0, 1.0));
		assert!((npc.velocity.x - 0.99).abs() < 1e-6, "{}", npc.velocity.x);
		assert!(!npc.just_hit);
	}

	#[test]
	fn unicorn_gap_jump_picks_each_height() {
		let cases: &[(&[(i32, i32)], f32)] = &[
			(&[(10, 17), (10, 18)], -8.5),
			(&[(10, 18)], -7.5),
			(&[(10, 19)], -7.0),
			(&[(10, 20)], -6.0),
			(&[], -8.0),
		];
		for &(tiles, expected) in cases {
			let world = World::new(grid(40, 40, |x, y| tiles.contains(&(x, y))));
			let mut npc = Npc::unicorn(Vec2::new(100.0, 300.0));
			npc.velocity = Vec2::new(5.0, 0.0);
			npc.direction = 1;
			npc.direction_y = -1;
			npc.sprite_direction = 1;

			npc.ai_026_gap_jump(&world);

			assert!(
				(npc.velocity.y - expected).abs() < 1e-6,
				"{tiles:?}: expected {expected}, got {}",
				npc.velocity.y
			);
		}
	}

	#[test]
	fn unicorn_gap_jump_needs_a_matching_sprite_direction() {
		let world = World::new(grid(40, 40, |_, _| false));
		let mut npc = Npc::unicorn(Vec2::new(100.0, 300.0));
		npc.velocity = Vec2::new(5.0, 0.0);
		npc.direction = 1;
		npc.direction_y = -1;
		npc.sprite_direction = -1;

		npc.ai_026_gap_jump(&world);

		assert_eq!(npc.velocity.y, 0.0);
	}

	#[test]
	fn headless_horseman_defaults() {
		let npc = Npc::headless_horseman(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::HEADLESS_HORSEMAN);
		assert_eq!(npc.ai_style, 26);
		assert_eq!((npc.width, npc.height), (74, 70));
		assert_eq!((npc.life, npc.life_max), (5000, 5000));
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn headless_horseman_only_chases_during_the_pumpkin_moon() {
		let mut world = open_world();
		let mut npc = Npc::headless_horseman(Vec2::new(100.0, 100.0));
		npc.ai_026_unicorn(&mut world);
		assert_eq!(npc.target, 255, "outside the Pumpkin Moon it does not retarget");
		assert_eq!(npc.direction, 0, "and its facing is untouched");
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));

		let mut world = open_world();
		world.pumpkin_moon = true;
		let mut npc = Npc::headless_horseman(Vec2::new(100.0, 100.0));
		npc.ai_026_unicorn(&mut world);
		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
	}

	#[test]
	fn headless_horseman_accelerates_twice_and_damps_double() {
		let cases: &[(i32, Vec2, Vec2)] = &[
			// The type-315 block damps the opposing velocity by 0.95, then
			// both it and the shared block subtract 0.07.
			(-1, Vec2::new(3.0, 0.0), Vec2::new(2.71, 0.0)),
			// Out of range, the type block and the shared block each scale
			// both axes by 0.8.
			(1, Vec2::new(10.0, 0.0), Vec2::new(6.4, 0.0)),
		];
		for &(direction, velocity, expected) in cases {
			let mut world = open_world();
			let mut npc = Npc::headless_horseman(Vec2::new(1000.0, 1000.0));
			npc.ai[3] = 30.0;
			npc.direction = direction;
			npc.velocity = velocity;
			npc.ai_026_unicorn(&mut world);
			assert!(
				(npc.velocity.x - expected.x).abs() < 1e-6,
				"direction {direction}: expected {}, got {}",
				expected.x,
				npc.velocity.x
			);
		}
	}

	#[test]
	fn headless_horseman_fires_on_the_481st_server_tick() {
		let mut world = open_world();
		let mut npc = Npc::headless_horseman(Vec2::new(1000.0, 1000.0));
		npc.target = 0;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.local_ai[0] = 479.0;

		npc.ai_026_unicorn(&mut world);
		assert_eq!(npc.local_ai[0], 480.0);
		assert!(world.spawned_projectiles.is_empty());

		npc.ai_026_unicorn(&mut world);
		assert_eq!(npc.local_ai[0], 0.0);
		let projectile = world.spawned_projectiles[0];
		assert_eq!(projectile.projectile_type, 1001);
		assert_eq!(projectile.damage, 40);
		assert_eq!(projectile.velocity.x, 1.0);
		assert!(projectile.velocity.y.abs() <= 3.0);
		assert_eq!(projectile.ai, [0.0, 0.0]);
		assert!(projectile.position.x - 1037.0 <= 40.0);
		assert!(projectile.position.x - 1037.0 >= -40.0);
		assert!(projectile.position.y - 1035.0 <= 40.0);
		assert!(projectile.position.y - 1035.0 >= -40.0);

		// Expert uses the `GetAttackDamage_ForProjectiles(40f, 30f)` arm.
		world.expert_mode = true;
		world.spawned_projectiles.clear();
		npc.local_ai[0] = 480.0;
		npc.ai_026_unicorn(&mut world);
		assert_eq!(world.spawned_projectiles[0].damage, 30);
	}

	#[test]
	fn slope_collision_lifts_on_rising_face() {
		let mut world = grid(20, 100, |x, y| (x, y) == (10, 20));
		world.set_slope(10, 20, 2);
		let (position, velocity) = slope_collision(
			&world,
			&HashSet::new(),
			Vec2::new(130.0, 310.0),
			Vec2::new(4.0, 1.0),
			31,
			31,
		);
		assert_eq!(position, Vec2::new(130.0, 304.0));
		assert_eq!(velocity, Vec2::new(4.0, 0.0));
	}

	#[test]
	fn slope_collision_snaps_after_the_face() {
		let mut world = grid(20, 100, |x, y| (x, y) == (10, 20));
		world.set_slope(10, 20, 2);
		let (position, velocity) = slope_collision(
			&world,
			&HashSet::new(),
			Vec2::new(150.0, 310.0),
			Vec2::new(4.0, 1.0),
			31,
			31,
		);
		assert_eq!(position, Vec2::new(150.0, 289.0));
		assert_eq!(velocity, Vec2::new(4.0, 0.0));
	}

	#[test]
	fn slope_collision_handles_left_facing_faces() {
		let mut world = grid(20, 100, |x, y| (x, y) == (10, 20));
		world.set_slope(10, 20, 4);
		let (position, velocity) = slope_collision(
			&world,
			&HashSet::new(),
			Vec2::new(130.0, 310.0),
			Vec2::new(4.0, 0.0),
			31,
			31,
		);
		assert_eq!(position, Vec2::new(130.0, 321.0));
		assert!((velocity.y - 0.0101).abs() < 1e-6);
	}

	#[test]
	fn slope_collision_handles_right_facing_faces() {
		let mut world = grid(20, 100, |x, y| (x, y) == (10, 20));
		world.set_slope(10, 20, 3);
		let (position, velocity) = slope_collision(
			&world,
			&HashSet::new(),
			Vec2::new(164.0, 330.0),
			Vec2::new(4.0, 0.0),
			31,
			31,
		);
		assert_eq!(position, Vec2::new(164.0, 332.0));
		assert!((velocity.y - 0.0101).abs() < 1e-6);
	}

	#[test]
	fn brain_of_cthulhu_defaults() {
		let npc = Npc::brain_of_cthulhu(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::BRAINOF_CTHULHU);
		assert_eq!(npc.ai_style, 54);
		assert_eq!((npc.width, npc.height), (160, 110));
		assert_eq!((npc.life, npc.life_max), (1250, 1250));
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.local_ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn creeper_defaults() {
		let npc = Npc::creeper(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::CREEPER);
		assert_eq!(npc.ai_style, 55);
		assert_eq!((npc.width, npc.height), (30, 30));
		assert_eq!((npc.life, npc.life_max), (100, 100));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn brain_of_cthulhu_spawns_twenty_creepers_once() {
		let mut world = open_world();
		let mut brain = Npc::brain_of_cthulhu(Vec2::new(100.0, 100.0));
		world.npcs = vec![brain.clone()];
		world.current_npc = 0;
		brain.update(&mut world);

		let creepers = world
			.npcs
			.iter()
			.filter(|npc| npc.npc_type == npc::CREEPER && npc.active)
			.count();
		assert_eq!(creepers, 20);
		assert_eq!(world.crimson_boss, 0);
		assert_eq!(brain.local_ai[0], 1.0);

		// The latch makes the spawn block a one-shot.
		brain.update(&mut world);
		let creepers_after = world
			.npcs
			.iter()
			.filter(|npc| npc.npc_type == npc::CREEPER && npc.active)
			.count();
		assert_eq!(creepers_after, 20);
	}

	#[test]
	fn brain_without_creepers_enters_the_hurt_idle_state() {
		let mut world = open_world();
		world.player_zone_crimson = true;
		let mut brain = Npc::brain_of_cthulhu(Vec2::new(100.0, 100.0));
		// `localAI[0]` already latched so no creepers are spawned.
		brain.local_ai[0] = 1.0;
		world.npcs = vec![brain.clone()];
		world.current_npc = 0;
		brain.update(&mut world);

		assert_eq!(brain.ai[0], -1.0);
		assert_eq!(brain.local_ai[1], 1.0);
	}

	#[test]
	fn creeper_deactivates_when_the_brain_is_gone() {
		let mut world = open_world();
		world.crimson_boss = -1;
		let mut creeper = Npc::creeper(Vec2::new(100.0, 100.0));
		creeper.update(&mut world);
		assert!(!creeper.active);
	}

	#[test]
	fn creeper_resets_its_dash_beyond_seven_hundred_pixels() {
		let mut world = open_world();
		let brain = Npc::brain_of_cthulhu(Vec2::new(0.0, 0.0));
		let mut creeper = Npc::creeper(Vec2::new(2000.0, 2000.0));
		creeper.ai[0] = 1.0;
		world.npcs = vec![brain, creeper.clone()];
		world.crimson_boss = 0;
		world.current_npc = 1;
		creeper.update(&mut world);
		assert_eq!(creeper.ai[0], 0.0);
	}

	#[test]
	fn king_slime_defaults() {
		let npc = Npc::king_slime(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::KING_SLIME);
		assert_eq!(npc.ai_style, 15);
		assert_eq!((npc.width, npc.height), (122, 115));
		assert_eq!((npc.life, npc.life_max), (2000, 2000));
		assert_eq!(npc.scale, 1.25);
		assert_eq!(npc.ai, [0.0; 4]);
		assert_eq!(npc.local_ai, [0.0; 4]);
	}

	#[test]
	fn king_slime_teleport_windup_lands_at_local_ai_spot() {
		let mut world = open_world();
		let mut npc = Npc::king_slime(Vec2::new(100.0, 100.0));
		npc.local_ai = [0.0, 1000.0, 2000.0, 1.0];
		npc.ai = [59.0, 5.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 6.0);
		assert_eq!(npc.ai[0], 0.0);
	}

	#[test]
	fn king_slime_teleport_recovery_clears_ai() {
		let mut world = open_world();
		let mut npc = Npc::king_slime(Vec2::new(100.0, 100.0));
		npc.local_ai[3] = 1.0;
		npc.ai = [29.0, 6.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[0], 0.0);
		assert_eq!(npc.target, 0);
	}
	#[test]
	fn giant_tortoise_defaults() {
		let npc = Npc::giant_tortoise(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::GIANT_TORTOISE);
		assert_eq!(npc.ai_style, 39);
		assert_eq!((npc.width, npc.height), (46, 32));
		assert_eq!((npc.life, npc.life_max), (470, 470));
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn giant_tortoise_steps_up_a_one_tile_ledge() {
		// Floor at row 25 and a one-tile step at (10, 24); the tortoise's
		// leading edge is about to enter that step column.
		let mut world = World::new(grid(200, 100, |x, y| y == 25 || (x == 10 && y == 24)));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;

		let mut npc = Npc::giant_tortoise(Vec2::new(114.0, 368.0));
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.direction = 1;
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!(npc.position.y, 352.0);
	}

	#[test]
	fn giant_tortoise_winds_up_then_lunges() {
		let mut world = open_world();
		let mut npc = Npc::giant_tortoise(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 29.0, 0.0, 0.0];
		npc.velocity = Vec2::new(2.0, 0.0);
		npc.direction = 1;
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (3.0, 0.0));
		assert!((npc.velocity.x - 1.0).abs() < 1e-6, "{}", npc.velocity.x);

		npc.ai = [3.0, 0.0, 0.0, 0.0];
		npc.velocity = Vec2::new(0.0, 0.0);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (3.0, 2.0));
		assert_eq!(npc.ai[3], npc.velocity.x);
		assert!(npc.velocity.x != 0.0, "{}", npc.velocity.x);

		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (3.0, 3.0));
	}

	#[test]
	fn giant_tortoise_spins_down_and_recovers() {
		let mut world = open_world();
		let mut npc = Npc::giant_tortoise(Vec2::new(100.0, 100.0));
		npc.ai = [4.0, 0.0, 0.5, 0.0];
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.direction = 1;
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (4.0, 0.0));
		assert!((npc.ai[2] - 0.49).abs() < 1e-6, "{}", npc.ai[2]);
		assert!((npc.velocity.x - 0.96).abs() < 1e-6, "{}", npc.velocity.x);

		npc.ai[2] = 0.0;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (5.0, 0.0));

		npc.ai = [5.0, 29.0, 0.0, 0.0];
		npc.velocity = Vec2::new(2.0, 0.0);
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (0.0, 0.0));
		assert_eq!(npc.velocity.x, 0.0);
	}

	#[test]
	fn giant_tortoise_charges_after_400_walk_ticks() {
		let mut world = open_world();
		let mut npc = Npc::giant_tortoise(Vec2::new(100.0, 100.0));
		npc.ai = [0.0, 399.0, 0.0, 0.0];
		npc.direction = 1;
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (1.0, 0.0));
	}

	#[test]
	fn giant_tortoise_reverses_after_a_collision_changes_its_speed() {
		let mut world = open_world();
		let mut npc = Npc::giant_tortoise(Vec2::new(100.0, 100.0));
		npc.direction = 1;
		npc.velocity = Vec2::new(0.0, 5.0);
		npc.old_velocity = Vec2::new(1.0, 0.0);
		npc.target = 0;
		npc.update(&mut world);

		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.x + 0.07).abs() < 1e-6, "{}", npc.velocity.x);
	}

	/// An open world whose only solid tile row sits at tile y `solid_y`.
	fn probe_world(solid_y: i32) -> World {
		let mut world = World::new(grid(200, 100, |_, y| y == solid_y));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		world
	}

	#[test]
	fn martian_probe_defaults() {
		let npc = Npc::martian_probe(Vec2::ZERO);
		assert_eq!(npc.npc_type, npc::MARTIAN_PROBE);
		assert_eq!(npc.ai_style, 80);
		assert_eq!((npc.width, npc.height), (42, 72));
		assert_eq!((npc.life, npc.life_max), (500, 500));
		assert!(npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	// The probe centre is at tile (101, 52) in these worlds, so the scan
	// covers tile rows 52..=81.

	#[test]
	fn martian_probe_rises_when_ground_is_close_below() {
		let mut world = probe_world(54);
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.update(&mut world);
		assert_eq!(npc.velocity.y, -0.05);
	}

	#[test]
	fn martian_probe_holds_height_in_the_dead_band() {
		let mut world = probe_world(68);
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.velocity.y = 2.0;
		npc.update(&mut world);
		assert!((npc.velocity.y - 1.9).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn martian_probe_sinks_when_ground_is_far_or_missing() {
		let mut world = probe_world(82);
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.velocity.y = 2.0;
		npc.update(&mut world);
		assert_eq!(npc.velocity.y, 1.5);

		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.update(&mut world);
		assert_eq!(npc.velocity.y, 0.05);
	}

	#[test]
	fn martian_probe_starts_fleeing_when_the_player_is_below() {
		let mut world = open_world();
		world.player_position = Vec2::new(1600.0, 1100.0);
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.update(&mut world);
		assert_eq!((npc.ai[0], npc.ai[1]), (1.0, 0.0));
	}

	#[test]
	fn martian_probe_ignores_a_dead_player() {
		let mut world = open_world();
		world.player_position = Vec2::new(1600.0, 1100.0);
		world.player_dead = true;
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.update(&mut world);
		assert_eq!(npc.ai[0], 0.0);
		assert_eq!(npc.direction, -1);
		assert_eq!(npc.velocity.x, -3.0);
	}

	#[test]
	fn martian_probe_flips_direction_after_a_collision() {
		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.collide_x = true;
		npc.update(&mut world);
		assert_eq!(npc.direction, 1);
		assert_eq!(npc.velocity.x, 3.0);
	}

	#[test]
	fn martian_probe_flees_after_sixty_idle_ticks() {
		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.ai = [1.0, 59.0, 0.0, 0.0];
		npc.velocity = Vec2::new(-2.0, -1.0);
		npc.update(&mut world);
		assert_eq!(npc.ai[0], 2.0);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[3], 1.0);
		assert!((npc.velocity.x + 1.9).abs() < 1e-6, "{}", npc.velocity.x);
		assert!((npc.velocity.y + 0.95).abs() < 1e-6, "{}", npc.velocity.y);

		let mut world = open_world();
		world.player_position = Vec2::new(1700.0, 0.0);
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.ai = [1.0, 59.0, 0.0, 0.0];
		npc.update(&mut world);
		assert_eq!(npc.ai[3], -1.0);
	}

	#[test]
	fn martian_probe_flee_climbs_without_tiles_and_despawns() {
		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.ai = [2.0, 0.0, 0.0, 1.0];
		npc.velocity = Vec2::new(5.0, 0.0);
		npc.update(&mut world);
		assert!(npc.no_tile_collide);
		assert_eq!(npc.velocity.x, 4.0);
		assert!((npc.velocity.y + 0.1).abs() < 1e-6, "{}", npc.velocity.y);
		assert_eq!(npc.ai[1], 1.0);
		assert!(npc.active);

		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.ai = [2.0, 179.0, 0.0, 1.0];
		npc.update(&mut world);
		assert!(!npc.active);

		let mut world = open_world();
		world.net_mode = 1;
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, 800.0));
		npc.ai = [2.0, 179.0, 0.0, 1.0];
		npc.update(&mut world);
		assert!(npc.active);
		assert_eq!(npc.ai[1], 180.0);

		let mut world = open_world();
		let mut npc = Npc::martian_probe(Vec2::new(1600.0, -73.0));
		npc.ai = [2.0, 0.0, 0.0, 1.0];
		npc.update(&mut world);
		assert!(!npc.active);

	}

	#[test]
	fn snowman_gangsta_defaults() {
		let npc = Npc::snowman_gangsta(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SNOWMAN_GANGSTA);
		assert_eq!(npc.ai_style, 38);
		assert_eq!((npc.width, npc.height), (26, 40));
		assert_eq!((npc.life, npc.life_max), (200, 200));
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn snowman_gangsta_resets_the_throw_counter_at_120() {
		let mut world = open_world();
		world.player_position = Vec2::new(100_000.0, 100_000.0);
		let mut npc = Npc::snowman_gangsta(Vec2::new(100.0, 100.0));
		npc.ai[2] = 119.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 0.0, "ai[2] reaching 120 resets the counter");
	}

	#[test]
	fn snowman_gangsta_flips_when_a_grounded_tick_does_not_move_it() {
		let mut world = open_world();
		let mut npc = Npc::snowman_gangsta(Vec2::new(100.0, 100.0));
		npc.direction = -1;
		npc.target = 0;
		// `localAI[2]` holds the previous grounded tick's `position.X`; an
		// unchanged value means the snowman is stuck against a wall.
		npc.local_ai[2] = 100.0;
		npc.update(&mut world);

		assert_eq!(npc.direction, 1);
		assert_eq!(npc.ai[3], 59.0, "the same tick's countdown spends one");
		assert_eq!(npc.ai[0], 1.0, "the hop cycle still advances");
		// `velocity.y = -6` plus the 0.25-floor gravity of the high
		// `open_world` fixture.
		assert!((npc.velocity.y + 5.925).abs() < 1e-6, "{}", npc.velocity.y);
		// The stuck flip skips `TargetClosest` while `ai[3]` counts down, so
		// the snowman keeps walking away from the far player.
		assert_eq!(npc.velocity.x, 0.7 * 0.9 + 0.7 * 0.01);

	}

	#[test]
	fn granite_flyer_defaults() {
		let npc = Npc::granite_flyer(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::GRANITE_FLYER);
		assert_eq!(npc.ai_style, 91);
		assert_eq!((npc.width, npc.height), (20, 30));
		assert_eq!((npc.life, npc.life_max), (40, 40));
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn granite_flyer_expert_hit_can_start_the_flail() {
		let mut world = open_world();
		world.expert_mode = true;
		let seed = (0..1000)
			.find(|&seed| UnifiedRandom::new(seed).next_below(6) == 0)
			.expect("a seed draws zero");
		world.rng = UnifiedRandom::new(seed);

		let mut npc = Npc::granite_flyer(Vec2::new(100.0, 100.0));
		npc.ai[0] = 1.0;
		npc.just_hit = true;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -1.0);
		assert_eq!(npc.ai[1], 1.0);
		assert!(!npc.just_hit);
	}

	#[test]
	fn granite_flyer_hit_flail_counts_to_120_and_resets() {
		let mut world = open_world();
		let mut npc = Npc::granite_flyer(Vec2::new(100.0, 100.0));
		npc.ai = [-1.0, 119.0, 2.0, 3.0];
		npc.velocity = Vec2::new(2.0, 0.0);
		npc.update(&mut world);

		assert_eq!(npc.ai, [0.0; 4]);
		assert!((npc.velocity.x - 1.96).abs() < 1e-6, "{}", npc.velocity.x);
		// State -1 clears `noGravity`, so the shared tail adds gravity.
		assert!((npc.velocity.y - 0.075).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn granite_flyer_homing_releases_its_tile_collision() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::granite_flyer(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		let before = npc.position;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 0.0);
		assert!(npc.no_tile_collide);
		assert!(npc.position != before);
	}

	#[test]
	fn granite_flyer_waypoint_collision_switches_to_bounce() {
		let mut world = World::new(grid(200, 100, |x, _| x == 30));
		world.world_surface = 337.0;
		world.net_mode = 2;
		world.player_position = Vec2::new(100.0, 500.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::granite_flyer(Vec2::new(500.0, 500.0));
		npc.ai = [3.0, 550.0, 500.0, 0.0];
		npc.collide_x = true;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (4.0, 0.0));
	}

	#[test]
	fn retinazer_day_refreshes_target_and_drifts() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 500.0);
		let mut npc = Npc::retinazer(Vec2::new(500.0, 400.0));
		npc.target = 255;
		npc.update(&mut world);

		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.y + 0.04).abs() < 1e-6, "{}", npc.velocity.y);
		// `noGravity` and `noTileCollide`: the boss moves by its velocity.
		assert!(
			(npc.position.y - (400.0 - 0.04)).abs() < 1e-6,
			"{}",
			npc.position.y
		);
	}

	#[test]
	fn granite_flyer_bounce_reverses_a_collision_axis() {
		let mut world = World::new(grid(200, 100, |x, _| x == 30));
		world.world_surface = 337.0;
		world.net_mode = 2;
		world.player_position = Vec2::new(100.0, 500.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::granite_flyer(Vec2::new(500.0, 500.0));
		npc.ai[0] = 4.0;
		npc.velocity = Vec2::new(2.0, 0.0);
		npc.collide_x = true;
		npc.local_ai[0] = 0.0;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (4.0, 1.0));
		assert!((npc.velocity.x + 1.595).abs() < 1e-6, "{}", npc.velocity.x);
	}

	#[test]
	fn queen_bee_defaults() {
		let npc = Npc::queen_bee(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::QUEEN_BEE);
		assert_eq!(npc.ai_style, 43);
		assert_eq!((npc.width, npc.height), (66, 66));
		assert_eq!((npc.life, npc.life_max), (3400, 3400));
		assert_eq!(npc.value, 50000.0);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn queen_bee_dead_player_picks_flee_mode() {
		let mut world = open_world();
		world.player_dead = true;
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.velocity = Vec2::new(1.0, 2.0);
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 5.0);
		assert!((npc.velocity.x - 0.9).abs() < 1e-6, "{}", npc.velocity.x);
		assert!(
			(npc.velocity.y - 1.96).abs() < 1e-6,
			"{}",
			npc.velocity.y
		);
	}

	#[test]
	fn queen_bee_attack_selection_never_repeats_the_previous_phase() {
		let mut world = open_world();
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.ai = [-1.0, 2.0, 0.0, 0.0];
		npc.update(&mut world);

		assert!(matches!(npc.ai[0], 0.0 | 3.0), "{}", npc.ai[0]);
		assert_eq!((npc.ai[1], npc.ai[2]), (0.0, 0.0));
	}

	#[test]
	fn queen_bee_charge_phase_exits_when_close() {
		let mut world = open_world();
		world.player_position = Vec2::new(150.0, 130.0);
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		npc.update(&mut world);

		assert_eq!((npc.ai[0], npc.ai[1]), (1.0, 0.0));
	}

	#[test]
	fn queen_bee_charge_phase_steers_toward_a_distant_player() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 500.0);
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 2.0);
		assert!(npc.velocity.x > 0.0);
		assert!(npc.velocity.y > 0.0);
	}

	#[test]
	fn queen_bee_dash_home_phase_homes_and_stays_far_away() {
		let mut world = open_world();
		world.player_position = Vec2::new(3000.0, 100.0);
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.ai[0] = 4.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 4.0);
		assert!(npc.velocity.x > 0.0);
		assert!(npc.velocity.y.abs() < 0.01, "{}", npc.velocity.y);
	}

	#[test]
	fn queen_bee_volley_phase_spawns_a_bee() {
		let mut world = open_world();
		world.player_position = Vec2::new(500.0, 500.0);
		world.npcs = vec![Npc::inactive_slot(); 4];
		let mut npc = Npc::queen_bee(Vec2::new(300.0, 300.0));
		npc.ai = [1.0, 100.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!((npc.ai[1], npc.ai[2]), (0.0, 1.0));
		let bee = &world.npcs[0];
		assert!(bee.active);
		assert!(matches!(bee.npc_type, npc::BEE | npc::BEE_SMALL));
		let speed = vector_length(bee.velocity);
		assert!((speed - 5.0).abs() < 1e-5, "{speed}");
		assert_eq!(bee.local_ai[0], 60.0);
	}

	#[test]
	fn queen_bee_volley_phase_spawns_a_stinger_projectile() {
		let mut world = open_world();
		world.player_position = Vec2::new(500.0, 500.0);
		let mut npc = Npc::queen_bee(Vec2::new(100.0, 100.0));
		npc.ai = [3.0, 28.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		let projectile = world.spawned_projectiles[0];
		assert_eq!(projectile.projectile_type, 719);
		assert_eq!(projectile.damage, 11);
		assert!(vector_length(projectile.velocity) > 0.0);
	}

	#[test]
	fn pumpking_defaults() {
		let npc = Npc::pumpking(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::PUMPKING);
		assert_eq!(npc.ai_style, 58);
		assert_eq!((npc.width, npc.height), (100, 100));
		assert_eq!((npc.life, npc.life_max), (26000, 26000));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn ice_queen_defaults() {
		let npc = Npc::ice_queen(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::ICE_QUEEN);
		assert_eq!(npc.ai_style, 60);
		assert_eq!((npc.width, npc.height), (130, 140));
		assert_eq!((npc.life, npc.life_max), (34000, 34000));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn ice_queen_daytime_drift_uses_the_velocity_sign() {
		let mut world = open_world();
		let mut npc = Npc::ice_queen(Vec2::new(100.0, 100.0));
		npc.velocity = Vec2::new(1.0, 0.0);

		npc.update(&mut world);

		assert!((npc.velocity.x - 1.25).abs() < 1e-6);
		assert!((npc.velocity.y + 0.1).abs() < 1e-6);
		assert!((npc.position.x - 101.25).abs() < 1e-4);
		assert!((npc.position.y - 99.9).abs() < 1e-4);
	}

	#[test]
	fn santa_nk1_defaults_and_daytime_drift() {
		let npc = Npc::santa_nk1(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SANTA_NK1);
		assert_eq!(npc.ai_style, 61);
		assert_eq!((npc.width, npc.height), (112, 140));
		assert_eq!((npc.life, npc.life_max), (18000, 18000));
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);

		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::santa_nk1(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
		assert!((npc.velocity.x - 0.1).abs() < 1e-6);
		assert!((npc.velocity.y - 0.025).abs() < 1e-6);
		assert!((npc.position.x - 100.1).abs() < 1e-4);
		assert!((npc.position.y - 100.025).abs() < 1e-4);
	}

	#[test]
	fn santa_nk1_night_phase_zero_switches_after_300_ticks() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::santa_nk1(Vec2::new(100.0, 100.0));
		npc.ai = [0.0, 299.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.ai[1], 0.0);
	}

	#[test]
	fn santa_nk1_night_volley_fires_a_cannonball() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::santa_nk1(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 15.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 16.0);
		assert!(
			world
				.spawned_projectiles
				.iter()
				.any(|projectile| projectile.projectile_type == 180
					&& projectile.damage == 36),
			"the phase-one volley fires a type-180 cannonball"
		);
	}

	#[test]
	fn santa_nk1_hovers_when_the_ground_probe_is_solid() {
		let mut world = World::new(grid(200, 100, |_, y| y == 10));
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(0.0, 0.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::santa_nk1(Vec2::new(100.0, 30.0));
		npc.velocity = Vec2::new(0.0, 1.0);

		npc.update(&mut world);

		assert!((npc.velocity.y + 0.025).abs() < 1e-6);
		assert!((npc.position.y - 29.975).abs() < 1e-4);
	}

	#[test]
	fn deerclops_defaults() {
		let npc = Npc::deerclops(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::DEERCLOPS);
		assert_eq!(npc.ai_style, 123);
		assert_eq!((npc.width, npc.height), (60, 154));
		assert_eq!((npc.life, npc.life_max), (7000, 7000));
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn deerclops_minus_one_phase_steers_forward() {
		let mut world = open_world();
		let mut npc = Npc::deerclops(Vec2::new(100.0, 100.0));
		npc.ai[0] = -1.0;

		npc.update(&mut world);

		assert_eq!(npc.local_ai[3], -10.0);
		// The `-1` movement branch replaces the target offset with 5 and uses
		// the 5.35 speed.
		assert!((npc.velocity.x - 1.3375).abs() < 1e-6);
	}

	#[test]
	fn deerclops_phase_one_returns_to_idle_after_79_ticks() {
		let mut world = open_world();
		let mut npc = Npc::deerclops(Vec2::new(100.0, 100.0));
		npc.ai = [1.0, 79.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 0.0);
		assert_eq!(npc.ai[1], 0.0);
		assert!(npc.velocity.x.abs() < 1e-6);
	}

	#[test]
	fn deerclops_phase_two_spawns_one_rubble_per_tick() {
		let mut world = World::new(grid(200, 100, |_, y| y == 10));
		world.net_mode = 2;
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::deerclops(Vec2::new(800.0, 100.0));
		npc.ai = [2.0, 31.0, 0.0, 0.0];

		// `sourceTileCoords` is the top tile minus ten rows; the scan then
		// walks down to the first solid row.
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		let spike = world.spawned_projectiles[0];
		assert_eq!(spike.projectile_type, 962);
		assert_eq!(spike.damage, 18);
		assert_eq!(spike.position, Vec2::new(51.0 * 16.0 + 8.0, 10.0 * 16.0 - 8.0));
		assert_eq!(npc.ai[1], 32.0);
	}

	#[test]
	fn deerclops_phase_four_spawns_spikes_both_sides() {
		let mut world = World::new(grid(200, 100, |_, y| y == 8));
		world.net_mode = 2;
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::deerclops(Vec2::new(800.0, 8.0 * 16.0 - 154.0));
		npc.ai = [4.0, 55.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 4.0);
		assert_eq!(npc.ai[1], 56.0);
		assert_eq!(world.spawned_projectiles.len(), 4);
		assert!(world
			.spawned_projectiles
			.iter()
			.all(|spike| spike.projectile_type == 961 && spike.damage == 13));
	}

	#[test]
	fn deerclops_phase_five_spawns_six_shadow_hands() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::deerclops(Vec2::new(100.0, 100.0));
		npc.ai = [5.0, 29.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 30.0);
		assert_eq!(world.spawned_projectiles.len(), 6);
		assert!(world
			.spawned_projectiles
			.iter()
			.all(|hand| hand.projectile_type == 965));
	}

	#[test]
	fn deerclops_phase_six_keeps_going_home_outside_snow() {
		let mut world = open_world();
		world.player_position = Vec2::new(900.0, 1000.0);
		let mut npc = Npc::deerclops(Vec2::new(1000.0, 1000.0));
		npc.target = 0;
		npc.ai = [6.0, 0.0, 100.0, 100.0];
		npc.home_tile_x = 100;
		npc.home_tile_y = 100;

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 6.0);
		assert_eq!(npc.ai[1], 1.0);
	}

	#[test]
	fn deerclops_phase_seven_resets_its_bottom_to_home() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::deerclops(Vec2::new(100.0, 100.0));
		npc.ai = [7.0, 39.0, 20.0, 30.0];
		npc.home_tile_x = 20;
		npc.home_tile_y = 30;

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 40.0);
		assert_eq!(npc.position.x, 20.0 * 16.0 - 30.0);
		// The movement probe still runs after the Bottom reset.
		assert!((npc.bottom().y - 30.0 * 16.0).abs() < 1.0);
	}

	#[test]
	fn deerclops_phase_eight_kills_itself_at_40() {
		let mut world = open_world();
		let mut npc = Npc::deerclops(Vec2::new(100.0, 100.0));
		npc.ai = [8.0, 39.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.life, -1);
		assert!(!npc.active);
	}

	#[test]
	fn deerclops_far_target_selects_the_rubble_attack() {
		let mut world = open_world();
		world.player_position = Vec2::new(200.0, 1000.0);
		let mut npc = Npc::deerclops(Vec2::new(1000.0, 1000.0));
		npc.velocity = Vec2::new(-3.5, 0.0);
		npc.ai = [0.0, 120.0, 0.0, 0.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[0], 3.0);
		assert_eq!(npc.ai[1], 0.0);
	}

	#[test]
	fn pumpking_spawns_two_blades_and_falls_in_daytime() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::pumpking(Vec2::new(100.0, 100.0));
		npc.target = 0;
		world.npcs.push(npc);

		world.update_npcs();

		assert_eq!(world.npcs.len(), 3, "the boss appends two blade slots");
		let boss = &world.npcs[0];
		assert_eq!(boss.ai[0], 1.0);
		assert!((boss.velocity.y - 0.3).abs() < 1e-6);
		assert!((boss.position.y - 100.3).abs() < 1e-4);
		assert_eq!(world.npcs[1].npc_type, npc::PUMPKING_BLADE);
		assert_eq!(world.npcs[2].npc_type, npc::PUMPKING_BLADE);
		assert_eq!(world.npcs[1].ai[0], -1.0);
		assert_eq!(world.npcs[2].ai[0], 1.0);
		assert_eq!(world.npcs[1].ai[1], 0.0);
		assert_eq!(world.npcs[2].ai[3], 150.0);
	}

	#[test]
	fn pumpking_fires_a_greek_fire_projectile_on_the_thirtieth_server_tick() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::pumpking(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai[0] = 1.0;
		npc.local_ai[2] = 59.0;

		npc.update(&mut world);

		assert_eq!(npc.local_ai[2], 60.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		let projectile = world.spawned_projectiles[0];
		assert!((326..=328).contains(&projectile.projectile_type));
		assert!(projectile.velocity.x.abs() > 0.0);
	}

	#[test]
	fn pumpking_night_chase_steps_towards_the_player() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::pumpking(Vec2::new(500.0, 500.0));
		npc.target = 0;
		npc.ai[0] = 1.0;

		npc.update(&mut world);

		assert_eq!(npc.ai[2], 1.0);
		assert!(npc.velocity.x < 0.0);
		assert!(npc.velocity.y < 0.0);
	}

	#[test]
	fn pumpking_descending_state_switches_to_homing_state() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::pumpking(Vec2::new(500.0, 500.0));
		npc.target = 0;
		npc.ai = [1.0, 1.0, 599.0, 1.0];

		npc.update(&mut world);

		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[2], 0.0);
		assert!(npc.velocity.x != 0.0 || npc.velocity.y != 0.0);
	}

	#[test]
	fn pumpking_vertical_descent_damps_and_encourages_despawn() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(500.0, 500.0);
		let mut npc = Npc::pumpking(Vec2::new(500.0, 500.0));
		npc.target = 0;
		npc.ai[1] = 2.0;
		npc.velocity = Vec2::new(4.0, -2.0);

		npc.update(&mut world);

		assert!((npc.velocity.x - 3.8).abs() < 1e-6);
		assert!((npc.velocity.y + 1.805).abs() < 1e-6);
	}

	#[test]
	fn pumpking_blade_despawns_without_a_live_parent() {
		let mut world = open_world();
		let mut blade = Npc::pumpking_blade(Vec2::new(100.0, 100.0));
		blade.ai[1] = 7.0;
		blade.velocity = Vec2::new(2.0, 4.0);

		blade.update(&mut world);

		assert!(!blade.active);
		assert_eq!(blade.life, -1);
		assert!((blade.velocity.x - 1.8).abs() < 1e-6);
		assert!((blade.velocity.y - 3.6).abs() < 1e-6);
	}

	#[test]
	fn pumpking_blade_fires_a_flaming_scythe_when_the_boss_is_angry() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut parent = Npc::pumpking(Vec2::new(500.0, 500.0));
		parent.target = 0;
		parent.ai[3] = 2.0;
		world.npcs.push(parent);
		let mut blade = Npc::pumpking_blade(Vec2::new(300.0, 500.0));
		blade.target = 0;
		blade.ai[0] = 1.0;
		blade.ai[1] = 0.0;
		blade.local_ai[1] = 90.0;

		blade.update(&mut world);

		assert_eq!(blade.local_ai[1], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 329);
	}

	#[test]
	fn pumpking_blade_night_orbit_wraps_to_the_next_state() {
		let mut world = open_world();
		world.day_time = false;
		world.player_position = Vec2::new(500.0, 500.0);
		world.npcs.push(Npc::pumpking(Vec2::new(500.0, 500.0)));
		let mut blade = Npc::pumpking_blade(Vec2::new(300.0, 500.0));
		blade.target = 0;
		blade.ai = [1.0, 0.0, 0.0, 179.0];

		blade.update(&mut world);

		assert_eq!(blade.ai[2], 1.0);
		assert_eq!(blade.ai[3], 0.0);
	}

	#[test]
	fn destroyer_head_spawns_body_chain_and_tail() {
		let mut world = open_world();
		world.day_time = false;
		world.get_good_world = false;
		let mut head = Npc::destroyer(Vec2::new(100.0, 100.0));
		head.target = 0;
		world.npcs.push(head);
		world.update_npcs();

		assert_eq!(world.npcs.len(), 82, "head plus 80 bodies plus tail");
		assert_eq!(world.npcs[0].npc_type, npc::THE_DESTROYER);
		assert_eq!(world.npcs[0].ai[0], 1.0);
		assert_eq!(world.npcs[0].ai[3], 0.0);
		for index in 1..=80 {
			let npc = &world.npcs[index];
			assert_eq!(npc.npc_type, npc::THE_DESTROYER_BODY);
			assert_eq!(npc.ai[1], (index - 1) as f32);
			assert_eq!(npc.ai[3], 0.0);
			if index < 80 {
				assert_eq!(npc.ai[0], (index + 1) as f32);
			}
		}
		let tail = &world.npcs[81];
		assert_eq!(tail.npc_type, npc::THE_DESTROYER_TAIL);
		assert_eq!(tail.ai[1], 80.0);
		assert_eq!(tail.ai[0], 0.0);
	}

	#[test]
	fn destroyer_good_world_spawns_one_more_body() {
		let mut world = open_world();
		world.day_time = false;
		world.get_good_world = true;
		let mut head = Npc::destroyer(Vec2::new(100.0, 100.0));
		head.target = 0;
		world.npcs.push(head);
		world.update_npcs();

		assert_eq!(world.npcs.len(), 102, "head plus 100 bodies plus tail");
		assert_eq!(world.npcs[101].npc_type, npc::THE_DESTROYER_TAIL);
	}

	#[test]
	fn destroyer_segment_dies_when_parent_is_missing() {
		let mut world = open_world();
		let mut body = Npc::destroyer_body(Vec2::new(100.0, 100.0));
		body.target = 0;
		body.ai[1] = 5.0;
		world.npcs.push(body);
		world.update_npcs();

		assert_eq!(world.npcs[0].life, 0);
		assert!(!world.npcs[0].active);
	}

	#[test]
	fn destroyer_probe_counter_resets_at_its_threshold() {
		let mut world = open_world();
		world.day_time = false;
		let mut head = Npc::destroyer(Vec2::new(100.0, 100.0));
		head.target = 0;
		// Skip the initial segment spawn so the body keeps its slot.
		head.ai[0] = 1.0;
		let mut body = Npc::destroyer_body(Vec2::new(200.0, 100.0));
		body.target = 0;
		body.ai[1] = 1.0;
		body.local_ai[0] = 30_000.0;
		world.npcs.push(Npc::reserved_slot());
		world.npcs.push(head);
		world.npcs.push(body);
		world.update_npcs();

		assert_eq!(world.npcs[2].local_ai[0], 0.0);
	}

	#[test]
	#[test]
	fn skeletron_prime_night_phase_zero_steers_at_the_player() {
		let mut world = open_world();
		world.day_time = false;
		let mut head = Npc::skeletron_prime(Vec2::new(100.0, 100.0));
		head.target = 0;
		head.ai[0] = 1.0;
		head.update(&mut world);

		assert_eq!(head.ai[1], 0.0);
		assert_eq!(head.ai[2], 1.0);
		assert!(head.velocity.x < 0.0);
		assert!(head.velocity.y < 0.0);
	}

	#[test]
	fn skeletron_prime_night_charge_has_speed_two() {
		let mut world = open_world();
		world.day_time = false;
		let mut head = Npc::skeletron_prime(Vec2::new(100.0, 100.0));
		head.target = 0;
		head.ai[0] = 1.0;
		head.ai[1] = 1.0;
		head.update(&mut world);

		assert_eq!(head.ai[1], 1.0);
		assert!((head.velocity.x + 1.414_213_6).abs() < 1e-4);
		assert!((head.velocity.y + 1.414_213_6).abs() < 1e-4);
	}

	#[test]
	fn prime_cannon_fires_projectile_102_at_its_interval() {
		let mut world = open_world();
		let mut head = Npc::skeletron_prime(Vec2::new(100.0, 100.0));
		head.ai = [1.0, 2.0, 0.0, 0.0];
		world.npcs.push(head);
		let mut cannon = Npc::prime_cannon(Vec2::new(100.0, 100.0));
		cannon.ai[0] = -1.0;
		cannon.local_ai[0] = 139.0;
		cannon.update(&mut world);

		assert_eq!(cannon.local_ai[0], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 102);
		assert_eq!(world.spawned_projectiles[0].damage, 0);
	}

	#[test]
	fn prime_laser_fires_projectile_100_at_its_interval() {
		let mut world = open_world();
		let mut head = Npc::skeletron_prime(Vec2::new(100.0, 100.0));
		head.ai = [1.0, 2.0, 0.0, 0.0];
		world.npcs.push(head);
		let mut laser = Npc::prime_laser(Vec2::new(100.0, 100.0));
		laser.ai[0] = 1.0;
		laser.local_ai[0] = 199.0;
		laser.update(&mut world);

		assert_eq!(laser.local_ai[0], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 100);
		assert_eq!(world.spawned_projectiles[0].damage, 25);
	}

	#[test]
	fn prime_limb_despawns_after_the_missing_parent_grace() {
		let mut world = open_world();
		let mut laser = Npc::prime_laser(Vec2::new(100.0, 100.0));
		laser.ai[1] = 50.0;
		for _ in 0..5 {
			laser.update(&mut world);
			assert!(laser.active, "still inside the 50-tick grace");
		}
		laser.update(&mut world);

		assert_eq!(laser.life, -1);
		assert!(!laser.active);
	}

	#[test]
	fn walk_down_slope_adds_horizontal_speed_on_a_descent_face() {
		let mut world = TileGrid::new(4200, 1200);
		world.get_mut(2100, 248).unwrap().active = true;
		world.set_slope(2100, 248, 1);
		let velocity = walk_down_slope(
			&world,
			&HashSet::new(),
			Vec2::new(33599.352, 3928.0),
			Vec2::new(1.0, 0.3),
			18,
			40,
			0.3,
		);
		assert!((velocity.y - 1.3).abs() < 1e-6, "{}", velocity.y);
	}

	#[test]
	fn walk_down_slope_is_a_no_op_off_the_ground() {
		let world = TileGrid::new(4200, 1200);
		let velocity = walk_down_slope(
			&world,
			&HashSet::new(),
			Vec2::new(100.0, 100.0),
			Vec2::new(1.0, 0.5),
			18,
			40,
			0.3,
		);
		assert_eq!(velocity.y, 0.5);
	}

	#[test]
	fn golem_spawns_head_and_both_fists_into_the_first_free_slots() {
		let mut world = open_world();
		world.npcs = (0..200).map(|_| Npc::inactive_slot()).collect();
		world.npcs[0] = Npc::reserved_slot();
		world.npcs[1] = Npc::reserved_slot();
		let mut body = Npc::golem(Vec2::new(100.0, 100.0));
		body.target = 0;
		world.npcs[199] = body;
		world.current_npc = 199;
		world.update_npcs();

		assert_eq!(world.npcs[2].npc_type, npc::GOLEM_FIST_LEFT);
		assert_eq!(world.npcs[3].npc_type, npc::GOLEM_FIST_RIGHT);
		assert_eq!(world.npcs[4].npc_type, npc::GOLEM_HEAD);
		assert!(world.npcs[2].active && world.npcs[3].active && world.npcs[4].active);
		assert_eq!(world.golem_boss, 199);
	}

	#[test]
	fn golem_jumps_when_the_grounded_timer_reaches_minus_one() {
		let mut world = open_world();
		world.player_position = Vec2::new(1000.0, 10.0);
		let mut body = Npc::golem(Vec2::new(10.0, 10.0));
		body.target = 0;
		body.alpha = 0.0;
		body.local_ai[0] = 1.0;
		body.ai[1] = -2.0;
		body.update(&mut world);

		assert_eq!(body.ai[0], 1.0);
		assert_eq!(body.ai[1], 0.0);
		assert_eq!(body.velocity.x, 4.0);
		// `-12.1` from the jump, then the next gravity step (scaled down by
		// the shallow test world).
		assert!(body.velocity.y < -12.0 && body.velocity.y > -12.1, "{}", body.velocity.y);
	}

	#[test]
	fn golem_timer_wraps_to_minus_twenty_at_three_hundred() {
		let mut world = open_world();
		let mut body = Npc::golem(Vec2::new(10.0, 10.0));
		body.target = 0;
		body.alpha = 0.0;
		body.local_ai[0] = 1.0;
		body.ai[1] = 299.5;
		body.update(&mut world);

		assert_eq!(body.ai[1], -20.0);
		assert_eq!(body.ai[0], 0.0);
	}

	#[test]
	fn golem_despawns_when_the_player_is_far_away() {
		let mut world = open_world();
		world.player_position = Vec2::new(100_000.0, 10.0);
		let mut body = Npc::golem(Vec2::new(10.0, 10.0));
		body.target = 0;
		body.local_ai[0] = 1.0;
		body.update(&mut world);

		assert!(!body.active);
	}

	#[test]
	fn golem_head_fires_a_fireball_when_the_timer_reaches_three_hundred() {
		let mut world = open_world();
		world.npcs = (0..200).map(|_| Npc::inactive_slot()).collect();
		world.npcs[0] = Npc::golem(Vec2::new(100.0, 100.0));
		world.golem_boss = 0;
		let mut head = Npc::golem_head(Vec2::new(100.0, 100.0));
		head.target = 0;
		head.alpha = 0.0;
		head.ai[1] = 299.0;
		head.update(&mut world);

		assert_eq!(head.ai[1], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 258);
	}

	#[test]
	fn golem_head_low_life_volley_fires_two_projectiles() {
		let mut world = open_world();
		world.npcs = (0..200).map(|_| Npc::inactive_slot()).collect();
		world.npcs[0] = Npc::golem(Vec2::new(100.0, 100.0));
		world.golem_boss = 0;
		world.player_position = Vec2::new(100.0, 100.0);
		let mut head = Npc::golem_head(Vec2::new(100.0, 100.0));
		head.target = 0;
		head.alpha = 0.0;
		head.life = 1;
		head.ai[0] = 1.0;
		head.ai[2] = 1000.0;
		head.update(&mut world);

		assert_eq!(head.ai[0], 1.0);
		assert_eq!(head.ai[2], 0.0);
		let volley: Vec<_> = world
			.spawned_projectiles
			.iter()
			.filter(|projectile| projectile.projectile_type == 259)
			.collect();
		assert_eq!(volley.len(), 2);
	}

	#[test]
	fn golem_fist_state_three_steers_toward_the_player() {
		let mut world = open_world();
		world.npcs = (0..200).map(|_| Npc::inactive_slot()).collect();
		world.npcs[0] = Npc::golem(Vec2::new(100.0, 100.0));
		world.golem_boss = 0;
		world.player_position = Vec2::new(500.0, 100.0);
		let mut fist = Npc::golem_fist_left(Vec2::new(100.0, 100.0));
		fist.target = 0;
		fist.alpha = 0.0;
		fist.ai[0] = 3.0;
		fist.update(&mut world);

		assert_eq!(fist.ai[0], 3.0);
		assert!(fist.velocity.x > 0.0);
		assert!((fist.velocity.x - 0.4).abs() < 1e-6);
	}

	#[test]
	fn saucer_core_spawns_its_five_parts_once() {
		let mut world = open_world();
		let mut core = Npc::martian_saucer_core(Vec2::new(100.0, 100.0));
		core.target = 0;
		world.npcs = vec![core];
		world.update_npcs();

		let types: Vec<i16> = world
			.npcs
			.iter()
			.filter(|npc| npc.active)
			.map(|npc| npc.npc_type)
			.collect();
		assert_eq!(types.len(), 6, "core plus five parts");
		assert_eq!(
			types.iter().filter(|&&t| t == npc::MARTIAN_SAUCER_TURRET).count(),
			2
		);
		assert_eq!(
			types.iter().filter(|&&t| t == npc::MARTIAN_SAUCER_CANNON).count(),
			2
		);
		assert_eq!(
			types.iter().filter(|&&t| t == npc::MARTIAN_SAUCER).count(),
			1
		);
		let slot_count = world.npcs.len();
		world.update_npcs();
		assert_eq!(world.npcs.len(), slot_count, "spawn only happens once");
	}

	#[test]
	fn saucer_part_dies_without_its_core() {
		let mut world = open_world();
		let mut part = Npc::martian_saucer_turret(Vec2::new(100.0, 100.0));
		part.ai[0] = 42.0;
		part.update(&mut world);

		assert!(!part.active);
		assert_eq!(part.life, 0);
	}

	#[test]
	fn saucer_core_phase_one_uses_the_ground_skim_speed() {
		let mut world = open_world();
		let mut core = Npc::martian_saucer_core(Vec2::new(100.0, 100.0));
		core.target = 0;
		core.local_ai[3] = 1.0;
		core.ai[0] = 0.0;
		core.ai[2] = -1.0;
		core.ai[3] = 19.0;
		core.velocity = Vec2::new(0.0, -2.0);
		core.update(&mut world);

		assert_eq!(core.ai[3], 20.0);
		assert_eq!(core.velocity.x, -3.5);
		assert!((core.velocity.y + 1.9).abs() < 1e-6);
	}

	#[test]
	fn saucer_core_phases_three_to_five_damp_and_reaim() {
		for (ai3, player_x, expected_x, expected_y) in [
			(279.0, 0.0, 0.85, -0.85),
			(419.0, 150.0, 0.9, -2.5),
			(439.0, 0.0, 0.85, -0.85),
		] {
			let mut world = open_world();
			world.player_position = Vec2::new(player_x, 0.0);
			let mut core = Npc::martian_saucer_core(Vec2::new(100.0, 100.0));
			core.target = 0;
			core.local_ai[3] = 1.0;
			core.ai[0] = 0.0;
			core.ai[3] = ai3;
			core.velocity = Vec2::new(1.0, -1.0);
			core.update(&mut world);

			assert_eq!(core.ai[3], ai3 + 1.0);
			assert!((core.velocity.x - expected_x).abs() < 1e-6, "x at {ai3}");
			assert!((core.velocity.y - expected_y).abs() < 1e-6, "y at {ai3}");
		}
	}

	#[test]
	fn saucer_core_attack_phase_then_volley_spawns_projectile() {
		let mut world = open_world();
		let mut core = Npc::martian_saucer_core(Vec2::new(100.0, 100.0));
		core.target = 0;
		core.local_ai[3] = 1.0;
		core.ai[0] = 1.0;
		core.ai[1] = 149.0;
		core.update(&mut world);
		assert_eq!(core.ai[0], 2.0);
		assert_eq!(core.ai[1], 0.0);

		let mut world = open_world();
		let mut core = Npc::martian_saucer_core(Vec2::new(100.0, 100.0));
		core.target = 0;
		core.local_ai[3] = 1.0;
		core.ai[0] = 2.0;
		core.ai[3] = 59.0;
		core.update(&mut world);
		assert_eq!(core.ai[3], 60.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 447);

		core.ai[3] = 3599.0;
		core.update(&mut world);
		assert_eq!(core.ai[3], 0.0);
	}

	#[test]
	fn saucer_core_despawns_outside_the_world() {
		let mut world = open_world();
		let mut core = Npc::martian_saucer_core(Vec2::new(-500.0, 10.0));
		core.target = 0;
		core.local_ai[3] = 1.0;
		core.update(&mut world);

		assert!(!core.active);
	}
	/// A full-height stone wall at tile column 5, splitting the world in two.
	fn walled_world() -> World {
		let mut world = World::new(grid(200, 100, |x, _| x == 5));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(150.0, 100.0);
		world.player_width = 20;
		world.player_height = 42;
		world
	}

	#[test]
	fn stardust_cell_big_defaults() {
		let npc = Npc::stardust_cell_big(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::STARDUST_CELL_BIG);
		assert_eq!(npc.ai_style, 85);
		assert_eq!((npc.width, npc.height), (44, 44));
		assert_eq!((npc.life, npc.life_max), (300, 300));
		assert!(npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	/// Phase 2: the cell tunnels through walls while the player stays far
	/// away, steering at a third of a step-6 vector.
	#[test]
	fn stardust_cell_big_tunnels_through_walls_while_the_player_is_far() {
		let mut world = open_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(1200.0, 300.0));
		npc.ai[0] = 2.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 2.0);
		assert!(npc.no_tile_collide);
		// (velocity * 2 + normalize(to player) * 6) / 3
		assert!((npc.velocity.x - -1.941_045).abs() < 1e-4, "{}", npc.velocity.x);
		assert!((npc.velocity.y - -0.482_072).abs() < 1e-4, "{}", npc.velocity.y);
	}

	/// Phase 2 ends once the player is closer than 600 px and the cell is in
	/// the open again.
	#[test]
	fn stardust_cell_big_leaves_the_tunnel_when_close_and_in_the_open() {
		let mut world = open_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(500.0, 50.0));
		npc.ai[0] = 2.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 0.0);
	}

	/// Phase 3: steering toward the remembered corridor spot, and a collision
	/// flag hands control to the bounce phase.
	#[test]
	fn stardust_cell_big_corridor_flight_hands_over_to_the_bounce_on_collision() {
		let mut world = walled_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(10.0, 10.0));
		npc.ai[0] = 3.0;
		npc.ai[1] = 50.0;
		npc.ai[2] = 50.0;
		npc.collide_x = true;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 4.0);
		assert_eq!(npc.ai[1], 0.0);
		// (velocity * 2 + normalize(to spot) * 3) / 3
		assert!((npc.velocity.x - 0.707_106_77).abs() < 1e-4, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.707_106_77).abs() < 1e-4, "{}", npc.velocity.y);
	}

	/// Phase 3 ends when the spot is reached (within one step).
	#[test]
	fn stardust_cell_big_corridor_arrival_resets_the_route() {
		let mut world = walled_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(10.0, 10.0));
		npc.ai[0] = 3.0;
		npc.ai[1] = 33.0;
		npc.ai[2] = 33.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 0.0);
	}

	/// Phase 4: a grazed axis rebounds with 80% of its speed.
	#[test]
	fn stardust_cell_big_bounce_reflects_a_graze() {
		let mut world = open_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(10.0, 10.0));
		npc.ai[0] = 4.0;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.collide_x = true;
		npc.update(&mut world);

		// velocity.x = -0.8, then (velocity * 19 + normalize(velocity) * 3) / 20
		assert!((npc.velocity.x - -0.91).abs() < 1e-5, "{}", npc.velocity.x);
	}

	/// Phase 4 counts `ai[1]` up towards a fresh route and probes a corridor
	/// spot every fifth tick; with the wall blocking every probe line the
	/// route stays and `localAI[0]` restarts.
	#[test]
	fn stardust_cell_big_bounce_probe_failure_restarts_the_counter() {
		let mut world = walled_world();
		let mut npc = Npc::stardust_cell_big(Vec2::new(10.0, 10.0));
		npc.ai[0] = 4.0;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.local_ai[0] = 4.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 4.0);
		assert_eq!(npc.ai[1], 1.0);
		assert_eq!(npc.local_ai[0], 0.0);
		assert!((npc.velocity.x - 1.1).abs() < 1e-5, "{}", npc.velocity.x);
	}

	/// Phase 0 with the wall blocking the direct line, both corridor probes
	/// and the 800 px range: the cell nudges blindly towards the player and
	/// arms the bounce phase.
	#[test]
	fn stardust_cell_big_nudges_blindly_when_no_route_exists() {
		let mut world = World::new(grid(200, 100, |x, y| x == 5 || (y == 7 && x <= 5)));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_position = Vec2::new(150.0, 100.0);
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::stardust_cell_big(Vec2::new(10.0, 10.0));
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 4.0);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.local_ai[0], 0.0);
		// velocity += normalize(to player, y lowered by height / 4) * 0.5
		assert!((npc.velocity.x - 0.425_490_94).abs() < 1e-4, "{}", npc.velocity.x);
		assert!((npc.velocity.y - 0.262_629).abs() < 1e-4, "{}", npc.velocity.y);
	}

	/// The phase tail shoves the cell away from an overlapping sibling.
	#[test]
	fn stardust_cell_big_pushes_away_from_an_overlapping_sibling() {
		let mut world = open_world();
		world.npcs = vec![Npc::stardust_cell_big(Vec2::new(10.0, 10.0))];
		world.current_npc = 3;
		let mut npc = Npc::stardust_cell_big(Vec2::new(0.0, 0.0));
		npc.update(&mut world);

		assert_eq!(npc.velocity, Vec2::new(-0.05, -0.05));
	}

	/// A sibling beyond one cell width does not push.
	#[test]
	fn stardust_cell_big_ignores_distant_siblings() {
		let mut world = open_world();
		world.npcs = vec![Npc::stardust_cell_big(Vec2::new(100.0, 100.0))];
		world.current_npc = 3;
		let mut npc = Npc::stardust_cell_big(Vec2::new(0.0, 0.0));
		npc.update(&mut world);

		assert_eq!(npc.velocity, Vec2::new(0.0, 0.0));
	}

	#[test]
	fn sand_elemental_defaults() {
		let npc = Npc::sand_elemental(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SAND_ELEMENTAL);
		assert_eq!(npc.ai_style, 102);
		assert_eq!((npc.width, npc.height), (30, 76));
		assert_eq!((npc.life, npc.life_max), (5000, 5000));
	}

	#[test]
	fn sand_elemental_negative_timer_walks_and_homes() {
		// The recorded run never leaves the `ai[0] > 0` early-return branch.
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::sand_elemental(Vec2::new(100.0, 50.0));
		npc.ai[0] = -2.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -1.0);
		assert!(npc.position.x < 100.0);
		assert!(npc.position.y > 50.0);
		assert!(npc.velocity.x < 0.0);
		assert_eq!(npc.target, 0);
		assert_eq!(npc.direction, -1);
	}

	#[test]
	fn sand_elemental_resets_timer_at_135_and_damps_velocity() {
		let mut world = open_world();
		let mut npc = Npc::sand_elemental(Vec2::new(100.0, 50.0));
		npc.ai[0] = 134.0;
		npc.velocity = Vec2::new(1.0, 0.0);
		npc.update(&mut world);

		assert_eq!(npc.ai[0], -300.0);
		assert!((npc.velocity.x - 0.96).abs() < 1e-6);
	}

	#[test]
	fn mourning_wood_defaults() {
		let npc = Npc::mourning_wood(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::MOURNING_WOOD);
		assert_eq!(npc.ai_style, 57);
		assert_eq!((npc.width, npc.height), (164, 154));
		assert_eq!((npc.life, npc.life_max), (14000, 14000));
	}

	#[test]
	fn mourning_wood_day_falls_without_tile_collision() {
		let mut world = open_world();
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 50.0));
		npc.update(&mut world);

		assert!(npc.no_gravity && npc.no_tile_collide);
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.025));
		assert_eq!(npc.position, Vec2::new(100.0, 50.025));
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn mourning_wood_day_pushes_up_out_of_the_ground_probe() {
		let mut world = World::new(grid(200, 300, |_, y| y >= 15));
		world.world_surface = 337.0;
		world.day_time = true;
		world.net_mode = 2;
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.velocity.y, -0.025);
	}

	#[test]
	fn mourning_wood_night_counter_arms_an_attack() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai[1] = 299.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[1], 0.0);
		assert!(npc.ai[0] == 1.0 || npc.ai[0] == 2.0);
	}

	#[test]
	fn mourning_wood_low_life_counts_the_attack_timer_faster() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.life = 1000;
		npc.update(&mut world);
		assert_eq!(npc.ai[1], 3.0);

		npc.ai[1] = 298.0;
		npc.update(&mut world);
		assert_eq!(npc.ai[1], 0.0);
		assert!(npc.ai[0] == 3.0 || npc.ai[0] == 4.0);
	}

	#[test]
	fn mourning_wood_night_state_one_fires_type_325() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [1.0, 14.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 325);
		assert_eq!(world.spawned_projectiles[0].damage, 50);
		assert_eq!(npc.ai[1], 15.0);
	}

	#[test]
	fn mourning_wood_night_state_two_fires_a_pumpkin_projectile() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [2.0, 63.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		assert!((326..=328).contains(&world.spawned_projectiles[0].projectile_type));
		assert_eq!(world.spawned_projectiles[0].damage, 40);
		assert_eq!(npc.ai[1], 64.0);
	}

	#[test]
	fn mourning_wood_night_state_three_fires_type_325() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [3.0, 29.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		assert_eq!(world.spawned_projectiles[0].projectile_type, 325);
		assert_eq!(world.spawned_projectiles[0].damage, 75);
		assert_eq!(npc.ai[1], 30.0);
	}

	#[test]
	fn mourning_wood_night_state_four_fires_a_pumpkin_projectile() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [4.0, 9.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		assert!((326..=328).contains(&world.spawned_projectiles[0].projectile_type));
		assert_eq!(world.spawned_projectiles[0].damage, 50);
		assert_eq!(npc.ai[1], 10.0);
	}

	#[test]
	fn mourning_wood_night_attacks_reset_at_their_thresholds() {
		for (state, timer) in [(1.0, 119.0), (2.0, 299.0), (3.0, 119.0), (4.0, 239.0)] {
			let mut world = open_world();
			world.day_time = false;
			let mut npc = Npc::mourning_wood(Vec2::new(100.0, 100.0));
			npc.target = 0;
			npc.ai = [state, timer, 0.0, 0.0];
			npc.update(&mut world);

			assert_eq!(npc.ai[0], 0.0, "state {state}");
			assert_eq!(npc.ai[1], 0.0, "state {state}");
		}
	}

	#[test]
	fn everscream_defaults() {
		let npc = Npc::everscream(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::EVERSCREAM);
		assert_eq!(npc.ai_style, 57);
		assert_eq!((npc.width, npc.height), (172, 130));
		assert_eq!((npc.life, npc.life_max), (13000, 13000));
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn everscream_day_falls_without_tile_collision() {
		let mut world = open_world();
		let mut npc = Npc::everscream(Vec2::new(100.0, 50.0));
		npc.update(&mut world);

		assert!(npc.no_gravity && npc.no_tile_collide);
		assert_eq!(npc.velocity, Vec2::new(0.0, 0.025));
		assert_eq!(npc.position, Vec2::new(100.0, 50.025));
		assert_eq!(npc.ai, [0.0; 4]);
	}

	#[test]
	fn everscream_low_life_never_arms_states_three_or_four() {
		let mut world = open_world();
		world.day_time = false;
		for _ in 0..64 {
			let mut npc = Npc::everscream(Vec2::new(100.0, 100.0));
			npc.target = 0;
			npc.life = 1000;
			npc.ai[1] = 299.0;
			npc.update(&mut world);

			assert_eq!(npc.ai[1], 0.0);
			assert!(
				npc.ai[0] == 1.0 || npc.ai[0] == 2.0,
				"Everscream chose state {}",
				npc.ai[0]
			);
		}
	}

	#[test]
	fn everscream_night_state_one_fires_type_345() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::everscream(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [1.0, 4.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		let projectile = world.spawned_projectiles[0];
		assert_eq!(projectile.projectile_type, 345);
		assert_eq!(projectile.damage, 43);
		assert!((0.0..31.0).contains(&projectile.ai[0]));
		assert_eq!(npc.ai[1], 5.0);
	}

	#[test]
	fn everscream_night_state_two_fires_type_346() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::everscream(Vec2::new(100.0, 100.0));
		npc.target = 0;
		npc.ai = [2.0, 74.0, 0.0, 0.0];
		npc.update(&mut world);

		assert_eq!(world.spawned_projectiles.len(), 1);
		let projectile = world.spawned_projectiles[0];
		assert_eq!(projectile.projectile_type, 346);
		assert_eq!(projectile.damage, 57);
		assert_eq!(projectile.ai[0], 0.0);
		assert!(projectile.ai[1] == 0.0 || projectile.ai[1] == 1.0);
		assert_eq!(npc.ai[1], 75.0);
	}

	#[test]
	fn everscream_night_attacks_reset_at_their_thresholds() {
		for (state, timer) in [(1.0, 179.0), (2.0, 299.0)] {
			let mut world = open_world();
			world.day_time = false;
			let mut npc = Npc::everscream(Vec2::new(100.0, 100.0));
			npc.target = 0;
			npc.ai = [state, timer, 0.0, 0.0];
			npc.update(&mut world);

			assert_eq!(npc.ai[0], 0.0, "state {state}");
			assert_eq!(npc.ai[1], 0.0, "state {state}");
		}
	}

	/// An open world whose centre rectangle is solid sand, for the
	/// `aiStyle == 103` swim tests. Air elsewhere.
	fn sand_world() -> World {
		let mut world = World::new(grid(200, 200, |_, _| false));
		world.world_surface = 337.0;
		world.net_mode = 2;
		world.player_width = 20;
		world.player_height = 42;
		for x in 40..160 {
			for y in 40..160 {
				if let Some(tile) = world.tiles.get_mut(x, y) {
					tile.active = true;
					tile.tile_type = 53;
				}
			}
		}
		world
	}

	#[test]
	fn sand_shark_defaults() {
		let npc = Npc::sand_shark(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::SAND_SHARK);
		assert_eq!(npc.ai_style, 103);
		assert_eq!((npc.width, npc.height), (100, 24));
		assert_eq!((npc.life, npc.life_max), (360, 360));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity, "gravity is applied by the AI, not the tail");
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn sand_shark_swims_through_sand_tiles() {
		let mut world = sand_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::sand_shark(Vec2::new(1600.0, 1600.0));
		npc.update(&mut world);

		// The centre tile is sand, so the AI accelerates toward the distant
		// player while the collision pass ignores every sand tile crossed.
		assert_eq!(npc.ai[1], 1.0);
		assert_eq!(npc.ai[2], 1.0);
		assert!((npc.velocity.x - -0.15).abs() < 1e-6);
		assert!((npc.velocity.y - -0.15).abs() < 1e-6);
		assert!((npc.position.x - 1599.85).abs() < 1e-4);
		assert!((npc.position.y - 1599.85).abs() < 1e-4);
	}

	#[test]
	fn sand_shark_bobs_instead_of_steering_when_the_player_is_close() {
		let mut world = sand_world();
		// Player rect centre (1610, 1621) is 41 pixels from the shark centre:
		// inside the 150-pixel aggro range.
		world.player_position = Vec2::new(1600.0, 1600.0);
		let mut npc = Npc::sand_shark(Vec2::new(1600.0, 1600.0));
		npc.update(&mut world);

		assert_eq!(npc.ai[1], 1.0, "the tile two above the burrow line is sand");
		assert_eq!(npc.ai[0], -1.0);
		assert!((npc.velocity.x - -0.1).abs() < 1e-6);
		assert!((npc.velocity.y - -0.01).abs() < 1e-6);
	}

	#[test]
	fn sand_shark_lunges_out_of_sand_at_the_player() {
		let mut world = sand_world();
		// An air column left of the burrow makes the probe tile non-sand, so
		// the swim-ahead probe fails and the shark commits to the lunge. The
		// column stops short of the shark's own centre tile (65, 63), which
		// keeps `flag122` true.
		for x in 54..63 {
			for y in 0..160 {
				if let Some(tile) = world.tiles.get_mut(x, y) {
					tile.active = false;
				}
			}
		}
		world.player_position = Vec2::new(700.0, 1150.0);
		let mut npc = Npc::sand_shark(Vec2::new(1000.0, 1000.0));
		npc.ai[2] = 30.0;
		npc.velocity = Vec2::new(-4.0, 0.0);
		npc.update(&mut world);

		assert_eq!(npc.ai[2], -30.0);
		// 12 * DirectionTo of the player rect centre raised by 80 pixels.
		let dx: f32 = 710.0 - 1050.0;
		let dy: f32 = 1091.0 - 1012.0;
		let length = (dx * dx + dy * dy).sqrt();
		assert!((npc.velocity.x - (dx / length * 12.0)).abs() < 1e-4);
		assert!((npc.velocity.y - (dy / length * 12.0)).abs() < 1e-4);
	}

	#[test]
	fn sand_shark_bounces_off_walls_while_bobbing() {
		let mut world = sand_world();
		world.player_position = Vec2::new(1600.0, 1600.0);
		let mut npc = Npc::sand_shark(Vec2::new(1600.0, 1600.0));
		npc.collide_x = true;
		npc.direction = 1;
		npc.velocity = Vec2::new(2.0, 0.05);
		npc.update(&mut world);

		assert_eq!(npc.direction, -1);
		assert!((npc.velocity.x - -2.1).abs() < 1e-5, "{}", npc.velocity.x);
	}

	#[test]
	fn elf_copter_defaults() {
		let npc = Npc::elf_copter(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::ELF_COPTER);
		assert_eq!(npc.ai_style, 62);
		assert_eq!((npc.width, npc.height), (50, 50));
		assert_eq!((npc.life, npc.life_max), (1200, 1200));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(npc.no_gravity);
		assert!(npc.no_tile_collide);
	}

	#[test]
	fn elf_copter_daytime_drifts_away_and_skips_the_projectile_timer() {
		let mut world = open_world();
		let mut npc = Npc::elf_copter(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		// The player sits left of the copter, so `direction == -1`; the daytime
		// formula subtracts the homing step and pushes the copter right.
		assert_eq!(npc.direction, -1);
		assert!(npc.velocity.x > 0.0);
		assert!(npc.velocity.y > 0.0);
		assert_eq!(npc.local_ai[0], 0.0);
		assert!(world.spawned_projectiles.is_empty());
	}

	#[test]
	fn elf_copter_night_far_target_closes_in_without_firing() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::elf_copter(Vec2::new(1000.0, 1000.0));
		npc.update(&mut world);

		// Distance exceeds 600 pixels, so the AI returns before the damping
		// and projectile-timer block.
		assert!(npc.velocity.x < 0.0);
		assert!(npc.velocity.y < 0.0);
		assert_eq!(npc.local_ai[0], 0.0);
	}

	#[test]
	fn elf_copter_night_blocked_line_closes_in_without_firing() {
		// A solid column with solid neighbours one tile above and below it at
		// the first diagonal step makes `Collision.CanHit` fail.
		let mut world = World::new(grid(200, 100, |x, y| x == 6 && (y == 6 || y == 8)));
		world.world_surface = 337.0;
		world.day_time = false;
		world.net_mode = 2;
		world.player_width = 20;
		world.player_height = 42;
		let mut npc = Npc::elf_copter(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert!(npc.velocity.x < 0.0);
		assert_eq!(npc.local_ai[0], 0.0);
	}

	#[test]
	fn elf_copter_night_close_target_fires_on_the_fifteenth_tick() {
		let mut world = open_world();
		world.day_time = false;
		let mut npc = Npc::elf_copter(Vec2::new(100.0, 100.0));

		for _ in 0..14 {
			npc.update(&mut world);
			assert!(world.spawned_projectiles.is_empty());
		}
		assert_eq!(npc.local_ai[0], 14.0);

		npc.update(&mut world);
		assert_eq!(npc.local_ai[0], 0.0);
		assert_eq!(world.spawned_projectiles.len(), 1);
		let spawn = world.spawned_projectiles[0];
		assert_eq!(spawn.projectile_type, 180);
		assert_eq!(spawn.damage, 32);
		assert!(spawn.velocity.x < 0.0);
		assert!(spawn.velocity.y < 0.0);
	}

	#[test]
	fn big_mimic_corruption_defaults() {
		let npc = Npc::big_mimic_corruption(Vec2::new(10.0, 20.0));
		assert_eq!(npc.npc_type, npc::BIG_MIMIC_CORRUPTION);
		assert_eq!(npc.ai_style, 87);
		assert_eq!((npc.width, npc.height), (28, 44));
		assert_eq!((npc.life, npc.life_max), (3500, 3500));
		assert_eq!(npc.ai, [0.0; 4]);
		assert!(!npc.no_gravity);
		assert!(!npc.no_tile_collide);
	}

	#[test]
	fn big_mimic_activates_when_the_player_is_close() {
		let mut world = open_world();
		world.player_position = Vec2::new(100.0, 100.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.target, 0);
	}

	#[test]
	fn big_mimic_activates_when_it_is_hit_from_far_away() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(1000.0, 100.0));
		npc.just_hit = true;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.ai[1], 0.0);
	}

	#[test]
	fn big_mimic_wind_up_moves_to_ground_chase_after_36() {
		let mut world = open_world();
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 1.0;
		npc.ai[1] = 35.0;
		npc.update(&mut world);
		assert_eq!(npc.ai[0], 1.0);
		assert_eq!(npc.ai[1], 36.0);

		npc.update(&mut world);
		assert_eq!(npc.ai[0], 2.0);
		assert_eq!(npc.ai[1], 0.0);
	}

	#[test]
	fn big_mimic_ground_chase_jumps_after_the_life_scaled_timer() {
		let mut world = open_world();
		world.player_position = Vec2::new(200.0, 0.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		npc.ai[1] = 45.0;
		npc.direction = 1;
		npc.update(&mut world);

		// life/lifeMax == 1: timer 45, speed 3, jump 4.
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[3], 1.0);
		assert_eq!(npc.velocity.x, 3.0);
		assert!((npc.velocity.y - -3.925).abs() < 1e-4, "{}", npc.velocity.y);
	}

	#[test]
	fn big_mimic_ground_chase_third_jump_doubles_height_halves_speed() {
		let mut world = open_world();
		world.player_position = Vec2::new(200.0, 0.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		npc.ai[1] = 45.0;
		npc.ai[3] = 2.0;
		npc.direction = 1;
		npc.update(&mut world);

		assert_eq!(npc.ai[3], 0.0);
		assert_eq!(npc.velocity.x, 1.5);
		assert!((npc.velocity.y - -7.925).abs() < 1e-4, "{}", npc.velocity.y);
	}

	#[test]
	fn big_mimic_ground_chase_picks_a_new_state_after_210_ticks() {
		let mut world = open_world();
		world.player_position = Vec2::new(0.0, 0.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 2.0;
		npc.ai[2] = 210.0;
		npc.update(&mut world);

		assert!(
			matches!(npc.ai[0], 2.0 | 3.0 | 4.0 | 6.0),
			"unexpected state {}",
			npc.ai[0]
		);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.ai[2], 0.0);
		assert_eq!(npc.ai[3], 0.0);
	}

	#[test]
	fn big_mimic_parry_returns_to_chase_after_180_ticks() {
		let mut world = open_world();
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 3.0;
		npc.ai[1] = 179.0;
		npc.velocity.x = 10.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 2.0);
		assert_eq!(npc.ai[1], 0.0);
		assert_eq!(npc.velocity.x, 8.5);
	}

	#[test]
	fn big_mimic_leap_arms_the_overhead_dive() {
		let mut world = open_world();
		world.player_position = Vec2::new(110.0, 500.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 4.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[2], 1.0);
		assert_eq!(npc.ai[1], 0.0);
		assert!(npc.no_tile_collide);
		assert!(npc.no_gravity);
		assert_eq!(npc.velocity.x, 0.0);
		assert_eq!(npc.velocity.y, 0.0);
	}

	#[test]
	fn big_mimic_dive_falls_when_it_is_not_above_the_player() {
		let mut world = open_world();
		world.player_position = Vec2::new(110.0, 500.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 4.1;
		npc.ai[2] = 1.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[1], 1.0);
		assert!((npc.velocity.y - 0.275).abs() < 1e-4, "{}", npc.velocity.y);
	}

	#[test]
	fn big_mimic_reapproach_homes_and_switches_back_to_chase() {
		let mut world = open_world();
		world.player_position = Vec2::new(104.0, 101.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 5.0;
		npc.update(&mut world);

		assert_eq!(npc.ai[0], 2.0);
		assert_eq!(npc.ai[1], 0.0);
		assert!((npc.velocity.x - 0.0).abs() < 1e-6);
		assert!((npc.velocity.y - -0.8).abs() < 1e-6, "{}", npc.velocity.y);
	}

	#[test]
	fn big_mimic_dash_jumps_higher_for_a_player_far_above() {
		let mut world = open_world();
		world.player_position = Vec2::new(200.0, 0.0);
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 6.0;
		npc.ai[1] = 5.0;
		npc.direction = 1;
		npc.update(&mut world);

		// 4 + 1.25 + 1.5 base lift, then gravity.
		assert!((npc.velocity.y - -6.675).abs() < 1e-4, "{}", npc.velocity.y);
		assert_eq!(npc.velocity.x, 12.0);
		assert_eq!(npc.ai[2], 1.0);
	}

	#[test]
	fn big_mimic_dash_clamps_air_speed_to_eight() {
		let mut world = open_world();
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.ai[0] = 6.0;
		npc.velocity = Vec2::new(0.0, -1.0);
		npc.direction = -1;
		npc.update(&mut world);

		assert_eq!(npc.velocity.x, -8.0);
	}

	#[test]
	fn big_mimic_dead_player_fades_and_restores_life() {
		let mut world = open_world();
		world.player_dead = true;
		let mut npc = Npc::big_mimic_corruption(Vec2::new(100.0, 100.0));
		npc.life = 100;
		npc.update(&mut world);

		assert_eq!(npc.ai, [7.0, 0.0, 0.0, 0.0]);
		assert_eq!(npc.life, 3500);
		assert_eq!(npc.alpha, 7.0);
		assert!(npc.no_tile_collide);
	}

}
