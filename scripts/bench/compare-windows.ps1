# Compare Text³ with other editors on Windows (docs/BENCHMARKS.md, #179).
#
# The Windows counterpart of compare.py / compare-linux.py. Every app is
# measured the same way, Text³ included:
#   window_ms   from starting the process with a file to the first visible
#               top-level window whose title names the file (EnumWindows
#               polled every millisecond; no in-app probe)
#   ws_mib      working set of the process that owns that window, after
#               -Settle seconds idle; private_mib: its private bytes
#   size_mib    Text³: the executable; Notepad++: its portable folder;
#               Notepad: its package folder when readable
#
# Text³ gets a scratch profile (TEXT3_* folders). Notepad++ runs with
# -multiInst -nosession. One discarded warm-up launch per app; rounds
# alternate the order. Missing apps are skipped and listed.
#
# Must run in the interactive desktop session (in the test VM: a scheduled
# task with /it, docs/TESTING.md). Usage:
#   powershell -File scripts\bench\compare-windows.ps1 -Text3 path\text3.exe
#       [-Npp C:\npp\notepad++.exe] [-Runs 10] [-Settle 5] [-Out x.json]
param(
    [string]$Text3 = "target\release\text3.exe",
    [string]$Npp = "C:\npp\notepad++.exe",
    [int]$Runs = 10,
    [double]$Settle = 5,
    [string]$Out = ""
)
$ErrorActionPreference = "Stop"

Add-Type @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    // PID of the first visible top-level window whose title contains
    // `name`, or 0.
    public static uint Find(string name) {
        uint found = 0;
        var sb = new StringBuilder(512);
        EnumWindows((h, l) => {
            if (!IsWindowVisible(h)) return true;
            sb.Clear();
            GetWindowText(h, sb, sb.Capacity);
            if (sb.ToString().IndexOf(name, StringComparison.OrdinalIgnoreCase) < 0) return true;
            GetWindowThreadProcessId(h, out found);
            return false;
        }, IntPtr.Zero);
        return found;
    }
    // Milliseconds until a window naming `name` shows, or -1 after timeoutMs.
    public static double Wait(Stopwatch sw, string name, int timeoutMs, out uint pid) {
        pid = 0;
        while (sw.ElapsedMilliseconds < timeoutMs) {
            pid = Find(name);
            if (pid != 0) return sw.Elapsed.TotalMilliseconds;
            System.Threading.Thread.Sleep(1);
        }
        return -1;
    }
}
'@

$work = Join-Path $env:TEMP ("cmp-" + [guid]::NewGuid().ToString("N").Substring(0, 8))
New-Item -ItemType Directory $work | Out-Null
$file = Join-Path $work "compare-sample.txt"
$lines = 0..1999 | ForEach-Object { "line ${_}: the quick brown fox" }
[IO.File]::WriteAllText($file, ($lines -join "`r`n") + "`r`n")
$name = "compare-sample.txt"
# Windows PowerShell 5.1 reads this file as ANSI: build the name from code.
$t3name = "Text" + [char]0xB3

function Size-Mib($path) {
    try {
        if (Test-Path $path -PathType Leaf) { return [math]::Round((Get-Item $path).Length / 1MB, 1) }
        $s = (Get-ChildItem $path -Recurse -File -ErrorAction Stop | Measure-Object Length -Sum).Sum
        return [math]::Round($s / 1MB, 1)
    } catch { return $null }
}

$apps = @()
$skipped = @()
$t3 = (Resolve-Path $Text3 -ErrorAction SilentlyContinue)
if ($t3) {
    $apps += [pscustomobject]@{ Name = $t3name; Exe = "$t3"; Args = @(); Size = (Size-Mib "$t3");
        Version = (Get-Item "$t3").VersionInfo.ProductVersion }
} else { $skipped += $t3name }
if (Test-Path $Npp) {
    $apps += [pscustomobject]@{ Name = "Notepad++"; Exe = $Npp; Args = @("-multiInst", "-nosession");
        Size = (Size-Mib (Split-Path $Npp)); Version = (Get-Item $Npp).VersionInfo.ProductVersion }
} else { $skipped += "Notepad++" }
$np = Get-AppxPackage Microsoft.WindowsNotepad -ErrorAction SilentlyContinue
if ($np) {
    $apps += [pscustomobject]@{ Name = "Notepad"; Exe = "notepad.exe"; Args = @();
        Size = (Size-Mib $np.InstallLocation); Version = $np.Version }
} else { $skipped += "Notepad" }

function Close-All {
    foreach ($n in "text3", "notepad++", "notepad") {
        Get-Process $n -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ([Win]::Find($name) -ne 0 -and $sw.ElapsedMilliseconds -lt 10000) { Start-Sleep -Milliseconds 20 }
    Start-Sleep -Milliseconds 500
}

function Launch($app, $settle) {
    Close-All
    $prof = Join-Path $work ("p-" + [guid]::NewGuid().ToString("N").Substring(0, 8))
    New-Item -ItemType Directory "$prof\c" | Out-Null
    # Text³'s first-start offer would be a second window: answered already.
    [IO.File]::WriteAllText("$prof\c\settings", "default_apps_asked=true`n")
    $env:TEXT3_CONFIG_DIR = "$prof\c"; $env:TEXT3_RECOVERY_DIR = "$prof\r"
    $env:TEXT3_NO_SESSION = "1"; $env:TEXT3_LOCALE = "en-US"
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Start-Process -FilePath $app.Exe -ArgumentList (@($app.Args) + "`"$file`"") | Out-Null
    $procId = [uint32]0
    $ms = [Win]::Wait($sw, $name, 30000, [ref]$procId)
    $ws = $null; $priv = $null
    if ($ms -ge 0) {
        Start-Sleep -Seconds $settle
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if ($p) { $ws = [math]::Round($p.WorkingSet64 / 1MB, 1); $priv = [math]::Round($p.PrivateMemorySize64 / 1MB, 1) }
    }
    Close-All
    return [pscustomobject]@{ ms = [math]::Round($ms, 1); ws = $ws; priv = $priv }
}

$raw = @{}
foreach ($a in $apps) { $raw[$a.Name] = @() ; Launch $a 1 | Out-Null }
for ($r = 0; $r -lt $Runs; $r++) {
    $order = @($apps)
    if ($r % 2) { [array]::Reverse($order) }
    foreach ($a in $order) {
        $m = Launch $a $Settle
        if ($m.ms -ge 0) { $raw[$a.Name] += $m }
        Write-Output ("run {0} {1}: window {2} ms, ws {3} MiB, private {4} MiB" -f ($r + 1), $a.Name, $m.ms, $m.ws, $m.priv)
    }
}

function Median($xs) { $s = @($xs | Sort-Object); if ($s.Count -eq 0) { return $null }
    if ($s.Count % 2) { return $s[[int](($s.Count - 1) / 2)] } return ($s[$s.Count / 2 - 1] + $s[$s.Count / 2]) / 2 }
function P95($xs) { $s = @($xs | Sort-Object); if ($s.Count -eq 0) { return $null }
    return $s[[math]::Max(0, [math]::Round($s.Count * 0.95) - 1)] }

$summary = foreach ($a in $apps) {
    $rs = $raw[$a.Name]
    [pscustomobject]@{
        app = $a.Name; version = $a.Version; runs = $rs.Count
        window_ms_median = (Median ($rs | ForEach-Object ms)); window_ms_p95 = (P95 ($rs | ForEach-Object ms))
        ws_mib_median = (Median ($rs | ForEach-Object ws)); private_mib_median = (Median ($rs | ForEach-Object priv))
        size_mib = $a.Size; raw = $rs
    }
}
$os = Get-CimInstance Win32_OperatingSystem
$result = [pscustomobject]@{
    date = (Get-Date -Format "yyyy-MM-dd"); os = "$($os.Caption) $($os.Version)"
    machine = $env:PROCESSOR_ARCHITECTURE; cpus = [Environment]::ProcessorCount
    runs = $Runs; settle_s = $Settle; skipped = $skipped; results = @($summary)
}
Write-Output ""
Write-Output "| App | Version | Window median / p95 | Working set | Private | Size |"
Write-Output "|---|---|---|---|---|---|"
foreach ($s in $summary) {
    Write-Output ("| {0} | {1} | {2} / {3} ms | {4} MiB | {5} MiB | {6} MiB |" -f $s.app, $s.version,
        $s.window_ms_median, $s.window_ms_p95, $s.ws_mib_median, $s.private_mib_median, $s.size_mib)
}
if ($Out) { $result | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 $Out }
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
