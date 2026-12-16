; CrankUp installer for Windows 10/11 x64 (Inno Setup 6): CrankUp 3, drawn with Rune.
; Built by GitHub Actions after `cargo build --release` in desktop/:
;   ISCC /DAppVersion=3.0.0 windows\installer\crankup.iss
#ifndef AppVersion
  #define AppVersion "3.0.0"
#endif
#ifndef Bin
  #define Bin "..\..\desktop\target\release"
#endif

[Setup]
; The AppId of CrankUp 2.x and of Copperline (the name until 2.2), so this setup replaces either
; in place and in Apps.
AppId={{8C1E2B5A-6D3F-4B8E-9A71-3C0F5D2E4B19}
AppName=CrankUp
AppVersion={#AppVersion}
AppVerName=CrankUp {#AppVersion}
AppPublisher=masluny
AppPublisherURL=https://github.com/masluny/CrankUp
DefaultDirName={autopf}\CrankUp
DefaultGroupName=CrankUp
DisableProgramGroupPage=yes
; Per-user by default, so no administrator prompt; an admin can choose all users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.18362
OutputDir=..\..\dist
OutputBaseFilename=CrankUp-{#AppVersion}-Windows-Setup
SetupIconFile=..\src\CrankUp.ico
UninstallDisplayIcon={app}\CrankUp.ico
UninstallDisplayName=CrankUp
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
; Registers .crankup presets, so Explorer refreshes their icons after setup.
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; One program: the interface, the engine and the ASIO host, with the C runtime linked in.
Source: "{#Bin}\CrankUp.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src\CrankUp.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src\Preset.ico"; DestDir: "{app}"; Flags: ignoreversion
; The Nunito typeface is built into the program; its licence goes with it.
Source: "..\..\desktop\assets\fonts\Nunito-OFL.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\CrankUp"; Filename: "{app}\CrankUp.exe"; IconFilename: "{app}\CrankUp.ico"
Name: "{autodesktop}\CrankUp"; Filename: "{app}\CrankUp.exe"; IconFilename: "{app}\CrankUp.ico"; Tasks: desktopicon

[Registry]
; Presets: .crankup files, and .copper files from Copperline, show the preset icon and open in CrankUp.
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset"; ValueType: string; ValueName: ""; ValueData: "CrankUp Preset"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\Preset.ico"
; The file comes as a file:/// link, which a running CrankUp takes over instead of a second copy.
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CrankUp.exe"" ""file:///%1"""
Root: HKA; Subkey: "Software\Classes\.crankup"; ValueType: string; ValueName: ""; ValueData: "CrankUp.Preset"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.crankup\OpenWithProgids"; ValueType: string; ValueName: "CrankUp.Preset"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.copper"; ValueType: string; ValueName: ""; ValueData: "CrankUp.Preset"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.copper\OpenWithProgids"; ValueType: string; ValueName: "CrankUp.Preset"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty

[Run]
Filename: "{app}\CrankUp.exe"; Description: "{cm:LaunchProgram,CrankUp}"; Flags: nowait postinstall skipifsilent

[InstallDelete]
; Shortcuts from when the app was called Copperline.
Type: files; Name: "{autoprograms}\Copperline.lnk"
Type: files; Name: "{autodesktop}\Copperline.lnk"
; The engine library of CrankUp 2.x: version 3 has the engine inside CrankUp.exe.
Type: files; Name: "{app}\CrankUpDSP.dll"

[Code]
// Upgrading from Copperline: a folder named Copperline becomes CrankUp next to it, and the
// old program files are removed once the new ones are in place. The app keeps the session and
// My Presets in %LOCALAPPDATA%\CrankUp, where CrankUp 2.x left them.
var
  LegacyDir: String;

function InitializeSetup(): Boolean;
begin
  if not RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8C1E2B5A-6D3F-4B8E-9A71-3C0F5D2E4B19}_is1',
    'Inno Setup: App Path', LegacyDir) then LegacyDir := '';
  if not FileExists(AddBackslash(LegacyDir) + 'Copperline.exe') then LegacyDir := '';
  Result := True;
end;

procedure InitializeWizard();
var
  Dir: String;
begin
  Dir := RemoveBackslashUnlessRoot(WizardForm.DirEdit.Text);
  if CompareText(ExtractFileName(Dir), 'Copperline') = 0 then
    WizardForm.DirEdit.Text := AddBackslash(ExtractFileDir(Dir)) + 'CrankUp';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Old: String;
begin
  if (CurStep <> ssPostInstall) or (LegacyDir = '') then Exit;
  Old := AddBackslash(LegacyDir);
  DeleteFile(Old + 'Copperline.exe');
  DeleteFile(Old + 'CopperDSP.dll');
  if CompareText(RemoveBackslashUnlessRoot(LegacyDir), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0 then
  begin
    DeleteFile(Old + 'unins000.exe');
    DeleteFile(Old + 'unins000.dat');
    RemoveDir(LegacyDir);
  end;
end;
