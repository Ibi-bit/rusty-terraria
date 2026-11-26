#!/usr/bin/env bash
# Decompile the local Terraria install into $ORACLE_DIR.
# Writes only outside the repository. Never run with the repo as ORACLE_DIR.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
oracle=$(oracle_root)
# shellcheck source=/dev/null
source "$root/versions.lock"

force=0
[ "${1:-}" = "--force" ] && force=1

install=$(terraria_dir) || die "Terraria not found. Set TERRARIA_DIR to the install directory."
if [ -f "$install/changelog.txt" ]; then
	found=$(sed -n '1s/^Version \([0-9.]*\).*/\1/p' "$install/changelog.txt")
	[ "$found" = "$TERRARIA_VERSION" ] ||
		die "found Terraria $found, pinned $TERRARIA_VERSION. Update versions.lock in its own commit."
fi

out="$oracle/src/TerrariaServer$TERRARIA_VERSION"
if [ -d "$out" ] && [ "$force" = 0 ]; then
	echo "oracle already at $out (use --force to rebuild)"
	exit 0
fi

dotnet=$(dotnet_bin)
[ -x "$dotnet" ] || die "dotnet not found"

ilspy="$oracle/tools/ilspycmd"
[ -f "$oracle/tools/ilspycmd.exe" ] && ilspy="$oracle/tools/ilspycmd.exe"
if ! "$ilspy" --version 2>/dev/null | grep -q "ilspycmd: $ILSPY_VERSION"; then
	mkdir -p "$oracle/tools"
	echo "installing ilspycmd $ILSPY_VERSION"
	"$dotnet" tool install --tool-path "$oracle/tools" ilspycmd --version "$ILSPY_VERSION"
	[ -f "$oracle/tools/ilspycmd.exe" ] && ilspy="$oracle/tools/ilspycmd.exe"
fi

mkdir -p "$oracle"
rm -rf "$out"

echo "decompiling $install/TerrariaServer.exe -> $out"
(
	cd "$install"
	"$ilspy" -p -o "$out" -r . -lv CSharp7_3 --no-dead-code TerrariaServer.exe
) 2>&1 | tee "$oracle/decompile.log"

files=$(find "$out" -name '*.cs' | wc -l)
[ "$files" -gt 1000 ] || die "decompile produced $files .cs files; see $oracle/decompile.log"
grep -q "AssemblyVersion(\"$TERRARIA_VERSION\")" "$out/Properties/AssemblyInfo.cs" ||
	die "decompiled assembly is not $TERRARIA_VERSION; check the install"

{
	echo "TERRARIA_VERSION=$TERRARIA_VERSION"
	echo "TERRARIA_SHA256=$(hash_file "$install/Terraria.exe")"
	echo "ILSPY_VERSION=$ILSPY_VERSION"
	echo "DECOMPILED_AT=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
} >"$oracle/oracle.env"

echo "oracle ready: $out ($files files)"
