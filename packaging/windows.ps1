#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$root = (Get-Location).Path
$version = ((Get-Content Cargo.toml | Select-String '^version = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value)
if (!$version) { throw 'Missing Cargo version' }
$hash = 'fcf30850371ad10c9373cc4f0f4501e7dee49e3e9ae9f20c72fb2661a1ca6323'
$target = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $root 'target' }
$archive = Join-Path $target 'vlc-3.0.24-win64.zip'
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
    if (!(Test-Path $archive)) {
        Invoke-WebRequest 'https://download.videolan.org/pub/videolan/vlc/3.0.24/win64/vlc-3.0.24-win64.zip' -OutFile $archive -MaximumRetryCount 3
    }
    if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $hash) { throw 'LibVLC SHA256 mismatch' }
    Expand-Archive -LiteralPath $archive -DestinationPath $stage
    $vlc = Join-Path $stage 'vlc-3.0.24'
    Copy-Item "$vlc\libvlc.dll","$vlc\libvlccore.dll" -Destination $app
    Copy-Item "$vlc\plugins" -Recurse -Destination $app
    Copy-Item "$PSScriptRoot\licenses" -Recurse -Destination $app
    cargo build --locked --release --target x86_64-pc-windows-msvc --bin treeplay --example check -j 3
    if ($LASTEXITCODE) { throw 'TreePlay build failed' }
    $bin = Join-Path $target 'x86_64-pc-windows-msvc\release'
    Copy-Item "$bin\treeplay.exe" "$app\TreePlay.exe"
    Copy-Item "$bin\examples\check.exe" $app
    & "$app\check.exe" --build-cache
    if ($LASTEXITCODE -or !(Test-Path "$app\plugins\plugins.dat")) { throw 'VLC plugin index failed' }
    & "$app\check.exe" "$root\tests\assets\样片.mp4"
    if ($LASTEXITCODE) { throw 'Playback check failed' }
    Remove-Item -LiteralPath "$app\check.exe"
    New-Item -ItemType Directory -Force -Path "$root\dist" | Out-Null
    & $iscc "/DAppVersion=$version" "/DStageDir=$app" "/O$root\dist" "$PSScriptRoot\TreePlay.iss"
    if ($LASTEXITCODE) { throw 'Inno Setup failed' }
    $installer = "$root\dist\TreePlay-$version-Windows-x64-Setup.exe"
    if (!(Test-Path $installer)) { throw 'Missing installer' }
    if ($env:GITHUB_ACTIONS -eq 'true') {
        $installed = Join-Path $stage 'verify'
        $setup = Start-Process -FilePath $installer -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$installed`"" -PassThru -Wait
        if ($setup.ExitCode -ne 0) { throw 'Silent test installation failed' }
        foreach ($entry in @('TreePlay.exe','libvlc.dll','libvlccore.dll','plugins\plugins.dat','plugins\video_output\libvmem_plugin.dll')) {
            if (!(Test-Path (Join-Path $installed $entry))) { throw "Installer missing $entry" }
        }
    }
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
