; 仅用于本地交叉编译的预览包。正式版由 TreePlay.iss 打包。
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
Name "TreePlay Preview"
Caption "TreePlay 安装程序"
InstallDir "$LOCALAPPDATA\TreePlay-Preview"
OutFile "${OutputDir}/TreePlay-Preview-2-x64-Setup.exe"
VIProductVersion "${Version}.0"
VIAddVersionKey "ProductName" "TreePlay Preview"
VIAddVersionKey "FileDescription" "TreePlay 预览版安装程序"
VIAddVersionKey "FileVersion" "${Version}"
VIAddVersionKey "LegalCopyright" "TreePlay contributors"
ShowInstDetails nevershow
ShowUninstDetails nevershow
BrandingText " "

!include "MUI2.nsh"
!include "nsDialogs.nsh"
!define MUI_ICON "TreePlay.ico"
!define MUI_UNICON "TreePlay.ico"
!define MUI_HEADER_TRANSPARENT_TEXT
!define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\TreePlay-Preview"

Var LaunchBox
Var HeadingFont
Var Logo

Page custom Welcome
!define MUI_PAGE_HEADER_TEXT "正在安装 TreePlay"
!define MUI_PAGE_HEADER_SUBTEXT "正在复制播放器和演示视频…"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FUNCTION_FULLWINDOW
Page custom Complete Launch
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Function .onInit
  CreateFont $HeadingFont "Microsoft YaHei UI" 15 600
FunctionEnd

; 两个页面共用白底、应用图标和标题，底部保留系统导航按钮。
Function Header
  nsDialogs::Create 1044
  Pop $0
  SetCtlColors $0 202124 FFFFFF
  ${NSD_CreateIcon} 22u 24u 26u 26u ""
  Pop $0
  ${NSD_SetIconFromInstaller} $0 $Logo
  ${NSD_CreateLabel} 55u 18u 250u 23u "$1"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $HeadingFont 0
  SetCtlColors $0 161719 FFFFFF
  ${NSD_CreateLabel} 56u 43u 245u 15u "预览版  ${Version}     ·     Windows x64"
  Pop $0
  SetCtlColors $0 60656F FFFFFF
FunctionEnd

Function ShowPage
  Call muiPageLoadFullWindow
  nsDialogs::Show
  Call muiPageUnloadFullWindow
  ${NSD_FreeIcon} $Logo
FunctionEnd

Function Welcome
  ${If} ${FileExists} "$INSTDIR\TreePlay.exe"
    StrCpy $1 "更新 TreePlay"
    StrCpy $2 "更新"
  ${Else}
    StrCpy $1 "安装 TreePlay"
    StrCpy $2 "安装"
  ${EndIf}
  Call Header
  SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:$2"
  ${NSD_CreateLabel} 22u 78u 280u 29u "仅为当前用户安装。安装后，在开始菜单中选择 TreePlay Preview 即可打开播放器。"
  Pop $0
  SetCtlColors $0 30343B FFFFFF
  ${NSD_CreateLabel} 22u 124u 280u 14u "安装位置"
  Pop $0
  SetCtlColors $0 60656F FFFFFF
  ${NSD_CreateLabel} 22u 141u 280u 38u "$INSTDIR"
  Pop $0
  SetCtlColors $0 202124 FFFFFF
  Call ShowPage
FunctionEnd

Function Complete
  StrCpy $1 "TreePlay 已安装"
  Call Header
  SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:完成"
  ${NSD_CreateLabel} 22u 78u 280u 38u "打开视频文件夹，然后在右侧文件树中选择视频。$\r$\n安装目录下的 Demo 文件夹里有一段测试样片。"
  Pop $0
  SetCtlColors $0 30343B FFFFFF
  ${NSD_CreateCheckbox} 22u 134u 255u 17u "完成后打开 TreePlay"
  Pop $LaunchBox
  SetCtlColors $LaunchBox 202124 FFFFFF
  Call ShowPage
FunctionEnd

Function Launch
  ${NSD_GetState} $LaunchBox $0
  ${If} $0 == ${BST_CHECKED}
    Exec '"$INSTDIR\TreePlay.exe"'
  ${EndIf}
FunctionEnd

Section
  SetDetailsPrint none
  SetOutPath "$INSTDIR"
  File "${StageDir}/TreePlay.exe"
  File "${StageDir}/GPUI.txt"
  SetOutPath "$INSTDIR\Shaders"
  File "${StageDir}/Shaders/*.hlsl"
  SetOutPath "$INSTDIR\Demo\Chapter 01"
  File /oname=Sample.mp4 "../tests/assets/样片.mp4"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\TreePlay Preview.lnk" "$INSTDIR\TreePlay.exe"
  WriteRegStr HKCU "${UninstallKey}" "DisplayName" "TreePlay Preview"
  WriteRegStr HKCU "${UninstallKey}" "DisplayVersion" "${Version}"
  WriteRegStr HKCU "${UninstallKey}" "DisplayIcon" "$INSTDIR\TreePlay.exe"
  WriteRegStr HKCU "${UninstallKey}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\TreePlay Preview.lnk"
  Delete "$INSTDIR\Demo\Chapter 01\Sample.mp4"
  RMDir "$INSTDIR\Demo\Chapter 01"
  RMDir "$INSTDIR\Demo"
  Delete "$INSTDIR\Shaders\alpha_correction.hlsl"
  Delete "$INSTDIR\Shaders\color_text_raster.hlsl"
  Delete "$INSTDIR\Shaders\shaders.hlsl"
  RMDir "$INSTDIR\Shaders"
  Delete "$INSTDIR\GPUI.txt"
  Delete "$INSTDIR\TreePlay.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UninstallKey}"
SectionEnd
