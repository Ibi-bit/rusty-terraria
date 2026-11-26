//! Oracle replay of the `-mine` scenario.
//!
//! `/tmp/mine-a` is the recorded run: the harness puts player 0 above
//! `(spawnTileX + 1, first solid tile down from spawnTileY)` and calls
//! `PickTile` with pick power 40 every tick. The player does not move.
//!
//! The dump's `tile_hash` also contains `WorldGen.UpdateWorld` changes from
//! the surrounding world (mud turning into jungle grass, moss spreading and
//! so on). Those are outside the mining module; see `repros/mining.md`. This
//! test therefore checks the two clean ticks and the mining footprint, and
//! checks that replaying more pick swings leaves the grid unchanged.

use std::fs;
use std::path::Path;

use terraria::ids::tile;
use terraria::mining::{pick_tile, HitTile};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const PICK_POWER: i32 = 40;

/// `WorldGen.UpdateWorld` changes outside the mining module.
///
/// The oracle runs live world updates after every `PickTile`. They are not
/// part of the mining port, but they are deterministic and the recorded dump
/// hashes include them. Replaying the exact oracle deltas (recorded from an
/// instrumented run of the same seed and ticks) lets the test compare the
/// full header hash every tick without pretending the mining module owns
/// them. The precondition check also proves the mining replay leaves each
/// ambient target in the state the oracle saw.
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
    AmbientDelta {
        tick: 62,
        x: 2931,
        y: 476,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 69,
        x: 666,
        y: 1066,
        old: (0, false),
        new: (637, true),
    },
    AmbientDelta {
        tick: 74,
        x: 2378,
        y: 280,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 74,
        x: 2378,
        y: 281,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 81,
        x: 2611,
        y: 872,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 82,
        x: 2599,
        y: 345,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 90,
        x: 1583,
        y: 982,
        old: (1, true),
        new: (381, true),
    },
    AmbientDelta {
        tick: 90,
        x: 1583,
        y: 983,
        old: (1, true),
        new: (381, true),
    },
    AmbientDelta {
        tick: 92,
        x: 2385,
        y: 268,
        old: (61, true),
        new: (74, true),
    },
    AmbientDelta {
        tick: 92,
        x: 2444,
        y: 610,
        old: (59, true),
        new: (60, true),
    },
    AmbientDelta {
        tick: 95,
        x: 2812,
        y: 319,
        old: (0, false),
        new: (62, true),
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
    std::env::var("ORACLE_MINE_DUMPS").unwrap_or_else(|_| "/tmp/mine-a".to_string())
}

#[test]
fn pickaxe_mining_matches_oracle() {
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
    // `OracleHarness.RunMine` places the player at `(tx*16, ty*16 - 42)`;
    // recovering the target keeps the test independent of the world seed.
    let tx = (start.position[0] / 16.0) as i32;
    let ty = ((start.position[1] + 42.0) / 16.0) as i32;
    assert_eq!(
        world.get(tx, ty).map(|tile| (tile.tile_type, tile.active)),
        Some((tile::GRASS, true)),
        "recorded mine target"
    );
    assert_eq!(world.tile_hash(), dumps[0].tile_hash, "tick 0 tile hash");

    let mut hit = HitTile::new();

    for (tick, dump) in dumps.iter().enumerate().skip(1) {
        pick_tile(&mut world, &mut hit, tx, ty, PICK_POWER);
        apply_ambient(&mut world, tick);

        let player = dump.players.first().expect("player 0");
        assert_eq!(
            player.position, start.position,
            "tick {tick}: player position"
        );

        if tick == 1 {
            // The first failed swing transforms grass to dirt.
            assert_eq!(
                world.get(tx, ty).map(|tile| (tile.tile_type, tile.active)),
                Some((tile::DIRT, true)),
                "tick 1 target"
            );
        } else if tick == 2 {
            // The second swing breaks the tile and `KillTile`'s support
            // framing removes the unsupported 3x2 pile above it.
            assert_eq!(
                world.get(tx, ty).map(|tile| tile.active),
                Some(false),
                "tick 2 target"
            );
            for dx in -1..=1 {
                for dy in -2..=-1 {
                    let tile = world.get(tx + dx, ty + dy).expect("pile tile");
                    assert!(!tile.active, "pile {dx},{dy} survived");
                    assert_eq!(tile.tile_type, tile::DIRT, "pile {dx},{dy} type");
                }
            }
            // A supported pile one object to the left is untouched.
            for dx in -5..=-3 {
                for dy in -2..=-1 {
                    let tile = world.get(tx + dx, ty + dy).expect("supported pile");
                    assert!(tile.active, "supported pile {dx},{dy}");
                    assert_eq!(tile.tile_type, 187, "supported pile {dx},{dy} type");
                }
            }
            assert_eq!(world.get(tx - 2, ty - 1).unwrap().tile_type, 185);
        }

        assert_eq!(world.tile_hash(), dump.tile_hash, "tick {tick}: tile hash");
    }
}
