; Script Inno Setup para gerar o instalador oficial do silicon (Windows x64)
; Pré-requisito: publicar o app em ..\dist-release\ (silicon.exe, silicon_engine.dll, LEIA-ME.txt)
; Uso: iscc installer\silicon.iss

#define MyAppName "silicon"
#define MyAppVersion "0.20.0"
#define MyAppPublisher "Void Studio"
#define MyAppURL "https://www.voidstudio.com.br"
#define MyAppExeName "silicon.exe"

[Setup]
AppId={{9E3B5D7F-4C2A-4A1E-8B6D-5F1A2C3D4E5F}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
LicenseFile=..\LICENSE
OutputDir=..\dist-installer
OutputBaseFilename=silicon-Setup-v{#MyAppVersion}-x64
SetupIconFile=..\Assets\app.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "pawnio"; Description: "Instalar driver PawnIO via winget (necessário para temperatura/consumo da CPU)"; GroupDescription: "Drivers de sensores:"; Flags: unchecked

[Files]
Source: "..\dist-release\silicon.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist-release\silicon_engine.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\dist-release\LEIA-ME.txt"; DestDir: "{app}"; Flags: ignoreversion

Source: "..\dist-release\silicon-cli-win-x64.exe"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{localappdata}\Microsoft\WindowsApps\winget.exe"; Parameters: "install --id namazso.PawnIO --exact --source winget --accept-source-agreements --accept-package-agreements"; StatusMsg: "Instalando driver PawnIO..."; Flags: skipifdoesntexist waituntilterminated; Tasks: pawnio
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
