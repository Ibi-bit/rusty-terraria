#!/usr/bin/env bash
# Shared helpers. Source from other scripts.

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

terraria_dir() {
	local candidate
	for candidate in "${TERRARIA_DIR:-}" \
		"$HOME/.local/share/Steam/steamapps/common/Terraria" \
		"$HOME/.steam/steam/steamapps/common/Terraria"; do
		if [ -n "$candidate" ] && [ -f "$candidate/Terraria.exe" ]; then
			echo "$candidate"
			return 0
		fi
	done
	return 1
}

dotnet_bin() {
	command -v dotnet || echo "$HOME/.dotnet/dotnet"
}
