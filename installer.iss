; Instalador de Windows (Inno Setup 6) de ScaleTools.
;
; La version NO se escribe aqui: la inyecta build_instalador.ps1 desde
; Cargo.toml (fuente unica de verdad):
;     iscc /DAppVersion=1.0.0 "/DAppTitle=ScaleTools 1.0.0" ^
;          /DOutputName=ScaleTools_1.0.0_Win_x64_Installer installer.iss
;
; Requiere "ScaleTools.exe" en la raiz (build.ps1 / cargo build --release).
;
; AppId fijo: permite actualizar sobre la version anterior y que el
; desinstalador sea el mismo entre versiones. NO cambiar.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppTitle
  #define AppTitle "ScaleTools"
#endif
#ifndef OutputName
  #define OutputName "ScaleTools_Win_x64_Installer"
#endif

#define AppName "ScaleTools"
#define AppExe "ScaleTools.exe"

[Setup]
AppId={{588E531E-7426-4A99-96DE-75E99BB3CC60}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppTitle}
AppPublisher=JAPR
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
OutputDir=dist-installers
OutputBaseFilename={#OutputName}
SetupIconFile=scale.ico
UninstallDisplayIcon={app}\{#AppExe}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Instala en C:\Archivos de programa (pide permisos de administrador).
PrivilegesRequired=admin
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
; La app no guarda preferencias; no hay que cerrar nada.
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "ScaleTools.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
; Alias en el Escritorio (marcado por defecto en la pantalla de tareas).
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
