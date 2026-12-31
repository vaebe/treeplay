# 构建与发布

[返回 TreePlay](../README.md)

使用稳定版 Rust 和仓库中的 `Cargo.lock`。以下命令在仓库根目录运行。

## macOS

需要 macOS 13 或更高版本、Xcode 和 Metal 编译器。先确认 `xcrun -sdk macosx metal --version` 可用。

```sh
cargo test --release --locked
./package.sh
open target/TreePlay.app
```

[打包脚本](../package.sh) 为当前 CPU 架构生成应用和 DMG。设置了 `CARGO_TARGET_DIR` 时，应用位于该目录下。

## Windows x64

准备 PowerShell 7、Rust 1.98 或更高版本的 `x86_64-pc-windows-msvc` 工具链、MSVC、包含 `fxc.exe` 和 `mt.exe` 的 Windows SDK 和 Inno Setup 6。

```powershell
./packaging/windows.ps1
```

构建完成后，运行 `dist/` 下的 `TreePlay-<版本号>-Windows-x64-Setup.exe`。[脚本](../packaging/windows.ps1) 会编译着色器，并从最终的 TreePlay.exe 读回清单，检查 TaskDialogIndirect 需要的 Common Controls v6 声明。GitHub Actions 还会运行单元测试并静默试装，检查主程序是否安装成功。

### 本地 Windows 预览包

[预览安装脚本](../packaging/preview.nsi) 使用 NSIS 3，安装在当前用户的 `%LOCALAPPDATA%\TreePlay-Preview`，独立于正式版。仅用于带外置着色器的测试构建。交叉编译时，`build.rs` 用 Zig 的资源编译器将应用图标和清单一起链接，环境变量 `ZIG` 可以指定它的路径。

准备一个独立的暂存目录，放入 `TreePlay.exe`、`GPUI.txt`（许可与改动说明）和 `Shaders` 文件夹。预览版 GPUI 需要从可执行文件旁的 `Shaders` 目录读取 `shaders.hlsl`、`color_text_raster.hlsl` 和 `alpha_correction.hlsl`。GPUI 0.2.2 的默认调试构建使用源码目录，无法直接移到另一台机器运行。使用绝对路径指定已存在的暂存目录和输出目录。

```sh
makensis -INPUTCHARSET UTF8 -DVersion=0.3.1 -DStageDir="$stage" -DOutputDir="$output" packaging/preview.nsi
```

## 播放与验证

macOS 用 AVPlayer 播放，AVPlayerLayer 直接显示画面。Windows 通过 viso-media 调用 Media Foundation，将最新一帧交给 GPUI 显示。Windows 会按原始分辨率解码，上传到 GPUI 的画面长边最多为 1920 像素。两端都依赖系统的解码能力，打包时无需下载额外的播放器。

开发时可以直接运行 `cargo run --release --locked`。两个平台的打包脚本都会用[项目样片](../tests/assets/样片.mp4)检查时长、播放进度和视频帧。样片没有音轨，验证声音、音量和倍速时请另用带 AAC 音轨的 H.264 MP4。也可以单独运行解码检查。

```sh
cargo run --release --locked --example check -- tests/assets/样片.mp4
```

检查快退后立即调速时，选一段超过 9 秒、带音轨的 MP4。以下命令会重复四次快退 5 秒并从 1.75× 切到 2×，根据播放进度和实际用时核对倍速。

```sh
cargo run --release --locked --example check -- "课程.mp4" --seek-speed
```

## 发布安装包

[TreePlay installers](../.github/workflows/release.yml) 分别构建 Apple 芯片、Intel 芯片和 Windows x64 的安装包。当前 macOS 构建使用本机临时签名，尚未公证。Windows 安装包未签名。

1. **试打包**　在仓库中启用 Actions，确认默认分支包含工作流。选择 Actions → TreePlay installers → Run workflow。安装包保存在本次运行的 Artifacts 中，不会创建或修改 Release。
2. **准备版本**　同步 `Cargo.toml`、`Cargo.lock` 和 `Info.plist` 中的应用版本，递增 `CFBundleVersion`。确认发布标签指向包含工作流的提交。
3. **发布**　发布对应版本的 GitHub Release。单独推送标签不会触发打包。三个构建任务全部通过后，上传任务会把两个 DMG、一个 Windows 安装包和 `SHA256SUMS.txt` 附到该 Release。

构建任务只需读取仓库。上传任务使用 GitHub 自动提供的令牌，需要写入发布附件的权限。若仓库启用了不可变发布，请先手动打包，并在草稿阶段附加文件。
