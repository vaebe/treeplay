; 仅用于本地交叉编译的预览包。正式版由 TreePlay.iss 打包。
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
Name "TreePlay Preview"
Caption "TreePlay 安装程序"
InstallDir "$LOCALAPPDATA\TreePlay-Preview"
OutFile "${OutputDir}/TreePlay-Preview-3-x64-Setup.exe"
VIProductVersion "${Version}.0"
VIAddVersionKey "ProductName" "TreePlay Preview"
VIAddVersionKey "FileDescription" "TreePlay 预览版安装程序"
VIAddVersionKey "FileVersion" "${Version}"
VIAddVersionKey "LegalCopyright" "TreePlay contributors"
AllowSkipFiles off
ShowInstDetails nevershow
ShowUninstDetails nevershow
BrandingText " "

!include "MUI2.nsh"
!include "nsDialogs.nsh"
!define MUI_ICON "TreePlay.ico"
!define MUI_UNICON "TreePlay.ico"
!define MUI_HEADER_TRANSPARENT_TEXT
!define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\TreePlay-Preview"

Var OldDir
Var DesktopBox
Var DesktopShortcut
Var LaunchBox
Var HeadingFont
Var Logo

Page custom Welcome SaveOptions
!define MUI_PAGE_HEADER_TEXT "安装位置"
!define MUI_PAGE_HEADER_SUBTEXT "仅为当前用户安装 TreePlay Preview"
!define MUI_DIRECTORYPAGE_TEXT_TOP "选择安装目录。若更换位置，新版安装成功后会自动移除原目录中的旧版程序。"
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE CheckDirectory
!insertmacro MUI_PAGE_DIRECTORY
!define MUI_PAGE_HEADER_TEXT "正在安装 TreePlay"
!define MUI_PAGE_HEADER_SUBTEXT "正在复制播放器和演示视频…"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FUNCTION_FULLWINDOW
Page custom Complete Launch
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Function .onInit
  ; 前两版都只支持固定目录，从第三版起记住用户选择。
  ReadRegStr $OldDir HKCU "${UninstallKey}" "InstallLocation"
  ${If} $OldDir == ""
    StrCpy $OldDir "$LOCALAPPDATA\TreePlay-Preview"
  ${EndIf}
  ${If} ${FileExists} "$OldDir\TreePlay.exe"
  ${AndIf} ${FileExists} "$OldDir\GPUI.txt"
  ${AndIf} ${FileExists} "$OldDir\Shaders\shaders.hlsl"
    StrCpy $INSTDIR "$OldDir"
  ${Else}
    StrCpy $OldDir ""
  ${EndIf}
  ClearErrors
  ReadRegDWORD $DesktopShortcut HKCU "${UninstallKey}" "DesktopShortcut"
  ${If} ${Errors}
    StrCpy $DesktopShortcut ${BST_CHECKED}
  ${EndIf}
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
  ${If} $OldDir == ""
    StrCpy $1 "安装 TreePlay"
  ${Else}
    StrCpy $1 "更新 TreePlay"
  ${EndIf}
  Call Header
  SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:下一步"
  ${NSD_CreateLabel} 22u 78u 279u 30u "下一步可选择安装位置。安装完成后，可以从开始菜单打开 TreePlay Preview。"
  Pop $0
  SetCtlColors $0 30343B FFFFFF
  ${NSD_CreateCheckbox} 22u 125u 260u 18u "创建桌面快捷方式"
  Pop $DesktopBox
  SetCtlColors $DesktopBox 202124 FFFFFF
  ${NSD_SetState} $DesktopBox $DesktopShortcut
  Call ShowPage
FunctionEnd

Function SaveOptions
  ${NSD_GetState} $DesktopBox $DesktopShortcut
FunctionEnd

Function CheckDirectory
  ; 不往别的程序或用户文件所在目录写入卸载器。
  GetFullPathName $0 "$INSTDIR"
  ${If} $0 == ""
    MessageBox MB_ICONEXCLAMATION "请选择有效的安装目录。"
    Abort
  ${EndIf}
  StrCpy $INSTDIR "$0"
  ${If} $INSTDIR != $OldDir
    FindFirst $0 $1 "$INSTDIR\*"
    ${While} $1 != ""
      ${If} $1 != "."
      ${AndIf} $1 != ".."
        FindClose $0
        MessageBox MB_ICONEXCLAMATION "请选择一个空文件夹，或使用原来的安装目录。"
        Abort
      ${EndIf}
      FindNext $0 $1
    ${EndWhile}
    FindClose $0
  ${EndIf}
  ${If} $OldDir != ""
    ; 只检查是否可写，避免播放器仍运行时覆盖或迁移一半。
    System::Call 'kernel32::CreateFileW(w "$OldDir\TreePlay.exe", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 == -1
      MessageBox MB_ICONEXCLAMATION "无法更新原程序。请退出 TreePlay Preview，并确认原目录可写后重试。"
      Abort
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
  ClearErrors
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

; 迁移和卸载共用文件清单，只移除本程序的文件和空目录。
!macro RemovePlayer Dir
  Delete "${Dir}\Demo\Chapter 01\Sample.mp4"
  RMDir "${Dir}\Demo\Chapter 01"
  RMDir "${Dir}\Demo"
  Delete "${Dir}\Shaders\alpha_correction.hlsl"
  Delete "${Dir}\Shaders\color_text_raster.hlsl"
  Delete "${Dir}\Shaders\shaders.hlsl"
  RMDir "${Dir}\Shaders"
  Delete "${Dir}\GPUI.txt"
  Delete "${Dir}\TreePlay.exe"
  Delete "${Dir}\Uninstall.exe"
  RMDir "${Dir}"
!macroend

Section
  SetDetailsPrint none
  ClearErrors
  SetOutPath "$INSTDIR"
  File "${StageDir}/TreePlay.exe"
  File "${StageDir}/GPUI.txt"
  SetOutPath "$INSTDIR\Shaders"
  File "${StageDir}/Shaders/*.hlsl"
  SetOutPath "$INSTDIR\Demo\Chapter 01"
  File /oname=Sample.mp4 "../tests/assets/样片.mp4"
  SetOutPath "$INSTDIR"
  ${If} ${Errors}
    Abort "文件复制失败，请检查目录权限和磁盘空间。"
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\TreePlay Preview.lnk" "$INSTDIR\TreePlay.exe"
  ${If} $DesktopShortcut == ${BST_CHECKED}
    CreateShortcut "$DESKTOP\TreePlay Preview.lnk" "$INSTDIR\TreePlay.exe"
  ${ElseIf} $OldDir != ""
  ${AndIf} ${FileExists} "$DESKTOP\TreePlay Preview.lnk"
    Delete "$DESKTOP\TreePlay Preview.lnk"
  ${EndIf}
  WriteRegStr HKCU "${UninstallKey}" "DisplayName" "TreePlay Preview"
  WriteRegStr HKCU "${UninstallKey}" "DisplayVersion" "${Version}"
  WriteRegStr HKCU "${UninstallKey}" "DisplayIcon" "$INSTDIR\TreePlay.exe"
  WriteRegStr HKCU "${UninstallKey}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UninstallKey}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${UninstallKey}" "DesktopShortcut" $DesktopShortcut
  ${If} ${Errors}
    Abort "安装未完成。请检查安装位置和写入权限。"
  ${EndIf}

  ${If} $OldDir != ""
  ${AndIf} $OldDir != $INSTDIR
    !insertmacro RemovePlayer "$OldDir"
    ${If} ${FileExists} "$OldDir\TreePlay.exe"
      MessageBox MB_ICONEXCLAMATION "新版已安装，但旧程序未能移除：$OldDir"
    ${EndIf}
  ${EndIf}
SectionEnd

Section "Uninstall"
  ReadRegStr $0 HKCU "${UninstallKey}" "InstallLocation"
  ${If} $0 == $INSTDIR
    Delete "$SMPROGRAMS\TreePlay Preview.lnk"
    ReadRegDWORD $0 HKCU "${UninstallKey}" "DesktopShortcut"
    ${If} $0 == ${BST_CHECKED}
      Delete "$DESKTOP\TreePlay Preview.lnk"
    ${EndIf}
    DeleteRegKey HKCU "${UninstallKey}"
  ${EndIf}
  !insertmacro RemovePlayer "$INSTDIR"
SectionEnd
