//! Bit-exact port of `Terraria.Utilities.UnifiedRandom`.
//!
//! The C# parameterless constructor seeds from `Environment.TickCount`; the
//! port deliberately has no such constructor. Every instance starts from an
//! explicit seed supplied by the recorder.

const MBIG: i32 = i32::MAX;
const MSEED: i32 = 161803398;

#[derive(Clone, Debug)]
pub struct UnifiedRandom {
	inext: u32,
	seed_array: [i32; 56],
}

impl UnifiedRandom {
	pub fn new(seed: i32) -> Self {
		let mut random = Self {
			inext: 0,
			seed_array: [0; 56],
		};
		random.set_seed(seed);
		random
	}

	/// Returns the cursor and seed array for the oracle RNG-state sidecar.
	#[must_use]
	pub fn state(&self) -> (u32, [i32; 56]) {
		(self.inext, self.seed_array)
	}

	/// Restores the generator from a dump's `inext` and `SeedArray`.
	#[must_use]
	pub fn from_state(inext: u64, seed_array: [i32; 56]) -> Self {
		Self {
			inext: inext as u32,
			seed_array,
		}
	}

	/// Returns `(inext, SeedArray)` for replay fixtures.
	#[must_use]
	pub fn state(&self) -> (u32, [i32; 56]) {
		(self.inext, self.seed_array)
	}

	/// Reseeds in place, matching `SetSeed` including the `int.MinValue` case.
	pub fn set_seed(&mut self, seed: i32) {
		self.seed_array = [0; 56];

		let num = if seed == i32::MIN { i32::MAX } else { seed.abs() };
		let mut num2 = MSEED.wrapping_sub(num);
		self.seed_array[55] = num2;
		let mut num3 = 1;

		for j in 1..55 {
			let num4 = (21 * j) % 55;
			self.seed_array[num4 as usize] = num3;
			num3 = num2.wrapping_sub(num3);
			if num3 < 0 {
				num3 = num3.wrapping_add(MBIG);
			}
			num2 = self.seed_array[num4 as usize];
		}

		for _ in 1..5 {
			for l in 1..56 {
				self.seed_array[l] = self.seed_array[l]
					.wrapping_sub(self.seed_array[1 + (l + 30) % 55]);
				if self.seed_array[l] < 0 {
					self.seed_array[l] = self.seed_array[l].wrapping_add(MBIG);
				}
			}
		}

		self.inext = 0;
	}

	fn internal_sample(&mut self) -> i32 {
		let mut num = self.inext.wrapping_add(1);
		if num > 55 {
			num = 1;
		}
		let mut num2 = num + 21;
		if num2 > 55 {
			num2 -= 55;
		}

		let mut num3 = self.seed_array[num as usize].wrapping_sub(self.seed_array[num2 as usize]);
		if num3 == i32::MAX {
			num3 -= 1;
		}
		num3 = num3.wrapping_add((num3 >> 31) & 0x7FFF_FFFF);
		self.seed_array[num as usize] = num3;
		self.inext = num;
		num3
	}

	/// Returns the next value without advancing, matching `Peek`.
	pub fn peek(&self) -> i32 {
		let mut num = self.inext.wrapping_add(1);
		if num > 55 {
			num = 1;
		}
		let mut num2 = num + 21;
		if num2 > 55 {
			num2 -= 55;
		}
		self.seed_array[num as usize].wrapping_sub(self.seed_array[num2 as usize])
	}

	fn sample(&mut self) -> f64 {
		f64::from(self.internal_sample()) * 4.656612875245797e-10
	}

	fn get_sample_for_large_range(&mut self) -> f64 {
		let mut num = self.internal_sample();
		if self.internal_sample() % 2 == 0 {
			num = num.wrapping_neg();
		}
		(f64::from(num) + 2147483646.0) / 4294967293.0
	}

	/// Matches `Next()`.
	pub fn next(&mut self) -> i32 {
		self.internal_sample()
	}

	/// Matches `Next(int maxValue)`.
	pub fn next_below(&mut self, max_value: i32) -> i32 {
		assert!(max_value >= 0, "maxValue must be positive.");
		(self.sample() * f64::from(max_value)) as i32
	}

	/// Matches `Next(int minValue, int maxValue)`.
	pub fn next_range(&mut self, min_value: i32, max_value: i32) -> i32 {
		assert!(
			min_value <= max_value,
			"minValue must be less than maxValue"
		);
		let num = i64::from(max_value) - i64::from(min_value);
		if num <= i64::from(i32::MAX) {
			(self.sample() * num as f64) as i32 + min_value
		} else {
			let value = (self.get_sample_for_large_range() * num as f64) as i64;
			(value + i64::from(min_value)) as i32
		}
	}

	/// Matches `NextDouble()`.
	pub fn next_double(&mut self) -> f64 {
		self.sample()
	}

	/// Matches `NextBytes(byte[])`.
	pub fn next_bytes(&mut self, buffer: &mut [u8]) {
		for byte in buffer {
			*byte = (self.internal_sample() % 256) as u8;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::UnifiedRandom;

	fn assert_next(seed: i32, expected: &[i32]) {
		let mut random = UnifiedRandom::new(seed);
		for &value in expected {
			assert_eq!(random.next(), value, "seed {seed}");
		}
	}

	fn assert_below(seed: i32, max: i32, expected: &[i32]) {
		let mut random = UnifiedRandom::new(seed);
		for &value in expected {
			assert_eq!(random.next_below(max), value, "seed {seed} max {max}");
		}
	}

	fn assert_range(seed: i32, min: i32, max: i32, expected: &[i32]) {
		let mut random = UnifiedRandom::new(seed);
		for &value in expected {
			assert_eq!(random.next_range(min, max), value, "seed {seed}");
		}
	}

	fn assert_large(seed: i32, expected: &[i32]) {
		let mut random = UnifiedRandom::new(seed);
		for &value in expected {
			assert_eq!(
				random.next_range(i32::MIN, i32::MAX),
				value,
				"seed {seed}"
			);
		}
	}

	fn assert_doubles(seed: i32, expected: &[f64]) {
		let mut random = UnifiedRandom::new(seed);
		for &value in expected {
			assert_eq!(random.next_double(), value, "seed {seed}");
		}
	}

	fn assert_bytes(seed: i32, expected: &[u8]) {
		let mut random = UnifiedRandom::new(seed);
		let mut buffer = [0u8; 8];
		random.next_bytes(&mut buffer);
		assert_eq!(&buffer, expected, "seed {seed}");
	}

	fn assert_peek(seed: i32, first: i32, next: i32, second: i32) {
		let mut random = UnifiedRandom::new(seed);
		assert_eq!(random.peek(), first, "seed {seed}");
		assert_eq!(random.next(), next, "seed {seed}");
		assert_eq!(random.peek(), second, "seed {seed}");
	}

	#[test]
	fn matches_csharp_seed_0() {
		assert_next(
			0,
			&[
				1559595546, 1755192844, 1649316166, 1198642031, 442452829, 1200195957, 1945678308,
				949569752, 2099272109, 587775847,
			],
		);
		assert_below(0, 100, &[72, 81, 76, 55, 20, 55, 90, 44, 97, 27]);
		assert_range(0, -10, 10, &[4, 6, 5, 1, -6, 1]);
		assert_large(0, &[-1559595548, 1649316165, 442452828, -1945678310]);
		assert_doubles(
			0,
			&[
				0.72624326996795985,
				0.81732535959096875,
				0.76802268939466345,
				0.5581611914365372,
				0.2060331540210327,
			],
		);
		assert_bytes(0, &[0x1A, 0x0C, 0x46, 0x6F, 0x5D, 0x75, 0xE4, 0xD8]);
		assert_peek(0, -587888101, 1559595546, -392290803);
	}

	#[test]
	fn matches_csharp_seed_42() {
		assert_next(
			42,
			&[
				1434747710, 302596119, 269548474, 1122627734, 361709742, 563913476, 1555655117,
				1101493307, 372913049, 1634773126,
			],
		);
		assert_below(42, 100, &[66, 14, 12, 52, 16, 26, 72, 51, 17, 76]);
		assert_range(42, -10, 10, &[3, -8, -8, 0, -7, -5]);
		assert_large(42, &[1434747709, -269548476, -361709744, 1555655116]);
		assert_doubles(
			42,
			&[
				0.66810646591154232,
				0.14090729837348093,
				0.12551828945312568,
				0.52276427602524134,
				0.16843422416990353,
			],
		);
		assert_bytes(42, &[0x3E, 0x17, 0xBA, 0x96, 0xAE, 0x04, 0xCD, 0x3B]);
		assert_peek(42, -712735937, 1434747710, -1844887528);
	}

	#[test]
	fn matches_csharp_seed_min() {
		assert_next(
			i32::MIN,
			&[
				1559595546, 1755192844, 1649316172, 1198642031, 442452829, 1200195955, 1945678308,
				949569752, 2099272109, 587775835,
			],
		);
		assert_below(
			i32::MIN,
			100,
			&[72, 81, 76, 55, 20, 55, 90, 44, 97, 27],
		);
		assert_range(i32::MIN, -10, 10, &[4, 6, 5, 1, -6, 1]);
		assert_large(
			i32::MIN,
			&[-1559595548, 1649316171, 442452828, -1945678310],
		);
		assert_doubles(
			i32::MIN,
			&[
				0.72624326996795985,
				0.81732535959096875,
				0.76802269218863117,
				0.5581611914365372,
				0.2060331540210327,
			],
		);
		assert_bytes(
			i32::MIN,
			&[0x1A, 0x0C, 0x4C, 0x6F, 0x5D, 0x73, 0xE4, 0xD8],
		);
		assert_peek(i32::MIN, -587888101, 1559595546, -392290803);
	}

	#[test]
	fn reseeding_restarts_the_sequence() {
		let mut random = UnifiedRandom::new(0);
		let first: Vec<i32> = (0..10).map(|_| random.next()).collect();
		random.set_seed(0);
		let second: Vec<i32> = (0..10).map(|_| random.next()).collect();
		assert_eq!(first, second);
	}

	#[test]
	fn negative_seed_matches_positive_seed() {
		let mut negative = UnifiedRandom::new(-1);
		let mut positive = UnifiedRandom::new(1);
		for _ in 0..10 {
			assert_eq!(negative.next(), positive.next());
		}
	}

	#[test]
	fn state_roundtrip_resumes_the_sequence() {
		let mut original = UnifiedRandom::new(42);
		for _ in 0..10 {
			original.next();
		}
		let (inext, seed_array) = original.state();
		let mut restored = UnifiedRandom::from_state(u64::from(inext), seed_array);
		for _ in 0..10 {
			assert_eq!(original.next(), restored.next());
		}
	}
}
