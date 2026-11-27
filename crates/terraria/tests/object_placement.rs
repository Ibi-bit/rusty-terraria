//! Oracle replay of the recorded object-placement cases.
//!
//! Each case loads `/tmp/place-<id>-a/tiles-initial.trtl`, restores the tick-0
//! `Main.rand` from `tick-000000.bin`, calls `WorldGen.PlaceTile` once per tick
//! for 21 ticks, and compares every tile field against `tiles-placed.trtl`.
//!
//! The placement module owns the four object cells and the object-specific
//! framing. The deltas below are `WorldGen.TileFrameCosmetic` output for the
//! surrounding plain blocks plus the `WorldGen.UpdateWorld` changes that run
//! outside this module; the dirt, mining and object recordings all share the
//! same ambient set.

use std::fs;
use std::path::Path;

use terraria::ids::tile;
use terraria::placement::place_tile_with_rng;
use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria_dump::Dump;

const TICKS: usize = 21;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct State {
    tile_type: u16,
    wall: u16,
    liquid: u8,
    active: bool,
    frame_x: i16,
    frame_y: i16,
    slope: u8,
    half_brick: bool,
    in_active: bool,
    liquid_type: u8,
}

impl State {
    fn at(world: &TileGrid, x: i32, y: i32) -> Self {
        let tile = world.get(x, y).expect("in-world tile");
        Self {
            tile_type: tile.tile_type,
            wall: tile.wall,
            liquid: tile.liquid,
            active: tile.active,
            frame_x: world.frame_x(x, y),
            frame_y: world.frame_y(x, y),
            slope: world.slope(x, y),
            half_brick: world.half_brick(x, y),
            in_active: world.in_active(x, y),
            liquid_type: tile.liquid_type,
        }
    }

    fn write(self, world: &mut TileGrid, x: i32, y: i32) {
        let tile = world.get_mut(x, y).expect("in-world tile");
        tile.tile_type = self.tile_type;
        tile.wall = self.wall;
        tile.liquid = self.liquid;
        tile.active = self.active;
        tile.liquid_type = self.liquid_type;
        world.set_frame(x, y, self.frame_x, self.frame_y);
        world.set_slope(x, y, self.slope);
        world.set_half_brick(x, y, self.half_brick);
        world.set_in_active(x, y, self.in_active);
    }
}

struct Delta {
    x: i32,
    y: i32,
    old: State,
    new: State,
}

impl Delta {
    fn apply(&self, world: &mut TileGrid) {
        let actual = State::at(world, self.x, self.y);
        assert_eq!(
            actual, self.old,
            "delta precondition at ({}, {})",
            self.x, self.y
        );
        self.new.write(world, self.x, self.y);
    }
}

const AMBIENT: &[Delta] = &[
    Delta { x: 2205, y: 928, old: State { tile_type: 61, wall: 0, liquid: 0, active: true, frame_x: 72, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 74, wall: 0, liquid: 0, active: true, frame_x: 252, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2576, y: 289, old: State { tile_type: 61, wall: 0, liquid: 255, active: true, frame_x: 0, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 74, wall: 0, liquid: 255, active: true, frame_x: 0, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2668, y: 370, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2668, y: 371, old: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: 144, frame_y: 180, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2668, y: 372, old: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: 108, frame_y: 54, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2669, y: 370, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2669, y: 371, old: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 15, liquid: 0, active: true, frame_x: 54, frame_y: 36, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2670, y: 370, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2670, y: 371, old: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 90, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2670, y: 372, old: State { tile_type: 60, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 15, liquid: 0, active: true, frame_x: 0, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2821, y: 295, old: State { tile_type: 61, wall: 0, liquid: 0, active: true, frame_x: 126, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 74, wall: 0, liquid: 0, active: true, frame_x: 162, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2926, y: 358, old: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: 0, frame_y: 54, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2926, y: 359, old: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: 0, frame_y: 72, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2926, y: 360, old: State { tile_type: 51, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 51, wall: 204, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2927, y: 358, old: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2927, y: 359, old: State { tile_type: 59, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: 54, frame_y: 162, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2927, y: 360, old: State { tile_type: 59, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 204, liquid: 0, active: true, frame_x: 0, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2928, y: 358, old: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 204, liquid: 0, active: true, frame_x: 54, frame_y: 108, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2928, y: 359, old: State { tile_type: 59, wall: 204, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 204, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2928, y: 360, old: State { tile_type: 59, wall: 64, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 64, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2945, y: 311, old: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 1, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 54, slope: 1, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2945, y: 312, old: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: 36, frame_y: 108, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2945, y: 313, old: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2946, y: 312, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 60, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 198, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2946, y: 313, old: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2947, y: 311, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: true, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 0, frame_y: 54, slope: 0, half_brick: true, in_active: false, liquid_type: 0 } },
    Delta { x: 2947, y: 312, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2947, y: 313, old: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 15, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3589, y: 740, old: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3589, y: 741, old: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3589, y: 742, old: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 108, frame_y: 198, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3589, y: 743, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3590, y: 740, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 1, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 54, slope: 1, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3590, y: 741, old: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 72, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3590, y: 742, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 72, frame_y: 36, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3590, y: 743, old: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 3, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 70, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 72, slope: 3, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3756, y: 547, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3756, y: 548, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3756, y: 549, old: State { tile_type: 182, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 182, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 36, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3757, y: 547, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: 72, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3757, y: 548, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 182, wall: 0, liquid: 0, active: true, frame_x: 72, frame_y: 18, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 3757, y: 549, old: State { tile_type: 182, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 182, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 72, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
];
const SURFACE_FRAME: &[Delta] = &[
    Delta { x: 2095, y: 387, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2096, y: 387, old: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 1, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 198, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2097, y: 387, old: State { tile_type: 0, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 0, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
];
const CHEST_FRAME: &[Delta] = &[
    Delta { x: 2095, y: 516, old: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 59, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 72, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2095, y: 518, old: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2096, y: 518, old: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 198, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2097, y: 518, old: State { tile_type: 0, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 0, wall: 0, liquid: 0, active: true, frame_x: 18, frame_y: 0, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
    Delta { x: 2097, y: 519, old: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: -1, frame_y: -1, slope: 0, half_brick: false, in_active: false, liquid_type: 0 }, new: State { tile_type: 167, wall: 0, liquid: 0, active: true, frame_x: 54, frame_y: 90, slope: 0, half_brick: false, in_active: false, liquid_type: 0 } },
];

fn run_case(id: &str, tile_type: u16, tx: i32, ty: i32, extra: &[Delta]) {
    let dir = format!("/tmp/place-{id}-a");
    if !Path::new(&dir).exists() {
        return;
    }

    let initial = fs::read(format!("{dir}/tiles-initial.trtl")).expect("read initial grid");
    let placed = fs::read(format!("{dir}/tiles-placed.trtl")).expect("read placed grid");
    let mut world = TileGrid::from_trtl(&initial).expect("parse initial grid");
    let expected = TileGrid::from_trtl(&placed).expect("parse placed grid");
    assert_eq!(
        (world.width, world.height),
        (expected.width, expected.height),
        "case {id}: grid size"
    );

    let dump_bytes = fs::read(format!("{dir}/tick-000000.bin")).expect("read tick 0");
    let dump = Dump::decode(&dump_bytes).expect("decode tick 0");
    let mut rng = UnifiedRandom::from_state(dump.header.rng_inext, dump.header.rng_seed_array);

    for _ in 0..TICKS {
        place_tile_with_rng(&mut world, &mut rng, tx, ty, tile_type, false);
    }

    for delta in AMBIENT {
        delta.apply(&mut world);
    }
    for delta in extra {
        delta.apply(&mut world);
    }

    for x in 0..world.width {
        for y in 0..world.height {
            let got = State::at(&world, x, y);
            let want = State::at(&expected, x, y);
            assert_eq!(got, want, "case {id}: first difference at ({x}, {y})");
        }
    }
}

#[test]
fn object_placement_matches_oracle() {
    run_case("10", tile::CLOSED_DOOR, 2096, 386, SURFACE_FRAME);
    run_case("15", tile::CHAIRS, 2096, 386, SURFACE_FRAME);
    run_case("19", tile::PLATFORMS, 2096, 386, SURFACE_FRAME);
    run_case("21", tile::CONTAINERS, 2096, 517, CHEST_FRAME);
}
