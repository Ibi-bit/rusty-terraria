#!/usr/bin/env bash
# Apply the harness patch to the server decompile and build it.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
oracle=$(oracle_root)
source "$root/versions.lock"

install=$(terraria_dir) || die "Terraria not found. Set TERRARIA_DIR."
src="$oracle/src/TerrariaServer$TERRARIA_VERSION"
patchfile="$root/patches/0001-server-headless-oracle.patch"

[ -d "$src" ] || die "missing $src; run scripts/acquire-oracle.sh"
[ -f "$patchfile" ] || die "missing $patchfile"

if patch -p1 --dry-run -d "$src" <"$patchfile" >/dev/null 2>&1; then
	patch -p1 -s -d "$src" <"$patchfile"
elif ! patch -p1 -R --dry-run -d "$src" <"$patchfile" >/dev/null 2>&1; then
	die "patch does not apply cleanly to $src"
fi

dotnet=$(dotnet_bin)
[ -x "$dotnet" ] || die "dotnet not found"

echo "building $src"
TERRARIA_DIR="$install" "$dotnet" build "$src/TerrariaServer.csproj" -v q

exe="$src/bin/Debug/net40/TerrariaServer.exe"
[ -f "$exe" ] || die "build produced no $exe"
echo "oracle built: $exe"
