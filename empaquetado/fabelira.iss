; Instalador de Windows (Inno Setup 6). Lo llama empaquetado/windows.sh.
; Se instala solo para quien lo abre, así que no pide permisos de administrador.
[Setup]
AppId={{8E5A9C91-7883-49C7-ACE0-A6AC8401878F}
AppName=Fabelira
AppVersion={#Version}
AppPublisher=Fabelira
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\Fabelira
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
DisableDirPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Salida}
OutputBaseFilename=Fabelira-x86_64
SetupIconFile={#Raiz}\recursos\fabelira.ico
UninstallDisplayIcon={app}\Fabelira.exe
UninstallDisplayName=Fabelira
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[InstallDelete]
; lo de la versión anterior no se mezcla con lo nuevo
Type: filesandordirs; Name: "{app}\python"
Type: filesandordirs; Name: "{app}\motor"
Type: filesandordirs; Name: "{app}\recursos"

[Files]
Source: "{#Piezas}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Tasks]
Name: escritorio; Description: "Crear un acceso directo en el escritorio"

[Icons]
Name: "{autoprograms}\Fabelira"; Filename: "{app}\Fabelira.exe"; AppUserModelID: "Fabelira"
Name: "{autodesktop}\Fabelira"; Filename: "{app}\Fabelira.exe"; AppUserModelID: "Fabelira"; Tasks: escritorio

[Run]
Filename: "{app}\Fabelira.exe"; Description: "Abrir Fabelira"; Flags: nowait postinstall skipifsilent
; al actualizar desde la propia aplicación, se vuelve a abrir sola
Filename: "{app}\Fabelira.exe"; Flags: nowait; Check: Reabrir

[Code]
function Reabrir: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:ABRIR|0}') = '1');
end;
