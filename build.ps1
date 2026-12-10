# Compila "ScaleTools" en release y deja una copia con nombre final.
# Uso: abre PowerShell en la raiz del proyecto y ejecuta  .\build.ps1
# (si PowerShell bloquea scripts:  powershell -ExecutionPolicy Bypass -File .\build.ps1)
$ErrorActionPreference = "Stop"

cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Copy-Item "target\release\ScaleTools.exe" -Destination "ScaleTools.exe" -Force
Write-Host ""
Write-Host "Listo: $(Join-Path (Get-Location) 'ScaleTools.exe')"