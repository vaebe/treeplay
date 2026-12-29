[Setup]
AppId=local.treeplay.desktop
AppName=TreePlay
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\TreePlay
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=TreePlay.ico
UninstallDisplayIcon={app}\TreePlay.exe
OutputBaseFilename=TreePlay-{#AppVersion}-Windows-x64-Setup
Compression=lzma2/fast
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=yes
UsePreviousAppDir=yes
DisableDirPage=auto
DisableProgramGroupPage=yes
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\TreePlay"; Filename: "{app}\TreePlay.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\TreePlay"; Filename: "{app}\TreePlay.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\TreePlay.exe"; Description: "{cm:LaunchProgram,TreePlay}"; Flags: nowait postinstall skipifsilent unchecked
