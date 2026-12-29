#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw Info.plist)
export MACOSX_DEPLOYMENT_TARGET
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
arch=$(uname -m)
case "$arch" in
  arm64|x86_64) ;;
  *) echo "暂不支持 $arch" >&2; exit 1 ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [[ -z "$version" || "$version" != "$(plutil -extract CFBundleShortVersionString raw Info.plist)" ]]; then
  echo "Cargo.toml 和 Info.plist 的版本号不一致" >&2
  exit 1
fi
cargo build --release --locked -j 4 --bin treeplay --example check "$@"
# font-kit 关闭后 GPUI 窗口不显示文字。
cargo tree --locked --offline -p gpui --depth 0 --prefix none -f '{f}' | grep -qw font-kit

release="$CARGO_TARGET_DIR/release"
"$release/examples/check" "$PWD/tests/assets/样片.mp4"

tmp=$(mktemp -d "$CARGO_TARGET_DIR/treeplay.XXXXXX")
app="$CARGO_TARGET_DIR/TreePlay.app"
cleanup() {
  if [[ -d "$tmp/previous.app" && ! -e "$app" ]]; then
    mv "$tmp/previous.app" "$app" || return 1
  fi
  rm -rf -- "$tmp"
}
trap cleanup EXIT
bundle="$tmp/disk/TreePlay.app"
bin="$bundle/Contents/MacOS"
mkdir -p "$bin" "$bundle/Contents/Resources"
cp Info.plist "$bundle/Contents/Info.plist"
cp TreePlay.icns "$bundle/Contents/Resources/"
install -m 755 "$release/treeplay" "$bin/TreePlay"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict --verbose=2 "$bundle"
ln -s /Applications "$tmp/disk/Applications"
mkdir -p dist
output="dist/TreePlay-$version-macOS-$arch.dmg"
# 镜像验证通过后再替换产物，打包失败时保留上次成功的构建。
hdiutil create -quiet -volname TreePlay -srcfolder "$tmp/disk" -format UDZO "$tmp/TreePlay.dmg"
hdiutil verify "$tmp/TreePlay.dmg"
mv -f "$tmp/TreePlay.dmg" "$output"
if [[ -e "$app" ]]; then
  mv "$app" "$tmp/previous.app"
fi
mv "$bundle" "$app"
echo "$output"
