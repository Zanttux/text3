# Windows start-up split and working set by module (#663, #327), on the
# Text³ build that run-windows.ps1 unpacked. Run it after that script:
#
#   powershell -ExecutionPolicy Bypass -File windows-details.ps1
#
# About 4 minutes; Text³ windows open and close by themselves. It installs
# nothing, uses scratch settings, and stops only the Text³ it started.
# Results: %TEMP%\text3-bench\details\ (text files only).

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:TEMP 'text3-bench'
$out = Join-Path $root 'details'
$t3 = Get-ChildItem (Join-Path $root 'text3') -Recurse -Filter text3.exe | Select-Object -First 1
if (-not $t3) { throw 'Run run-windows.ps1 first: no Text3 build found.' }
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force $out | Out-Null
$map = Join-Path $out 'wsmap.ps1'
Invoke-WebRequest -UseBasicParsing https://raw.githubusercontent.com/Zanttux/text3/v0.2.7/scripts/bench/wsmap.ps1 -OutFile $map

$file = Join-Path $out 'lines.txt'
[IO.File]::WriteAllLines($file, [string[]](1..2000 | ForEach-Object { "Line $_ of a plain text file for the measurement." }))

$env:TEXT3_NO_SESSION = '1'
function Start-One([string[]]$argv, [string]$renderer, [string]$probe) {
    $profileDir = Join-Path $out ('p' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory $profileDir | Out-Null
    $env:TEXT3_CONFIG_DIR = Join-Path $profileDir 'config'
    $env:TEXT3_RECOVERY_DIR = Join-Path $profileDir 'recovery'
    $env:TEXT3_MEASURE_STARTUP = $probe
    if ($renderer) { $env:TEXT3_RENDERER = $renderer }
    else { Remove-Item Env:TEXT3_RENDERER -ErrorAction SilentlyContinue }
    $a = @{ FilePath = $t3.FullName; PassThru = $true }
    if ($argv) { $a.ArgumentList = $argv }
    $spawn = [DateTime]::UtcNow
    $p = Start-Process @a
    [pscustomobject]@{ P = $p; Spawn = $spawn; Dir = $profileDir }
}
function Stop-One($run) {
    if (-not $run.P.HasExited) { $run.P.Kill(); $run.P.WaitForExit() }
    Start-Sleep -Milliseconds 300
    Remove-Item -Recurse -Force $run.Dir -ErrorAction SilentlyContinue
}

# 1. Start-up: how long before main(), then Text3's own marks.
$epoch = [DateTime]::new(1970, 1, 1, 0, 0, 0, [DateTimeKind]::Utc)
$rows = @()
foreach ($i in 0..11) {
    $probe = Join-Path $out "probe-$i.txt"
    $run = Start-One @("`"$file`"") '' $probe
    $n = 0
    while (-not (Test-Path $probe) -and $n -lt 100) { Start-Sleep -Milliseconds 100; $n++ }
    Start-Sleep -Milliseconds 700
    $line = if (Test-Path $probe) { (Get-Content $probe -Raw).Trim() } else { '' }
    if ($line -match 'main_epoch_us=(\d+)') {
        $created = $run.P.StartTime.ToUniversalTime()
        $main = [double]$Matches[1] / 1000
        $rows += 'run {0}: spawn_to_process_ms={1:N1} process_to_main_ms={2:N1} {3}' -f $i,
            ($created - $run.Spawn).TotalMilliseconds, ($main - ($created - $epoch).TotalMilliseconds), $line
    } else { $rows += "run ${i}: no measurement" }
    Stop-One $run
    Remove-Item $probe -ErrorAction SilentlyContinue
    Write-Host "start-up $($i + 1) of 12"
}
$rows | Out-File (Join-Path $out 'startup.txt') -Encoding utf8

# 2. Working set by module, 10 s after the start.
foreach ($renderer in '', 'wgpu') {
    foreach ($what in 'empty', 'file') {
        $name = "ws-$(if ($renderer) { $renderer } else { 'default' })-$what"
        Write-Host "memory: $name"
        $argv = if ($what -eq 'file') { @("`"$file`"") } else { $null }
        $run = Start-One $argv $renderer (Join-Path $out 'unused.txt')
        Start-Sleep -Seconds 10
        & $map -ProcId $run.P.Id -Out (Join-Path $out "$name.txt")
        Stop-One $run
    }
}
Remove-Item $map, $file, (Join-Path $out 'unused.txt') -ErrorAction SilentlyContinue
Write-Host "`nDone. Results: $out"
Start-Process explorer.exe $out
