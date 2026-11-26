//! Oracle replay of a straight vertical fall.

use std::fs;

use terraria::player::{PlayerBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

#[test]
fn player_fall_matches_oracle() {
    let (Ok(tiles_path), Ok(dumps_dir)) =
        (std::env::var("ORACLE_TILES"), std::env::var("ORACLE_DUMPS"))
    else {
        return;
    };

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        let path = format!("{dumps_dir}/tick-{tick:06}.bin");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        dumps.push(Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}")));
    }

    let start = dumps[FIRST_TICK as usize]
        .players
        .first()
        .expect("tick 0 has a player");
    let mut body = PlayerBody::new(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );

    eprintln!(
        "tick {FIRST_TICK}: pos.y={} vel.y={}",
        body.position.y, body.velocity.y
    );

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        let want = expected.players.first().expect("player 0");
        let position_error = (body.position.y - want.position[1]).abs();
        let velocity_error = (body.velocity.y - want.velocity[1]).abs();
        assert!(
            position_error <= TOLERANCE && velocity_error <= TOLERANCE,
            "tick {tick}: expected pos.y={} vel.y={}, actual pos.y={} vel.y={} \
             (position error {position_error}, velocity error {velocity_error})",
            want.position[1],
            want.velocity[1],
            body.position.y,
            body.velocity.y,
        );
    }

    eprintln!(
        "tick {LAST_TICK}: pos.y={} vel.y={} (all {} ticks match)",
        body.position.y,
        body.velocity.y,
        LAST_TICK - FIRST_TICK,
    );
}
