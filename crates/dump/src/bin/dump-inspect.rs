use std::env;
use std::fs;
use std::process::ExitCode;
use terraria_dump::Dump;

fn flag(args: &[String], name: &str) -> Option<i16> {
    let index = args.iter().position(|arg| arg == name)?;
    args.get(index + 1)?.parse().ok()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(path) = args.get(1) else {
        eprintln!("usage: dump-inspect <dump.bin> [--npc-type N] [--projectile-type N]");
        return ExitCode::from(2);
    };
    let npc_filter = flag(&args, "--npc-type");
    let projectile_filter = flag(&args, "--projectile-type");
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
            let show_npcs = npc_filter.is_some() || projectile_filter.is_none();
            let show_projectiles = projectile_filter.is_some() || npc_filter.is_none();
            for npc in dump
                .npcs
                .iter()
                .filter(|npc| npc_filter.is_none_or(|filter| npc.npc_type == filter))
                .take(if show_npcs { 8 } else { 0 })
            {
                println!(
                    "npc[{}] type={} style={} pos=({}, {}) vel=({}, {}) life={} active={} ai=[{}, {}, {}, {}]",
                    npc.index,
                    npc.npc_type,
                    npc.ai_style,
                    npc.position[0], npc.position[1],
                    npc.velocity[0], npc.velocity[1],
                    npc.life,
                    npc.active,
                    npc.ai[0], npc.ai[1], npc.ai[2], npc.ai[3]
                );
            }
            for projectile in dump
                .projectiles
                .iter()
                .filter(|projectile| {
                    projectile_filter.is_none_or(|filter| projectile.projectile_type == filter)
                })
                .take(if show_projectiles { 8 } else { 0 })
            {
                println!(
                    "projectile[{}] type={} style={} pos=({}, {}) vel=({}, {}) life={} active={}",
                    projectile.index,
                    projectile.projectile_type,
                    projectile.ai_style,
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
