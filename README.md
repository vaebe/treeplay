# TreePlay

TreePlay 用 GPUI 做桌面界面，使用随应用打包的 LibVLC 3 播放本地视频。支持 macOS 和 Windows x64 构建，无需单独安装 VLC。

## Mac 上没有苹果公证，能安装吗？

可以。TreePlay 目前只有本机临时签名，未使用 Developer ID 签名，也未通过苹果公证。从网上下载的版本首次打开时，macOS 可能会拦截。

1. 下载与芯片匹配的 DMG。Apple 芯片选 `arm64`，Intel 芯片选 `x86_64`。双击 DMG，把 TreePlay 拖到「应用程序」。
2. 在「应用程序」里双击 TreePlay。能正常打开就完成了。
3. 如果提示无法验证开发者或无法检查恶意软件，先关闭提示。**仅在确认来源可信且文件未被篡改时**，打开「系统设置」→「隐私与安全性」，向下滚动，找到 TreePlay 旁的「仍要打开」。
4. 按系统提示验证身份，再点击「打开」。系统会记住对这个应用的许可，无需关闭全局安全保护。

找不到「仍要打开」时，先从「应用程序」再启动一次 TreePlay，然后回到「隐私与安全性」。受管理的 Mac 可能需要管理员授权。若系统提示应用已损坏或会损害电脑，请停止安装并核查来源。详见 [Apple 官方说明](https://support.apple.com/zh-cn/102445)。

## 看视频

点击「打开文件夹」，或按 ⌘O（Windows 用 Ctrl+O）。在右侧展开文件夹，单击视频播放。右上角按钮收起或展开文件树。默认窗口下切换文件树，视频区保持 16∶9。手动调整窗口大小后，切换文件树会保留窗口尺寸，画面等比显示，周围可能出现黑边。

- 单击画面或按空格暂停、继续。播放和暂停时，鼠标移到画面上会显示控制栏，静止约 2.3 秒后自动隐藏。停在控件上或拖动滑块时保持显示。
- 文件树中名称过长时，鼠标悬停可查看完整名称。再次点击当前视频会保留进度和播放状态，播完后再点可重播。
- 拖动进度条定位。点击倍速数字循环切换 1×、1.25×、1.5×、1.75×、2×、0.75×。拖动音量条调音量，点击扬声器静音或恢复。
- 仅列出文件夹和 MP4、M4V、MOV、MKV、WebM、AVI、WMV、TS、M2TS，忽略点号开头的名称和符号链接。能否播放取决于文件中的实际编码。应用不保存播放历史。

## 构建和验证

使用稳定版 Rust 和仓库中的 Cargo.lock。首次打包会下载 VideoLAN 官方 VLC 3.0.24，校验 SHA-256，生成插件索引，然后用随项目提供的中文路径 MP4 检查时长、播放进度和视频帧。

| 平台 | 构建环境 | 打包命令 | 产物 |
| --- | --- | --- | --- |
| macOS 13 及以上 | Xcode 和 Metal 编译器 | `./package.sh` | `target/TreePlay.app` 和当前 CPU 架构的 DMG |
| Windows x64 | PowerShell 7、MSVC、Windows SDK（含 fxc.exe）、Inno Setup 6 | `./packaging/windows.ps1` | 当前用户安装的 Setup.exe |

安装包写入 `dist/`。macOS 可通过环境变量 `VLC_DMG` 指向对应架构的官方磁盘映像。直接执行 `cargo run` 时，Cargo 输出目录没有随包的运行库，建议使用打包脚本构建。运行 `cargo test --locked` 检查文件树、时间显示、画面缩放和侧栏切换。

Windows 安装包未配置代码签名。下载后系统可能提示来源未知。分发前请核对 [VideoLAN 许可和源码信息](packaging/licenses/VideoLAN.txt)。

## GitHub 打包

[工作流](.github/workflows/release.yml) 需要包含在仓库默认分支和发布标签对应的提交里。启用 Actions 后有两种用法。

1. 在 Actions → TreePlay installers → Run workflow 试打包。三个安装包保存在本次运行的 Artifacts 中，不创建或修改 Release。
2. 将 Cargo.toml、Cargo.lock 和 Info.plist 的应用版本同步，递增 CFBundleVersion，发布对应的 [GitHub Release](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release)（如 `v0.2.3`）。三个任务全部通过后，工作流会把 Apple 芯片和 Intel 芯片的两个 DMG、Windows x64 安装包和 SHA256SUMS.txt 上传到该 Release。单独推送标签不会触发。

构建任务只有读权限。上传任务使用 GitHub 自动提供的令牌，需要仓库允许写入发布附件。若仓库启用不可变发布，请先手动运行工作流并在发布草稿阶段附加产物。Windows 任务在上传前还会静默试装，检查程序、解码库与插件索引。

## 播放性能

- 文件树只读取展开的目录，在后台枚举文件，只绘制当前可见行。
- Mac 把视频交给原生视图，由 LibVLC 按编码选用 VideoToolbox 等解码器。GPUI 绘制控制栏和文件树，不逐帧搬运像素。
- Windows 把最新一帧交给 GPUI，队列容量为 1，显示用帧的长边上限为 1920 像素。4K 文件仍须解码，显示时会缩小。Windows 的 CPU、内存和流畅度需要在目标机器上实测。
