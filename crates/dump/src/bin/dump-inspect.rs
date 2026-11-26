use std::env;
use std::fs;
use std::process::ExitCode;
use terraria_dump::Dump;

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: dump-inspect <dump.bin>");
        return ExitCode::from(2);
    };
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match Dump::decode(&bytes) {
        Ok(dump) => {
            println!(
                "tick={} world_tick={} players={} npcs={} projectiles={} tiles={}x{} tile_hash={:016x} liquid_hash={:016x}",
                dump.header.tick,
                dump.header.world_tick,
                dump.players.len(),
                dump.npcs.len(),
                dump.projectiles.len(),
                dump.header.max_tiles_x,
                dump.header.max_tiles_y,
                dump.tile_hash,
                dump.liquid_hash
            );
            if let Some(player) = dump.players.first() {
                println!(
                    "player0 pos=({}, {}) vel=({}, {}) life={} dead={}",
                    player.position[0], player.position[1],
                    player.velocity[0], player.velocity[1],
                    player.life, player.dead
                );
            }
            if let Some(projectile) = dump.projectiles.first() {
                println!(
                    "projectile0 type={} pos=({}, {}) vel=({}, {}) life={} active={}",
                    projectile.projectile_type,
                    projectile.position[0], projectile.position[1],
                    projectile.velocity[0], projectile.velocity[1],
                    projectile.life, projectile.active
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{path}: {error:?}");
            ExitCode::FAILURE
        }
    }
}
