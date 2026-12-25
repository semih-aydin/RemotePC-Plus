; RemotePC+ v3.0 Windows Installer (Inno Setup)
#define MyAppName "RemotePC+"
#define MyAppVersion "3.0.0"
#define MyAppPublisher "Semih Aydin"
#define MyAppURL "https://github.com/semih-aydin/RemotePC-Plus"
#define MyAppExeName "RemotePCPlus.exe"

[Setup]
AppId={{8E9A7B2C-4F1D-4C2B-9A3E-1D5F6A7B8C9D}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\dist_installer
OutputBaseFilename=RemotePCPlus-Setup
SetupIconFile=..\tray\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "autostart"; Description: "Start RemotePC+ automatically when Windows starts"; GroupDescription: "System Integration:"; Flags: checkedonce
Name: "firewall"; Description: "Allow RemotePC+ ports (TCP 5000/5443, UDP 5055) in Windows Firewall"; GroupDescription: "System Integration:"; Flags: checkedonce

[Files]
Source: "..\rust\app\target\release\RemotePCPlus.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\settings.json"; DestDir: "{app}"; Flags: onlyifdoesntexist
Source: "..\scripts\firewall_setup.bat"; DestDir: "{app}\scripts"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "RemotePCPlus"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""RemotePC+ HTTP (5000)"" dir=in action=allow protocol=TCP localport=5000"; Flags: runhidden; Tasks: firewall
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""RemotePC+ HTTPS (5443)"" dir=in action=allow protocol=TCP localport=5443"; Flags: runhidden; Tasks: firewall
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""RemotePC+ UDP Discovery (5055)"" dir=in action=allow protocol=UDP localport=5055"; Flags: runhidden; Tasks: firewall
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
