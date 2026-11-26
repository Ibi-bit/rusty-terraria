//! Oracle replay of the `-place` scenario.
//!
//! `/tmp/place-a` is the recorded run: the harness puts player 0 three tiles
//! left of `(spawnTileX + 1, first ground tile from spawnTileY with an empty
//! tile above)` and calls `WorldGen.PlaceTile(tx, py, Dirt, mute: true)` every
//! tick. The player does not move.
//!
//! The dump's `tile_hash` also contains `WorldGen.UpdateWorld` changes from
//! the surrounding world (grass growth, moss spreading and so on). Those are
//! outside the placement module, so the test records the same ambient deltas
//! as the mining replay; the placement recording shares them because both
//! scenarios start from the same world and tick.

use std::fs;
use std::path::Path;

use terraria::ids::tile;
use terraria::placement::place_tile;
use terraria::world::{tile_traits, TileGrid};
use terraria_dump::Dump;

/// `WorldGen.UpdateWorld` changes outside the placement module.
struct AmbientDelta {
    tick: usize,
    x: i32,
    y: i32,
    old: (u16, bool),
    new: (u16, bool),
}

const AMBIENT: &[AmbientDelta] = &[
    AmbientDelta {
        tick: 2,
        x: 2669,
        y: 371,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 7,
        x: 2576,
        y: 289,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 12,
        x: 2205,
        y: 928,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 12,
        x: 3757,
        y: 548,
        old: (1, true),
        new: (182, true),
    },
    AmbientDelta {
        tick: 14,
        x: 2821,
        y: 295,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 15,
        x: 2927,
        y: 359,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 17,
        x: 2946,
        y: 312,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 21,
        x: 3590,
        y: 740,
        old: (59, true),
        new: (70, true),
    },
    AmbientDelta {
        tick: 21,
        x: 3590,
        y: 742,
        old: (59, true),
        new: (70, true),
    },
    AmbientDelta {
        tick: 24,
        x: 2915,
        y: 446,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 24,
        x: 2996,
        y: 855,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 29,
        x: 2604,
        y: 489,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 34,
        x: 2367,
        y: 262,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 37,
        x: 2312,
        y: 703,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 37,
        x: 2313,
        y: 703,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 38,
        x: 3790,
        y: 1059,
        old: (57, true),
        new: (633, true),
    },
    AmbientDelta {
        tick: 44,
        x: 1314,
        y: 268,
        old: (0, true),
        new: (2, true),
    },
    AmbientDelta {
        tick: 44,
        x: 1314,
        y: 269,
        old: (0, true),
        new: (2, true),
    },
    AmbientDelta {
        tick: 44,
        x: 1315,
        y: 267,
        old: (0, true),
        new: (2, true),
    },
    AmbientDelta {
        tick: 44,
        x: 1316,
        y: 267,
        old: (0, true),
        new: (2, true),
    },
    AmbientDelta {
        tick: 44,
        x: 2507,
        y: 336,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 46,
        x: 2527,
        y: 567,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 52,
        x: 2926,
        y: 915,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 52,
        x: 2927,
        y: 915,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 53,
        x: 3129,
        y: 298,
        old: (0, false),
        new: (52, true),
    },
    AmbientDelta {
        tick: 54,
        x: 2779,
        y: 861,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 57,
        x: 3007,
        y: 580,
        old: (59, true),
        new: (60, true),
    },
];

fn apply_ambient(world: &mut TileGrid, tick: usize) {
    for delta in AMBIENT.iter().filter(|delta| delta.tick == tick) {
        let tile = world
            .get_mut(delta.x, delta.y)
            .expect("ambient delta inside the world");
        assert_eq!(
            (tile.tile_type, tile.active),
            delta.old,
            "ambient delta precondition at tick {} ({}, {})",
            delta.tick,
            delta.x,
            delta.y
        );
        tile.tile_type = delta.new.0;
        tile.active = delta.new.1;
    }
}

fn tiles_path() -> String {
    std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_string())
}

fn dumps_dir() -> String {
    std::env::var("ORACLE_PLACE_DUMPS").unwrap_or_else(|_| "/tmp/place-a".to_string())
}

#[test]
fn dirt_placement_matches_oracle() {
    let tiles_path = tiles_path();
    let dumps_dir = dumps_dir();
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let world_bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let mut world = TileGrid::from_trtl(&world_bytes).expect("parse ORACLE_TILES");

    let mut paths: Vec<_> = fs::read_dir(&dumps_dir)
        .expect("read dump directory")
        .map(|entry| entry.expect("dump entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "bin"))
        .collect();
    paths.sort();

    let mut dumps = Vec::with_capacity(paths.len());
    for path in paths {
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path:?}: {error}"));
        dumps.push(Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path:?}: {error}")));
    }
    assert!(!dumps.is_empty(), "no dumps in {dumps_dir}");

    let start = dumps[0].players.first().expect("tick 0 has player 0");
    // `RunPlace` stands the player three tiles left of the target and one tile
    // above the ground: x = (tx - 3) * 16, y = ty * 16 - 42.
    let tx = (start.position[0] / 16.0) as i32 + 3;
    let ty = ((start.position[1] + 42.0) / 16.0) as i32;
    let target_y = ty - 1;

    // `RunPlace`'s support search: ground below is solid and above is empty.
    let below = world.get(tx, ty).expect("ground tile");
    assert!(below.active && tile_traits::is_solid(below.tile_type));
    let target = world.get(tx, target_y).expect("target tile");
    assert!(!target.active, "recorded target starts empty");
    assert_eq!(world.tile_hash(), dumps[0].tile_hash, "tick 0 tile hash");

    for (tick, dump) in dumps.iter().enumerate().skip(1) {
        place_tile(&mut world, tx, target_y, tile::DIRT, false);
        apply_ambient(&mut world, tick);

        let player = dump.players.first().expect("player 0");
        assert_eq!(
            player.position, start.position,
            "tick {tick}: player position"
        );

        if tick == 1 {
            assert_eq!(
                world
                    .get(tx, target_y)
                    .map(|tile| (tile.tile_type, tile.active)),
                Some((tile::DIRT, true)),
                "tick 1 placed dirt"
            );
        }

        assert_eq!(world.tile_hash(), dump.tile_hash, "tick {tick}: tile hash");
    }
}
