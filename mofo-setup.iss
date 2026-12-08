#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppName=Mofo Language
AppVersion={#AppVersion}
DefaultDirName={autopf}\MofoLanguage
DefaultGroupName=Mofo Language
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=setup
Compression=lzma
SolidCompression=yes

[Files]
; Copy the binary to the installation directory
Source: "target\release\mofo.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
; Create a desktop shortcut
Name: "{userdesktop}\Mofo Language"; Filename: "{app}\mofo.exe"
; Create a Start Menu shortcut
Name: "{group}\Mofo Language"; Filename: "{app}\mofo.exe"

[Run]
; Verify installed binary after setup
Filename: "{app}\mofo.exe"; Parameters: "--version"; Description: "Verify Mofo Language installation"; Flags: postinstall nowait skipifsilent
