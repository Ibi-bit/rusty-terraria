//! Versioned binary dump of one simulation tick.
//!
//! Layout is specified in `docs/DUMP_FORMAT.md` and frozen at version 1. The
//! codec has no dependencies, preserves float bits exactly, and rejects
//! truncated, trailing or corrupted input.

use std::fmt;

pub mod diff;

pub const MAGIC: [u8; 4] = *b"TRDM";
pub const VERSION: u16 = 1;
/// Total header length, including the magic and this length field.
pub const HEADER_LEN: u32 = 269;
pub const MAX_PLAYERS: usize = 256;
pub const MAX_NPCS: usize = 200;
pub const MAX_PROJECTILES: usize = 1000;
/// `UnifiedRandom.SeedArray` length.
pub const RNG_SEED_WORDS: usize = 56;

/// FNV-1a 64-bit hash, used for the footer checksum.
#[must_use]
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Clone, Debug, PartialEq)]
pub struct DumpHeader {
    pub tick: u64,
    /// Absolute world update count (`Main.GameUpdateCount`).
    pub world_tick: u64,
    /// `UnifiedRandom.inext` cursor.
    pub rng_inext: u64,
    /// `UnifiedRandom.SeedArray`.
    pub rng_seed_array: [i32; RNG_SEED_WORDS],
    pub day_time: bool,
    pub net_mode: u8,
    pub game_mode: u8,
    pub max_tiles_x: i32,
    pub max_tiles_y: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerState {
    pub index: i32,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub direction: i32,
    pub life: i32,
    pub stat_life: i32,
    /// Bit `i` is set when buff slot `i` is active.
    pub active_buffs: u64,
    pub dead: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NpcState {
    pub index: i32,
    pub npc_type: i16,
    pub ai_style: i16,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub life: i32,
    pub ai: [f32; 4],
    pub target: i32,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectileState {
    pub index: i32,
    pub projectile_type: i16,
    pub ai_style: i16,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub damage: i32,
    pub life: i32,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dump {
    pub header: DumpHeader,
    pub players: Vec<PlayerState>,
    pub npcs: Vec<NpcState>,
    pub projectiles: Vec<ProjectileState>,
    pub tile_hash: u64,
    pub liquid_hash: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DumpError {
    Truncated {
        offset: usize,
    },
    BadMagic([u8; 4]),
    UnsupportedVersion(u16),
    BadHeaderLen(u32),
    InvalidBool {
        offset: usize,
        value: u8,
    },
    TooManyRecords {
        kind: &'static str,
        count: usize,
        max: usize,
    },
    TrailingBytes(usize),
    ChecksumMismatch {
        stored: u64,
        computed: u64,
    },
}

impl fmt::Display for DumpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { offset } => {
                write!(f, "unexpected end of dump at byte {offset}")
            }
            Self::BadMagic(magic) => write!(f, "bad magic {magic:02x?}, expected TRDM"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported dump version {version}")
            }
            Self::BadHeaderLen(len) => {
                write!(f, "bad header length {len}, expected {HEADER_LEN}")
            }
            Self::InvalidBool { offset, value } => {
                write!(f, "invalid boolean {value} at byte {offset}")
            }
            Self::TooManyRecords { kind, count, max } => {
                write!(f, "{count} {kind} records exceed the v1 maximum of {max}")
            }
            Self::TrailingBytes(count) => {
                write!(f, "{count} trailing bytes after the footer")
            }
            Self::ChecksumMismatch { stored, computed } => write!(
                f,
                "footer checksum {stored:#018x} does not match computed {computed:#018x}"
            ),
        }
    }
}

impl std::error::Error for DumpError {}

impl Dump {
    /// Encodes the dump. Panics if a record count exceeds its v1 bound.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let header = &self.header;
        let mut out = Vec::new();

        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&HEADER_LEN.to_le_bytes());
        out.extend_from_slice(&header.tick.to_le_bytes());
        out.extend_from_slice(&header.world_tick.to_le_bytes());
        out.extend_from_slice(&header.rng_inext.to_le_bytes());
        for word in &header.rng_seed_array {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.push(u8::from(header.day_time));
        out.push(header.net_mode);
        out.push(header.game_mode);
        out.extend_from_slice(&header.max_tiles_x.to_le_bytes());
        out.extend_from_slice(&header.max_tiles_y.to_le_bytes());

        out.extend_from_slice(&count_u16(self.players.len(), MAX_PLAYERS, "player").to_le_bytes());
        for player in &self.players {
            out.extend_from_slice(&player.index.to_le_bytes());
            out.extend_from_slice(&player.position[0].to_le_bytes());
            out.extend_from_slice(&player.position[1].to_le_bytes());
            out.extend_from_slice(&player.velocity[0].to_le_bytes());
            out.extend_from_slice(&player.velocity[1].to_le_bytes());
            out.extend_from_slice(&player.direction.to_le_bytes());
            out.extend_from_slice(&player.life.to_le_bytes());
            out.extend_from_slice(&player.stat_life.to_le_bytes());
            out.extend_from_slice(&player.active_buffs.to_le_bytes());
            out.push(u8::from(player.dead));
        }

        out.extend_from_slice(&count_u16(self.npcs.len(), MAX_NPCS, "NPC").to_le_bytes());
        for npc in &self.npcs {
            out.extend_from_slice(&npc.index.to_le_bytes());
            out.extend_from_slice(&npc.npc_type.to_le_bytes());
            out.extend_from_slice(&npc.ai_style.to_le_bytes());
            out.extend_from_slice(&npc.position[0].to_le_bytes());
            out.extend_from_slice(&npc.position[1].to_le_bytes());
            out.extend_from_slice(&npc.velocity[0].to_le_bytes());
            out.extend_from_slice(&npc.velocity[1].to_le_bytes());
            out.extend_from_slice(&npc.life.to_le_bytes());
            for value in &npc.ai {
                out.extend_from_slice(&value.to_le_bytes());
            }
            out.extend_from_slice(&npc.target.to_le_bytes());
            out.push(u8::from(npc.active));
        }

        out.extend_from_slice(
            &count_u16(self.projectiles.len(), MAX_PROJECTILES, "projectile").to_le_bytes(),
        );
        for projectile in &self.projectiles {
            out.extend_from_slice(&projectile.index.to_le_bytes());
            out.extend_from_slice(&projectile.projectile_type.to_le_bytes());
            out.extend_from_slice(&projectile.ai_style.to_le_bytes());
            out.extend_from_slice(&projectile.position[0].to_le_bytes());
            out.extend_from_slice(&projectile.position[1].to_le_bytes());
            out.extend_from_slice(&projectile.velocity[0].to_le_bytes());
            out.extend_from_slice(&projectile.velocity[1].to_le_bytes());
            out.extend_from_slice(&projectile.damage.to_le_bytes());
            out.extend_from_slice(&projectile.life.to_le_bytes());
            out.push(u8::from(projectile.active));
        }

        out.extend_from_slice(&self.tile_hash.to_le_bytes());
        out.extend_from_slice(&self.liquid_hash.to_le_bytes());

        let checksum = fnv1a64(&out[4..]);
        out.extend_from_slice(&checksum.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DumpError> {
        let mut reader = Reader::new(bytes);

        let magic = reader.array::<4>()?;
        if magic != MAGIC {
            return Err(DumpError::BadMagic(magic));
        }
        let version = reader.u16()?;
        if version != VERSION {
            return Err(DumpError::UnsupportedVersion(version));
        }
        let header_len = reader.u32()?;
        if header_len != HEADER_LEN {
            return Err(DumpError::BadHeaderLen(header_len));
        }

        let tick = reader.u64()?;
        let world_tick = reader.u64()?;
        let rng_inext = reader.u64()?;
        let mut rng_seed_array = [0i32; RNG_SEED_WORDS];
        for word in &mut rng_seed_array {
            *word = reader.i32()?;
        }
        let day_time = reader.boolean()?;
        let net_mode = reader.u8()?;
        let game_mode = reader.u8()?;
        let max_tiles_x = reader.i32()?;
        let max_tiles_y = reader.i32()?;

        let player_count = reader.u16()? as usize;
        if player_count > MAX_PLAYERS {
            return Err(DumpError::TooManyRecords {
                kind: "player",
                count: player_count,
                max: MAX_PLAYERS,
            });
        }
        let mut players = Vec::with_capacity(player_count);
        for _ in 0..player_count {
            players.push(PlayerState {
                index: reader.i32()?,
                position: [reader.f32()?, reader.f32()?],
                velocity: [reader.f32()?, reader.f32()?],
                direction: reader.i32()?,
                life: reader.i32()?,
                stat_life: reader.i32()?,
                active_buffs: reader.u64()?,
                dead: reader.boolean()?,
            });
        }

        let npc_count = reader.u16()? as usize;
        if npc_count > MAX_NPCS {
            return Err(DumpError::TooManyRecords {
                kind: "NPC",
                count: npc_count,
                max: MAX_NPCS,
            });
        }
        let mut npcs = Vec::with_capacity(npc_count);
        for _ in 0..npc_count {
            npcs.push(NpcState {
                index: reader.i32()?,
                npc_type: reader.i16()?,
                ai_style: reader.i16()?,
                position: [reader.f32()?, reader.f32()?],
                velocity: [reader.f32()?, reader.f32()?],
                life: reader.i32()?,
                ai: [reader.f32()?, reader.f32()?, reader.f32()?, reader.f32()?],
                target: reader.i32()?,
                active: reader.boolean()?,
            });
        }

        let projectile_count = reader.u16()? as usize;
        if projectile_count > MAX_PROJECTILES {
            return Err(DumpError::TooManyRecords {
                kind: "projectile",
                count: projectile_count,
                max: MAX_PROJECTILES,
            });
        }
        let mut projectiles = Vec::with_capacity(projectile_count);
        for _ in 0..projectile_count {
            projectiles.push(ProjectileState {
                index: reader.i32()?,
                projectile_type: reader.i16()?,
                ai_style: reader.i16()?,
                position: [reader.f32()?, reader.f32()?],
                velocity: [reader.f32()?, reader.f32()?],
                damage: reader.i32()?,
                life: reader.i32()?,
                active: reader.boolean()?,
            });
        }

        let tile_hash = reader.u64()?;
        let liquid_hash = reader.u64()?;
        let stored_checksum = reader.u64()?;

        if reader.offset != bytes.len() {
            return Err(DumpError::TrailingBytes(bytes.len() - reader.offset));
        }
        let computed_checksum = fnv1a64(&bytes[4..bytes.len() - 8]);
        if stored_checksum != computed_checksum {
            return Err(DumpError::ChecksumMismatch {
                stored: stored_checksum,
                computed: computed_checksum,
            });
        }

        Ok(Self {
            header: DumpHeader {
                tick,
                world_tick,
                rng_inext,
                rng_seed_array,
                day_time,
                net_mode,
                game_mode,
                max_tiles_x,
                max_tiles_y,
            },
            players,
            npcs,
            projectiles,
            tile_hash,
            liquid_hash,
        })
    }
}

fn count_u16(len: usize, max: usize, kind: &str) -> u16 {
    assert!(
        len <= max,
        "{kind} count {len} exceeds the v1 maximum {max}"
    );
    len as u16
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], DumpError> {
        let end = self.offset + len;
        if end > self.bytes.len() {
            return Err(DumpError::Truncated {
                offset: self.offset,
            });
        }
        let slice = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(slice)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], DumpError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, DumpError> {
        Ok(self.array::<1>()?[0])
    }

    fn i16(&mut self) -> Result<i16, DumpError> {
        Ok(i16::from_le_bytes(self.array()?))
    }

    fn u16(&mut self) -> Result<u16, DumpError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    fn i32(&mut self) -> Result<i32, DumpError> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    fn u32(&mut self) -> Result<u32, DumpError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn u64(&mut self) -> Result<u64, DumpError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    fn f32(&mut self) -> Result<f32, DumpError> {
        Ok(f32::from_bits(u32::from_le_bytes(self.array()?)))
    }

    fn boolean(&mut self) -> Result<bool, DumpError> {
        let offset = self.offset;
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(DumpError::InvalidBool { offset, value }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Dump {
        let mut rng_seed_array = [0i32; RNG_SEED_WORDS];
        for (i, word) in rng_seed_array.iter_mut().enumerate() {
            *word = (i as i32).wrapping_mul(1_000_003).wrapping_sub(20_000_000);
        }

        Dump {
            header: DumpHeader {
                tick: 9_000,
                world_tick: 123_456_789,
                rng_inext: 55,
                rng_seed_array,
                day_time: true,
                net_mode: 0,
                game_mode: 2,
                max_tiles_x: 8400,
                max_tiles_y: 2400,
            },
            players: vec![
                PlayerState {
                    index: 0,
                    position: [123.5, 45_678.25],
                    velocity: [-0.5, 4.75],
                    direction: -1,
                    life: 100,
                    stat_life: 120,
                    active_buffs: 0b1001,
                    dead: false,
                },
                PlayerState {
                    index: 7,
                    position: [-0.0, 1.0],
                    velocity: [3.25, -0.125],
                    direction: 1,
                    life: 0,
                    stat_life: 0,
                    active_buffs: 1 << 43,
                    dead: true,
                },
            ],
            npcs: vec![
                NpcState {
                    index: 3,
                    npc_type: 72,
                    ai_style: 21,
                    position: [16.0, 32.0],
                    velocity: [1.25, -9.0],
                    life: 230,
                    ai: [1.0, -2.0, 3.0, 4.0],
                    target: 0,
                    active: true,
                },
                NpcState {
                    index: 199,
                    npc_type: 547,
                    ai_style: 104,
                    position: [0.0, 0.0],
                    velocity: [0.0, 0.0],
                    life: 0,
                    ai: [0.0; 4],
                    target: -1,
                    active: false,
                },
            ],
            projectiles: vec![
                ProjectileState {
                    index: 2,
                    projectile_type: 1,
                    ai_style: 0,
                    position: [8.5, -16.25],
                    velocity: [12.0, -0.75],
                    damage: 17,
                    life: 300,
                    active: true,
                },
                ProjectileState {
                    index: 999,
                    projectile_type: 873,
                    ai_style: 7,
                    position: [1.0, 2.0],
                    velocity: [-3.0, 4.0],
                    damage: 0,
                    life: 0,
                    active: false,
                },
            ],
            tile_hash: 0x0123_4567_89ab_cdef,
            liquid_hash: 0xfedc_ba98_7654_3210,
        }
    }

    #[test]
    fn round_trip() {
        let dump = sample();
        let bytes = dump.encode();
        assert_eq!(
            bytes.len(),
            299 + 41 * dump.players.len() + 49 * dump.npcs.len() + 33 * dump.projectiles.len()
        );
        let decoded = Dump::decode(&bytes).expect("valid dump");
        assert_eq!(decoded, dump);
        assert_eq!(decoded.encode(), bytes);
    }

    #[test]
    fn encode_is_deterministic() {
        assert_eq!(sample().encode(), sample().encode());
    }

    #[test]
    fn truncated_input_is_rejected() {
        let bytes = sample().encode();
        assert!(Dump::decode(&bytes).is_ok());
        for len in 0..bytes.len() {
            assert!(
                Dump::decode(&bytes[..len]).is_err(),
                "accepted a {len}-byte prefix"
            );
        }
    }

    #[test]
    fn wrong_magic_is_rejected() {
        let mut bytes = sample().encode();
        bytes[0] ^= 0xff;
        assert!(matches!(Dump::decode(&bytes), Err(DumpError::BadMagic(_))));
    }

    #[test]
    fn corrupted_byte_is_rejected() {
        let mut bytes = sample().encode();
        bytes[10] ^= 0x01; // inside `tick`
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn unsupported_version_is_rejected() {
        let mut bytes = sample().encode();
        bytes[4..6].copy_from_slice(&2u16.to_le_bytes());
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::UnsupportedVersion(2))
        ));
    }

    #[test]
    fn bad_header_len_is_rejected() {
        let mut bytes = sample().encode();
        bytes[6..10].copy_from_slice(&(HEADER_LEN + 1).to_le_bytes());
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::BadHeaderLen(270))
        ));
    }

    #[test]
    fn invalid_boolean_is_rejected() {
        let mut bytes = sample().encode();
        bytes[258] = 2; // `day_time`
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::InvalidBool {
                offset: 258,
                value: 2
            })
        ));
    }

    #[test]
    fn record_counts_are_bounded() {
        let mut bytes = sample().encode();
        bytes[269..271].copy_from_slice(&257u16.to_le_bytes());
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::TooManyRecords {
                kind: "player",
                count: 257,
                max: MAX_PLAYERS
            })
        ));
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let mut bytes = sample().encode();
        bytes.push(0);
        assert!(matches!(
            Dump::decode(&bytes),
            Err(DumpError::TrailingBytes(1))
        ));
    }

    #[test]
    fn fnv1a64_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }
}
