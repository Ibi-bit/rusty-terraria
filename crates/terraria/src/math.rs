//! Shared math types. One `Vec2` for every simulation subsystem.

/// A two-dimensional `f32` vector, matching XNA's `Vector2` field layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
	pub x: f32,
	pub y: f32,
}

impl Vec2 {
	pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

	#[must_use]
	pub const fn new(x: f32, y: f32) -> Self {
		Self { x, y }
	}
}
