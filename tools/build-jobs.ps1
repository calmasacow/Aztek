# Prints how many jobs a build may run at once on this Windows machine, so that it leaves room for everything else.
# tools/build-jobs.sh says how the number is worked out: change both together. The parameters are for its test.
param(
    [int]$Cores = [Environment]::ProcessorCount,
    [long]$FreeMB = -1
)
$ErrorActionPreference = "Stop"

if ($env:AZTEK_JOBS) {
    if ($env:AZTEK_JOBS -notmatch '^[1-9][0-9]*$') { throw "AZTEK_JOBS is '$env:AZTEK_JOBS': give a number of jobs, 1 or more" }
    Write-Host "Building with $env:AZTEK_JOBS jobs at once (AZTEK_JOBS)."
    return [int]$env:AZTEK_JOBS
}

# What can't be read is taken as little: a slow build is better than a frozen machine.
if ($FreeMB -lt 0) {
    try { $FreeMB = [long]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1024) } catch { $FreeMB = 4096 }
}
$jobs = if ($Cores -lt 8) { $Cores - 1 } else { $Cores - 2 }
$jobs = [Math]::Min($jobs, [Math]::Floor(($FreeMB - 2048) / 2048))
foreach ($cap in $env:CARGO_BUILD_JOBS, $env:CMAKE_BUILD_PARALLEL_LEVEL) {
    if ($cap -match '^[1-9][0-9]*$') { $jobs = [Math]::Min($jobs, [int]$cap) }
}
$jobs = [int][Math]::Max($jobs, 1)
Write-Host "Building with $jobs job(s) at once: $Cores cores, $([Math]::Floor($FreeMB / 1024)) GB of memory free. AZTEK_JOBS=<n> sets another number."
return $jobs
