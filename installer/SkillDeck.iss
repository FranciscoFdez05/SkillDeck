; Instalador de SkillDeck. Lo compila scripts\package.ps1, que define AppVersion,
; Arch (x64, x86 o arm64) y SourceExe.
#ifndef AppVersion
  #error Falta AppVersion: usa scripts\package.ps1
#endif
; Solo las pruebas de actualizacion usan otros, para no tocar una instalacion real.
#ifndef AppGuid
  #define AppGuid "7E0B6C52-3F0D-4C39-9A57-5D1C2B8E4F16"
#endif
#ifndef AppName
  #define AppName "SkillDeck"
#endif
#ifndef OutputDir
  #define OutputDir "..\target\dist"
#endif

[Setup]
; No cambiar nunca: identifica la app para actualizarla en vez de duplicarla.
AppId={{{#AppGuid}}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=FranciscoFdez05
AppPublisherURL=https://github.com/FranciscoFdez05
AppSupportURL=https://github.com/FranciscoFdez05/SkillDeck/issues
AppUpdatesURL=https://github.com/FranciscoFdez05/SkillDeck/releases
AppCopyright=© 2026 FranciscoFdez05
UninstallDisplayName={#AppName}
VersionInfoVersion={#AppVersion}
VersionInfoProductTextVersion={#AppVersion}
VersionInfoDescription=Instalador de SkillDeck, gestor de skills de Claude Code
; Por usuario y sin administrador: queda en %LOCALAPPDATA%\Programs\SkillDeck.
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
#if Arch == "x64"
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#elif Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#elif Arch != "x86"
  #error Arch tiene que ser x64, x86 o arm64
#endif
MinVersion=10.0
SetupIconFile=..\assets\logo.ico
UninstallDisplayIcon={app}\SkillDeck.exe
LicenseFile=..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=SkillDeck-{#AppVersion}-win-{#Arch}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

; Los datos del usuario (%LOCALAPPDATA%\SkillDeck) no se tocan ni al actualizar
; ni al desinstalar.
[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "SkillDeck.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\SkillDeck.exe"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\SkillDeck.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\SkillDeck.exe"; Description: "{cm:LaunchProgram,SkillDeck}"; Flags: nowait postinstall skipifsilent
; Al actualizar desde el propio programa (src\core\update.rs), que se cierra antes.
Filename: "{app}\SkillDeck.exe"; Flags: nowait; Check: MustRelaunch

[Code]
function MustRelaunch: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:relaunch|0}') = '1');
end;
