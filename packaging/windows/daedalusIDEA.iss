; Inno Setup script for daedalusIDEA. Built by scripts/package-windows.ps1:
;   iscc /DAppVersion=<ver> /DSourceExe=<path\daedalus.exe> /DOutDir=<dist> daedalusIDEA.iss
; Per-user install by default (no admin prompt); can be switched to all users.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\dist\daedalus.exe"
#endif
#ifndef OutDir
  #define OutDir "..\..\dist"
#endif

[Setup]
AppId={{6B0F3C2E-6D1A-4E8B-9F2C-DAED0A1D5EA1}
AppName=daedalusIDEA
AppVersion={#AppVersion}
AppPublisher=daedalus
DefaultDirName={autopf}\daedalusIDEA
DefaultGroupName=daedalusIDEA
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutDir}
OutputBaseFilename=daedalusIDEA-{#AppVersion}-windows-x64-setup
SetupIconFile=..\icons\daedalus.ico
UninstallDisplayIcon={app}\daedalus.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=no

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "addtopath"; Description: "Add daedalus to PATH"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\icons\daedalus.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme

[Icons]
Name: "{group}\daedalusIDEA"; Filename: "{app}\daedalus.exe"; IconFilename: "{app}\daedalus.ico"
Name: "{group}\Uninstall daedalusIDEA"; Filename: "{uninstallexe}"
Name: "{autodesktop}\daedalusIDEA"; Filename: "{app}\daedalus.exe"; IconFilename: "{app}\daedalus.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{app}'))

[Run]
Filename: "{app}\daedalus.exe"; Description: "{cm:LaunchProgram,daedalusIDEA}"; Flags: nowait postinstall skipifsilent

[Code]
function NeedsAddPath(Dir: string): Boolean;
var
  Path: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Path) then
    Path := '';
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Path) + ';') = 0;
end;
