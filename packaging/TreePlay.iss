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
DisableDirPage=no
DisableProgramGroupPage=yes
CloseApplications=yes

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\TreePlay"; Filename: "{app}\TreePlay.exe"

[Run]
Filename: "{app}\TreePlay.exe"; Description: "{cm:LaunchProgram,TreePlay}"; Flags: nowait postinstall skipifsilent unchecked
