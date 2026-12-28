# Why Windows needs time before Text³'s main() (#663). `text3.exe --version`
# leaves main() at once, so its run time is process creation, loading and any
# scan of the file. The same is timed for copies and for reference programs.
#
#   powershell -ExecutionPolicy Bypass -File windows-premain.ps1
#
# Under a minute, no windows, no administrator rights; it changes no setting.
# Uses the Text³ build that run-windows.ps1 unpacked, or -Exe PATH.
# Result: %TEMP%\text3-bench\premain.txt

param([string]$Exe, [int]$Runs = 10)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:TEMP 'text3-bench'
if (-not $Exe) { $Exe = (Get-ChildItem (Join-Path $root 'text3') -Recurse -Filter text3.exe | Select-Object -First 1).FullName }
if (-not $Exe) { throw 'Run run-windows.ps1 first: no Text3 build found.' }
$work = Join-Path $root 'premain'
$other = Join-Path $env:LOCALAPPDATA 'text3-bench-premain'
foreach ($d in $work, $other) { New-Item -ItemType Directory -Force $d | Out-Null }
$lines = New-Object Collections.Generic.List[string]

function Measure-Start([string]$name, [string]$path, [string]$argument, [switch]$Shell) {
    $wall = @(); $cpu = @()
    foreach ($i in 1..$Runs) {
        $info = New-Object Diagnostics.ProcessStartInfo $path, $argument
        # -Shell starts it as Explorer does; otherwise a plain CreateProcess.
        $info.UseShellExecute = [bool]$Shell
        if ($Shell) { $info.WindowStyle = 'Hidden' }
        else {
            $info.CreateNoWindow = $true
            $info.RedirectStandardOutput = $true
            $info.RedirectStandardError = $true
        }
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $p = [Diagnostics.Process]::Start($info)
        $made = $clock.Elapsed.TotalMilliseconds
        if (-not $Shell) { $p.StandardOutput.ReadToEnd() | Out-Null }
        $p.WaitForExit()
        $wall += $clock.Elapsed.TotalMilliseconds
        $cpu += $p.TotalProcessorTime.TotalMilliseconds
        $p.Dispose()
    }
    $s = $wall | Sort-Object; $c = $cpu | Sort-Object; $h = [int][math]::Floor($Runs / 2)
    $sig = (Get-AuthenticodeSignature $path).Status
    $line = '{0,-34} first {1,7:N1} median {2,7:N1} max {3,7:N1} ms, CPU median {4,6:N1} ms, last create {5,6:N1} ms, {6,5:N1} MiB, signature {7}' -f `
        $name, $wall[0], $s[$h], $s[-1], $c[$h], $made, ((Get-Item $path).Length / 1MB), $sig
    $lines.Add($line); Write-Host $line
}

try {
    # Who scans programs here; read-only.
    Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct -ErrorAction SilentlyContinue |
        ForEach-Object { $lines.Add("antivirus: $($_.displayName) state $($_.productState)") }
    $mp = Get-MpComputerStatus -ErrorAction SilentlyContinue
    if ($mp) { $lines.Add("defender: realtime $($mp.RealTimeProtectionEnabled), on access $($mp.OnAccessProtectionEnabled), behaviour $($mp.BehaviorMonitorEnabled), smart app control $($mp.SmartAppControlState), engine $($mp.AMEngineVersion)") }
    $zone = Get-Item $Exe -Stream Zone.Identifier -ErrorAction SilentlyContinue
    $lines.Add("windows $([Environment]::OSVersion.Version), marked as downloaded: $([bool]$zone)")

    # A tiny program without a signature, and the same made as large as Text3.
    $small = Join-Path $work 'small.exe'
    if (Test-Path $small) { Remove-Item $small }
    Add-Type -TypeDefinition 'public static class S { public static void Main() { System.Console.WriteLine("x"); } }' `
        -OutputAssembly $small -OutputType ConsoleApplication
    $large = Join-Path $work 'large.exe'
    $bytes = New-Object byte[] ((Get-Item $Exe).Length)
    (New-Object Random 1).NextBytes($bytes)
    $file = [IO.File]::Create($large)
    $start = [IO.File]::ReadAllBytes($small)
    $file.Write($start, 0, $start.Length); $file.Write($bytes, 0, $bytes.Length); $file.Close()
    $copy = Join-Path $work 'text3-copy.exe'
    Copy-Item $Exe $copy -Force
    $moved = Join-Path $other 'text3.exe'
    Copy-Item $Exe $moved -Force

    foreach ($round in 1, 2) {
        $lines.Add("round $round")
        Measure-Start 'text3 as unpacked' $Exe '--version'
        Measure-Start 'text3 as Explorer starts it' $Exe '--version' -Shell
        Measure-Start 'text3 copy, same drive' $copy '--version'
        Measure-Start 'text3 copy, outside Temp' $moved '--version'
        Measure-Start 'unsigned, small (.NET)' $small ''
        Measure-Start 'unsigned, as large as text3 (.NET)' $large ''
        Measure-Start 'Windows whoami.exe' (Join-Path $env:SystemRoot 'System32\whoami.exe') ''
    }
} finally {
    $lines | Out-File (Join-Path $root 'premain.txt') -Encoding utf8
    Remove-Item -Recurse -Force $work, $other -ErrorAction SilentlyContinue
}
Write-Host "`nDone. Result: $(Join-Path $root 'premain.txt')"
Start-Process notepad.exe (Join-Path $root 'premain.txt')
