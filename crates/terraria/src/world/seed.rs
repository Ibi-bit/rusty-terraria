//! World seed handling from `Terraria.IO.WorldFileData`.

/// CRC-32 (IEEE) over the low byte of each UTF-16 code unit, matching
/// ReLogic's `Crc32.Calculate(string)`.
pub fn crc32(text: &str) -> u32 {
	let mut crc = u32::MAX;
	for unit in text.encode_utf16() {
		crc ^= u32::from(unit & 0xFF);
		for _ in 0..8 {
			crc = if crc & 1 != 0 {
				(crc >> 1) ^ 0xEDB8_8320
			} else {
				crc >> 1
			};
		}
	}
	!crc
}

/// Matches `WorldFileData.TranslateSeed`.
pub fn translate_seed(text: &str) -> i32 {
	match text.trim().parse::<i32>() {
		Ok(value) if value != i32::MIN => value.abs(),
		Ok(_) => i32::MAX,
		Err(_) => crc32(text) as i32,
	}
}

#[cfg(test)]
mod tests {
	use super::{crc32, translate_seed};

	#[test]
	fn matches_csharp_translate_seed() {
		let cases = [
			("oracle-1", 1144809147),
			("12345", 12345),
			("0", 0),
			("-1", 1),
			("-2147483648", 2147483647),
			("2147483648", -2056316095),
			("hello", 907060870),
			("pumpkinseason|oracle-1", -1298977438),
			("", 0),
		];
		for (text, expected) in cases {
			assert_eq!(translate_seed(text), expected, "{text}");
		}
	}

	#[test]
	fn crc_matches_csharp_for_non_ascii() {
		assert_eq!(crc32("é"), 198489425);
		assert_eq!(crc32("日本"), 1342732725);
		assert_eq!(crc32("😀"), 724654657);
	}
}
