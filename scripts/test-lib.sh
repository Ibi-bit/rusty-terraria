#!/usr/bin/env bash
# Host-independent checks for Steam discovery. Runs on Linux, macOS, Windows Git Bash.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
source "$root/scripts/lib.sh"

fail() {
	echo "FAIL: $*" >&2
	exit 1
}

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
unset TERRARIA_DIR

# Start from a Linux host so the fixture sequence is identical everywhere.
uname() { echo Linux; }

# Linux primary library.
primary="$home/.local/share/Steam/steamapps/common/Terraria"
mkdir -p "$primary"
touch "$primary/Terraria.exe"
got=$(HOME="$home" terraria_dir)
[ "$got" = "$primary" ] || fail "linux primary: $got"

# Secondary library from libraryfolders.vdf.
secondary="$home/games/steamapps/common/Terraria"
mkdir -p "$secondary"
touch "$secondary/Terraria.exe"
printf '"libraryfolders"\n{\n\t"1"\n\t{\n\t\t"path"\t\t"%s/games"\n\t}\n}\n' "$home" \
	>"$home/.local/share/Steam/steamapps/libraryfolders.vdf"
rm "$primary/Terraria.exe"
got=$(HOME="$home" terraria_dir)
[ "$got" = "$secondary" ] || fail "linux secondary library: $got"

# macOS app bundle.
mac="$home/Library/Application Support/Steam/steamapps/common/Terraria"
mkdir -p "$mac/Terraria.app/Contents/Resources"
touch "$mac/Terraria.app/Contents/Resources/Terraria.exe"
uname() { echo Darwin; }
got=$(HOME="$home" terraria_dir)
[ "$got" = "$mac/Terraria.app/Contents/Resources" ] || fail "macOS: $got"

# Windows Git Bash default library.
win="$home/win/Steam/steamapps/common/Terraria"
mkdir -p "$win"
touch "$win/Terraria.exe"
uname() { echo MINGW64_NT-10.0; }
printenv() {
	if [ "${1:-}" = "ProgramFiles(x86)" ]; then
		echo "$home/win"
	else
		command printenv "$@" || true
	fi
}
got=$(HOME="$home" terraria_dir)
[ "$got" = "$win" ] || fail "windows: $got"

echo "lib tests passed"
