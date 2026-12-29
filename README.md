<p align="center">
  <img src="assets/TreePlay.png" width="80" alt="">
</p>
<h1 align="center">TreePlay</h1>
<p align="center">带文件树的本地视频播放器 · macOS / Windows</p>
<p align="center">
  <a href="#安装">安装</a> ·
  <a href="#使用">使用</a> ·
  <a href="#开发">开发</a>
</p>

![TreePlay 在左侧播放「水平位移」，右侧文件树展开了两个章节，当前视频已高亮](docs/screenshots/tree.png)

TreePlay 保留你在电脑上整理好的目录结构。打开最外层的文件夹，就能在播放器里按章节找课、按季选集，不用来回切换窗口。

- **按数字排序**　“第 2 课”排在“第 10 课”前面。文件树只列出文件夹和视频，自动略过讲义和压缩包。
- **随时收起文件树**　点右上角的侧栏按钮，视频继续播放。再展开时，刚才打开的章节还在。
- **暂停也能看清画面**　鼠标移到画面上，控制栏就会出现。鼠标停在控件上时保持显示，在画面上静止片刻后自动隐藏。

## 安装

在 GitHub 的 **Releases** 页面展开对应版本的 **Assets**，按系统选择安装包。TreePlay 使用系统自带的播放组件。

- **macOS 13 及以上**　Apple 芯片选 `arm64.dmg`，Intel 芯片选 `x86_64.dmg`。打开 DMG，将 TreePlay 拖到「应用程序」。
- **Windows x64**　下载文件名以 `Windows-x64-Setup.exe` 结尾的安装包，双击运行。安装包尚未签名，系统可能提示发布者未知。

<details>
<summary>Mac 首次打开时提示“无法验证开发者”怎么办？</summary>

TreePlay 尚未通过 Apple 公证。仅在确认安装包来源可信且未被篡改时，按以下步骤打开。

1. 在「应用程序」里双击 TreePlay，然后关闭弹出的警告。
2. 进入「系统设置」→「隐私与安全性」，向下滚动，点 TreePlay 旁的「仍要打开」。
3. 按提示验证身份，再点「打开」。无需关闭系统的安全保护。

如果提示应用已损坏或会损害电脑，请停止安装并核实来源。详见 [Apple 官方说明](https://support.apple.com/zh-cn/102445)。

</details>

## 使用

点 **打开文件夹**，选择视频所在的目录。在右侧展开文件夹，单击视频开始播放。

<p align="center">
  <img src="docs/screenshots/folders.png" width="56%" alt="展开文件夹，浏览各章节的视频">
  <img src="docs/screenshots/controls.png" width="41.4%" alt="收起文件树，使用画面底部的进度条、倍速和音量控件">
</p>

| 功能 | 操作 |
| --- | --- |
| 打开目录 | macOS 按 <kbd>⌘</kbd> + <kbd>O</kbd>，Windows 按 <kbd>Ctrl</kbd> + <kbd>O</kbd> |
| 播放 / 暂停 | 单击画面或按 <kbd>空格</kbd> |
| 后退 / 快进 | 按 <kbd>←</kbd> 后退 5 秒，按 <kbd>→</kbd> 快进 5 秒。长按连续跳转，暂停时保持暂停 |
| 调整进度 | 拖动进度条，松手后跳到选定位置 |
| 调整倍速 | 点击倍速数字，在 0.75× 到 2× 之间切换，共六档 |
| 调整音量 | 拖动音量条，点击扬声器可静音或恢复 |
| 查看全名 | 将鼠标停在文件树中显示不全的名称上 |

**视频格式**　推荐 MP4（H.264 视频和 AAC 音频）。文件树也会列出 M4V、MOV、MKV、WebM、AVI、WMV、TS 和 M2TS。能否播放取决于系统对文件格式和音视频编码的支持。

## 开发

TreePlay 使用 Rust 和 [GPUI](https://gpui.rs/)。安装稳定版 Rust 后，可在仓库根目录用 `cargo test --locked` 运行单元测试。

- **macOS**　安装 Xcode 和 Metal 编译器，运行 `./package.sh`，然后用 `open target/TreePlay.app` 启动。
- **Windows x64**　安装 MSVC、Windows SDK 和 Inno Setup 6，在 PowerShell 7 中运行 `./packaging/windows.ps1`。

打包脚本会验证样片解码，并将安装包写入 `dist/`。详见[构建与发布指南](docs/development.md)。
