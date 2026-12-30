# Intel Open Image Denoise, the denoiser Harold's denoiser imager runs (crates/aztek_render/src/oidn.rs): the official
# release build for 64-bit Windows, checked against its published SHA-256. Apache-2.0; its notices go with the program
# (THIRD_PARTY.md).
#   tools\oidn\fetch-oidn.ps1 <folder>
# Unpacks bin\ and doc\ into <folder> and returns <folder>. Nothing is downloaded when it is already there.
param([Parameter(Mandatory = $true)][string]$Dest)
$ErrorActionPreference = "Stop"
. "$PSScriptRoot\..\bundle\versions.ps1"

$version = $AztekOidnVersion
$sum = "f11f91bc072a5e3a564515724cb72ab8fcfbc445c84a84c197ff9b16cc01396f"
$stamp = Join-Path $Dest ".aztek-oidn-$version"
if (Test-Path $stamp) { return (Resolve-Path $Dest).Path }

$name = "oidn-$version.x64.windows"
$url = "https://github.com/RenderKit/oidn/releases/download/v$version/$name.zip"
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("aztek-oidn-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    Write-Host "Downloading Open Image Denoise ${version}: $url"
    Invoke-WebRequest -Uri $url -OutFile "$tmp\oidn.zip" -UseBasicParsing
    $got = (Get-FileHash "$tmp\oidn.zip" -Algorithm SHA256).Hash.ToLower()
    if ($got -ne $sum) { throw "Open Image Denoise download: checksum mismatch" }
    Expand-Archive "$tmp\oidn.zip" -DestinationPath $tmp
    if (Test-Path $Dest) { Remove-Item $Dest -Recurse -Force }
    New-Item -ItemType Directory -Force $Dest | Out-Null
    Move-Item "$tmp\$name\bin" (Join-Path $Dest "bin")
    Move-Item "$tmp\$name\doc" (Join-Path $Dest "doc")
    New-Item -ItemType File $stamp | Out-Null
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
return (Resolve-Path $Dest).Path
