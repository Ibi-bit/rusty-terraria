//! Minimal debug viewer: draws a TRTL snapshot as colored tiles.
//!
//! This is a map, not a game client. It exists so worldgen and collisions can be
//! inspected without the C# oracle.

use std::env;
use std::fs;
use std::io::{self, Write};

use macroquad::prelude::*;
use terraria::world::{Tile, TileGrid};

const TILE_PX: f32 = 16.0;

struct Args {
	world: String,
	ppm: Option<String>,
	player: Option<(f32, f32)>,
}

fn parse_args() -> Result<Args, String> {
	let args: Vec<String> = env::args().skip(1).collect();
	let mut world = None;
	let mut ppm = None;
	let mut player = None;
	let mut i = 0;
	while i < args.len() {
		match args[i].as_str() {
			"--ppm" => {
				i += 1;
				ppm = Some(args.get(i).ok_or("--ppm needs a path")?.clone());
			}
			"--player" => {
				i += 1;
				let value = args.get(i).ok_or("--player needs x,y")?;
				let (x, y) = value
					.split_once(',')
					.ok_or("--player needs x,y")?;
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
		world: world.ok_or("usage: terraria-view <world.trtl> [--ppm out.ppm] [--player x,y]")?,
		ppm,
		player,
	})
}

fn load(path: &str) -> Result<TileGrid, String> {
	let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
	TileGrid::from_trtl(&bytes).map_err(|e| format!("{path}: {e}"))
}

/// Rough palette. The dump has no textures; this is for reading structure.
fn tile_color(tile: &Tile, x: i32, y: i32) -> [u8; 4] {
	let mut color = if tile.active {
		match tile.tile_type {
			0 => [121, 85, 58, 255],   // dirt
			1 => [118, 118, 118, 255], // stone
			2 => [74, 146, 62, 255],   // grass
			3 => [62, 121, 52, 255],   // plants
			4 => [198, 170, 74, 255],  // torch
			5 => [112, 92, 70, 255],   // tree
			6 => [86, 122, 70, 255],   // iron ore
			7 => [126, 106, 78, 255],  // copper
			8 => [108, 92, 70, 255],   // gold
			9 => [104, 104, 104, 255], // silver
			30..=39 => [92, 132, 72, 255],
			53 => [219, 195, 123, 255], // sand
			57 => [184, 146, 66, 255],
			58 => [196, 158, 74, 255],
			59 => [166, 128, 82, 255],
			60 => [152, 134, 94, 255],
			61 => [178, 126, 66, 255],
			116 => [190, 70, 40, 255], // hellstone
			117 => [94, 72, 60, 255],  // ash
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
		// Unlit background. Deep rock is dark; caves read as holes.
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

fn render_rgba(world: &TileGrid) -> Vec<u8> {
	let mut pixels = vec![0u8; world.width as usize * world.height as usize * 4];
	for x in 0..world.width {
		for y in 0..world.height {
			if let Some(tile) = world.get(x, y) {
				let color = tile_color(tile, x, y);
				let offset = (x as usize * world.height as usize + y as usize) * 4;
				pixels[offset..offset + 4].copy_from_slice(&color);
			}
		}
	}
	pixels
}

fn write_ppm(path: &str, width: i32, height: i32, pixels: &[u8]) -> io::Result<()> {
	let mut file = fs::File::create(path)?;
	write!(file, "P6\n{width} {height}\n255\n")?;
	for pixel in pixels.chunks_exact(4) {
		file.write_all(&pixel[..3])?;
	}
	Ok(())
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

async fn run(world: TileGrid, player: Option<(f32, f32)>) {
	let pixels = render_rgba(&world);
	let image = Image {
		width: world.width as u16,
		height: world.height as u16,
		bytes: pixels,
	};
	let texture = Texture2D::from_image(&image);
	texture.set_filter(FilterMode::Nearest);

	let player_tile = player.map(|(x, y)| (x / TILE_PX, y / TILE_PX));
	let start = player_tile.unwrap_or((world.width as f32 / 2.0, world.height as f32 / 2.0));
	let mut scale = 6.0_f32;
	let mut view = vec2(
		start.0 - screen_width() / (2.0 * scale),
		start.1 - screen_height() / (2.0 * scale),
	);
	let mut last_mouse = mouse_position();
	clamp_view(&world, &mut view, scale);

	loop {
		let dt = get_frame_time().min(0.1);
		if is_key_pressed(KeyCode::Escape) {
			break;
		}

		let pan = 420.0 * dt / scale;
		if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
			view.x -= pan;
		}
		if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
			view.x += pan;
		}
		if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
			view.y -= pan;
		}
		if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
			view.y += pan;
		}

		let mouse = mouse_position();
		if is_mouse_button_down(MouseButton::Left) {
			view.x -= (mouse.0 - last_mouse.0) / scale;
			view.y -= (mouse.1 - last_mouse.1) / scale;
		}
		last_mouse = mouse;

		let (_, wheel) = mouse_wheel();
		if wheel != 0.0 && mouse.0 >= 0.0 && mouse.1 >= 0.0 {
			let world_x = view.x + mouse.0 / scale;
			let world_y = view.y + mouse.1 / scale;
			let factor = if wheel > 0.0 { 1.25 } else { 0.8 };
			scale = (scale * factor).clamp(1.0, 32.0);
			view.x = world_x - mouse.0 / scale;
			view.y = world_y - mouse.1 / scale;
		}

		if is_key_pressed(KeyCode::R) {
			scale = 6.0;
			view = vec2(
				start.0 - screen_width() / (2.0 * scale),
				start.1 - screen_height() / (2.0 * scale),
			);
		}

		clamp_view(&world, &mut view, scale);
		clear_background(Color::new(0.02, 0.02, 0.04, 1.0));
		draw_texture_ex(
			&texture,
			-view.x * scale,
			-view.y * scale,
			WHITE,
			DrawTextureParams {
				dest_size: Some(vec2(
					world.width as f32 * scale,
					world.height as f32 * scale,
				)),
				..Default::default()
			},
		);

		if let Some((px, py)) = player {
			let sx = (px / TILE_PX - view.x) * scale;
			let sy = (py / TILE_PX - view.y) * scale;
			draw_circle(sx, sy, (scale * 0.8).max(4.0), YELLOW);
			draw_circle_lines(sx, sy, (scale * 0.8).max(4.0), 1.5, BLACK);
		}

		let cursor_tile = (
			(view.x + mouse.0 / scale).floor() as i32,
			(view.y + mouse.1 / scale).floor() as i32,
		);
		let hover = world
			.get(cursor_tile.0, cursor_tile.1)
			.map(|tile| {
				format!(
					"tile {} wall {} liquid {} active {}",
					tile.tile_type, tile.wall, tile.liquid, tile.active
				)
			})
			.unwrap_or_else(|| "outside world".to_string());

		draw_rectangle(0.0, 0.0, screen_width(), 76.0, Color::new(0.0, 0.0, 0.0, 0.65));
		draw_text("rusty-terraria debug map", 12.0, 24.0, 22.0, WHITE);
		draw_text(
			&format!(
				"{}x{}  zoom {:.1}px/tile  view {:.0},{:.0}  {}  {}",
				world.width,
				world.height,
				scale,
				view.x,
				view.y,
				cursor_tile.0,
				cursor_tile.1
			),
			12.0,
			47.0,
			18.0,
			LIGHTGRAY,
		);
		draw_text(
			&format!("{hover}   |   WASD/arrows pan, wheel zoom, drag pan, R reset, Esc quit"),
			12.0,
			68.0,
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
	let player = args.player.or(Some((33_520.0, 3_926.0)));

	if let Some(path) = args.ppm {
		let pixels = render_rgba(&world);
		if let Err(error) = write_ppm(&path, world.width, world.height, &pixels) {
			eprintln!("{path}: {error}");
			std::process::exit(1);
		}
		println!("wrote {path} ({}x{})", world.width, world.height);
		return;
	}

	let mut conf = Conf::default();
	conf.window_title = "rusty-terraria debug map".to_string();
	conf.window_width = 1280;
	conf.window_height = 720;
	conf.high_dpi = true;
	macroquad::Window::from_config(conf, run(world, player));
}
