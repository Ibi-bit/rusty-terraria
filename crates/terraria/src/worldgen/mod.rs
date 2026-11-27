//! World generation state and the first twenty-eight passes (`Terrain`,
//! `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`, `MountainCaves`,
//! `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`, `Clay`,
//! `SmallHoles`, `DirtLayerCaves`, `RockLayerCaves`, `SurfaceCaves`,
//! `WavyCaves`, `IceBiome`, `Grass`, `Jungle`, `MudCavesToJungleGrass`,
//! `DesertBiome`, `GlowingMushroomPatches`, `Marble`, `Granite`,
//! `FloatingIslands`, `DirtToMud`, `Silt`, `OresAndShinies`, `Webs`).
//!
//! The oracle starts every pass with `Main.rand = new UnifiedRandom(seed)`, so
//! each pass owns a fresh RNG stream. `Reset` runs before the pass list and
//! computes the values those passes read from the same seed; only that RNG
//! prefix is ported here.

pub mod alchemy_herbs;
pub mod altars;
pub mod beaches;
pub mod bee_larva;
pub mod beehives;
pub mod broken_traps;
pub mod cave_wall_variety;
pub mod cactus_palms;
pub mod clay;
pub mod corruption;
pub mod desert;
pub mod dirt_in_rocks;
pub mod dirt_layer_caves;
pub mod dirt_rock_wall_runner;
pub mod dirt_to_mud;
pub mod dirt_wall_cleanup;
pub mod dirt_walls;
pub mod dirt_walls_into_mud_walls;
pub mod enclosed_cave_walls;
pub mod dunes;
pub mod dye_plants;
pub mod fallen_logs;
pub mod floating_island_houses;
pub mod floating_islands;
pub mod flowers;
pub mod fragile_ice;
pub mod gem_caves;
pub mod gems;
pub mod gems_ice;
pub mod gems_underground;
pub mod granite;
pub mod grass;
pub mod grass_plants;
pub mod gravitating_sand_cleanup;
pub mod hellforges;
pub mod ice_biome;
pub mod jungle;
pub mod jungle_plants;
pub mod jungle_shrine_chests;
pub mod jungle_shrines;
pub mod lakes;
pub mod life_crystals;
pub mod lihzahrd_temple;
pub mod lihzahrd_temple_part2;
pub mod lilypads;
pub mod living_tree_walls;
pub mod living_trees;
pub mod long_moss;
pub mod marble;
pub mod moss_caves;
pub mod mountain_cave_openings;
pub mod mountain_caves;
pub mod mud_caves_to_jungle_grass;
pub mod micro_biomes;
pub mod mushroom;
pub mod mushroom_plants;
pub mod mushrooms;
pub mod oasis;
pub mod ocean_caves;
pub mod ocean_sand;
pub mod ores;
pub mod piles;
pub mod quick_cleanup;
pub mod remove_surface_water;
pub mod reset;
pub mod rock_layer_caves;
pub mod rocks_in_dirt;
pub mod sand_patches;
pub mod settle_liquids;
pub mod shell_piles;
pub mod shimmer;
pub mod silt;
pub mod speleothems;
pub mod small_holes;
pub mod smooth_world;
pub mod spider_caves;
pub mod spider_webs;
pub mod spreading_grass;
pub mod statues;
pub mod stone_to_ice;
pub mod sunflowers;
pub mod surface_caves;
pub mod traps;
pub mod trees;
pub mod surface_chests;
pub mod surface_dirt_walls;
pub mod surface_ore;
pub mod surface_water_in_jungle;
pub mod terrain;
pub mod tile_cleanup;
pub mod tunnels;
pub mod underground_jungle_trees;
pub mod underworld;
pub mod vines;
pub mod waterfalls;
pub mod water_chests;
pub mod wavy_caves;
pub mod webs;

use crate::world::TileGrid;

/// `GenVars` values written by `Reset` and `TerrainPass`.
#[derive(Clone, Debug, Default)]
pub struct GenVars {
	pub world_surface_low: f64,
	pub world_surface: f64,
	pub world_surface_high: f64,
	pub rock_layer_low: f64,
	pub rock_layer: f64,
	pub rock_layer_high: f64,
	pub water_line: i32,
	pub lava_line: i32,
	pub left_beach_end: i32,
	pub right_beach_start: i32,
	/// `GenVars.shellStartXLeft`/`shellStartYLeft`, written by Beaches.
	pub shell_start_x_left: i32,
	pub shell_start_y_left: i32,
	/// `GenVars.shellStartXRight`/`shellStartYRight`, written by Beaches.
	pub shell_start_x_right: i32,
	pub shell_start_y_right: i32,
	pub jungle_origin_x: i32,
	/// `GenVars.jungleX`, written by `JunglePass`.
	pub jungle_x: i32,
	/// `GenVars.jungleMinX`/`jungleMaxX`, written by
	/// `DirtWallsIntoMudWallsInJungleAndJungleMinMax`.
	pub jungle_min_x: i32,
	pub jungle_max_x: i32,
	pub snow_origin_left: i32,
	pub snow_origin_right: i32,
	pub snow_min_x: Vec<i32>,
	pub snow_max_x: Vec<i32>,
	pub snow_top: i32,
	pub snow_bottom: i32,
	/// `GenVars.CurrentDungeonGenVars.dungeonSide == DungeonSide.Right`.
	pub dungeon_side_right: bool,
	/// `GenVars.CurrentDungeonGenVars.dungeonLocation`.
	pub dungeon_location: i32,
	/// `GenVars.crimsonLeft`.
	pub crimson_left: bool,
	pub remix_mushroom_layer_low: i32,
	pub remix_mushroom_layer_high: i32,
	pub remix_surface_layer_low: i32,
	pub remix_surface_layer_high: i32,
	/// `GenVars.numMCaves` and the `mCaveX`/`mCaveY` arrays (30 entries).
	pub num_m_caves: i32,
	pub m_cave_x: [i32; 30],
	pub m_cave_y: [i32; 30],
	/// `GenVars.numTunnels` and `GenVars.tunnelX` (50 entries), written by the
	/// `Tunnels` pass and read by `Lakes`.
	pub num_tunnels: i32,
	pub tunnel_x: Vec<i32>,
	/// `GenVars.numLakes` and `GenVars.LakeX` (50 entries), written by `Lakes`.
	pub num_lakes: i32,
	pub lake_x: Vec<i32>,
	/// `GenVars.UndergroundDesertLocation` (already inflated by 10).
	pub underground_desert_x: i32,
	pub underground_desert_y: i32,
	pub underground_desert_width: i32,
	pub underground_desert_height: i32,
	/// `GenVars.UndergroundDesertHiveLocation`.
	pub underground_desert_hive_x: i32,
	pub underground_desert_hive_y: i32,
	pub underground_desert_hive_width: i32,
	pub underground_desert_hive_height: i32,
	/// `GenVars.desertHiveHigh/Low/Left/Right`.
	pub desert_hive_high: i32,
	pub desert_hive_low: i32,
	pub desert_hive_left: i32,
	pub desert_hive_right: i32,
	/// `GenVars.skipDesertTileCheck`.
	pub skip_desert_tile_check: bool,
	/// `GenVars.shimmerPosition`.
	pub shimmer_x: f64,
	pub shimmer_y: f64,
	/// `GenVars.numMushroomBiomes` and `GenVars.mushroomBiomesPosition`. The
	/// array always has `GenVars.maxMushroomBiomes` (50) entries.
	pub num_mushroom_biomes: i32,
	pub mushroom_biomes_position: Vec<(i32, i32)>,
	/// `GenVars.copper`/`iron`/`silver`/`gold`, the ore tiers `OresAndShinies`
	/// places.
	pub copper: u16,
	pub iron: u16,
	pub silver: u16,
	pub gold: u16,
	/// `WorldGen.crimson`, choosing crimstone (`204`) or ebonstone (`22`).
	pub crimson: bool,
	/// `GenVars.jungleHut`, the shrine tile type set by `Reset`.
	pub jungle_hut: u16,
	/// `GenVars.numLarva`, `GenVars.larvaX` and `GenVars.larvaY` (100
	/// entries), written by `Beehives` and consumed by `BeeLarvaInBeehives`.
	pub num_larva: usize,
	pub larva_x: Vec<i32>,
	pub larva_y: Vec<i32>,
	/// `GenVars.numJChests`, `JChestX` and `JChestY` (100 entries), written by
	/// `JungleShrines` and consumed by `ChestsInJungleShrines`.
	pub num_jungle_chests: i32,
	pub jungle_chest_x: Vec<i32>,
	pub jungle_chest_y: Vec<i32>,
	/// `GenVars.numOasis`, `GenVars.oasisPosition` and `GenVars.oasisWidth`
	/// (20 entries), written by `Oasis` and read by later decoration passes.
	pub num_oasis: i32,
	pub oasis_position: Vec<(i32, i32)>,
	pub oasis_width: Vec<i32>,
	/// `GenVars.numOceanCaveTreasure` and `GenVars.oceanCaveTreasure`, consumed
	/// by the later treasure pass.
	pub num_ocean_cave_treasure: usize,
	pub ocean_cave_treasure: [(i32, i32); 2],
	/// `GenVars.numOrePatch` and `GenVars.orePatchX` (50 entries), written by
	/// `SurfaceOreAndStone`.
	pub num_ore_patch: i32,
	pub ore_patch_x: Vec<i32>,
	/// `GenVars.logX`/`logY`, set by `FallenLogsAndWaterFeatures` and consumed
	/// by `Flowers`.
	pub log_x: i32,
	pub log_y: i32,
	/// `GenVars.numIslandHouses` and its parallel arrays (300 entries).
	pub num_island_houses: i32,
	pub sky_island_house_count: i32,
	pub sky_lake: Vec<bool>,
	pub floating_island_house_x: Vec<i32>,
	pub floating_island_house_y: Vec<i32>,
	pub floating_island_style: Vec<i32>,
	/// `GenVars.tLeft`/`tRight`/`tTop`/`tBottom`/`tRooms`, written by
	/// `makeTemple` and read by `LihzahrdTemplePart2`.
	pub t_left: i32,
	pub t_right: i32,
	pub t_top: i32,
	pub t_bottom: i32,
	pub t_rooms: i32,
}

/// Worldgen state for the implemented passes.
///
/// Tiles are `Main.tile[x, y]`; the RNG is per pass, not part of the durable
/// world, and is passed separately to each pass.
pub struct World {
	pub tiles: TileGrid,
	pub gen: GenVars,
	/// `Main.worldSurface`, set by `TerrainPass` (not `GenVars.worldSurface`).
	pub main_world_surface: f64,
	/// `Main.rockLayer`, set by `TerrainPass` (not `GenVars.rockLayer`).
	pub main_rock_layer: f64,
	pub seed: i32,
	/// `Main.tileSolid[484]`, which the Desert pass clears before placing the
	/// rolling cactus.
	pub solid_484: bool,
	/// Wire and actuator bits. TRTL v2 does not carry them; recorded replays
	/// load the oracle sidecar into this grid.
	pub wires: Option<broken_traps::WireGrid>,
}

impl World {
	/// `Main.tileSolid[type]` with the in-generation overrides applied.
	#[must_use]
	pub fn is_solid(&self, tile_type: u16) -> bool {
		if tile_type == 484 {
			self.solid_484
		} else {
			crate::world::tile_traits::is_solid(tile_type)
		}
	}

	/// Creates a cleared world (`clearWorld`: every tile is the `Tile`
	/// default) and applies the Reset RNG prefix that `TerrainPass` reads.
	#[must_use]
	pub fn new(width: i32, height: i32, seed: i32) -> Self {
		let reset = reset::reset_values(seed, width);
		Self {
			tiles: TileGrid::new(width, height),
			gen: GenVars {
				left_beach_end: reset.left_beach_end,
				right_beach_start: reset.right_beach_start,
				jungle_origin_x: reset.jungle_origin_x,
				snow_origin_left: reset.snow_origin_left,
				snow_origin_right: reset.snow_origin_right,
				snow_min_x: vec![0; height as usize],
				snow_max_x: vec![0; height as usize],
				dungeon_side_right: reset.dungeon_side_right,
				dungeon_location: reset.dungeon_location,
				crimson_left: reset.crimson_left,
				copper: reset.copper,
				iron: reset.iron,
				silver: reset.silver,
				gold: reset.gold,
				crimson: reset.crimson,
				jungle_hut: reset.jungle_hut,
				// `WorldGen.Reset` initialises both bounds to -1.
				jungle_min_x: -1,
				jungle_max_x: -1,
				log_x: -1,
				log_y: -1,
				jungle_chest_x: vec![0; 100],
				jungle_chest_y: vec![0; 100],
				larva_x: vec![0; 100],
				larva_y: vec![0; 100],
				desert_hive_high: height,
				desert_hive_low: 0,
				desert_hive_left: width,
				desert_hive_right: 0,
				mushroom_biomes_position: vec![(0, 0); 50],
				tunnel_x: vec![0; 50],
				lake_x: vec![0; 50],
				oasis_position: vec![(0, 0); 20],
				oasis_width: vec![0; 20],
				ore_patch_x: vec![0; 50],
				sky_lake: vec![false; 300],
				floating_island_house_x: vec![0; 300],
				floating_island_house_y: vec![0; 300],
				floating_island_style: vec![0; 300],
				..GenVars::default()
			},
			main_world_surface: 0.0,
			main_rock_layer: 0.0,
			seed,
			solid_484: true,
			wires: None,
		}
	}
}

/// Runs `clearWorld` + `Reset` (`WorldGen.GenerateWorld`) and then the
/// `Terrain` pass, which is pass 0.
#[must_use]
pub fn generate_terrain(seed: i32, width: i32, height: i32) -> World {
	let mut world = World::new(width, height, seed);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	terrain::apply_pass(&mut world, &mut rng);
	world
}

/// Runs pass 0 (`Terrain`) and pass 1 (`Dunes`). Each pass starts its own
/// `Main.rand` stream, matching `WorldGenerator.RunPass`.
#[must_use]
pub fn generate_terrain_and_dunes(seed: i32, width: i32, height: i32) -> World {
	let mut world = generate_terrain(seed, width, height);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	dunes::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-2 (`Terrain`, `Dunes`, `OceanSand`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_and_ocean_sand(seed: i32, width: i32, height: i32) -> World {
	let mut world = generate_terrain_and_dunes(seed, width, height);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	ocean_sand::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-3 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`), each on
/// its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_and_sand_patches(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_and_ocean_sand(seed, width, height);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	sand_patches::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-4 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`),
/// each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_and_tunnels(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_and_sand_patches(seed, width, height);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	tunnels::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-5 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_and_mountain_caves(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world =
		generate_terrain_dunes_ocean_sand_sand_patches_and_tunnels(seed, width, height);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	mountain_caves::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-6 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_and_dirt_walls(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world =
		generate_terrain_dunes_ocean_sand_sand_patches_tunnels_and_mountain_caves(
			seed, width, height,
		);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	dirt_walls::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-7 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_and_rocks_in_dirt(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world =
		generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_and_dirt_walls(
			seed, width, height,
		);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	rocks_in_dirt::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-8 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`), each
/// on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_and_dirt_in_rocks(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_and_rocks_in_dirt(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	dirt_in_rocks::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-9 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`,
/// `Clay`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_and_clay(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_and_dirt_in_rocks(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	clay::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-10 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`,
/// `Clay`, `SmallHoles`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_and_small_holes(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_and_clay(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	small_holes::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-11 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`,
/// `Clay`, `SmallHoles`, `DirtLayerCaves`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_and_dirt_layer_caves(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_and_small_holes(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	dirt_layer_caves::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-12 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`,
/// `Clay`, `SmallHoles`, `DirtLayerCaves`, `RockLayerCaves`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_and_rock_layer_caves(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_and_dirt_layer_caves(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	rock_layer_caves::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-13 (`Terrain`, `Dunes`, `OceanSand`, `SandPatches`, `Tunnels`,
/// `MountainCaves`, `DirtWallBackgrounds`, `RocksInDirt`, `DirtInRocks`,
/// `Clay`, `SmallHoles`, `DirtLayerCaves`, `RockLayerCaves`, `SurfaceCaves`),
/// each on its own `Main.rand` stream.
/// Runs passes 0-13 (`Terrain` through `SurfaceCaves`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_and_surface_caves(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_and_rock_layer_caves(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	surface_caves::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-14 (`Terrain` through `WavyCaves`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_and_wavy_caves(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_and_surface_caves(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	wavy_caves::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-15 (`Terrain` through `IceBiome`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_and_ice_biome(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_and_wavy_caves(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	ice_biome::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-16 (`Terrain` through `Grass`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_and_grass(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_and_ice_biome(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	grass::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-17 (`Terrain` through `Jungle`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_and_jungle(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_and_grass(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	jungle::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-18 (`Terrain` through `MudCavesToJungleGrass`), each on its
/// own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_and_mud_caves_to_jungle_grass(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_and_jungle(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	mud_caves_to_jungle_grass::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-19 (`Terrain` through `DesertBiome`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_and_desert(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_and_mud_caves_to_jungle_grass(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	desert::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-20 (`Terrain` through `GlowingMushroomPatches`), each on its
/// own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_and_glowing_mushroom_patches(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_and_desert(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	mushroom::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-21 (`Terrain` through `Marble`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_and_marble(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_and_glowing_mushroom_patches(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	marble::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-22 (`Terrain` through `Granite`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_and_granite(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_and_marble(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	granite::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-23 (`Terrain` through `FloatingIslands`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_and_floating_islands(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_and_granite(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	floating_islands::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-24 (`Terrain` through `DirtToMud`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_and_dirt_to_mud(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_and_floating_islands(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	dirt_to_mud::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-25 (`Terrain` through `Silt`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_and_silt(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_and_dirt_to_mud(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	silt::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-26 (`Terrain` through `OresAndShinies`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_and_silt(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	ores::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-27 (`Terrain` through `Webs`), each on its own `Main.rand`
/// stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	webs::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-28 (`Terrain` through `Underworld`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	underworld::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-29 (`Terrain` through `CorruptionAndCrimson`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	corruption::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-30 (`Terrain` through `Lakes`), each on its own
/// `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption_and_lakes(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	lakes::apply_pass(&mut world, &mut rng);
	world
}

/// Runs passes 0-31 (`Terrain` through
/// `StoneToIceAndSiltPlusMudIntoSlush`), each on its own `Main.rand` stream.
#[must_use]
pub fn generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption_and_lakes_and_stone_to_ice(
	seed: i32,
	width: i32,
	height: i32,
) -> World {
	let mut world = generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption_and_lakes(
		seed, width, height,
	);
	let mut rng = crate::utilities::UnifiedRandom::new(seed);
	stone_to_ice::apply_pass(&mut world, &mut rng);
	world
}

#[cfg(test)]
mod tests {
	use super::{generate_terrain, reset};

	#[test]
	fn beach_bounds_match_oracle() {
		// Values printed by the oracle at the start of `TerrainPass.ApplyPass`.
		assert_eq!(reset::beach_bounds(89_534_530, 4200), (353, 3827));
		assert_eq!(reset::beach_bounds(1_144_809_147, 4200), (324, 3855));
		// Right-side dungeon, to cover the other beach-extra branch.
		assert_eq!(reset::beach_bounds(2_065_822_687, 4200), (378, 3866));
		// Medium and large widths cover the other tree/cave background branches.
		assert_eq!(reset::beach_bounds(89_534_530, 6400), (343, 6052));
		assert_eq!(reset::beach_bounds(89_534_530, 8400), (375, 8048));
	}

	#[test]
	fn oracle_1_seed_matches_oracle() {
		// `TranslateSeed("oracle-1") == 1144809147`; hash recorded from the
		// oracle with that seed forced, since `-worldgen-stop` ignores `-seed`.
		assert_eq!(
			generate_terrain(1_144_809_147, 4200, 1200)
				.tiles
				.tile_hash(),
			0x010b_21ac_f303_1089
		);
	}

	#[test]
	fn larger_worlds_use_the_non_small_branch() {
		// Oracle pass-0 hashes for the same seed at the other world sizes.
		assert_eq!(
			generate_terrain(89_534_530, 6400, 1800).tiles.tile_hash(),
			0xd43d_a3a0_89a0_0153
		);
		assert_eq!(
			generate_terrain(89_534_530, 8400, 2400).tiles.tile_hash(),
			0x9a9f_7bb7_0506_b508
		);
	}
}
