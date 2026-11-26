#!/usr/bin/env bash
# Shared helpers. Source from other scripts. Must run on Linux, macOS, and
# Windows Git Bash/MSYS.

repo_root() {
	cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd
}

oracle_root() {
	echo "${ORACLE_DIR:-$HOME/terraria-oracle}"
}

die() {
	echo "error: $*" >&2
	exit 1
}

dotnet_bin() {
	command -v dotnet || echo "$HOME/.dotnet/dotnet"
}

hash_file() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | cut -d' ' -f1
	elif command -v shasum >/dev/null 2>&1; then
		shasum -a 256 "$1" | cut -d' ' -f1
	else
		die "need sha256sum or shasum to hash $1"
	fi
}

steam_roots() {
	case "$(uname -s)" in
	Darwin)
		echo "$HOME/Library/Application Support/Steam"
		;;
	MINGW* | MSYS* | CYGWIN*)
		local pf86 pf
		pf86=$(printenv 'ProgramFiles(x86)' || true)
		pf=$(printenv 'ProgramFiles' || true)
		[ -n "$pf86" ] && echo "$pf86/Steam"
		[ -n "$pf" ] && echo "$pf/Steam"
		echo "C:/Program Files (x86)/Steam"
		;;
	*)
		echo "$HOME/.local/share/Steam"
		echo "$HOME/.steam/steam"
		echo "$HOME/.steam/debian-installation"
		;;
	esac
}

# Every plausible Terraria install directory, including secondary Steam
# libraries listed in libraryfolders.vdf and the appmanifest install dir.
terraria_candidates() {
	local root apps vdf library manifest install_dir
	while IFS= read -r root; do
		apps="$root/steamapps"
		[ -d "$apps" ] || continue

		echo "$apps/common/Terraria"

		vdf="$apps/libraryfolders.vdf"
		if [ -f "$vdf" ]; then
			while IFS= read -r library; do
				[ -d "$library/steamapps" ] && echo "$library/steamapps/common/Terraria"
			done < <(sed -n 's/.*"path"[[:space:]]*"\(.*\)".*/\1/p' "$vdf" | sed 's|\\\\|/|g')
		fi

		manifest="$apps/appmanifest_105600.acf"
		if [ -f "$manifest" ]; then
			install_dir=$(sed -n 's/.*"installdir"[[:space:]]*"\(.*\)".*/\1/p' "$manifest" | head -1)
			[ -n "$install_dir" ] && echo "$apps/common/$install_dir"
		fi
	done < <(steam_roots)
}

# Prints the directory containing Terraria.exe (or the macOS Resources dir).
terraria_dir() {
	local candidate
	if [ -n "${TERRARIA_DIR:-}" ]; then
		if [ -f "$TERRARIA_DIR/Terraria.exe" ]; then
			echo "$TERRARIA_DIR"
			return 0
		fi
		if [ -f "$TERRARIA_DIR/Terraria.app/Contents/Resources/Terraria.exe" ]; then
			echo "$TERRARIA_DIR/Terraria.app/Contents/Resources"
			return 0
		fi
		die "TERRARIA_DIR=$TERRARIA_DIR does not contain Terraria.exe"
	fi

	while IFS= read -r candidate; do
		if [ -f "$candidate/Terraria.exe" ]; then
			echo "$candidate"
			return 0
		fi
		if [ -f "$candidate/Terraria.app/Contents/Resources/Terraria.exe" ]; then
			echo "$candidate/Terraria.app/Contents/Resources"
			return 0
		fi
	done < <(terraria_candidates)

	return 1
}
