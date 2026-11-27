//! Debug runtime: a controllable player in a TRTL world.
//!
//! The map viewer became a fixed-step play loop. It draws tiles and walls with
//! optional local textures, runs the `Game` at 60 Hz, follows the player, and
//! lets the mouse mine or place dirt. It is deliberately not a game client: no
//! items, lighting or save/load.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use macroquad::prelude::*;
use terraria::game::Game;
use terraria::math::Vec2 as TVec2;
use terraria::player::{Input, PlayerBody};
use terraria::world::{tile_traits, Tile, TileGrid};

const TILE_PX: f32 = 16.0;
const TICK_SECONDS: f32 = 1.0 / 60.0;
const PICK_POWER: i32 = 40;
const REACH_TILES: f32 = 12.0;

struct Args {
	world: String,
	ppm: Option<String>,
	player: Option<(f32, f32)>,
	assets: String,
}

fn parse_args() -> Result<Args, String> {
	let args: Vec<String> = env::args().skip(1).collect();
	let mut world = None;
	let mut ppm = None;
	let mut player = None;
	let mut assets = "assets/images".to_string();
	let mut i = 0;
	while i < args.len() {
		match args[i].as_str() {
			"--ppm" => {
				i += 1;
				ppm = Some(args.get(i).ok_or("--ppm needs a path")?.clone());
			}
			"--assets" => {
				i += 1;
				assets = args.get(i).ok_or("--assets needs a directory")?.clone();
			}
			"--player" => {
				i += 1;
				let value = args.get(i).ok_or("--player needs x,y")?;
				let (x, y) = value.split_once(',').ok_or("--player needs x,y")?;
				player = Some((
					x.trim().parse().map_err(|_| "bad player x")?,
					y.trim().parse().map_err(|_| "bad player y")?,
				));
			}
			value if value.starts_with("--") => return Err(format!("unknown flag {value}")),
			value => {
				if world.is_some() {
					return Err("more than one world path".into());
				}
				world = Some(value.to_string());
			}
		}
		i += 1;
	}

	Ok(Args {
		world: world.ok_or("usage: terraria-view <world.trtl> [--ppm out.ppm] [--player x,y] [--assets dir]")?,
		ppm,
		player,
		assets,
	})
}

fn load(path: &str) -> Result<TileGrid, String> {
	let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
	TileGrid::from_trtl(&bytes).map_err(|e| format!("{path}: {e}"))
}

/// Lazily loaded local textures. Missing files fall back to the palette.
#[derive(Default)]
struct TileTextures {
	dir: PathBuf,
	tiles: HashMap<u16, Sheet>,
	walls: HashMap<u16, Sheet>,
}

struct Sheet {
	image: Image,
	x: i32,
	y: i32,
}

impl Sheet {
	fn load(path: PathBuf, size: i32, stride: i32) -> Option<Self> {
		let image = fs::read(path)
			.ok()
			.and_then(|bytes| Image::from_file_with_format(&bytes, None).ok())?;
		if image.width < size as u16 || image.height < size as u16 {
			return None;
		}
		let (x, y) = best_frame(&image, size, stride);
		Some(Self { image, x, y })
	}
}

/// Picks the frame with the most opaque pixels; frame 0 is often an edge
/// variant with transparent borders.
fn best_frame(image: &Image, size: i32, stride: i32) -> (i32, i32) {
	let cols = image.width as i32 / stride;
	let rows = image.height as i32 / stride;
	let mut best = (0, 0);
	let mut best_pixels = -1;
	for row in 0..rows {
		for col in 0..cols {
			let mut opaque = 0;
			for y in 0..size {
				for x in 0..size {
					let offset =
						(((row * stride + y) as usize * image.width as usize)
							+ (col * stride + x) as usize)
							* 4;
					if image.bytes.get(offset + 3).is_some_and(|alpha| *alpha > 0) {
						opaque += 1;
					}
				}
			}
			if opaque > best_pixels {
				best_pixels = opaque;
				best = (col * stride, row * stride);
			}
		}
	}
	best
}

impl TileTextures {
	fn new(dir: String) -> Self {
		Self {
			dir: PathBuf::from(dir),
			..Default::default()
		}
	}

	fn sheet(&mut self, wall: bool, id: u16, size: i32, stride: i32) -> Option<&Sheet> {
		let cache = if wall { &mut self.walls } else { &mut self.tiles };
		if !cache.contains_key(&id) {
			let name = if wall {
				format!("Wall_{id}.png")
			} else {
				format!("Tiles_{id}.png")
			};
			let sheet = Sheet::load(self.dir.join(name), size, stride);
			if let Some(sheet) = sheet {
				cache.insert(id, sheet);
			} else {
				return None;
			}
		}
		cache.get(&id)
	}

	fn tile_pixel(&mut self, id: u16, x: i32, y: i32) -> Option<[u8; 4]> {
		let sheet = self.sheet(false, id, 16, 18)?;
		pixel_at(&sheet.image, sheet.x + x.clamp(0, 15), sheet.y + y.clamp(0, 15))
	}

	fn wall_pixel(&mut self, id: u16, x: i32, y: i32) -> Option<[u8; 4]> {
		let sheet = self.sheet(true, id, 32, 36)?;
		pixel_at(
			&sheet.image,
			sheet.x + (x * 2).clamp(0, 31),
			sheet.y + (y * 2).clamp(0, 31),
		)
	}
}

fn pixel_at(image: &Image, x: i32, y: i32) -> Option<[u8; 4]> {
	let offset = ((y as usize * image.width as usize) + x as usize) * 4;
	let bytes = image.bytes.get(offset..offset + 4)?;
	Some([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn tint_liquid(color: &mut [u8; 4], liquid: u8) {
	if liquid == 0 {
		return;
	}
	let level = f32::from(liquid) / 255.0;
	let water = [56, 112, 220];
	for channel in 0..3 {
		color[channel] =
			(color[channel] as f32 * (1.0 - level * 0.75) + water[channel] as f32 * level * 0.75)
				as u8;
	}
}

fn background_color(x: i32, y: i32) -> [u8; 4] {
	let n = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663);
	[
		(8 + (n & 7)) as u8,
		(10 + ((n >> 8) & 7)) as u8,
		(18 + ((n >> 16) & 7)) as u8,
		255,
	]
}

fn blend_under(top: [u8; 4], base: [u8; 4]) -> [u8; 4] {
	let alpha = f32::from(top[3]) / 255.0;
	let mut out = [0u8; 4];
	for channel in 0..3 {
		out[channel] = (f32::from(top[channel]) * alpha
			+ f32::from(base[channel]) * (1.0 - alpha)) as u8;
	}
	out[3] = 255;
	out
}

/// One world pixel: wall first, then the tile, then a liquid tint.
fn shade(world: &TileGrid, textures: &mut TileTextures, x: i32, y: i32) -> [u8; 4] {
	let Some(tile) = world.get(x, y) else {
		return background_color(x, y);
	};

	let background = background_color(x, y);
	let wall = if tile.wall != 0 {
		textures
			.wall_pixel(tile.wall, x & 15, y & 15)
			.map(|color| blend_under(color, background))
	} else {
		None
	};

	if tile.active {
		if let Some(mut color) = textures.tile_pixel(tile.tile_type, x & 15, y & 15) {
			color = blend_under(color, wall.unwrap_or(background));
			tint_liquid(&mut color, tile.liquid);
			return color;
		}
	} else if let Some(color) = wall {
		return color;
	}

	tile_color(tile, x, y)
}

/// Rough palette. The dump has no textures; this is for reading structure.
fn tile_color(tile: &Tile, x: i32, y: i32) -> [u8; 4] {
	let mut color = if tile.active {
		match tile.tile_type {
			0 => [121, 85, 58, 255],
			1 => [118, 118, 118, 255],
			2 => [74, 146, 62, 255],
			3 => [62, 121, 52, 255],
			4 => [198, 170, 74, 255],
			5 => [112, 92, 70, 255],
			6 => [86, 122, 70, 255],
			7 => [126, 106, 78, 255],
			8 => [108, 92, 70, 255],
			9 => [104, 104, 104, 255],
			30..=39 => [92, 132, 72, 255],
			53 => [219, 195, 123, 255],
			57 => [184, 146, 66, 255],
			58 => [196, 158, 74, 255],
			59 => [166, 128, 82, 255],
			60 => [152, 134, 94, 255],
			61 => [178, 126, 66, 255],
			116 => [190, 70, 40, 255],
			117 => [94, 72, 60, 255],
			other => {
				let n = (other as u32).wrapping_mul(2_654_435_761);
				[
					(90 + (n & 63)) as u8,
					(80 + ((n >> 8) & 63)) as u8,
					(70 + ((n >> 16) & 63)) as u8,
					255,
				]
			}
		}
	} else if tile.wall != 0 {
		match tile.wall {
			1 => [58, 58, 62, 255],
			2 => [76, 60, 48, 255],
			187 => [112, 88, 60, 255],
			other => {
				let n = (other as u32).wrapping_mul(2_246_822_519);
				[
					(38 + (n & 31)) as u8,
					(34 + ((n >> 8) & 31)) as u8,
					(32 + ((n >> 16) & 31)) as u8,
					255,
				]
			}
		}
	} else {
		let n = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663);
		[
			(8 + (n & 7)) as u8,
			(10 + ((n >> 8) & 7)) as u8,
			(18 + ((n >> 16) & 7)) as u8,
			255,
		]
	};

	if tile.liquid > 0 {
		let level = f32::from(tile.liquid) / 255.0;
		let water = [56, 112, 220];
		for channel in 0..3 {
			color[channel] =
				(color[channel] as f32 * (1.0 - level * 0.75) + water[channel] as f32 * level * 0.75)
					as u8;
		}
	}

	color
}

fn render_rgba(world: &TileGrid, textures: &mut TileTextures) -> Vec<u8> {
	let mut pixels = vec![0u8; world.width as usize * world.height as usize * 4];
	for y in 0..world.height {
		for x in 0..world.width {
			let color = shade(world, textures, x, y);
			// Image and PPM are row-major; the tile grid is x-major.
			let offset = (y as usize * world.width as usize + x as usize) * 4;
			pixels[offset..offset + 4].copy_from_slice(&color);
		}
	}
	pixels
}

fn region_rgba(
	world: &TileGrid,
	textures: &mut TileTextures,
	x0: i32,
	y0: i32,
	width: i32,
	height: i32,
) -> Vec<u8> {
	let mut pixels = vec![0u8; (width * height * 4) as usize];
	for row in 0..height {
		for column in 0..width {
			let x = x0 + column;
			let y = y0 + row;
			let color = shade(world, textures, x, y);
			let offset = ((row * width + column) * 4) as usize;
			pixels[offset..offset + 4].copy_from_slice(&color);
		}
	}
	pixels
}

fn upload_region(
	texture: &Texture2D,
	world: &TileGrid,
	textures: &mut TileTextures,
	x: i32,
	y: i32,
) {
	let x0 = (x - 3).max(0);
	let y0 = (y - 3).max(0);
	let x1 = (x + 4).min(world.width);
	let y1 = (y + 4).min(world.height);
	let width = x1 - x0;
	let height = y1 - y0;
	if width <= 0 || height <= 0 {
		return;
	}
	let image = Image {
		width: width as u16,
		height: height as u16,
		bytes: region_rgba(world, textures, x0, y0, width, height),
	};
	texture.update_part(&image, x0, y0, width, height);
}

fn write_ppm(path: &str, width: i32, height: i32, pixels: &[u8]) -> io::Result<()> {
	let mut file = fs::File::create(path)?;
	write!(file, "P6\n{width} {height}\n255\n")?;
	for pixel in pixels.chunks_exact(4) {
		file.write_all(&pixel[..3])?;
	}
	Ok(())
}

fn find_spawn(world: &TileGrid) -> TVec2 {
	let x = world.width / 2;
	for y in 0..world.height {
		if let Some(tile) = world.get(x, y) {
			if tile.active && tile_traits::is_solid(tile.tile_type) {
				return TVec2::new(
					(x * 16 + 8) as f32 - 10.0,
					(y * 16 - 42) as f32,
				);
			}
		}
	}
	TVec2::new((world.width * 8) as f32, 0.0)
}

fn clamp_view(world: &TileGrid, view: &mut Vec2, scale: f32) {
	let visible_w = screen_width() / scale;
	let visible_h = screen_height() / scale;
	let max_x = (world.width as f32 - visible_w).max(0.0);
	let max_y = (world.height as f32 - visible_h).max(0.0);
	view.x = if max_x == 0.0 {
		(world.width as f32 - visible_w) / 2.0
	} else {
		view.x.clamp(0.0, max_x)
	};
	view.y = if max_y == 0.0 {
		(world.height as f32 - visible_h) / 2.0
	} else {
		view.y.clamp(0.0, max_y)
	};
}

fn draw_player(game: &Game, view: Vec2, scale: f32) {
	let player = &game.player;
	let x = (player.position.x / TILE_PX - view.x) * scale;
	let y = (player.position.y / TILE_PX - view.y) * scale;
	let width = player.width as f32 / TILE_PX * scale;
	let height = player.height as f32 / TILE_PX * scale;
	draw_rectangle(x, y, width, height, Color::new(0.96, 0.55, 0.18, 1.0));
	let head = 10.0 / TILE_PX * scale;
	draw_rectangle(x, y, width, head, Color::new(0.95, 0.82, 0.58, 1.0));
	let eye_x = if player.direction >= 0 { x + width - 2.0 } else { x + 1.0 };
	draw_rectangle(eye_x, y + head * 0.35, 1.5, 1.5, BLACK);
	draw_rectangle_lines(x, y, width, height, 1.0, BLACK);
}

fn load_npc_image(assets: &str) -> Option<Image> {
	let bytes = fs::read(PathBuf::from(assets).join("NPC_1.png")).ok()?;
	Image::from_file_with_format(&bytes, None).ok()
}

/// Draws every active NPC. Blue Slime uses its real 32x26 sheet frame; the
/// remaining ported NPCs still fall back to colored boxes.
fn draw_npcs(game: &Game, view: Vec2, scale: f32, blue_slime: Option<&Texture2D>) {
	for npc in game.npc_world.npcs.iter().filter(|npc| npc.active) {
		let width = 24.0 / TILE_PX * scale;
		let height = 18.0 / TILE_PX * scale;
		let center_x = (npc.position.x + npc.width as f32 / 2.0) / TILE_PX;
		let center_y = (npc.position.y + npc.height as f32 / 2.0) / TILE_PX;
		let x = (center_x - view.x) * scale;
		let y = (center_y - view.y) * scale;

		if npc.npc_type == 1 {
			if let Some(texture) = blue_slime {
				let dest_w = 32.0 / TILE_PX * scale;
				let dest_h = 26.0 / TILE_PX * scale;
				draw_texture_ex(
					texture,
					x - dest_w / 2.0,
					y - dest_h / 2.0,
					WHITE,
					DrawTextureParams {
						dest_size: Some(vec2(dest_w, dest_h)),
						source: Some(Rect::new(0.0, 0.0, 32.0, 26.0)),
						flip_x: npc.direction < 0,
						..Default::default()
					},
				);
				continue;
			}
		}

		draw_rectangle(
			x - width / 2.0,
			y - height / 2.0,
			width,
			height,
			Color::new(0.22, 0.42, 0.92, 1.0),
		);
		let eye_x = if npc.direction >= 0 { x + width / 2.0 - 4.0 } else { x - width / 2.0 + 1.0 };
		let eye_y = y - height / 2.0 + height * 0.3;
		draw_rectangle(eye_x, eye_y, 3.0, 3.0, WHITE);
		draw_rectangle(eye_x + 1.0, eye_y + 1.0, 1.5, 1.5, BLACK);
	}
}

async fn run(
	mut game: Game,
	spawn: TVec2,
	mut textures: TileTextures,
	npc_image: Option<Image>,
) {
	let npc_texture = npc_image.map(|image| Texture2D::from_image(&image));
	let image = Image {
		width: game.tiles().width as u16,
		height: game.tiles().height as u16,
		bytes: render_rgba(game.tiles(), &mut textures),
	};
	let texture = Texture2D::from_image(&image);
	texture.set_filter(FilterMode::Nearest);

	let mut scale = 6.0_f32;
	let mut view = vec2(
		game.player_center().x / TILE_PX - screen_width() / (2.0 * scale),
		game.player_center().y / TILE_PX - screen_height() / (2.0 * scale),
	);
	clamp_view(game.tiles(), &mut view, scale);
	let mut accumulator = 0.0_f32;
	let mut action_cooldown = 0.0_f32;
	let mut previous_jump = false;

	loop {
		let dt = get_frame_time().min(0.25);
		if is_key_pressed(KeyCode::Escape) {
			break;
		}
		if is_key_pressed(KeyCode::R) {
			game.player.position = spawn;
			game.player.velocity = TVec2::new(0.0, 0.0);
		}

		let jump = is_key_down(KeyCode::Space)
			|| is_key_down(KeyCode::W)
			|| is_key_down(KeyCode::Up);
		let input = Input {
			left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
			right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
			jump,
			up: is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
			down: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
			release_jump: !previous_jump,
		};

		accumulator += dt;
		let mut steps = 0;
		let mut step_input = input;
		while accumulator >= TICK_SECONDS && steps < 8 {
			game.step(step_input);
			step_input.release_jump = false;
			accumulator -= TICK_SECONDS;
			steps += 1;
		}
		previous_jump = jump;

		// Keep the body inside the horizontal bounds and recover from a fall.
		game.player.position.x = game
			.player
			.position
			.x
			.clamp(0.0, (game.tiles().width * 16 - game.player.width) as f32);
		if game.player.position.y > (game.tiles().height * 16 + 200) as f32 {
			game.player.position = spawn;
			game.player.velocity = TVec2::new(0.0, 0.0);
		}

		let (mouse_x, mouse_y) = mouse_position();
		let cursor_x = (view.x + mouse_x / scale).floor() as i32;
		let cursor_y = (view.y + mouse_y / scale).floor() as i32;
		let center = game.player_center();
		let dx = (cursor_x as f32 * 16.0 + 8.0) - center.x;
		let dy = (cursor_y as f32 * 16.0 + 8.0) - center.y;
		let reachable = dx.hypot(dy) <= REACH_TILES * 16.0;

		action_cooldown -= dt;
		if action_cooldown <= 0.0 && reachable {
			let left = is_mouse_button_down(MouseButton::Left);
			let right = is_mouse_button_down(MouseButton::Right);
			if left {
				game.mine(cursor_x, cursor_y, PICK_POWER);
				upload_region(&texture, game.tiles(), &mut textures, cursor_x, cursor_y);
				action_cooldown = 0.12;
			} else if right {
				if game.place(cursor_x, cursor_y, 0) {
					upload_region(&texture, game.tiles(), &mut textures, cursor_x, cursor_y);
				}
				action_cooldown = 0.12;
			}
		}

		let (_, wheel) = mouse_wheel();
		if wheel != 0.0 {
			scale = (scale * if wheel > 0.0 { 1.15 } else { 0.87 }).clamp(1.0, 24.0);
		}

		let target_view = vec2(
			center.x / TILE_PX - screen_width() / (2.0 * scale),
			center.y / TILE_PX - screen_height() / (2.0 * scale),
		);
		let follow = 1.0 - (-12.0 * dt).exp();
		view += (target_view - view) * follow;
		clamp_view(game.tiles(), &mut view, scale);

		clear_background(Color::new(0.02, 0.02, 0.04, 1.0));
		draw_texture_ex(
			&texture,
			-view.x * scale,
			-view.y * scale,
			WHITE,
			DrawTextureParams {
				dest_size: Some(vec2(
					game.tiles().width as f32 * scale,
					game.tiles().height as f32 * scale,
				)),
				..Default::default()
			},
		);
		draw_npcs(&game, view, scale, npc_texture.as_ref());
		draw_player(&game, view, scale);

		let hover = game
			.tiles()
			.get(cursor_x, cursor_y)
			.map(|tile| {
				format!(
					"tile {} wall {} liquid {} active {}",
					tile.tile_type, tile.wall, tile.liquid, tile.active
				)
			})
			.unwrap_or_else(|| "outside world".to_string());
		let active_npcs = game
			.npc_world
			.npcs
			.iter()
			.filter(|npc| npc.active)
			.count();

		draw_rectangle(0.0, 0.0, screen_width(), 92.0, Color::new(0.0, 0.0, 0.0, 0.68));
		draw_text("rusty-terraria runtime", 12.0, 24.0, 22.0, WHITE);
		draw_text(
			&format!(
				"tick {}  pos {:.1},{:.1}  vel {:.2},{:.2}  zoom {:.1}  npcs {}  fps {}",
				game.ticks(),
				game.player.position.x,
				game.player.position.y,
				game.player.velocity.x,
				game.player.velocity.y,
				scale,
				active_npcs,
				get_fps()
			),
			12.0,
			47.0,
			18.0,
			LIGHTGRAY,
		);
		draw_text(
			&format!(
				"{cursor_x},{cursor_y}  {hover}  reach {}",
				if reachable { "yes" } else { "no" }
			),
			12.0,
			68.0,
			16.0,
			GRAY,
		);
		draw_text(
			"A/D or arrows move, Space/W jump, left-click mine, right-click place dirt, R respawn, Esc quit",
			12.0,
			87.0,
			16.0,
			GRAY,
		);

		next_frame().await;
	}
}

fn main() {
	let args = match parse_args() {
		Ok(args) => args,
		Err(message) => {
			eprintln!("{message}");
			std::process::exit(2);
		}
	};
	let world = match load(&args.world) {
		Ok(world) => world,
		Err(message) => {
			eprintln!("{message}");
			std::process::exit(1);
		}
	};

	if let Some(path) = args.ppm {
		let mut textures = TileTextures::new(args.assets.clone());
		let pixels = render_rgba(&world, &mut textures);
		if let Err(error) = write_ppm(&path, world.width, world.height, &pixels) {
			eprintln!("{path}: {error}");
			std::process::exit(1);
		}
		println!("wrote {path} ({}x{})", world.width, world.height);
		return;
	}

	let spawn = args
		.player
		.map(|(x, y)| TVec2::new(x, y))
		.unwrap_or_else(|| find_spawn(&world));
	let game = Game::new(world, PlayerBody::new(spawn, TVec2::new(0.0, 0.0)));

	let mut conf = Conf::default();
	conf.window_title = "rusty-terraria runtime".to_string();
	conf.window_width = 1280;
	conf.window_height = 720;
	conf.high_dpi = true;
	let npc_image = load_npc_image(&args.assets);
	let textures = TileTextures::new(args.assets.clone());
	macroquad::Window::from_config(conf, run(game, spawn, textures, npc_image));
}
