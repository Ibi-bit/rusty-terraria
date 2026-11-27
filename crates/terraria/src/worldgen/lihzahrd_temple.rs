//! Pass 46: `LihzahrdTemple`.
//!
//! Ports the normal-seed branch of the inline `GenPassNameID.LihzahrdTemple`
//! callback, `WorldGen.makeTemple`, its brick/pather helpers, the simplified
//! `DungeonBounds` used by `makeTemple_GenerateBricks`, and the `PlaceTile`
//! paths for the closed door and the altar. Only tile type/active/wall/liquid
//! affect the tile hash; framing and `GenVars.t*` writes are omitted.

use super::World;
use crate::ids::tile;
use crate::ids::wall;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const MAX_PASS_ATTEMPTS: u64 = 1_000_000;

fn active(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall_at(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    tile.active
        && world.is_solid(tile.tile_type)
        && !SOLID_TOP
            .get(tile.tile_type as usize)
            .copied()
            .unwrap_or(false)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    let platform = tile.tile_type == tile::PLATFORMS;
    tile.active
        && world.is_solid(tile.tile_type)
        && ((platform
            && (world.tiles.half_brick(x, y) || matches!(world.tiles.slope(x, y), 1 | 2)))
            || world.tiles.slope(x, y) == 0)
        && !world.tiles.half_brick(x, y)
        && !world.tiles.in_active(x, y)
}

fn clear_everything(world: &mut World, x: i32, y: i32) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = false;
        tile.tile_type = 0;
        tile.wall = 0;
        tile.liquid = 0;
        tile.liquid_type = 0;
    }
    world.tiles.set_frame(x, y, 0, 0);
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
    world.tiles.set_in_active(x, y, false);
}

fn set_brick(world: &mut World, x: i32, y: i32) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = true;
        tile.tile_type = tile::LIHZAHRD_BRICK;
        tile.liquid = 0;
    }
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
}

fn clear_to_temple_wall(world: &mut World, x: i32, y: i32) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = false;
        tile.wall = wall::LIHZAHRD_BRICK_UNSAFE;
    }
}

/// `WorldGen.templeCleaner`.
fn temple_cleaner(world: &mut World, x: i32, y: i32) {
    let mut num = 0;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if active(world, x + dx, y + dy) && tile_type(world, x + dx, y + dy) == tile::LIHZAHRD_BRICK
        {
            num += 1;
        }
    }
    if active(world, x, y) && tile_type(world, x, y) == tile::LIHZAHRD_BRICK {
        if num <= 1 {
            clear_to_temple_wall(world, x, y);
        }
    } else if !active(world, x, y) && num == 3 {
        if let Some(tile) = world.tiles.get_mut(x, y) {
            tile.active = true;
            tile.tile_type = tile::LIHZAHRD_BRICK;
            tile.liquid = 0;
        }
        world.tiles.set_slope(x, y, 0);
        world.tiles.set_half_brick(x, y, false);
    }
}

/// `WorldGen.outerTempled`.
fn outer_templed(world: &mut World, x: i32, y: i32) {
    if (active(world, x, y) && tile_type(world, x, y) == tile::LIHZAHRD_BRICK)
        || wall_at(world, x, y) == wall::LIHZAHRD_BRICK_UNSAFE
    {
        return;
    }
    for i in x - 6..=x + 6 {
        for j in y - 6..=y + 6 {
            if !active(world, i, j) && wall_at(world, i, j) == wall::LIHZAHRD_BRICK_UNSAFE {
                if let Some(tile) = world.tiles.get_mut(x, y) {
                    tile.active = true;
                    tile.tile_type = tile::LIHZAHRD_BRICK;
                    tile.liquid = 0;
                }
                world.tiles.set_slope(x, y, 0);
                world.tiles.set_half_brick(x, y, false);
                return;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Rect {
    fn left(self) -> i32 {
        self.x
    }

    fn top(self) -> i32 {
        self.y
    }

    fn right(self) -> i32 {
        self.x + self.width
    }

    fn bottom(self) -> i32 {
        self.y + self.height
    }

    /// `Rectangle.Intersects`: touching edges do not count.
    fn intersects(self, other: Self) -> bool {
        other.left() < self.right()
            && self.left() < other.right()
            && other.top() < self.bottom()
            && self.top() < other.bottom()
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct DVec2 {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct V2 {
    x: f32,
    y: f32,
}

impl V2 {
    const UNIT_X: Self = Self { x: 1.0, y: 0.0 };
    const ZERO: Self = Self { x: 0.0, y: 0.0 };

    fn distance(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        f64::from(dx * dx + dy * dy).sqrt() as f32
    }

    fn length(self) -> f32 {
        f64::from(self.x * self.x + self.y * self.y).sqrt() as f32
    }

    fn safe_normalize(self, fallback: Self) -> Self {
        if self == Self::ZERO {
            return fallback;
        }
        let scale = 1.0 / self.length();
        Self {
            x: self.x * scale,
            y: self.y * scale,
        }
    }
}

/// `DungeonBounds`, reduced to the fields this pass reads.
#[derive(Clone, Copy, Debug)]
struct DungeonBounds {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    hitbox: Option<Rect>,
}

impl DungeonBounds {
    fn new() -> Self {
        Self {
            left: 0,
            right: 0,
            top: 0,
            bottom: 0,
            hitbox: None,
        }
    }

    fn clamp_x(value: i32, max_x: i32) -> i32 {
        let value = value as f32;
        let max = (max_x - 10) as f32;
        let clamped = if value > max {
            max
        } else if value < 10.0 {
            10.0
        } else {
            value
        };
        clamped as i32
    }

    fn clamp_y(value: i32, max_y: i32) -> i32 {
        let value = value as f32;
        let max = (max_y - 10) as f32;
        let clamped = if value > max {
            max
        } else if value < 10.0 {
            10.0
        } else {
            value
        };
        clamped as i32
    }

    fn set_bounds(
        &mut self,
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
        world_width: i32,
        world_height: i32,
    ) {
        self.left = Self::clamp_x(min_x, world_width);
        self.right = Self::clamp_x(max_x, world_width);
        self.top = Self::clamp_y(min_y, world_height);
        self.bottom = Self::clamp_y(max_y, world_height);
        self.calculate_hitbox(world_width, world_height);
    }

    fn update_bounds(
        &mut self,
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
        world_width: i32,
        world_height: i32,
    ) {
        if min_x < self.left {
            self.left = Self::clamp_x(min_x, world_width);
        }
        if max_x > self.right {
            self.right = Self::clamp_x(max_x, world_width);
        }
        if min_y < self.top {
            self.top = Self::clamp_y(min_y, world_height);
        }
        if max_y > self.bottom {
            self.bottom = Self::clamp_y(max_y, world_height);
        }
    }

    fn inflate(&mut self, amount: i32, world_width: i32, world_height: i32) {
        self.set_bounds(
            self.left - amount,
            self.top - amount,
            self.right + amount,
            self.bottom + amount,
            world_width,
            world_height,
        );
    }

    fn calculate_hitbox(&mut self, world_width: i32, world_height: i32) {
        if self.right <= self.left {
            self.right = Self::clamp_x(self.left + 1, world_width);
        }
        if self.bottom <= self.top {
            self.bottom = Self::clamp_y(self.top + 1, world_height);
        }
        self.hitbox = Some(Rect {
            x: self.left,
            y: self.top,
            width: self.right - self.left,
            height: self.bottom - self.top,
        });
    }
}

/// `WorldGen.makeTemple_GenerateBricks_Line`.
fn make_temple_generate_bricks_line(
    world: &mut World,
    start_x: i32,
    start_y: i32,
    end_x: i32,
    end_y: i32,
    fill_left: bool,
    fill_upwards: bool,
) {
    let mut vector = V2 {
        x: start_x as f32,
        y: start_y as f32,
    };
    let vector2 = V2 {
        x: end_x as f32 - vector.x,
        y: end_y as f32 - vector.y,
    };
    if vector2 == V2::ZERO {
        return;
    }
    let vector3 = vector2.safe_normalize(V2::UNIT_X);
    let mut num = vector2.length();
    let num2 = vector3.length();
    let mut num3 = 2000;
    let mut last_x_adjusted = -1;
    let mut last_y_adjusted = -1;
    while num > 0.0 {
        num3 -= 1;
        if num3 > 0 {
            let num4 = f64::from(vector.x).round_ties_even() as i32;
            let num5 = f64::from(vector.y).round_ties_even() as i32;
            if world.tiles.in_world(num4, num5, 5) {
                clear_everything(world, num4, num5);
                set_brick(world, num4, num5);
                make_temple_generate_bricks_line_fill_y(
                    world,
                    fill_upwards,
                    last_x_adjusted,
                    num4,
                    num5,
                );
                make_temple_generate_bricks_line_fill_x(
                    world,
                    fill_left,
                    last_y_adjusted,
                    num4,
                    num5,
                );
                last_x_adjusted = num4;
                last_y_adjusted = num5;
                vector.x += vector3.x;
                vector.y += vector3.y;
                num -= num2;
                continue;
            }
            break;
        }
        break;
    }
}

/// `WorldGen.makeTemple_GenerateBricks_Line_FillY`.
fn make_temple_generate_bricks_line_fill_y(
    world: &mut World,
    fill_upwards: bool,
    last_x_adjusted: i32,
    current_x: i32,
    current_y: i32,
) {
    if current_x == last_x_adjusted {
        return;
    }
    let num = if fill_upwards { -1 } else { 1 };
    let mut num2 = current_y + num;
    let mut num3 = 0;
    while !(active(world, current_x, num2)
        && tile_type(world, current_x, num2) == tile::LIHZAHRD_BRICK)
    {
        num3 += 1;
        num2 += num;
        if !world.tiles.in_world(current_x, num2, 5) {
            break;
        }
    }
    if num3 >= 300 || num2 <= 10 || num2 >= world.tiles.height - 10 {
        return;
    }
    num2 = current_y + num;
    while !(active(world, current_x, num2)
        && tile_type(world, current_x, num2) == tile::LIHZAHRD_BRICK)
    {
        clear_everything(world, current_x, num2);
        set_brick(world, current_x, num2);
        num2 += num;
        if !world.tiles.in_world(current_x, num2, 5) {
            break;
        }
    }
}

/// `WorldGen.makeTemple_GenerateBricks_Line_FillX`.
fn make_temple_generate_bricks_line_fill_x(
    world: &mut World,
    fill_left: bool,
    last_y_adjusted: i32,
    current_x: i32,
    current_y: i32,
) {
    if current_y == last_y_adjusted {
        return;
    }
    let num = if fill_left { -1 } else { 1 };
    let mut num2 = current_x + num;
    let mut num3 = 0;
    while !(active(world, num2, current_y)
        && tile_type(world, num2, current_y) == tile::LIHZAHRD_BRICK)
    {
        num3 += 1;
        num2 += num;
        if !world.tiles.in_world(num2, current_y, 5) {
            break;
        }
    }
    if num3 >= 300 || num2 <= 10 || num2 >= world.tiles.width - 10 {
        return;
    }
    num2 = current_x + num;
    while !(active(world, num2, current_y)
        && tile_type(world, num2, current_y) == tile::LIHZAHRD_BRICK)
    {
        clear_everything(world, num2, current_y);
        set_brick(world, num2, current_y);
        num2 += num;
        if !world.tiles.in_world(num2, current_y, 5) {
            break;
        }
    }
}

/// `WorldGen.makeTemple_GenerateBricks_Line_StrictAngles`.
fn make_temple_generate_bricks_line_strict_angles(
    world: &mut World,
    start_x: i32,
    start_y: i32,
    end_x: i32,
    end_y: i32,
    fill_left: bool,
    fill_upwards: bool,
) {
    if start_x == end_x || start_y == end_y {
        make_temple_generate_bricks_line(
            world,
            start_x,
            start_y,
            end_x,
            end_y,
            fill_left,
            fill_upwards,
        );
        return;
    }
    let origin = if fill_upwards {
        V2 {
            x: end_x as f32,
            y: start_y as f32,
        }
    } else {
        V2 {
            x: start_x as f32,
            y: end_y as f32,
        }
    };
    let num = origin.distance(V2 {
        x: start_x as f32,
        y: start_y as f32,
    });
    let num2 = origin.distance(V2 {
        x: end_x as f32,
        y: end_y as f32,
    });
    let mut vector = V2 {
        x: start_x as f32,
        y: start_y as f32,
    };
    let mut vector2 = V2 {
        x: end_x as f32,
        y: end_y as f32,
    };
    if num2 > num {
        vector = V2 {
            x: end_x as f32,
            y: end_y as f32,
        };
        vector2 = V2 {
            x: start_x as f32,
            y: start_y as f32,
        };
    }
    let mut vector3 = vector;
    let num3 = if vector2.x > vector.x { 1.0 } else { -1.0 };
    let num4 = if vector2.y > vector.y { 1.0 } else { -1.0 };
    let vector4 = V2 { x: num3, y: num4 };
    let mut num5 = 500;
    while vector3.x != vector2.x && vector3.y != vector2.y {
        num5 -= 1;
        if num5 < 0 {
            break;
        }
        vector3.x += vector4.x;
        vector3.y += vector4.y;
    }
    if num5 < 0 {
        make_temple_generate_bricks_line(
            world,
            start_x,
            start_y,
            end_x,
            end_y,
            fill_left,
            fill_upwards,
        );
        return;
    }
    let num6 = vector3.x as i32;
    let num7 = vector3.y as i32;
    make_temple_generate_bricks_line(world, start_x, start_y, num6, num7, fill_left, fill_upwards);
    make_temple_generate_bricks_line(world, num6, num7, end_x, end_y, fill_left, fill_upwards);
}

/// `WorldGen.makeTemple_GenerateBricks`.
fn make_temple_generate_bricks(
    world: &mut World,
    num_rooms: i32,
    room_rects: &[Rect],
    room_depths: &[i32],
) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let mut bounds = vec![None; room_depths.len()];
    for i in 0..num_rooms {
        let rectangle = room_rects[i as usize];
        let num2 = room_depths[i as usize] as usize;
        match bounds[num2].as_mut() {
            None => {
                let mut dungeon_bounds = DungeonBounds::new();
                dungeon_bounds.set_bounds(
                    rectangle.left(),
                    rectangle.top(),
                    rectangle.right(),
                    rectangle.bottom(),
                    max_x,
                    max_y,
                );
                bounds[num2] = Some(dungeon_bounds);
            }
            Some(dungeon_bounds) => dungeon_bounds.update_bounds(
                rectangle.left(),
                rectangle.top(),
                rectangle.right(),
                rectangle.bottom(),
                max_x,
                max_y,
            ),
        }
    }

    for index in 0..bounds.len() {
        let Some(mut dungeon_bounds) = bounds[index] else {
            continue;
        };
        dungeon_bounds.inflate(10, max_x, max_y);
        dungeon_bounds.calculate_hitbox(max_x, max_y);
        for k in dungeon_bounds.left..=dungeon_bounds.right {
            for l in dungeon_bounds.top..=dungeon_bounds.bottom {
                clear_everything(world, k, l);
                set_brick(world, k, l);
            }
        }
        bounds[index] = Some(dungeon_bounds);
    }

    for m in 0..bounds.len() {
        let Some(bounds2) = bounds[m] else {
            continue;
        };
        for n in m + 1..bounds.len() {
            let Some(bounds3) = bounds[n] else {
                continue;
            };
            make_temple_generate_bricks_line_strict_angles(
                world,
                bounds2.left,
                bounds2.top,
                bounds3.left,
                bounds3.top,
                false,
                false,
            );
            make_temple_generate_bricks_line_strict_angles(
                world,
                bounds2.right,
                bounds2.top,
                bounds3.right,
                bounds3.top,
                true,
                false,
            );
            make_temple_generate_bricks_line_strict_angles(
                world,
                bounds2.left,
                bounds2.bottom,
                bounds3.left,
                bounds3.bottom,
                false,
                true,
            );
            make_temple_generate_bricks_line_strict_angles(
                world,
                bounds2.right,
                bounds2.bottom,
                bounds3.right,
                bounds3.bottom,
                true,
                true,
            );
        }
    }
}

/// `WorldGen.PlaceDoor` for `style == 11`, the only style the temple uses.
fn place_door(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
    if nactive(world, x, y - 2)
        && world.is_solid(tile_type(world, x, y - 2))
        && solid_tile(world, x, y + 2)
    {
        for k in -1..=1 {
            let frame_x = (rng.next_below(3) * 18) as i16;
            if let Some(tile) = world.tiles.get_mut(x, y + k) {
                tile.active = true;
                tile.tile_type = tile::CLOSED_DOOR;
            }
            world
                .tiles
                .set_frame(x, y + k, frame_x, 594 + (k + 1) as i16 * 18);
        }
        return true;
    }
    false
}

/// `WorldGen.Place3x2` for the Lihzahrd altar.
fn place_3x2(world: &mut World, x: i32, y: i32, tile_type_: u16) {
    if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
        return;
    }
    let num = y - 1;
    for i in x - 1..x + 2 {
        for j in num..y + 1 {
            if active(world, i, j) {
                return;
            }
        }
        if !solid_tile2(world, i, y + 1) {
            return;
        }
    }
    for i in x - 1..x + 2 {
        for j in num..y + 1 {
            if let Some(tile) = world.tiles.get_mut(i, j) {
                tile.active = true;
                tile.tile_type = tile_type_;
            }
            // `style == 0`: 54 * 0, frameX 0/18/36, frameY 0/18.
            world
                .tiles
                .set_frame(i, j, ((i - (x - 1)) * 18) as i16, ((j - num) * 18) as i16);
        }
    }
}

/// The subset of `WorldGen.PlaceTile` reached by the temple.
fn place_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, tile_type_: u16) -> bool {
    if !world.tiles.in_world(x, y, 0) {
        return false;
    }
    if active(world, x, y) && tile_type_at(world, x, y) == 488 {
        return false;
    }
    if !active(world, x, y) {
        // `tile.Clear(Tile | TilePaint | Slope)`: wall and liquid survive.
        if let Some(tile) = world.tiles.get_mut(x, y) {
            tile.tile_type = 0;
            tile.active = false;
        }
        world.tiles.set_frame(x, y, 0, 0);
        world.tiles.set_slope(x, y, 0);
        world.tiles.set_half_brick(x, y, false);
    }
    if tile_type_ == tile::CLOSED_DOOR {
        if !active(world, x, y - 1)
            && !active(world, x, y - 2)
            && active(world, x, y - 3)
            && world.is_solid(tile_type_at(world, x, y - 3))
        {
            place_door(world, rng, x, y - 1);
            return true;
        }
        if active(world, x, y + 1)
            || active(world, x, y + 2)
            || !active(world, x, y + 3)
            || !world.is_solid(tile_type_at(world, x, y + 3))
        {
            return false;
        }
        place_door(world, rng, x, y + 1);
        return true;
    }
    match tile_type_ {
        tile::LIHZAHRD_ALTAR => place_3x2(world, x, y, tile_type_),
        _ => {
            if let Some(tile) = world.tiles.get_mut(x, y) {
                tile.active = true;
                tile.tile_type = tile_type_;
            }
        }
    }
    active(world, x, y) && tile_type_at(world, x, y) == tile_type_
}

fn tile_type_at(world: &World, x: i32, y: i32) -> u16 {
    tile_type(world, x, y)
}

/// `WorldGen.makeTemple`.
fn make_temple(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let num = f64::from(max_x) / 4200.0;
    let mut num2 = rng.next_range((num * 10.0) as i32, (num * 16.0) as i32);
    let mut room_rects = vec![Rect::default(); (num2 + 10) as usize];
    let mut room_depths = vec![0i32; (num2 + 10) as usize];
    let mut num3 = 1;
    if rng.next_range(0, 2) == 0 {
        num3 = -1;
    }
    let num4 = num3;
    let num5 = x;
    let mut num6 = y;
    let mut num7 = x;
    let mut num8 = y;
    let mut num9 = rng.next_range(1, 3);
    let mut num10 = 0;
    let _num11 = 11.0f32;
    let _num12 = 1.0f32 / 11.0f32;
    let mut num13 = 0;
    for i in 0..num2 {
        num10 += 1;
        let mut num15 = num3;
        let mut num16 = num7;
        let mut num17 = num8;
        let mut flag = true;
        let mut num18 = 0;
        let mut num19 = 0;
        let mut num20 = -10;
        let mut rectangle = Rect {
            x: num16 - num18 / 2,
            y: num17 - num19 / 2,
            width: num18,
            height: num19,
        };
        let mut flag2;
        loop {
            num16 = num7;
            num17 = num8;
            num18 = rng.next_range(25, 50);
            num19 = rng.next_range(20, 35);
            if num19 > num18 {
                num19 = num18;
            }
            flag2 = num17 + 70 >= max_y - 200 - 10;
            if i == num2 - 1 || flag2 {
                num2 = i + 1;
                num18 = rng.next_range(55, 65);
                num19 = rng.next_range(45, 50);
                if num19 > num18 {
                    num19 = num18;
                }
                num18 = (f64::from(num18) * 1.6) as i32;
                num19 = (f64::from(num19) * 1.35) as i32;
                num17 += rng.next_range(5, 10);
            }
            if num10 > num9 {
                num17 += rng.next_range(num19 + 1, num19 + 3) + num20;
                num16 += rng.next_range(-5, 6);
                num15 = num3 * -1;
            } else {
                num16 += (rng.next_range(num18 + 1, num18 + 3) + num20) * num15;
                num17 += rng.next_range(-5, 6);
            }
            flag = false;
            let x2 = num16 - num18 / 2;
            let y2 = num17 - num19 / 2;
            rectangle = Rect {
                x: x2,
                y: y2,
                width: num18,
                height: num19,
            };
            if flag2 {
                break;
            }
            for j in 0..i {
                if rectangle.intersects(room_rects[j as usize]) {
                    flag = true;
                }
                if rng.next_range(0, 100) == 0 {
                    num20 += 1;
                }
            }
            if !flag {
                break;
            }
        }
        room_depths[i as usize] = num13;
        if num10 > num9 {
            num9 += 1;
            num10 = 1;
            num13 += 1;
        }
        room_rects[i as usize] = rectangle;
        num3 = num15;
        num7 = num16;
        num8 = num17;
    }
    make_temple_generate_bricks(world, num2, &room_rects, &room_depths);

    for k in 0..num2 {
        let rectangle = room_rects[k as usize];
        for l in rectangle.x..rectangle.x + rectangle.width {
            for m in rectangle.y..rectangle.y + rectangle.height {
                set_brick(world, l, m);
            }
        }
        let mut x3 = rectangle.x;
        let mut num22 = x3 + rectangle.width;
        let mut y3 = rectangle.y;
        let mut num23 = y3 + rectangle.height;
        x3 += rng.next_range(3, 8);
        num22 -= rng.next_range(3, 8);
        y3 += rng.next_range(3, 8);
        num23 -= rng.next_range(3, 8);
        let mut num24 = x3;
        let mut num25 = num22;
        let mut num26 = y3;
        let mut num27 = num23;
        let num28 = (x3 + num22) / 2;
        let num29 = (y3 + num23) / 2;
        for n in x3..num22 {
            for num30 in y3..num23 {
                if rng.next_range(0, 20) == 0 {
                    num26 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num27 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num24 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num25 += rng.next_range(-1, 2);
                }
                if num24 < x3 {
                    num24 = x3;
                }
                if num25 > num22 {
                    num25 = num22;
                }
                if num26 < y3 {
                    num26 = y3;
                }
                if num27 > num23 {
                    num27 = num23;
                }
                if num24 > num28 {
                    num24 = num28;
                }
                if num25 < num28 {
                    num25 = num28;
                }
                if num26 > num29 {
                    num26 = num29;
                }
                if num27 < num29 {
                    num27 = num29;
                }
                if n >= num24 && (n < num25) && num30 >= num26 && num30 <= num27 {
                    clear_to_temple_wall(world, n, num30);
                }
            }
        }
        for num31 in (y3 + 1..=num23).rev() {
            for num32 in (x3 + 1..=num22).rev() {
                if rng.next_range(0, 20) == 0 {
                    num26 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num27 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num24 += rng.next_range(-1, 2);
                }
                if rng.next_range(0, 20) == 0 {
                    num25 += rng.next_range(-1, 2);
                }
                if num24 < x3 {
                    num24 = x3;
                }
                if num25 > num22 {
                    num25 = num22;
                }
                if num26 < y3 {
                    num26 = y3;
                }
                if num27 > num23 {
                    num27 = num23;
                }
                if num24 > num28 {
                    num24 = num28;
                }
                if num25 < num28 {
                    num25 = num28;
                }
                if num26 > num29 {
                    num26 = num29;
                }
                if num27 < num29 {
                    num27 = num29;
                }
                if num32 >= num24 && (num32 < num25) && num31 >= num26 && num31 <= num27 {
                    clear_to_temple_wall(world, num32, num31);
                }
            }
        }
    }

    let mut val = DVec2 {
        x: f64::from(num5),
        y: f64::from(num6),
    };
    for num33 in 0..num2 {
        let mut rectangle2 = room_rects[num33 as usize];
        rectangle2.x += 8;
        rectangle2.y += 8;
        rectangle2.width -= 16;
        rectangle2.height -= 16;
        let mut flag3 = true;
        while flag3 {
            let mut num35 = rng.next_range(rectangle2.x, rectangle2.x + rectangle2.width);
            let mut num36 = rng.next_range(rectangle2.y, rectangle2.y + rectangle2.height);
            if num33 == num2 - 1 {
                num35 = rectangle2.x + rectangle2.width / 2 + rng.next_range(-10, 10);
                num36 = rectangle2.y + rectangle2.height / 2 + rng.next_range(-10, 10);
            }
            val = temple_pather_rng(world, rng, val, num35, num36);
            if val.x == f64::from(num35) && val.y == f64::from(num36) {
                flag3 = false;
            }
        }
        if num33 >= num2 - 1 {
            continue;
        }
        if rng.next_range(0, 3) != 0 {
            let num37 = num33 + 1;
            if room_rects[num37 as usize].y
                >= room_rects[num33 as usize].y + room_rects[num33 as usize].height
            {
                rectangle2.x = room_rects[num37 as usize].x;
                if num33 == 0 {
                    if num3 > 0 {
                        rectangle2.x += (f64::from(room_rects[num37 as usize].width) * 0.8) as i32;
                    } else {
                        rectangle2.x += (f64::from(room_rects[num37 as usize].width) * 0.2) as i32;
                    }
                } else if room_rects[num37 as usize].x < room_rects[num33 as usize].x {
                    rectangle2.x += (f64::from(room_rects[num37 as usize].width) * 0.2) as i32;
                } else {
                    rectangle2.x += (f64::from(room_rects[num37 as usize].width) * 0.8) as i32;
                }
                rectangle2.y = room_rects[num37 as usize].y;
            } else {
                rectangle2.x = (room_rects[num33 as usize].x
                    + room_rects[num33 as usize].width / 2
                    + room_rects[num37 as usize].x
                    + room_rects[num37 as usize].width / 2)
                    / 2;
                rectangle2.y = (f64::from(room_rects[num37 as usize].y)
                    + f64::from(room_rects[num37 as usize].height) * 0.8)
                    as i32;
            }
            let x4 = rectangle2.x;
            let y4 = rectangle2.y;
            flag3 = true;
            while flag3 {
                let num38 = rng.next_range(x4 - 6, x4 + 7);
                let num39 = rng.next_range(y4 - 6, y4 + 7);
                val = temple_pather_rng(world, rng, val, num38, num39);
                if val.x == f64::from(num38) && val.y == f64::from(num39) {
                    flag3 = false;
                }
            }
            continue;
        }
        let num40 = num33 + 1;
        let num41 = (room_rects[num33 as usize].x
            + room_rects[num33 as usize].width / 2
            + room_rects[num40 as usize].x
            + room_rects[num40 as usize].width / 2)
            / 2;
        let num42 = (room_rects[num33 as usize].y
            + room_rects[num33 as usize].height / 2
            + room_rects[num40 as usize].y
            + room_rects[num40 as usize].height / 2)
            / 2;
        flag3 = true;
        while flag3 {
            let num43 = rng.next_range(num41 - 6, num41 + 7);
            let num44 = rng.next_range(num42 - 6, num42 + 7);
            val = temple_pather_rng(world, rng, val, num43, num44);
            if val.x == f64::from(num43) && val.y == f64::from(num44) {
                flag3 = false;
            }
        }
    }

    let mut num45 = max_x - 20;
    let mut num46 = 20;
    let mut num47 = max_y - 20;
    let mut num48 = 20;
    for num49 in 0..num2 {
        let rectangle = room_rects[num49 as usize];
        if rectangle.x != 0 && rectangle.y != 0 && rectangle.width != 0 && rectangle.height != 0 {
            if rectangle.x < num45 {
                num45 = rectangle.x;
            }
            if rectangle.x + rectangle.width > num46 {
                num46 = rectangle.x + rectangle.width;
            }
            if rectangle.y < num47 {
                num47 = rectangle.y;
            }
            if rectangle.y + rectangle.height > num48 {
                num48 = rectangle.y + rectangle.height;
            }
        }
    }
    num45 -= 10;
    num46 += 10;
    num47 -= 10;
    num48 += 10;

    for num51 in num45..num46 {
        for num53 in num47..num48 {
            outer_templed(world, num51, num53);
        }
    }
    for num54 in (num45..=num46).rev() {
        for num56 in num47..num48 {
            outer_templed(world, num54, num56);
        }
    }
    for num57 in num47..num48 {
        for num59 in num45..num46 {
            outer_templed(world, num59, num57);
        }
    }
    for num60 in (num47..=num48).rev() {
        for num62 in num45..num46 {
            outer_templed(world, num62, num60);
        }
    }

    let mut num63 = num6;
    num3 = -num4;
    let mut val2 = DVec2 {
        x: f64::from(num5),
        y: f64::from(num6),
    };
    let num64 = rng.next_range(2, 5);
    let mut flag4 = true;
    let mut num65 = 0;
    let num66 = rng.next_range(9, 14);
    while flag4 {
        num65 += 1;
        if num65 >= num66 {
            num65 = 0;
            val2.y -= 1.0;
        }
        val2.x += f64::from(num3);
        let num67 = val2.x as i32;
        flag4 = false;
        let mut num68 = val2.y as i32 - num64;
        while f64::from(num68) < val2.y + f64::from(num64) {
            if wall_at(world, num67, num68) == wall::LIHZAHRD_BRICK_UNSAFE
                || (active(world, num67, num68)
                    && tile_type(world, num67, num68) == tile::LIHZAHRD_BRICK)
            {
                flag4 = true;
            }
            if active(world, num67, num68) && tile_type(world, num67, num68) == tile::LIHZAHRD_BRICK
            {
                if num68 > num63 {
                    num63 = num68;
                }
                clear_to_temple_wall(world, num67, num68);
            }
            num68 += 1;
        }
    }
    num63 += 2;
    let num69 = num5;
    let mut num70 = num6;
    while !active(world, num69, num70) {
        num70 += 1;
        if num70 >= num63 {
            num70 = num63;
            clear_everything(world, num69, num70);
            set_brick(world, num69, num70);
            break;
        }
    }
    num70 -= 4;
    let mut num71 = num70;
    while (active(world, num69, num71) && tile_type(world, num69, num71) == tile::LIHZAHRD_BRICK)
        || wall_at(world, num69, num71) == wall::LIHZAHRD_BRICK_UNSAFE
    {
        num71 -= 1;
    }
    num71 += 2;
    for num72 in num69 - 1..=num69 + 1 {
        for num73 in num71..=num70 {
            set_brick(world, num72, num73);
        }
    }
    for num74 in num69 - 4..=num69 + 4 {
        for num75 in num70 - 1..num70 + 3 {
            clear_to_temple_wall(world, num74, num75);
        }
    }
    for num76 in num69 - 1..=num69 + 1 {
        for num77 in num70 - 5..=num70 + 8 {
            set_brick(world, num76, num77);
        }
    }
    for num78 in num69 - 3..=num69 + 3 {
        for num79 in num70 - 2..num70 + 3 {
            if num79 >= num70 || num78 < num5 - 1 || num78 > num5 + 1 {
                clear_to_temple_wall(world, num78, num79);
            }
        }
    }
    place_tile(world, rng, num69, num70, tile::CLOSED_DOOR);

    for num80 in num45..num46 {
        for num81 in num47..num48 {
            temple_cleaner(world, num80, num81);
        }
    }
    for num82 in (num47..=num48).rev() {
        for num83 in (num45..=num46).rev() {
            temple_cleaner(world, num83, num82);
        }
    }
    for num84 in num45..num46 {
        for num86 in num47..num48 {
            let mut flag5 = true;
            'outer: for num87 in num84 - 1..=num84 + 1 {
                for num88 in num86 - 1..=num86 + 1 {
                    if (!active(world, num87, num88)
                        || tile_type(world, num87, num88) != tile::LIHZAHRD_BRICK)
                        && wall_at(world, num87, num88) != wall::LIHZAHRD_BRICK_UNSAFE
                    {
                        flag5 = false;
                        break 'outer;
                    }
                }
            }
            if flag5 {
                if let Some(tile) = world.tiles.get_mut(num84, num86) {
                    tile.wall = wall::LIHZAHRD_BRICK_UNSAFE;
                }
            }
        }
    }

    let mut num89 = 0;
    let rectangle3 = room_rects[(num2 - 1) as usize];
    let num90 = rectangle3.width / 2;
    let num91 = rectangle3.height / 2;
    loop {
        num89 += 1;
        let num92 = rectangle3.x + num90 + 15 - rng.next_range(0, 30);
        let num93 = rectangle3.y + num91 + 15 - rng.next_range(0, 30);
        place_tile(world, rng, num92, num93, tile::LIHZAHRD_ALTAR);
        if tile_type(world, num92, num93) == tile::LIHZAHRD_ALTAR {
            break;
        }
        if num89 < 1000 {
            continue;
        }
        let mut num92 = rectangle3.x + num90;
        let mut num93 = rectangle3.y + num91;
        num92 += rng.next_range(-10, 11);
        num93 += rng.next_range(-10, 11);
        while num93 < rectangle3.bottom() - 2 && active(world, num92, num93) {
            num93 += 1;
        }
        while !active(world, num92, num93) {
            num93 += 1;
        }
        for (dx, dy) in [(-1, 0), (0, 0), (1, 0)] {
            if let Some(tile) = world.tiles.get_mut(num92 + dx, num93 + dy) {
                tile.active = true;
                tile.tile_type = tile::LIHZAHRD_BRICK;
            }
            world.tiles.set_slope(num92 + dx, num93 + dy, 0);
            world.tiles.set_half_brick(num92 + dx, num93 + dy, false);
        }
        num93 -= 2;
        num92 -= 1;
        for dx in -1..=3 {
            for dy in -1..=1 {
                if let Some(tile) = world.tiles.get_mut(num92 + dx, num93 + dy) {
                    tile.active = false;
                }
            }
        }
        for dx in 0..=2 {
            for dy in 0..=1 {
                if let Some(tile) = world.tiles.get_mut(num92 + dx, num93 + dy) {
                    tile.active = true;
                    tile.tile_type = tile::LIHZAHRD_ALTAR;
                }
                world
                    .tiles
                    .set_frame(num92 + dx, num93 + dy, (dx * 18) as i16, (dy * 18) as i16);
            }
        }
        break;
    }

    let mut num100 = f64::from(num2) * 1.1;
    num100 *= 1.0 + f64::from(rng.next_range(-25, 26)) * 0.01;
    let mut num102 = 0;
    while num100 > 0.0 {
        num102 += 1;
        let num104 = rng.next_range(0, num2);
        let rectangle = room_rects[num104 as usize];
        let mut num105 = rng.next_range(rectangle.x, rectangle.x + rectangle.width);
        let mut num106 = rng.next_range(rectangle.y, rectangle.y + rectangle.height);
        if wall_at(world, num105, num106) == wall::LIHZAHRD_BRICK_UNSAFE
            && !active(world, num105, num106)
        {
            let mut flag6 = false;
            if rng.next_range(0, 2) == 0 {
                let mut num107 = 1;
                if rng.next_range(0, 2) == 0 {
                    num107 = -1;
                }
                while !active(world, num105, num106) {
                    num106 += num107;
                }
                num106 -= num107;
                let mut num108 = rng.next_range(0, 2);
                let num109 = rng.next_range(3, 10);
                let mut flag7 = true;
                for num110 in num105 - num109..num105 + num109 {
                    for num111 in num106 - num109..num106 + num109 {
                        if active(world, num110, num111)
                            && matches!(
                                tile_type(world, num110, num111),
                                tile::CLOSED_DOOR | tile::LIHZAHRD_ALTAR
                            )
                        {
                            flag7 = false;
                            break;
                        }
                    }
                }
                if flag7 {
                    for num112 in num105 - num109..num105 + num109 {
                        for num113 in num106 - num109..num106 + num109 {
                            if !solid_tile(world, num112, num113)
                                || tile_type(world, num112, num113) == tile::WOODEN_SPIKES
                                || solid_tile(world, num112, num113 - num107)
                            {
                                continue;
                            }
                            if let Some(tile) = world.tiles.get_mut(num112, num113) {
                                tile.tile_type = tile::WOODEN_SPIKES;
                            }
                            flag6 = true;
                            if num108 == 0 {
                                if let Some(tile) = world.tiles.get_mut(num112, num113 - 1) {
                                    tile.tile_type = tile::WOODEN_SPIKES;
                                    tile.active = true;
                                }
                            } else {
                                if let Some(tile) = world.tiles.get_mut(num112, num113 + 1) {
                                    tile.tile_type = tile::WOODEN_SPIKES;
                                    tile.active = true;
                                }
                            }
                            num108 += 1;
                            if num108 > 1 {
                                num108 = 0;
                            }
                        }
                    }
                }
                if flag6 {
                    num102 = 0;
                    num100 -= 1.0;
                }
            } else {
                let mut num114 = 1;
                if rng.next_range(0, 2) == 0 {
                    num114 = -1;
                }
                while !active(world, num105, num106) {
                    num105 += num114;
                }
                num105 -= num114;
                let mut num115 = rng.next_range(0, 2);
                let num116 = rng.next_range(3, 10);
                let mut flag8 = true;
                for num117 in num105 - num116..num105 + num116 {
                    for num118 in num106 - num116..num106 + num116 {
                        if active(world, num117, num118)
                            && tile_type(world, num117, num118) == tile::CLOSED_DOOR
                        {
                            flag8 = false;
                            break;
                        }
                    }
                }
                if flag8 {
                    for num119 in num105 - num116..num105 + num116 {
                        for num120 in num106 - num116..num106 + num116 {
                            if !solid_tile(world, num119, num120)
                                || tile_type(world, num119, num120) == tile::WOODEN_SPIKES
                                || solid_tile(world, num119 - num114, num120)
                            {
                                continue;
                            }
                            if let Some(tile) = world.tiles.get_mut(num119, num120) {
                                tile.tile_type = tile::WOODEN_SPIKES;
                            }
                            flag6 = true;
                            if num115 == 0 {
                                if let Some(tile) = world.tiles.get_mut(num119 - 1, num120) {
                                    tile.tile_type = tile::WOODEN_SPIKES;
                                    tile.active = true;
                                }
                            } else {
                                if let Some(tile) = world.tiles.get_mut(num119 + 1, num120) {
                                    tile.tile_type = tile::WOODEN_SPIKES;
                                    tile.active = true;
                                }
                            }
                            num115 += 1;
                            if num115 > 1 {
                                num115 = 0;
                            }
                        }
                    }
                }
                if flag6 {
                    num102 = 0;
                    num100 -= 1.0;
                }
            }
        }
        if num102 > 1000 {
            num102 = 0;
            num100 -= 1.0;
        }
    }

    world.gen.t_left = num45;
    world.gen.t_right = num46;
    world.gen.t_top = num47;
    world.gen.t_bottom = num48;
    world.gen.t_rooms = num2;
}

/// `WorldGen.templePather` with the pass RNG.
fn temple_pather_rng(
    world: &mut World,
    rng: &mut UnifiedRandom,
    path: DVec2,
    dest_x: i32,
    dest_y: i32,
) -> DVec2 {
    let mut num = path.x as i32;
    let mut num2 = path.y as i32;
    let mut num3 = rng.next_range(5, 20);
    let num4 = rng.next_range(2, 5);
    while num3 > 0 && (num != dest_x || num2 != dest_y) {
        num3 -= 1;
        if num > dest_x {
            num -= 1;
        }
        if num < dest_x {
            num += 1;
        }
        if num2 > dest_y {
            num2 -= 1;
        }
        if num2 < dest_y {
            num2 += 1;
        }
        for i in num - num4..num + num4 {
            for j in num2 - num4..num2 + num4 {
                clear_to_temple_wall(world, i, j);
            }
        }
    }
    DVec2 {
        x: f64::from(num),
        y: f64::from(num2),
    }
}

/// The `GenPassNameID.LihzahrdTemple` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let mut num = 0;
    let mut num2 = 0u64;
    let mut num3 = 0.25;
    let mut flag = false;
    loop {
        let mut num4 = world.main_rock_layer as i32;
        let num5 = max_y - 600;
        if num4 > num5 - 1 {
            num4 = num5 - 1;
        }
        let num6 = rng.next_range(num4, num5);
        // `DungeonSide.Left == -1`, `DungeonSide.Right == 1`.
        let dungeon_side = if world.gen.dungeon_side_right { 1 } else { -1 };
        let num7 = (((rng.next_double() * num3 + 0.1) * f64::from(-dungeon_side) + 0.5)
            * f64::from(max_x)) as i32;
        // The `remixWorldGen` block, including its `num6` walk and the
        // `60 | 59` branch, is unreachable for this world.
        if active(world, num7, num6) && tile_type(world, num7, num6) == 60 {
            flag = true;
            make_temple(world, rng, num7, num6);
            break;
        }
        if num2 > MAX_PASS_ATTEMPTS {
            if num3 == 0.35 {
                num += 1;
                if num > 10 {
                    break;
                }
            }
            num3 = f64::min(0.35, num3 + 0.05);
            num2 = 0;
        }
        num2 += 1;
    }
    if !flag {
        let x = max_x - world.gen.dungeon_location;
        let y = world.main_rock_layer as i32 + 100;
        make_temple(world, rng, x, y);
    }
}
