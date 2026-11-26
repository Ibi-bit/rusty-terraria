//! Tolerant comparison of two decoded dumps.
//!
//! Policy is fixed in `docs/DUMP_FORMAT.md`: positions and velocities are
//! compared with an absolute tolerance, everything else exactly.

use std::fmt;

use crate::{Dump, NpcState, PlayerState, ProjectileState};

/// Largest number of real differences collected before comparison is cut off.
pub const MAX_DIFFS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiffOptions {
    pub position_tolerance: f32,
    pub velocity_tolerance: f32,
}

impl Default for DiffOptions {
    fn default() -> Self {
        Self {
            position_tolerance: 1e-4,
            velocity_tolerance: 1e-4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub tick: u64,
    pub field: String,
    pub expected: String,
    pub actual: String,
}

/// Compares two dumps, returning at most [`MAX_DIFFS`] field differences plus a
/// `truncated` entry when more were found.
#[must_use]
pub fn diff(expected: &Dump, actual: &Dump, options: &DiffOptions) -> Vec<Diff> {
    let mut out = Diffs {
        tick: expected.header.tick,
        items: Vec::new(),
        truncated: false,
    };

    let e = &expected.header;
    let a = &actual.header;
    out.exact("header.tick", e.tick, a.tick);
    out.exact("header.world_tick", e.world_tick, a.world_tick);
    out.exact("header.rng_inext", e.rng_inext, a.rng_inext);
    for (i, (e, a)) in e.rng_seed_array.iter().zip(&a.rng_seed_array).enumerate() {
        out.exact(&format!("header.rng_seed_array[{i}]"), *e, *a);
    }
    out.exact("header.day_time", e.day_time, a.day_time);
    out.exact("header.net_mode", e.net_mode, a.net_mode);
    out.exact("header.game_mode", e.game_mode, a.game_mode);
    out.exact("header.max_tiles_x", e.max_tiles_x, a.max_tiles_x);
    out.exact("header.max_tiles_y", e.max_tiles_y, a.max_tiles_y);

    out.exact(
        "players.count",
        expected.players.len(),
        actual.players.len(),
    );
    for (i, (e, a)) in expected.players.iter().zip(&actual.players).enumerate() {
        compare_player(&mut out, i, e, a, options);
    }

    out.exact("npcs.count", expected.npcs.len(), actual.npcs.len());
    for (i, (e, a)) in expected.npcs.iter().zip(&actual.npcs).enumerate() {
        compare_npc(&mut out, i, e, a, options);
    }

    out.exact(
        "projectiles.count",
        expected.projectiles.len(),
        actual.projectiles.len(),
    );
    for (i, (e, a)) in expected
        .projectiles
        .iter()
        .zip(&actual.projectiles)
        .enumerate()
    {
        compare_projectile(&mut out, i, e, a, options);
    }

    out.exact("tile_hash", expected.tile_hash, actual.tile_hash);
    out.exact("liquid_hash", expected.liquid_hash, actual.liquid_hash);

    out.finish()
}

fn compare_player(
    out: &mut Diffs,
    i: usize,
    e: &PlayerState,
    a: &PlayerState,
    options: &DiffOptions,
) {
    let p = format!("player[{i}]");
    out.exact(&format!("{p}.index"), e.index, a.index);
    out.float(
        &format!("{p}.position.x"),
        e.position[0],
        a.position[0],
        options.position_tolerance,
    );
    out.float(
        &format!("{p}.position.y"),
        e.position[1],
        a.position[1],
        options.position_tolerance,
    );
    out.float(
        &format!("{p}.velocity.x"),
        e.velocity[0],
        a.velocity[0],
        options.velocity_tolerance,
    );
    out.float(
        &format!("{p}.velocity.y"),
        e.velocity[1],
        a.velocity[1],
        options.velocity_tolerance,
    );
    out.exact(&format!("{p}.direction"), e.direction, a.direction);
    out.exact(&format!("{p}.life"), e.life, a.life);
    out.exact(&format!("{p}.stat_life"), e.stat_life, a.stat_life);
    out.exact(
        &format!("{p}.active_buffs"),
        format!("{:#x}", e.active_buffs),
        format!("{:#x}", a.active_buffs),
    );
    out.exact(&format!("{p}.dead"), e.dead, a.dead);
}

fn compare_npc(out: &mut Diffs, i: usize, e: &NpcState, a: &NpcState, options: &DiffOptions) {
    let p = format!("npc[{i}]");
    out.exact(&format!("{p}.index"), e.index, a.index);
    out.exact(&format!("{p}.npc_type"), e.npc_type, a.npc_type);
    out.exact(&format!("{p}.ai_style"), e.ai_style, a.ai_style);
    for axis in 0..2 {
        out.float(
            &format!("{p}.position.{}", axis_name(axis)),
            e.position[axis],
            a.position[axis],
            options.position_tolerance,
        );
        out.float(
            &format!("{p}.velocity.{}", axis_name(axis)),
            e.velocity[axis],
            a.velocity[axis],
            options.velocity_tolerance,
        );
    }
    out.exact(&format!("{p}.life"), e.life, a.life);
    for slot in 0..4 {
        out.float(
            &format!("{p}.ai[{slot}]"),
            e.ai[slot],
            a.ai[slot],
            options.position_tolerance,
        );
    }
    out.exact(&format!("{p}.target"), e.target, a.target);
    out.exact(&format!("{p}.active"), e.active, a.active);
}

fn compare_projectile(
    out: &mut Diffs,
    i: usize,
    e: &ProjectileState,
    a: &ProjectileState,
    options: &DiffOptions,
) {
    let p = format!("projectile[{i}]");
    out.exact(&format!("{p}.index"), e.index, a.index);
    out.exact(
        &format!("{p}.projectile_type"),
        e.projectile_type,
        a.projectile_type,
    );
    out.exact(&format!("{p}.ai_style"), e.ai_style, a.ai_style);
    for axis in 0..2 {
        out.float(
            &format!("{p}.position.{}", axis_name(axis)),
            e.position[axis],
            a.position[axis],
            options.position_tolerance,
        );
        out.float(
            &format!("{p}.velocity.{}", axis_name(axis)),
            e.velocity[axis],
            a.velocity[axis],
            options.velocity_tolerance,
        );
    }
    out.exact(&format!("{p}.damage"), e.damage, a.damage);
    out.exact(&format!("{p}.life"), e.life, a.life);
    out.exact(&format!("{p}.active"), e.active, a.active);
}

fn axis_name(axis: usize) -> &'static str {
    if axis == 0 {
        "x"
    } else {
        "y"
    }
}

struct Diffs {
    tick: u64,
    items: Vec<Diff>,
    truncated: bool,
}

impl Diffs {
    fn push(&mut self, field: &str, expected: impl Into<String>, actual: impl Into<String>) {
        if self.items.len() >= MAX_DIFFS {
            self.truncated = true;
            return;
        }
        self.items.push(Diff {
            tick: self.tick,
            field: field.to_string(),
            expected: expected.into(),
            actual: actual.into(),
        });
    }

    fn exact<T: PartialEq + fmt::Display>(&mut self, field: &str, expected: T, actual: T) {
        if expected != actual {
            self.push(field, expected.to_string(), actual.to_string());
        }
    }

    fn float(&mut self, field: &str, expected: f32, actual: f32, tolerance: f32) {
        // NaNs are incomparable and must be reported, so test them explicitly.
        let difference = (expected - actual).abs();
        if difference.is_nan() || difference > tolerance {
            self.push(field, format!("{expected:?}"), format!("{actual:?}"));
        }
    }

    fn finish(mut self) -> Vec<Diff> {
        if self.truncated {
            self.items.push(Diff {
                tick: self.tick,
                field: "truncated".to_string(),
                expected: format!("at most {MAX_DIFFS} differences"),
                actual: "more differences not shown".to_string(),
            });
        }
        self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DumpHeader, RNG_SEED_WORDS};

    fn sample() -> Dump {
        Dump {
            header: DumpHeader {
                tick: 7,
                world_tick: 1234,
                rng_inext: 5,
                rng_seed_array: [0; RNG_SEED_WORDS],
                day_time: true,
                net_mode: 0,
                game_mode: 1,
                max_tiles_x: 8400,
                max_tiles_y: 2400,
            },
            players: vec![PlayerState {
                index: 0,
                position: [10.0, 20.0],
                velocity: [0.5, -0.5],
                direction: 1,
                life: 100,
                stat_life: 120,
                active_buffs: 0b1001,
                dead: false,
            }],
            npcs: vec![NpcState {
                index: 1,
                npc_type: 22,
                ai_style: 0,
                position: [30.0, 40.0],
                velocity: [1.5, -1.5],
                life: 50,
                ai: [0.0, 1.0, 2.0, 3.0],
                target: 0,
                active: true,
            }],
            projectiles: vec![ProjectileState {
                index: 2,
                projectile_type: 1,
                ai_style: 0,
                position: [50.0, 60.0],
                velocity: [2.5, -2.5],
                damage: 10,
                life: 30,
                active: true,
            }],
            tile_hash: 0x0123_4567_89ab_cdef,
            liquid_hash: 0xfedc_ba98_7654_3210,
        }
    }

    #[test]
    fn identical_dumps_have_no_diff() {
        let dump = sample();
        assert!(diff(&dump, &dump, &DiffOptions::default()).is_empty());
    }

    #[test]
    fn changed_player_position_is_reported() {
        let expected = sample();
        let mut actual = sample();
        actual.players[0].position[0] = 11.0;
        let diffs = diff(&expected, &actual, &DiffOptions::default());
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert_eq!(diffs[0].tick, 7);
        assert_eq!(diffs[0].field, "player[0].position.x");
        assert_eq!(diffs[0].expected, "10.0");
        assert_eq!(diffs[0].actual, "11.0");
    }

    #[test]
    fn change_within_tolerance_is_ignored() {
        let expected = sample();
        let mut actual = sample();
        actual.players[0].position[0] += 0.000_05;
        actual.players[0].velocity[1] -= 0.000_09;
        assert!(diff(&expected, &actual, &DiffOptions::default()).is_empty());
    }

    #[test]
    fn change_outside_tolerance_is_reported() {
        let expected = sample();
        let mut actual = sample();
        actual.players[0].position[0] += 0.001;
        let diffs = diff(&expected, &actual, &DiffOptions::default());
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert_eq!(diffs[0].field, "player[0].position.x");
    }

    #[test]
    fn npc_ai_uses_tolerance() {
        let expected = sample();
        let mut actual = sample();
        actual.npcs[0].ai[2] += 0.001;
        let diffs = diff(&expected, &actual, &DiffOptions::default());
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert_eq!(diffs[0].field, "npc[0].ai[2]");
    }

    #[test]
    fn tile_hash_mismatch_is_reported() {
        let expected = sample();
        let mut actual = sample();
        actual.tile_hash ^= 1;
        let diffs = diff(&expected, &actual, &DiffOptions::default());
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert_eq!(diffs[0].field, "tile_hash");
    }

    #[test]
    fn differences_are_truncated() {
        let expected = sample();
        let mut actual = sample();
        actual.header.rng_seed_array.fill(1); // 56 differences
        let diffs = diff(&expected, &actual, &DiffOptions::default());
        assert_eq!(diffs.len(), MAX_DIFFS + 1);
        assert_eq!(diffs[MAX_DIFFS].field, "truncated");
    }
}
