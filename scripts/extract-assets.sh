#!/usr/bin/env bash
# Extract the textures from the local Terraria install into assets/images.
# Output is gitignored and stays on this machine.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

root=$(repo_root)
source "$root/versions.lock"
version=$XNBCLI_VERSION
platform=$(uname -s)
case "$platform" in
Linux)
	asset=xnbcli-linux.zip
	sha=16fde01138f6a4cce730a3fd7b7298a28f26b2d35cf9a41a98cb311de5cd9eaa
	exe=xnbcli
	tool=xnbcli-linux
	;;
Darwin)
	asset=xnbcli-macos.zip
	sha=f708e1ce5251cd83ebff33d2c25c55afd542977e8322ccf79bcbf952137a145f
	exe=xnbcli
	tool=xnbcli-macos
	;;
MINGW* | MSYS* | CYGWIN*)
	asset=xnbcli-windows-x64.zip
	sha=dc670b63a4ce9f65414f9dfafede675beae9bfe056ffce42103ee53b2a32b968
	exe=xnbcli.exe
	tool=xnbcli-windows
	;;
*)
	die "unsupported host $platform"
	;;
esac

tool_dir="$(oracle_root)/tools/$tool-$version"
bin="$tool_dir/$exe"
if [ ! -x "$bin" ]; then
	mkdir -p "$tool_dir"
	zip="$tool_dir/$asset"
	echo "downloading xnbcli $version for $platform"
	curl -fsSL -o "$zip" "https://github.com/LeonBlade/xnbcli/releases/download/v$version/$asset"
	[ "$(hash_file "$zip")" = "$sha" ] || die "xnbcli checksum mismatch"
	unzip -q -o "$zip" -d "$tool_dir"
	chmod +x "$bin"
fi
[ -x "$bin" ] || die "xnbcli did not install to $bin"

install=$(terraria_dir) || die "Terraria not found. Set TERRARIA_DIR."
out=${ASSETS_DIR:-$root/assets/images}
if [ "${1:-}" = "--force" ]; then
	rm -rf "$out"
fi
mkdir -p "$out"

if [ "$(find "$out" -name '*.png' 2>/dev/null | wc -l)" -lt 1000 ]; then
	echo "extracting $(find "$install/Content/Images" -name '*.xnb' | wc -l) textures; this takes a few minutes"
	"$bin" unpack "$install/Content/Images" "$out" --silent
	find "$out" -name '*.json' -delete
fi

python3 "$root/scripts/gen_asset_map.py" --images "$out"
echo "assets are local only; do not commit $out"
