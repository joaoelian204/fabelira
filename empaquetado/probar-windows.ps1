# Comprueba el instalador recién creado en un Windows de verdad: lo instala, abre la ventana, lo actualiza y lo quita.
# Solo para máquinas de prueba, como las de GitHub: instala y desinstala Fabelira de verdad.
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'Esto instala y desinstala Fabelira: solo se usa en máquinas de prueba.' }
$raiz = Split-Path $PSScriptRoot; $instalador = "$raiz\dist\Fabelira-x86_64.exe"; $app = "$env:LOCALAPPDATA\Programs\Fabelira"
$version = (Select-String -Path "$raiz\Cargo.toml" -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
$callado = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CLOSEAPPLICATIONS'
$env:FABELIRA_REPO = ''
function Falla($t) { throw "✗ $t" }
function Abierta { Get-Process Fabelira -ErrorAction SilentlyContinue | Where-Object MainWindowTitle }
function Espera-Ventana($s) { foreach ($i in 1..$s) { if (Abierta) { return $true }; Start-Sleep 1 }; $false }

$esperada = (Get-Content "$instalador.sha256").Split(' ')[0]
if ((Get-FileHash $instalador).Hash -ne $esperada) { Falla 'la huella no coincide' }
Write-Output '✓ huella'

$p = Start-Process $instalador $callado -Wait -PassThru
if ($p.ExitCode) { Falla "el instalador terminó con $($p.ExitCode)" }
foreach ($f in "$app\Fabelira.exe", "$app\python\python.exe", "$([Environment]::GetFolderPath('Programs'))\Fabelira.lnk") { if (-not (Test-Path $f)) { Falla "falta $f" } }
Write-Output '✓ se instala sin administrador y con acceso directo'

$dice = (& "$app\Fabelira.exe" --version | Out-String).Trim()
if ($dice -ne "Fabelira $version") { Falla "dice «$dice» y no $version" }
Write-Output "✓ versión $version"

$prueba = @'
import json, sys
sys.path.insert(0, sys.argv[1])
import actualizar, conectar, equipo, llavero, servicio, colab_cli.cli
larga = json.dumps({"token": "t" * 2000, "refresh_token": "r" * 103, "client_id": "c" * 72, "client_secret": "s" * 35})
llavero.guardar(larga)
assert json.loads(llavero.leer())["refresh_token"] == "r" * 103
llavero.borrar()
assert llavero.leer() is None
with equipo.despierto():
    pass
'@
Set-Content "$env:TEMP\motor.py" $prueba -Encoding utf8
& "$app\python\python.exe" -X utf8 -B -s "$env:TEMP\motor.py" "$app\motor"
if ($LASTEXITCODE) { Falla 'el motor no funciona' }
Write-Output '✓ motor y cartera de contraseñas'

function Foto($nombre) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $a = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $b = New-Object System.Drawing.Bitmap $a.Width, $a.Height
    [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($a.Location, [System.Drawing.Point]::Empty, $a.Size)
    New-Item -ItemType Directory -Force "$raiz\target\fotos" | Out-Null
    $b.Save("$raiz\target\fotos\$nombre.png")
}
Start-Process "$app\Fabelira.exe"
if (-not (Espera-Ventana 20)) { Falla 'la ventana no abrió' }
Start-Sleep 8
if (-not (Abierta)) { Falla 'la ventana se cerró sola' }
Foto 'ventana'
Add-Type -Name Marco -Namespace Win -MemberDefinition '[StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, D, B; } [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);'
$r = New-Object Win.Marco+R; [Win.Marco]::GetWindowRect((Abierta).MainWindowHandle, [ref]$r) | Out-Null
$zona = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
Write-Output "  ventana $($r.L),$($r.T) a $($r.D),$($r.B) en una zona de $($zona.Width)x$($zona.Height)"
if ($r.L -lt -10 -or $r.T -lt 0 -or $r.D -gt $zona.Right + 10 -or $r.B -gt $zona.Bottom + 10) { Falla 'la ventana no cabe en la pantalla' }
Write-Output '✓ la ventana abre y sigue abierta'

# Como al pulsar «Reiniciar»: se cierra la ventana y el instalador la vuelve a abrir
Set-Content "$env:LOCALAPPDATA\Fabelira\prueba.txt" 'x'
(Abierta).CloseMainWindow() | Out-Null
foreach ($i in 1..15) { if (-not (Get-Process Fabelira -ErrorAction SilentlyContinue)) { break }; Start-Sleep 1 }
if (Get-Process Fabelira -ErrorAction SilentlyContinue) { Falla 'no se cierra' }
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Fabelira\version-nueva" | Out-Null
Copy-Item $instalador "$env:LOCALAPPDATA\Fabelira\version-nueva\"
& "$app\python\python.exe" -X utf8 -B -s "$app\motor\actualizar.py" abrir "$app\Fabelira.exe"
if (-not (Espera-Ventana 60)) { Falla 'no se volvió a abrir después de actualizar' }
if (-not (Test-Path "$env:LOCALAPPDATA\Fabelira\prueba.txt")) { Falla 'actualizar borró los datos' }
Write-Output '✓ se actualiza, vuelve a abrir y conserva los datos'
Get-Process Fabelira | Stop-Process -Force; Start-Sleep 2

Start-Process "$app\unins000.exe" $callado -Wait
foreach ($i in 1..15) { if (-not (Test-Path "$app\Fabelira.exe")) { break }; Start-Sleep 1 }
if (Test-Path "$app\Fabelira.exe") { Falla 'no se desinstala' }
Write-Output '✓ se desinstala'
