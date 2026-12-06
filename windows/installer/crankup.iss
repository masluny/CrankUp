; CrankUp installer for Windows 10/11 x64 (Inno Setup 6).
; Built by GitHub Actions: ISCC /DAppVersion=2.8.2 windows\installer\crankup.iss
#ifndef AppVersion
  #define AppVersion "2.8.2"
#endif

[Setup]
; Same AppId as Copperline (the name until 2.2), so this setup replaces it in Apps.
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
; Windows 10 1903 and later ship .NET Framework 4.8.
MinVersion=10.0.18362
OutputDir=..\..\dist
OutputBaseFilename=CrankUp-{#AppVersion}-Windows-Setup
SetupIconFile=..\src\CrankUp.ico
UninstallDisplayIcon={app}\CrankUp.exe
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
Source: "..\out\CrankUp.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\out\CrankUpDSP.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src\Preset.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\CrankUp"; Filename: "{app}\CrankUp.exe"
Name: "{autodesktop}\CrankUp"; Filename: "{app}\CrankUp.exe"; Tasks: desktopicon

[Registry]
; Presets: .crankup files, and .copper files from Copperline, show the preset icon and open in CrankUp.
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset"; ValueType: string; ValueName: ""; ValueData: "CrankUp Preset"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\Preset.ico"
Root: HKA; Subkey: "Software\Classes\CrankUp.Preset\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CrankUp.exe"" ""%1"""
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

[Code]
// Upgrading from Copperline: a folder named Copperline becomes CrankUp next to it, and the
// old program files are removed once the new ones are in place. The app copies the settings.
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
