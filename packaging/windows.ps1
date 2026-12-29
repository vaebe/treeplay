#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$root = (Get-Location).Path
$version = ((Get-Content Cargo.toml | Select-String '^version = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value)
if (!$version) { throw 'Missing Cargo version' }
$target = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $root 'target' }
$stage = Join-Path $target ('package-' + [guid]::NewGuid().ToString('N'))
$app = Join-Path $stage 'TreePlay'
$env:CARGO_TARGET_DIR = $target
$env:GPUI_FXC_PATH = (Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\fxc.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1).FullName
if (!$env:GPUI_FXC_PATH) { throw 'Windows SDK x64 fxc.exe missing' }
$iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
if (!$iscc) { $iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
if (!(Test-Path $iscc)) { throw 'Install Inno Setup 6' }

# GPUI 测试和安装包使用相同的 SDK、目标平台与运行库配置。
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
if ($env:GITHUB_ACTIONS -eq 'true') {
    cargo test --release --locked --target x86_64-pc-windows-msvc -j 3
    if ($LASTEXITCODE) { throw 'TreePlay tests failed' }
}

try {
    New-Item -ItemType Directory -Path $app -Force | Out-Null
    cargo build --locked --release --target x86_64-pc-windows-msvc --bin treeplay --example check -j 3
    if ($LASTEXITCODE) { throw 'TreePlay build failed' }
    $bin = Join-Path $target 'x86_64-pc-windows-msvc\release'
    Copy-Item "$bin\treeplay.exe" "$app\TreePlay.exe"

    # 样片检查无法发现主程序加载阶段缺少的 Windows 公共控件。
    $mt = Join-Path (Split-Path -Parent $env:GPUI_FXC_PATH) 'mt.exe'
    $manifest = Join-Path $stage 'TreePlay.manifest'
    & $mt -nologo "-inputresource:$app\TreePlay.exe;#1" "-out:$manifest"
    if ($LASTEXITCODE) { throw 'Cannot read the embedded TreePlay manifest' }
    [xml]$xml = Get-Content -Raw -LiteralPath $manifest
    $commonControls = $xml.GetElementsByTagName('assemblyIdentity', 'urn:schemas-microsoft-com:asm.v1') | Where-Object {
        $_.GetAttribute('name') -eq 'Microsoft.Windows.Common-Controls' -and
        $_.GetAttribute('version') -eq '6.0.0.0' -and
        $_.GetAttribute('publicKeyToken') -eq '6595b64144ccf1df'
    }
    if (!$commonControls) { throw 'TreePlay.exe requires Common Controls v6 for TaskDialogIndirect' }

    & "$bin\examples\check.exe" "$root\tests\assets\样片.mp4"
    if ($LASTEXITCODE) { throw 'Playback check failed' }
    New-Item -ItemType Directory -Force -Path "$root\dist" | Out-Null
    & $iscc "/DAppVersion=$version" "/DStageDir=$app" "/O$root\dist" "$PSScriptRoot\TreePlay.iss"
    if ($LASTEXITCODE) { throw 'Inno Setup failed' }
    $installer = "$root\dist\TreePlay-$version-Windows-x64-Setup.exe"
    if (!(Test-Path $installer)) { throw 'Missing installer' }
    if ($env:GITHUB_ACTIONS -eq 'true') {
        $installed = Join-Path $stage 'verify 安装目录'
        $setup = Start-Process -FilePath $installer -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$installed`"" -PassThru -Wait
        if ($setup.ExitCode -ne 0) { throw 'Silent test installation failed' }
        $player = Join-Path $installed 'TreePlay.exe'
        if (!(Test-Path -LiteralPath $player)) { throw 'Installer missing TreePlay.exe' }

        # 通过 Windows Shell 读取 Unicode 目标路径，避免 WScript.Shell 按系统代码页转换中文。
        $shell = New-Object -ComObject Shell.Application
        foreach ($folder in 'Programs', 'DesktopDirectory') {
            $directory = [Environment]::GetFolderPath($folder)
            $link = Join-Path $directory 'TreePlay.lnk'
            if (!(Test-Path -LiteralPath $link -PathType Leaf)) {
                throw "Missing shortcut: $link"
            }
            $item = $shell.NameSpace($directory).ParseName('TreePlay.lnk')
            $destination = $item.GetLink.Path
            if ($destination -ne $player) {
                throw "Incorrect shortcut $link (expected '$player', got '$destination')"
            }
            Write-Host "Verified $link -> $destination"
        }
    }
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
