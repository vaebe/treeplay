; 仅用于本地交叉编译的预览包。正式版由 TreePlay.iss 打包。
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
Name "TreePlay Preview"
Caption "TreePlay 安装程序"
InstallDir "$LOCALAPPDATA\TreePlay-Preview"
OutFile "${OutputDir}/TreePlay-Preview-7-x64-Setup.exe"
VIProductVersion "${Version}.0"
VIAddVersionKey "ProductName" "TreePlay Preview"
VIAddVersionKey "FileDescription" "TreePlay 预览版安装程序"
VIAddVersionKey "FileVersion" "${Version}"
VIAddVersionKey "LegalCopyright" "TreePlay contributors"
AllowSkipFiles off
ShowInstDetails nevershow
ShowUninstDetails nevershow
BrandingText " "
MiscButtonText "上一步" "下一步" "取消" "完成"
AutoCloseWindow false

!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!define MUI_CUSTOMFUNCTION_GUIINIT ArrangeButtons
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.ArrangeButtons
!define MUI_ICON "TreePlay.ico"
!define MUI_UNICON "TreePlay.ico"
!define MUI_HEADER_TRANSPARENT_TEXT
!define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\TreePlay-Preview"

Var OldDir
Var DesktopBox
Var DesktopShortcut
Var DirectoryBox
Var HeadingFont
Var Logo
Var StepStarted

Page custom Options SaveOptions
!define MUI_PAGE_HEADER_TEXT "正在安装 TreePlay"
!define MUI_PAGE_HEADER_SUBTEXT "请稍候，安装完成后即可使用。"
!define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "安装完成"
!define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "点击「完成」关闭安装程序。"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW BeginInstall
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE FinishInstall
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FUNCTION_FULLWINDOW
UninstPage custom un.Confirm un.CheckPlayer
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.BeginInstall
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.FinishInstall
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_PAGE_FUNCTION_FULLWINDOW
!insertmacro MUI_LANGUAGE "SimpChinese"
SetFont "Microsoft YaHei UI" 9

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
FunctionEnd

; 交换系统按钮的位置，保留原有的默认按钮、键盘操作和 DPI 缩放。
!macro ArrangeButtons Prefix
Function ${Prefix}ArrangeButtons
  CreateFont $HeadingFont "Microsoft YaHei UI" 15 600
  ; 没有可返回的步骤。NSIS 会在进度结束时重新显示“上一步”，将其尺寸置零。
  System::Call 'user32::MoveWindow(p $mui.Button.Back, i 0, i 0, i 0, i 0, i 0)'
  System::Alloc 16
  Pop $0
  System::Call 'user32::GetWindowRect(p $mui.Button.Next, p r0)'
  System::Call 'user32::ScreenToClient(p $HWNDPARENT, p r0)'
  System::Call '*$0(i .r1, i .r2)'
  System::Call 'user32::GetWindowRect(p $mui.Button.Cancel, p r0)'
  System::Call 'user32::ScreenToClient(p $HWNDPARENT, p r0)'
  System::Call '*$0(i .r3, i .r4)'
  System::Free $0
  ; SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE
  System::Call 'user32::SetWindowPos(p $mui.Button.Next, p 0, i r3, i r4, i 0, i 0, i 0x15)'
  System::Call 'user32::SetWindowPos(p $mui.Button.Cancel, p 0, i r1, i r2, i 0, i 0, i 0x15)'
FunctionEnd
!macroend
!insertmacro ArrangeButtons ""
!insertmacro ArrangeButtons "un."

!macro Header
  nsDialogs::Create 1044
  Pop $0
  SetCtlColors $0 202124 FFFFFF
  ${NSD_CreateIcon} 22u 24u 26u 26u ""
  Pop $0
  SetCtlColors $0 "" FFFFFF
  ${NSD_SetIconFromInstaller} $0 $Logo
  ${NSD_CreateLabel} 55u 18u 250u 23u "$1"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $HeadingFont 0
  SetCtlColors $0 161719 FFFFFF
  ${NSD_CreateLabel} 56u 43u 245u 15u "预览版 ${Version}   ·   Windows x64"
  Pop $0
  SetCtlColors $0 60656F FFFFFF
!macroend

!macro PathField Prefix Label Style Width FrameWidth
  ${NSD_CreateLabel} 22u 73u 280u 13u "${Label}"
  Pop $0
  SetCtlColors $0 30343B FFFFFF
  ; 单行编辑框的文字靠上。用一行字高（8u）的输入区，上下各留 5u。
  nsDialogs::CreateControl EDIT ${DEFAULT_STYLES}|${WS_TABSTOP}|${ES_AUTOHSCROLL}|${Style} 0 25u 93u ${Width} 8u "$INSTDIR"
  Pop $DirectoryBox
  SetCtlColors $DirectoryBox 202124 FFFFFF
  nsDialogs::CreateControl STATIC ${DEFAULT_STYLES}|${SS_ETCHEDFRAME}|${SS_NOTIFY} 0 22u 88u ${FrameWidth} 18u ""
  Pop $0
  ${NSD_OnClick} $0 ${Prefix}FocusDirectory
!macroend

!macro ShowOptions Prefix
  Call ${Prefix}muiPageLoadFullWindow
  nsDialogs::Show
  Call ${Prefix}muiPageUnloadFullWindow
  ${NSD_FreeIcon} $Logo
!macroend

Function Options
  ${If} $OldDir == ""
    StrCpy $1 "安装 TreePlay"
    SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:安装"
  ${Else}
    StrCpy $1 "更新 TreePlay"
    SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:更新"
  ${EndIf}
  !insertmacro Header
  !insertmacro PathField "" "安装位置" 0 218u 224u
  ${NSD_CreateBrowseButton} 252u 88u 55u 18u "浏览…"
  Pop $0
  ${NSD_OnClick} $0 Browse
  ${NSD_CreateCheckbox} 22u 125u 260u 18u "创建桌面快捷方式"
  Pop $DesktopBox
  SetCtlColors $DesktopBox 202124 FFFFFF
  ${NSD_SetState} $DesktopBox $DesktopShortcut
  !insertmacro ShowOptions ""
FunctionEnd

Function un.Confirm
  StrCpy $1 "卸载 TreePlay"
  SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:卸载"
  !insertmacro Header
  !insertmacro PathField "un." "卸载位置" ${ES_READONLY} 279u 285u
  ${NSD_CreateLabel} 22u 125u 285u 25u "将移除播放器和快捷方式，保留你的视频文件。"
  Pop $0
  SetCtlColors $0 60656F FFFFFF
  !insertmacro ShowOptions "un."
FunctionEnd

!macro FocusDirectory Prefix
Function ${Prefix}FocusDirectory
  Pop $0
  ${NSD_SetFocus} $DirectoryBox
FunctionEnd
!macroend
!insertmacro FocusDirectory ""
!insertmacro FocusDirectory "un."

Function Browse
  Pop $0
  ${NSD_GetText} $DirectoryBox $1
  nsDialogs::SelectFolderDialog "选择安装位置" "$1"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $DirectoryBox "$0"
  ${EndIf}
FunctionEnd

!macro CheckPlayer Dir
  ${If} ${FileExists} "${Dir}\TreePlay.exe"
    ; 只检查是否可写，避免播放器仍运行时覆盖或迁移一半。
    System::Call 'kernel32::CreateFileW(w "${Dir}\TreePlay.exe", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 == -1
      MessageBox MB_ICONEXCLAMATION "请先退出 TreePlay Preview，并确认安装目录可写后重试。"
      Abort
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
!macroend

Function un.CheckPlayer
  !insertmacro CheckPlayer "$INSTDIR"
FunctionEnd

Function SaveOptions
  ${NSD_GetState} $DesktopBox $DesktopShortcut
  ${NSD_GetText} $DirectoryBox $0
  ; 新目录还不存在时，NSIS 的 GetFullPathName 会返回空串。
  ; 由 Windows 展开路径，创建目录交给安装阶段的 SetOutPath。
  ${GetRoot} "$0" $3
  StrLen $4 "$3"
  StrCpy $1 "$0" 1 $4
  System::Call 'kernel32::GetFullPathNameW(w r0, i ${NSIS_MAX_STRLEN}, w .r2, p 0) i.r4'
  StrCpy $5 "$2" 1 -1
  ${If} $5 == "\"
    StrCpy $2 "$2" -1
  ${EndIf}
  ${If} $3 == ""
  ${OrIf} $1 != "\"
  ${OrIf} $4 <= 0
  ${OrIf} $4 >= ${NSIS_MAX_STRLEN}
  ${OrIf} $2 == ""
  ${OrIf} $2 == "$3"
    MessageBox MB_ICONEXCLAMATION "请选择完整的安装目录，例如 D:\TreePlay-Preview。"
    Abort
  ${EndIf}
  ${If} ${FileExists} "$2"
  ${AndIfNot} ${FileExists} "$2\*.*"
    MessageBox MB_ICONEXCLAMATION "这个位置是文件，请选择一个文件夹。"
    Abort
  ${EndIf}
  StrCpy $INSTDIR "$2"
  ; 卸载后可能还留有用户视频。重装只拦截会覆盖的同名文件和目录。
  ${If} $INSTDIR != $OldDir
    ${If} ${FileExists} "$INSTDIR\TreePlay.exe"
    ${OrIf} ${FileExists} "$INSTDIR\Uninstall.exe"
    ${OrIf} ${FileExists} "$INSTDIR\GPUI.txt"
    ${OrIf} ${FileExists} "$INSTDIR\Shaders"
    ${OrIf} ${FileExists} "$INSTDIR\Demo"
      MessageBox MB_ICONEXCLAMATION "此目录包含同名程序文件或文件夹，请选择其他安装位置。"
      Abort
    ${EndIf}
  ${EndIf}
  ${If} $OldDir != ""
    !insertmacro CheckPlayer "$OldDir"
  ${EndIf}
  ClearErrors
FunctionEnd

!macro ProgressPage Prefix Status
Function ${Prefix}BeginInstall
  ; 最后一页默认沿用关闭按钮文字，安装时单独覆盖这个禁用按钮。
  SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:${Status}"
  ShowWindow $mui.Button.Cancel ${SW_HIDE}
FunctionEnd

Function ${Prefix}FinishInstall
  ${If} ${Abort}
    ShowWindow $mui.Button.Next ${SW_HIDE}
    ShowWindow $mui.Button.Cancel ${SW_SHOW}
    Return
  ${EndIf}
  ; 复用原进度页，NSIS 随后会启用最右侧的“完成”按钮。
  SendMessage $mui.InstFilesPage.ProgressBar ${PBM_GETRANGE} 0 0 $0
  SendMessage $mui.InstFilesPage.ProgressBar ${PBM_SETPOS} $0 0
  SendMessage $mui.InstFilesPage.Text ${WM_SETTEXT} 0 "STR:100%"
FunctionEnd
!macroend
!insertmacro ProgressPage "" "安装中…"
!insertmacro ProgressPage "un." "卸载中…"

; 只给过快的步骤补足阅读时间，进度由 NSIS 按实际执行的指令更新。
!macro StartStep Message
  ${IfNot} ${Silent}
    SendMessage $mui.InstFilesPage.Text ${WM_SETTEXT} 0 "STR:${Message}"
    System::Call 'kernel32::GetTickCount() i.r0'
    StrCpy $StepStarted $0
  ${EndIf}
!macroend

Function FinishStep
  IfSilent done
  System::Call 'kernel32::GetTickCount() i.r0'
  IntOp $0 $0 - $StepStarted
  ${If} $0 >= 0
  ${AndIf} $0 < 500
    IntOp $0 500 - $0
    Sleep $0
  ${EndIf}
  done:
FunctionEnd

; 打包和清理使用同一份清单，避免漏打包或误删用户添加的文件。
!macro ShaderFiles Command Base
  ${Command} "${Base}alpha_correction.hlsl"
  ${Command} "${Base}color_text_raster.hlsl"
  ${Command} "${Base}shaders.hlsl"
!macroend

; 迁移和卸载共用文件清单，只移除本程序的文件和空目录。
!macro RemovePlayer Dir
  Delete "${Dir}\Demo\Chapter 01\Sample.mp4"
  RMDir "${Dir}\Demo\Chapter 01"
  RMDir "${Dir}\Demo"
  !insertmacro ShaderFiles Delete "${Dir}\Shaders\"
  RMDir "${Dir}\Shaders"
  Delete "${Dir}\GPUI.txt"
  Delete "${Dir}\TreePlay.exe"
  Delete "${Dir}\Uninstall.exe"
  RMDir "${Dir}"
!macroend

Section
  SetDetailsPrint none
  !insertmacro StartStep "正在复制播放器和演示视频…"
  ClearErrors
  SetOutPath "$INSTDIR"
  File "${StageDir}/TreePlay.exe"
  File "${StageDir}/GPUI.txt"
  SetOutPath "$INSTDIR\Shaders"
  !insertmacro ShaderFiles File "${StageDir}/Shaders/"
  SetOutPath "$INSTDIR\Demo\Chapter 01"
  File /oname=Sample.mp4 "../tests/assets/样片.mp4"
  SetOutPath "$INSTDIR"
  ${If} ${Errors}
    Abort "文件复制失败，请检查目录权限和磁盘空间。"
  ${EndIf}
  Call FinishStep

  !insertmacro StartStep "正在设置快捷方式…"
  ClearErrors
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

  Call FinishStep
  ${If} $OldDir != ""
  ${AndIf} $OldDir != $INSTDIR
    ${IfNot} ${Silent}
      SendMessage $mui.InstFilesPage.Text ${WM_SETTEXT} 0 "STR:正在清理旧版程序…"
    ${EndIf}
    !insertmacro RemovePlayer "$OldDir"
    ${If} ${FileExists} "$OldDir\TreePlay.exe"
      MessageBox MB_ICONEXCLAMATION "新版已安装，但旧程序未能移除：$OldDir"
    ${EndIf}
  ${EndIf}
SectionEnd

Section "Uninstall"
  SetDetailsPrint none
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
