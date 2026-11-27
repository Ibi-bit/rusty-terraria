//! Rectangular tile grid and the oracle-compatible TRTL fixture loader.

use std::fmt;

use super::Tile;

const MAGIC: [u8; 4] = *b"TRTL";
const VERSION_V1: u16 = 1;
const VERSION_V2: u16 = 2;
const HEADER_LEN: usize = 14;
const RECORD_V1: usize = 6;
const RECORD_V2: usize = 14;

/// Tiles are stored x-major, `tiles[x * height + y]`, matching `Main.tile[x, y]`
/// and the oracle's `for x { for y }` hash walk.
#[derive(Clone, Debug)]
pub struct TileGrid {
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    /// `Tile.slope` per cell. TRTL v1 has no frame data, so this defaults to
    /// zero; v2 recordings carry it.
    slopes: Vec<u8>,
    frame_x: Vec<i16>,
    frame_y: Vec<i16>,
    half_brick: Vec<bool>,
    in_active: Vec<bool>,
}

impl TileGrid {
    /// Creates a cleared grid: every tile is `Tile::default()`, matching
    /// `WorldGen.clearWorld`.
    ///
    /// # Panics
    ///
    /// Panics if either dimension is not positive.
    #[must_use]
    pub fn new(width: i32, height: i32) -> Self {
        assert!(
            width > 0 && height > 0,
            "tile grid dimensions must be positive"
        );
        Self {
            width,
            height,
            tiles: vec![Tile::default(); (width as usize) * (height as usize)],
            slopes: vec![0; (width as usize) * (height as usize)],
            frame_x: vec![0; (width as usize) * (height as usize)],
            frame_y: vec![0; (width as usize) * (height as usize)],
            half_brick: vec![false; (width as usize) * (height as usize)],
            in_active: vec![false; (width as usize) * (height as usize)],
        }
    }

    /// Reads a local oracle export. This is a test fixture format, not a game
    /// file format.
    ///
    /// # Errors
    ///
    /// Rejects a bad magic or version, non-positive dimensions, a record count
    /// that does not exactly fill the input, and active bytes other than 0/1.
    pub fn from_trtl(bytes: &[u8]) -> Result<Self, TrtlError> {
        if bytes.len() < HEADER_LEN {
            return Err(TrtlError::TooShort);
        }
        if bytes[..4] != MAGIC {
            return Err(TrtlError::BadMagic);
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        let record_len = match version {
            VERSION_V1 => RECORD_V1,
            VERSION_V2 => RECORD_V2,
            other => return Err(TrtlError::UnsupportedVersion(other)),
        };
        let width = i32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
        let height = i32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
        if width <= 0 || height <= 0 {
            return Err(TrtlError::BadDimensions);
        }

        let count = (width as usize)
            .checked_mul(height as usize)
            .ok_or(TrtlError::BadDimensions)?;
        let expected = count
            .checked_mul(record_len)
            .and_then(|n| n.checked_add(HEADER_LEN))
            .ok_or(TrtlError::BadDimensions)?;
        if bytes.len() < expected {
            return Err(TrtlError::Truncated);
        }
        if bytes.len() > expected {
            return Err(TrtlError::TrailingBytes);
        }

        let mut tiles = Vec::with_capacity(count);
        let mut slopes = vec![0; count];
        let mut frame_x = vec![0; count];
        let mut frame_y = vec![0; count];
        let mut half_brick = vec![false; count];
        let mut in_active = vec![false; count];
        for (i, record) in bytes[HEADER_LEN..].chunks_exact(record_len).enumerate() {
            let active = match record[5] {
                0 => false,
                1 => true,
                other => return Err(TrtlError::InvalidActive(other)),
            };
            let mut tile = Tile {
                active,
                tile_type: u16::from_le_bytes([record[0], record[1]]),
                wall: u16::from_le_bytes([record[2], record[3]]),
                liquid: record[4],
                liquid_type: 0,
            };
            if version == VERSION_V2 {
                frame_x[i] = i16::from_le_bytes([record[6], record[7]]);
                frame_y[i] = i16::from_le_bytes([record[8], record[9]]);
                slopes[i] = record[10];
                half_brick[i] = record[11] != 0;
                in_active[i] = record[12] != 0;
                tile.liquid_type = record[13];
            }
            tiles.push(tile);
        }
        Ok(Self {
            width,
            height,
            tiles,
            slopes,
            frame_x,
            frame_y,
            half_brick,
            in_active,
        })
    }

    /// Returns the tile at `(x, y)`, or `None` outside the world.
    #[must_use]
    pub fn get(&self, x: i32, y: i32) -> Option<&Tile> {
        self.index(x, y).map(|i| &self.tiles[i])
    }

    /// Returns `Tile.slope` at `(x, y)`, or zero outside the world.
    #[must_use]
    pub fn slope(&self, x: i32, y: i32) -> u8 {
        self.index(x, y).map_or(0, |i| self.slopes[i])
    }

    /// Records `Tile.slope` at `(x, y)`.
    pub fn set_slope(&mut self, x: i32, y: i32, slope: u8) {
        if let Some(i) = self.index(x, y) {
            self.slopes[i] = slope;
        }
    }

    /// Returns `Tile.frameX` at `(x, y)`, or zero outside the world.
    #[must_use]
    pub fn frame_x(&self, x: i32, y: i32) -> i16 {
        self.index(x, y).map_or(0, |i| self.frame_x[i])
    }

    /// Returns `Tile.frameY` at `(x, y)`, or zero outside the world.
    #[must_use]
    pub fn frame_y(&self, x: i32, y: i32) -> i16 {
        self.index(x, y).map_or(0, |i| self.frame_y[i])
    }

    /// Returns `Tile.halfBrick()` at `(x, y)`.
    #[must_use]
    pub fn half_brick(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| self.half_brick[i])
    }

    /// Returns `Tile.inActive()` at `(x, y)`.
    #[must_use]
    pub fn in_active(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| self.in_active[i])
    }

    /// Records the frame coordinates at `(x, y)`.
    pub fn set_frame(&mut self, x: i32, y: i32, frame_x: i16, frame_y: i16) {
        if let Some(i) = self.index(x, y) {
            self.frame_x[i] = frame_x;
            self.frame_y[i] = frame_y;
        }
    }

    /// Records `Tile.halfBrick()` at `(x, y)`.
    pub fn set_half_brick(&mut self, x: i32, y: i32, half_brick: bool) {
        if let Some(i) = self.index(x, y) {
            self.half_brick[i] = half_brick;
        }
    }

    /// Records `Tile.inActive()` at `(x, y)`.
    pub fn set_in_active(&mut self, x: i32, y: i32, in_active: bool) {
        if let Some(i) = self.index(x, y) {
            self.in_active[i] = in_active;
        }
    }

    /// Returns the tile at `(x, y)`, or `None` outside the world.
    pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut Tile> {
        self.index(x, y).map(|i| &mut self.tiles[i])
    }

    /// Mirrors `WorldGen.InWorld`: `(x, y)` must be at least `pad` tiles from
    /// every edge.
    #[must_use]
    pub fn in_world(&self, x: i32, y: i32, pad: i32) -> bool {
        x >= pad && x < self.width - pad && y >= pad && y < self.height - pad
    }

    /// FNV-1a 64 over the packed tiles, in the oracle's x-outer/y-inner order.
    #[must_use]
    pub fn tile_hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for tile in &self.tiles {
            // The oracle packs in a C# `uint` before widening to `ulong`, so bit
            // 32 is dropped: the top bit of `liquid << 25` never reaches the hash.
            let packed = (u64::from(tile.active)
                | (u64::from(tile.tile_type) << 1)
                | (u64::from(tile.wall) << 17)
                | (u64::from(tile.liquid) << 25))
                & u64::from(u32::MAX);
            hash ^= packed;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        self.in_world(x, y, 0)
            .then(|| x as usize * self.height as usize + y as usize)
    }
}

/// Why a TRTL fixture could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrtlError {
    TooShort,
    BadMagic,
    UnsupportedVersion(u16),
    BadDimensions,
    Truncated,
    TrailingBytes,
    InvalidActive(u8),
}

impl fmt::Display for TrtlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => f.write_str("TRTL input shorter than header"),
            Self::BadMagic => f.write_str("bad TRTL magic"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported TRTL version {version}")
            }
            Self::BadDimensions => f.write_str("invalid TRTL dimensions"),
            Self::Truncated => f.write_str("TRTL tile data truncated"),
            Self::TrailingBytes => f.write_str("trailing bytes after TRTL tile data"),
            Self::InvalidActive(value) => write!(f, "invalid TRTL active byte {value}"),
        }
    }
}

impl std::error::Error for TrtlError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records are `(type, wall, liquid, active)`.
    fn trtl(width: i32, height: i32, records: &[(u16, u16, u8, u8)]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&VERSION_V1.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for &(tile_type, wall, liquid, active) in records {
            bytes.extend_from_slice(&tile_type.to_le_bytes());
            bytes.extend_from_slice(&wall.to_le_bytes());
            bytes.push(liquid);
            bytes.push(active);
        }
        bytes
    }

    /// Records are `(type, wall, liquid, active, frameX, frameY, slope, halfBrick, inActive, liquidType)`.
    fn trtl_v2(
        width: i32,
        height: i32,
        records: &[(u16, u16, u8, u8, i16, i16, u8, u8, u8, u8)],
    ) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&VERSION_V2.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for &(tile_type, wall, liquid, active, frame_x, frame_y, slope, half, inactive, liquid_type) in
            records
        {
            bytes.extend_from_slice(&tile_type.to_le_bytes());
            bytes.extend_from_slice(&wall.to_le_bytes());
            bytes.push(liquid);
            bytes.push(active);
            bytes.extend_from_slice(&frame_x.to_le_bytes());
            bytes.extend_from_slice(&frame_y.to_le_bytes());
            bytes.push(slope);
            bytes.push(half);
            bytes.push(inactive);
            bytes.push(liquid_type);
        }
        bytes
    }

    #[test]
    fn trtl_v2_carries_frame_slope_and_liquid_type() {
        let bytes = trtl_v2(
            2,
            1,
            &[
                (19, 7, 40, 1, 18, -36, 2, 1, 0, 1),
                (0, 0, 0, 0, 0, 0, 0, 0, 1, 3),
            ],
        );
        let grid = TileGrid::from_trtl(&bytes).unwrap();

        assert_eq!(grid.frame_x(0, 0), 18);
        assert_eq!(grid.frame_y(0, 0), -36);
        assert_eq!(grid.slope(0, 0), 2);
        assert!(grid.half_brick(0, 0));
        assert!(!grid.in_active(0, 0));
        assert_eq!(grid.get(0, 0).unwrap().liquid_type, 1);
        assert!(grid.in_active(1, 0));
        assert_eq!(grid.get(1, 0).unwrap().liquid_type, 3);
        assert!(!grid.half_brick(1, 0));
    }

    #[test]
    fn handcrafted_tile_hash() {
        let grid = TileGrid {
            width: 2,
            height: 2,
            // x-major: (0,0), (0,1), (1,0), (1,1).
            tiles: vec![
                Tile {
                    active: true,
                    tile_type: 1,
                    wall: 0,
                    liquid: 0,
                    liquid_type: 0,
                },
                Tile::default(),
                Tile {
                    active: true,
                    tile_type: 0,
                    wall: 5,
                    liquid: 0,
                    liquid_type: 0,
                },
                Tile {
                    active: false,
                    tile_type: 7,
                    wall: 2,
                    liquid: 1,
                    liquid_type: 0,
                },
            ],
            slopes: vec![0; 4],
            frame_x: vec![0; 4],
            frame_y: vec![0; 4],
            half_brick: vec![false; 4],
            in_active: vec![false; 4],
        };

        assert_eq!(grid.get(0, 0).unwrap().tile_type, 1);
        assert_eq!(grid.get(0, 1), Some(&Tile::default()));
        assert_eq!(grid.get(1, 1).unwrap().tile_type, 7);
        assert!(grid.get(2, 0).is_none());
        assert!(grid.in_world(1, 1, 0));
        assert!(!grid.in_world(0, 1, 1));
        assert!(!grid.in_world(1, 1, 1));

        // Packed values in hash order: 0x3, 0x0, 0xa0001, 0x204000e.
        assert_eq!(grid.tile_hash(), 0xf523_8e67_b538_bde1);

        let mut grid = grid;
        grid.get_mut(0, 1).unwrap().liquid = 4;
        assert_eq!(grid.get(0, 1).unwrap().liquid, 4);
    }

    #[test]
    fn liquid_high_bit_matches_oracle_uint() {
        let mut grid = TileGrid {
            width: 1,
            height: 1,
            tiles: vec![Tile::default()],
            slopes: vec![0],
            frame_x: vec![0],
            frame_y: vec![0],
            half_brick: vec![false],
            in_active: vec![false],
        };

        // 0x80 << 25 is bit 32, which the oracle's `uint` cast drops.
        grid.tiles[0].liquid = 0x80;
        assert_eq!(grid.tile_hash(), 0xaf63_bd4c_8601_b7df);

        // 0x7f << 25 = 0xfe000000 still fits.
        grid.tiles[0].liquid = 0x7f;
        assert_eq!(grid.tile_hash(), 0xaf63_bd3b_8801_b7df);
    }

    #[test]
    fn trtl_round_trip() {
        let bytes = trtl(2, 1, &[(3, 7, 9, 1), (0, 0, 0, 0)]);
        let grid = TileGrid::from_trtl(&bytes).unwrap();

        assert_eq!((grid.width, grid.height), (2, 1));
        assert_eq!(
            grid.get(0, 0),
            Some(&Tile {
                active: true,
                tile_type: 3,
                wall: 7,
                liquid: 9,
                liquid_type: 0,
            })
        );
        assert_eq!(grid.get(1, 0), Some(&Tile::default()));
    }

    #[test]
    fn trtl_rejects_bad_input() {
        let good = trtl(1, 1, &[(0, 0, 0, 0)]);

        let mut bytes = good.clone();
        bytes[0] = b'X';
        assert!(matches!(
            TileGrid::from_trtl(&bytes),
            Err(TrtlError::BadMagic)
        ));

        let mut bytes = good.clone();
        bytes[4] = 3;
        assert!(matches!(
            TileGrid::from_trtl(&bytes),
            Err(TrtlError::UnsupportedVersion(3))
        ));

        assert!(matches!(
            TileGrid::from_trtl(&good[..5]),
            Err(TrtlError::TooShort)
        ));

        let mut bytes = good.clone();
        bytes[6..10].copy_from_slice(&0i32.to_le_bytes());
        assert!(matches!(
            TileGrid::from_trtl(&bytes),
            Err(TrtlError::BadDimensions)
        ));

        assert!(matches!(
            TileGrid::from_trtl(&good[..good.len() - 1]),
            Err(TrtlError::Truncated)
        ));

        let mut bytes = good.clone();
        bytes.push(0);
        assert!(matches!(
            TileGrid::from_trtl(&bytes),
            Err(TrtlError::TrailingBytes)
        ));

        let mut bytes = good;
        bytes[HEADER_LEN + 5] = 2;
        assert!(matches!(
            TileGrid::from_trtl(&bytes),
            Err(TrtlError::InvalidActive(2))
        ));
    }

    #[test]
    fn oracle_tile_hash() {
        let Ok(path) = std::env::var("ORACLE_TILES") else {
            return;
        };
        let bytes = std::fs::read(&path).expect("read ORACLE_TILES");
        let grid = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

        assert_eq!((grid.width, grid.height), (4200, 1200));
        assert_eq!(grid.tile_hash(), 0x410a_759d_b4d1_51e4);
    }
}
