# State dump format v1

Status: **frozen**. The oracle dump hook, the Rust codec (`crates/dump`), and
every diff test use this layout byte for byte. Once a recording or fixture is
committed against v1, no field may be reordered, resized, retyped, or
reinterpreted. Any change needs a new version.

One dump describes exactly one simulation tick and is self-contained. A
recording is a sequence of dumps framed outside this format (one file per tick,
or a length prefix); concatenating two dumps is invalid because the footer must
be the last eight bytes.

## Conventions

- Little-endian, fixed width, no padding or alignment.
- `f32` is IEEE-754 binary32 stored as its raw 4-byte little-endian bit pattern.
  The codec preserves `-0.0` and NaN payloads bit for bit.
- Booleans are one byte: `0` is false, `1` is true. Any other value is rejected.
- Counts are `u16`. Every section is present, including when its count is zero.
- Offsets below are relative to the start of the dump.

## Header

269 bytes.

| Offset | Size | Type | Field | Meaning |
|---:|---:|---|---|---|
| 0 | 4 | bytes | `magic` | `b"TRDM"` |
| 4 | 2 | `u16` | `version` | `1` |
| 6 | 4 | `u32` | `header_len` | Total header length in bytes, including magic: `269` in v1 |
| 10 | 8 | `u64` | `tick` | Dump index in the recording, starting at 0 |
| 18 | 8 | `u64` | `world_tick` | Absolute world update count (`Main.GameUpdateCount`, zero-extended) |
| 26 | 8 | `u64` | `rng_inext` | `UnifiedRandom.inext` cursor, zero-extended |
| 34 | 224 | `i32[56]` | `rng_seed_array` | `UnifiedRandom.SeedArray` |
| 258 | 1 | `u8` | `day_time` | `1` = day, `0` = night (`Main.dayTime`) |
| 259 | 1 | `u8` | `net_mode` | `Main.netMode`: 0 single-player, 1 client, 2 server |
| 260 | 1 | `u8` | `game_mode` | `Main.ActiveWorldFileData.GameMode`: 0 normal, 1 expert, 2 master, 3 journey |
| 261 | 4 | `i32` | `max_tiles_x` | World width in tiles |
| 265 | 4 | `i32` | `max_tiles_y` | World height in tiles |

The RNG fields capture `Main.rand` at dump time, after per-subsystem
`SwapRandom` streams have been restored. The 1.4.6.1 oracle keeps `inext` in
`0..=55`; the `u64` slot leaves room for RNGs with wider cursors.

`header_len` is a hard check in v1: a version 1 reader rejects any value other
than 269. A future version may grow the header; it must bump `version` and use
`header_len` to skip the v1 header.

## Records

After the header, three record arrays follow in this order, then the two state
hashes and the footer. With player count `P`, NPC count `N` and projectile
count `K`:

| Offset | Size | Field |
|---:|---:|---|
| 269 | 2 | `u16` player count (`P`) |
| 271 | `41 * P` | player records |
| `271 + 41*P` | 2 | `u16` NPC count (`N`) |
| `273 + 41*P` | `49 * N` | NPC records |
| `273 + 41*P + 49*N` | 2 | `u16` projectile count (`K`) |
| `275 + 41*P + 49*N` | `33 * K` | projectile records |
| `275 + 41*P + 49*N + 33*K` | 8 | `u64` tile hash |
| `283 + 41*P + 49*N + 33*K` | 8 | `u64` liquid hash |
| `291 + 41*P + 49*N + 33*K` | 8 | `u64` footer checksum |

Counts are bounded: players ≤ 256, NPCs ≤ 200, projectiles ≤ 1000. Indices are
array slots and are not checked by the codec.

### Player record — 41 bytes

| Offset | Size | Type | Field |
|---:|---:|---|---|
| 0 | 4 | `i32` | `index` |
| 4 | 4 | `f32` | `position.x` |
| 8 | 4 | `f32` | `position.y` |
| 12 | 4 | `f32` | `velocity.x` |
| 16 | 4 | `f32` | `velocity.y` |
| 20 | 4 | `i32` | `direction` |
| 24 | 4 | `i32` | `life` |
| 28 | 4 | `i32` | `stat_life` |
| 32 | 8 | `u64` | `active_buffs` |
| 40 | 1 | `u8` | `dead` |

`active_buffs` is a bitmask of buff **slots**: bit `i` is set when slot `i` has
an active buff. 1.4.6.1 uses `Player.maxBuffs = 44`, so `u32` would lose slots
13–43; v1 therefore uses `u64`. Bits 44–63 are reserved and are written as zero.

### NPC record — 49 bytes

| Offset | Size | Type | Field |
|---:|---:|---|---|
| 0 | 4 | `i32` | `index` |
| 4 | 2 | `i16` | `npc_type` |
| 6 | 2 | `i16` | `ai_style` |
| 8 | 4 | `f32` | `position.x` |
| 12 | 4 | `f32` | `position.y` |
| 16 | 4 | `f32` | `velocity.x` |
| 20 | 4 | `f32` | `velocity.y` |
| 24 | 4 | `i32` | `life` |
| 28 | 16 | `i32[4]` | `ai[0..3]` |
| 44 | 4 | `i32` | `target` |
| 48 | 1 | `u8` | `active` |

### Projectile record — 33 bytes

| Offset | Size | Type | Field |
|---:|---:|---|---|
| 0 | 4 | `i32` | `index` |
| 4 | 2 | `i16` | `projectile_type` |
| 6 | 2 | `i16` | `ai_style` |
| 8 | 4 | `f32` | `position.x` |
| 12 | 4 | `f32` | `position.y` |
| 16 | 4 | `f32` | `velocity.x` |
| 20 | 4 | `f32` | `velocity.y` |
| 24 | 4 | `i32` | `damage` |
| 28 | 4 | `i32` | `life` |
| 32 | 1 | `u8` | `active` |

### Tile and liquid hashes

`tile_hash` and `liquid_hash` are opaque 64-bit hashes of the full tile and
liquid arrays. The dump hook must compute them with a deterministic,
order-defined walk over tile fields, never over memory layout; diff tools
compare them for exact equality. Their construction is outside this container
format and may evolve only if the resulting values remain replay-stable.

## Footer checksum

The final 8 bytes are the FNV-1a 64-bit hash of every preceding byte **except
the magic**:

```
offset_basis = 0xCBF29CE484222325
prime        = 0x00000100000001B3
hash         = offset_basis
for byte in dump[4 .. len - 8]:
    hash ^= byte
    hash *= prime          // wrapping u64
```

So the hashed region runs from `version` through `liquid_hash`; the magic is
checked separately so a bad magic reports `BadMagic`, not a checksum error. The
stored footer is the little-endian `u64` of `hash`.

For a dump of `P` players, `N` NPCs and `K` projectiles the total size is:

```
269 + 2 + 41*P + 2 + 49*N + 2 + 33*K + 8 + 8 + 8
```

## Decoder validation

`Dump::decode` rejects, in this order:

1. any input too short to read a field (`Truncated`);
2. magic other than `b"TRDM"` (`BadMagic`);
3. version other than 1 (`UnsupportedVersion`);
4. `header_len` other than 269 (`BadHeaderLen`);
5. boolean bytes other than 0 or 1 (`InvalidBool`);
6. player count > 256, NPC count > 200, or projectile count > 1000
   (`TooManyRecords`);
7. any bytes after the footer (`TrailingBytes`);
8. a footer checksum that does not match the computed hash (`ChecksumMismatch`).

The decoder deliberately does **not** validate record indices, tile dimensions,
`net_mode`, `game_mode`, float finiteness, or the reserved high bits of
`active_buffs`. Those are writer invariants; the codec only guarantees that a
valid dump round-trips byte for byte.

## Comparison policy

The codec is bit-preserving and does no float rounding. The diff layer compares
decoded structures as follows:

- `f32` position and velocity: absolute difference ≤ `1e-4` (PLAN.md float
  tolerance) when comparing the C# oracle against the Rust port.
- integers, booleans, buff masks, counts and both state hashes: exact.

Re-encoding a decoded dump must produce the original bytes; `crates/dump` tests
this, so a non-canonical encoder cannot silently drift.
