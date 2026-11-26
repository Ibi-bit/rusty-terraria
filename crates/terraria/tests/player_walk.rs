//! Oracle replay of the harness walk scenario: 40 ticks left, 40 right, then
//! 10 ticks of jump, then 10 idle ticks.

use std::fs;

use terraria::player::{Input, PlayerBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, PlayerState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

fn input_for(tick: u64) -> Input {
    match tick {
        1..=40 => Input::new(true, false, false, false, false),
        41..=80 => Input::new(false, true, false, false, false),
        81..=90 => Input::new(false, false, true, false, false),
        _ => Input::new(false, false, false, false, false),
    }
}

fn assert_movement(tick: u64, body: &PlayerBody, want: &PlayerState) {
    let position_error = [
        (body.position.x - want.position[0]).abs(),
        (body.position.y - want.position[1]).abs(),
    ];
    let velocity_error = [
        (body.velocity.x - want.velocity[0]).abs(),
        (body.velocity.y - want.velocity[1]).abs(),
    ];
    assert!(
        position_error[0] <= TOLERANCE
            && position_error[1] <= TOLERANCE
            && velocity_error[0] <= TOLERANCE
            && velocity_error[1] <= TOLERANCE
            && body.direction == want.direction,
        "tick {tick}: expected pos=({}, {}) vel=({}, {}) dir={}, \
         actual pos=({}, {}) vel=({}, {}) dir={} \
         (position error {:?}, velocity error {:?})",
        want.position[0],
        want.position[1],
        want.velocity[0],
        want.velocity[1],
        want.direction,
        body.position.x,
        body.position.y,
        body.velocity.x,
        body.velocity.y,
        body.direction,
        position_error,
        velocity_error,
    );
}

#[test]
fn player_walk_matches_oracle() {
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
    assert_movement(FIRST_TICK, &body, start);

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        let tick = tick as u64;
        let want = expected.players.first().expect("player 0");
        // Fields outside the movement slice must stay at their tick-0 values.
        assert_eq!(want.index, start.index, "tick {tick}: index");
        assert_eq!(want.life, start.life, "tick {tick}: life");
        assert_eq!(want.stat_life, start.stat_life, "tick {tick}: stat_life");
        assert_eq!(
            want.active_buffs, start.active_buffs,
            "tick {tick}: active_buffs"
        );
        assert_eq!(want.dead, start.dead, "tick {tick}: dead");

        body.step_with_input(&world, input_for(tick));
        assert_movement(tick, &body, want);
    }

    eprintln!(
        "tick {LAST_TICK}: pos=({}, {}) vel=({}, {}) dir={} (all {} ticks match)",
        body.position.x,
        body.position.y,
        body.velocity.x,
        body.velocity.y,
        body.direction,
        LAST_TICK - FIRST_TICK,
    );
}
