#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
arch=$(uname -m)
case "$arch" in
  arm64|x86_64) ;;
  *) echo "暂不支持 $arch" >&2; exit 1 ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
test "$version" = "$(plutil -extract CFBundleShortVersionString raw Info.plist)"
cargo build --release --locked -j 4 --bin treeplay --example check "$@"
# font-kit 关闭后 GPUI 窗口不显示文字。
cargo tree --locked --offline -p gpui --depth 0 --prefix none -f '{f}' | grep -qw font-kit

tmp=$(mktemp -d "$CARGO_TARGET_DIR/treeplay.XXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
"$CARGO_TARGET_DIR/release/examples/check" "$PWD/tests/assets/样片.mp4"
bundle="$tmp/disk/TreePlay.app"
bin="$bundle/Contents/MacOS"
mkdir -p "$bin" "$bundle/Contents/Resources"
cp Info.plist "$bundle/Contents/Info.plist"
cp TreePlay.icns "$bundle/Contents/Resources/"
install -m 755 "$CARGO_TARGET_DIR/release/treeplay" "$bin/TreePlay"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict --verbose=2 "$bundle"
ln -s /Applications "$tmp/disk/Applications"
mkdir -p dist
output="dist/TreePlay-$version-macOS-$arch.dmg"
hdiutil create -ov -quiet -volname TreePlay -srcfolder "$tmp/disk" -format UDZO "$output"
hdiutil verify "$output"
# 替换上次构建结果，避免合并目录留下旧文件。
if [[ -e "$CARGO_TARGET_DIR/TreePlay.app" ]]; then
  mv "$CARGO_TARGET_DIR/TreePlay.app" "$tmp/previous.app"
fi
mv "$bundle" "$CARGO_TARGET_DIR/TreePlay.app"
echo "$output"
