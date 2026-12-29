#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
arch=$(uname -m)
case "$arch" in
  arm64) variant=arm64; hash=64a89d93cdd30b0e97131743e246373db82d6826ea882d265d46d74b136da2b7 ;;
  x86_64) variant=intel64; hash=1ef6c903e2dc026d4e58ddf7b2a9ed0eb6f8caf80a9a9f46f96490340b962707 ;;
  *) echo "暂不支持 $arch" >&2; exit 1 ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
test "$version" = "$(plutil -extract CFBundleShortVersionString raw Info.plist)"
cargo build --release --locked -j 4 --bin treeplay --example check "$@"
# font-kit 关闭后 GPUI 窗口不显示文字。
cargo tree --locked --offline -p gpui --depth 0 --prefix none -f '{f}' | grep -qw font-kit

tmp=$(mktemp -d "$CARGO_TARGET_DIR/treeplay.XXXXXX")
mounted=false
cleanup() {
  if $mounted; then hdiutil detach "$tmp/vlc" -quiet || return; fi
  rm -rf -- "$tmp"
}
trap cleanup EXIT
image="vlc-3.0.24-$variant.dmg"
archive="${VLC_DMG:-$CARGO_TARGET_DIR/$image}"
if [[ ! -f "$archive" ]]; then
  curl --fail --location --silent --show-error --retry 3 \
    "https://download.videolan.org/pub/videolan/vlc/3.0.24/macosx/$image" -o "$tmp/vlc.dmg"
  echo "$hash  $tmp/vlc.dmg" | shasum -a 256 -c -
  mv "$tmp/vlc.dmg" "$archive"
fi
echo "$hash  $archive" | shasum -a 256 -c -
mkdir "$tmp/vlc"
hdiutil attach -readonly -nobrowse -quiet -mountpoint "$tmp/vlc" "$archive"
mounted=true
bundle="$tmp/disk/TreePlay.app"
bin="$bundle/Contents/MacOS"
mkdir -p "$bin" "$bundle/Contents/Resources"
cp Info.plist "$bundle/Contents/Info.plist"
cp TreePlay.icns "$bundle/Contents/Resources/"
ditto packaging/licenses "$bundle/Contents/Resources/licenses"
bash packaging/mac-runtime.sh "$tmp/vlc/VLC.app/Contents/MacOS" "$bin"
install -m 755 "$CARGO_TARGET_DIR/release/treeplay" "$bin/TreePlay"
install -m 755 "$CARGO_TARGET_DIR/release/examples/check" "$bin/check"
# 索引为数据文件，连同插件放在资源目录，签名时一并校验。
mv "$bin/plugins" "$bundle/Contents/Resources/plugins"
"$bin/check" --build-cache
test -s "$bundle/Contents/Resources/plugins/plugins.dat"
"$bin/check" "$PWD/tests/assets/样片.mp4"
rm "$bin/check"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict --verbose=2 "$bundle"
ln -s /Applications "$tmp/disk/Applications"
mkdir -p dist
output="dist/TreePlay-$version-macOS-$arch.dmg"
hdiutil create -ov -quiet -volname TreePlay -srcfolder "$tmp/disk" -format UDZO "$output"
hdiutil verify "$output"
# 替换上次构建结果，避免合并目录留下已失效的插件。
if [[ -e "$CARGO_TARGET_DIR/TreePlay.app" ]]; then
  mv "$CARGO_TARGET_DIR/TreePlay.app" "$tmp/previous.app"
fi
mv "$bundle" "$CARGO_TARGET_DIR/TreePlay.app"
echo "$output"
