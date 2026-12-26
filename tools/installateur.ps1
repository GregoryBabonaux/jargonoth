# Construit l'installateur Windows. Les DLL Visual C++ sont posées à côté de l'exe : un Windows neuf
# ne les a pas, et l'app comme le moteur de transcription en ont besoin.
param([string]$TargetDir = "target")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -products * -latest -property installationPath
$crt = Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" | Sort-Object FullName | Select-Object -Last 1
if (-not $crt) { throw "DLL Visual C++ introuvables dans $vs" }
$resources = @{}
New-Item -ItemType Directory -Force "$TargetDir\vcredist" | Out-Null
foreach ($name in "msvcp140.dll", "msvcp140_1.dll", "vcruntime140.dll", "vcruntime140_1.dll") {
    $file = Join-Path $crt.FullName $name
    if (-not (Test-Path $file)) { throw "$file introuvable" }
    # Chemin relatif : Tauri lit mal une lettre de lecteur.
    Copy-Item $file "$TargetDir\vcredist" -Force
    $resources["$TargetDir/vcredist/$name"] = $name
}
$config = Join-Path ([IO.Path]::GetTempPath()) "jargonoth-installateur.json"
$json = @{ bundle = @{ resources = $resources } } | ConvertTo-Json -Depth 4
[IO.File]::WriteAllText($config, $json)
$env:CARGO_TARGET_DIR = $TargetDir
npx --yes "@tauri-apps/cli@2.13.1" build --config $config
exit $LASTEXITCODE
