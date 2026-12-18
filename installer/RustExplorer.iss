; Inno Setup script for the optional RustExplorer Windows installer.
; Build with installer\build-installer.ps1 or the GitHub Actions workflow.
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "RustExplorer"
#define AppPublisher "RustExplorer"
#define AppExeName "rustexplorer.exe"
#define ProjectRoot ".."

[Setup]
AppId={{C74A6E1B-2F4D-4B7A-9E6D-8D5B3A1F9021}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL=https://github.com/marcozsh/rustexplorer
AppSupportURL=https://github.com/marcozsh/rustexplorer/issues
AppUpdatesURL=https://github.com/marcozsh/rustexplorer/releases
DefaultDirName={localappdata}\Programs\RustExplorer
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#ProjectRoot}\target\installer
OutputBaseFilename=RustExplorer-Setup
SetupIconFile={#ProjectRoot}\crates\app\assets\app.ico
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
CloseApplicationsFilter={#AppExeName}
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "contextmenu"; Description: "Add ""Open in RustExplorer"" to folder context menus"; GroupDescription: "Explorer integration:"; Flags: checkedonce
Name: "folderhandler"; Description: "Use RustExplorer as the default folder handler"; GroupDescription: "Explorer integration:"; Flags: unchecked

[Files]
Source: "{#ProjectRoot}\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Registry]
; "Open in RustExplorer" on folders and on the empty background of a folder.
Root: HKCU; Subkey: "Software\Classes\Directory\shell\RustExplorer"; ValueType: string; ValueName: ""; ValueData: "Open in RustExplorer"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\RustExplorer"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\{#AppExeName},0"; Flags: uninsdeletevalue; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\RustExplorer\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\RustExplorer"; ValueType: string; ValueName: ""; ValueData: "Open in RustExplorer"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\RustExplorer"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\{#AppExeName},0"; Flags: uninsdeletevalue; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\RustExplorer\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%V"""; Flags: uninsdeletekey; Tasks: contextmenu

; Optional default folder handler. Previous HKCU values are backed up by [Code]
; and restored on uninstall.
Root: HKCU; Subkey: "Software\Classes\Folder\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""; Tasks: folderhandler
Root: HKCU; Subkey: "Software\Classes\Directory\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""; Tasks: folderhandler

[UninstallDelete]
Type: files; Name: "{app}\installed.flag"

[Code]
const
  BackupKey = 'Software\RustExplorer\InstallerBackup';
  FolderCommandKey = 'Software\Classes\Folder\shell\open\command';
  DirectoryCommandKey = 'Software\Classes\Directory\shell\open\command';

procedure BackupCommand(const Key, Prefix: String);
var
  Value: String;
begin
  if RegQueryStringValue(HKCU, Key, '', Value) then
  begin
    RegWriteDWordValue(HKCU, BackupKey, Prefix + 'HadValue', 1);
    RegWriteStringValue(HKCU, BackupKey, Prefix + 'Value', Value);
  end
  else
    RegWriteDWordValue(HKCU, BackupKey, Prefix + 'HadValue', 0);
end;

procedure RestoreCommand(const Key, Prefix: String);
var
  HadValue: Cardinal;
  Value: String;
begin
  if not RegQueryDWordValue(HKCU, BackupKey, Prefix + 'HadValue', HadValue) then
    Exit;
  if HadValue <> 0 then
  begin
    if RegQueryStringValue(HKCU, BackupKey, Prefix + 'Value', Value) then
      RegWriteStringValue(HKCU, Key, '', Value);
  end
  else
    RegDeleteValue(HKCU, Key, '');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssInstall) and WizardIsTaskSelected('folderhandler') then
  begin
    if not RegValueExists(HKCU, BackupKey, 'FolderHandlerInstalled') then
    begin
      BackupCommand(FolderCommandKey, 'Folder');
      BackupCommand(DirectoryCommandKey, 'Directory');
      RegWriteDWordValue(HKCU, BackupKey, 'FolderHandlerInstalled', 1);
    end;
  end;
  if CurStep = ssPostInstall then
  begin
    SaveStringToFile(ExpandConstant('{app}\installed.flag'), 'installed', False);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Installed: Cardinal;
begin
  if CurUninstallStep = usUninstall then
  begin
    if RegQueryDWordValue(HKCU, BackupKey, 'FolderHandlerInstalled', Installed) and (Installed <> 0) then
    begin
      RestoreCommand(FolderCommandKey, 'Folder');
      RestoreCommand(DirectoryCommandKey, 'Directory');
    end;
    RegDeleteValue(HKCU, BackupKey, 'FolderHadValue');
    RegDeleteValue(HKCU, BackupKey, 'FolderValue');
    RegDeleteValue(HKCU, BackupKey, 'DirectoryHadValue');
    RegDeleteValue(HKCU, BackupKey, 'DirectoryValue');
    RegDeleteValue(HKCU, BackupKey, 'FolderHandlerInstalled');
    RegDeleteKeyIfEmpty(HKCU, BackupKey);
    RegDeleteKeyIfEmpty(HKCU, 'Software\RustExplorer');
  end;
end;
