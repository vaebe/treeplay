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

[打包脚本](../package.sh) 为当前 CPU 架构生成应用和 DMG。已有对应架构的 VLC 官方磁盘映像时，可以用环境变量 `VLC_DMG` 指定本地文件。设置了 `CARGO_TARGET_DIR` 时，应用位于该目录下。

## Windows x64

准备 PowerShell 7、Rust 的 `x86_64-pc-windows-msvc` 工具链、MSVC、包含 `fxc.exe` 的 Windows SDK 和 Inno Setup 6。

```powershell
./packaging/windows.ps1
```

构建完成后，运行 `dist/` 下的 `TreePlay-<版本号>-Windows-x64-Setup.exe`。[脚本](../packaging/windows.ps1) 会定位 SDK 中的着色器编译器。GitHub Actions 还会运行单元测试并静默试装，检查主程序、解码库和插件索引。

## 运行库与验证

首次打包会下载 VideoLAN 官方 VLC 3.0.24，校验 SHA-256 并生成插件索引。两个平台都用[项目样片](../tests/assets/样片.mp4)检查时长、播放进度和视频帧。直接运行 `cargo run` 时，默认输出目录缺少随包分发的运行库。验证播放请使用打包后的应用。

文件树在后台读取展开的目录，只绘制可见行。macOS 使用原生视频视图，LibVLC 可按编码选用 VideoToolbox。Windows 将最新一帧交给 GPUI，队列容量为一帧，显示帧长边上限为 1920 像素。更高分辨率的视频仍需解码，显示时会缩小。

## 发布安装包

[TreePlay installers](../.github/workflows/release.yml) 分别构建 Apple 芯片、Intel 芯片和 Windows x64 的安装包。发布前核对 [VideoLAN 许可和源码信息](../packaging/licenses/VideoLAN.txt)。当前 macOS 构建使用本机临时签名，尚未公证。Windows 安装包未签名。

1. **试打包**　在仓库中启用 Actions，确认默认分支包含工作流。选择 Actions → TreePlay installers → Run workflow。安装包保存在本次运行的 Artifacts 中，不会创建或修改 Release。
2. **准备版本**　同步 `Cargo.toml`、`Cargo.lock` 和 `Info.plist` 中的应用版本，递增 `CFBundleVersion`。确认发布标签指向包含工作流的提交。
3. **发布**　发布对应版本的 GitHub Release。单独推送标签不会触发打包。三个构建任务全部通过后，上传任务会把两个 DMG、一个 Windows 安装包和 `SHA256SUMS.txt` 附到该 Release。

构建任务只需读取仓库。上传任务使用 GitHub 自动提供的令牌，需要写入发布附件的权限。若仓库启用了不可变发布，请先手动打包，并在草稿阶段附加文件。
