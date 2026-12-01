param([int]$ProcId, [string]$Out)
# Working set of a running process by module (#309): the pages of each
# loaded image (DLLs, the exe), and the rest split into private and
# shareable (mapped files, sections). Read-only: it only queries the
# process. Example, 10 s after starting Text³:
#   powershell -ExecutionPolicy Bypass -File scripts\bench\wsmap.ps1 `
#     -ProcId (Get-Process text3).Id -Out ws.txt
# The same user must own the process; a Text³ started from another session
# (schtasks /it) can be queried over SSH.
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class Ws {
  [DllImport("kernel32.dll", SetLastError=true)] public static extern IntPtr OpenProcess(uint a, bool i, int pid);
  [DllImport("psapi.dll", SetLastError=true)] public static extern bool QueryWorkingSet(IntPtr h, IntPtr pv, int cb);
  public static ulong[] Pages(int pid) {
    IntPtr h = OpenProcess(0x0400 | 0x0010, false, pid);
    if (h == IntPtr.Zero) throw new Exception("OpenProcess " + Marshal.GetLastWin32Error());
    int cb = 64 * 1024 * 1024;
    IntPtr buf = Marshal.AllocHGlobal(cb);
    if (!QueryWorkingSet(h, buf, cb)) throw new Exception("QueryWorkingSet " + Marshal.GetLastWin32Error());
    long n = Marshal.ReadInt64(buf);
    ulong[] r = new ulong[n];
    for (long i = 0; i < n; i++) r[i] = (ulong)Marshal.ReadInt64(buf, (int)(8 + i * 8));
    Marshal.FreeHGlobal(buf);
    return r;
  }
}
"@
$p = Get-Process -Id $ProcId
$mods = $p.Modules | ForEach-Object { [pscustomobject]@{ Name = $_.ModuleName; Base = [uint64]$_.BaseAddress.ToInt64(); End = [uint64]$_.BaseAddress.ToInt64() + [uint64]$_.ModuleMemorySize } } | Sort-Object Base
$pages = [Ws]::Pages($ProcId)
$byMod = @{}
$privOther = 0; $shOther = 0
foreach ($e in $pages) {
  $va = $e -band 0xFFFFFFFFFFFFF000
  $shared = ($e -band 0x100) -ne 0
  $m = $null
  foreach ($x in $mods) { if ($va -ge $x.Base -and $va -lt $x.End) { $m = $x.Name; break } }
  if ($m) { if (-not $byMod.ContainsKey($m)) { $byMod[$m] = @(0, 0) }; if ($shared) { $byMod[$m][1]++ } else { $byMod[$m][0]++ } }
  elseif ($shared) { $shOther++ } else { $privOther++ }
}
$lines = @("total pages $($pages.Length) = {0:N1} MiB" -f ($pages.Length * 4096 / 1MB))
$lines += "non-image private: {0:N1} MiB" -f ($privOther * 4096 / 1MB)
$lines += "non-image shareable (mapped files, sections): {0:N1} MiB" -f ($shOther * 4096 / 1MB)
$imgTotal = 0
$rows = $byMod.GetEnumerator() | ForEach-Object { [pscustomobject]@{ Module = $_.Key; MiB = [math]::Round(($_.Value[0] + $_.Value[1]) * 4096 / 1MB, 2); PrivMiB = [math]::Round($_.Value[0] * 4096 / 1MB, 2) } } | Sort-Object MiB -Descending
foreach ($r in $rows) { $imgTotal += $r.MiB }
$lines += "images total: {0:N1} MiB in {1} modules" -f $imgTotal, $rows.Count
$lines += ($rows | Select-Object -First 30 | Format-Table -AutoSize | Out-String)
$lines | Out-File $Out
