# Microsoft Store screenshots from a real Windows build (#408).
#
# Run in the Windows desktop session (a scheduled task when started over
# SSH; docs/TESTING.md, "Microsoft Store screenshots"), after
# windows-scenes.py has written the scenes to -Root:
#
#   powershell -ExecutionPolicy Bypass -File shoot-windows.ps1 `
#       -Exe C:\path\to\text3.exe -Root C:\Users\text3\shots [-Scene 08-find,06-log]
#
# The screen must be 1920x1080 at 100 % scaling. Each scene starts
# text3.exe with the scene's own config and recovery folder (never the
# user's), maximises the window with the taskbar set to auto-hide, and
# saves the window as -Root\out\<scene>.png. The taskbar setting is
# restored at the end.
#
# The scenes t1-... to t7-... are the trailer's (-Scene trailer runs them
# all): the window is 1920x960, and every state is saved as
# -Root\out\trailer\<scene>-<n>.png with its time in <scene>.txt, which
# trailer.py reads on the Mac.

param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Root,
    [string[]]$Scene = @()
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct APPBARDATA {
    public int cbSize; public IntPtr hWnd; public uint msg; public uint edge; public RECT rc; public IntPtr lParam; }
  [DllImport("shell32.dll")] static extern IntPtr SHAppBarMessage(uint m, ref APPBARDATA d);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool RedrawWindow(IntPtr h, IntPtr r, IntPtr g, uint f);
  [DllImport("user32.dll")] static extern IntPtr FindWindow(string c, string n);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int n);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);
  public static string FrontClass() { var s = new System.Text.StringBuilder(256); GetClassName(GetForegroundWindow(), s, 256); return s.ToString(); }
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, UIntPtr e);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  static APPBARDATA Bar() { var d = new APPBARDATA(); d.cbSize = Marshal.SizeOf(d); d.hWnd = FindWindow("Shell_TrayWnd", null); return d; }
  public static int TaskbarState() { var d = Bar(); return (int)SHAppBarMessage(4, ref d); }
  public static void SetTaskbarState(int s) { var d = Bar(); d.lParam = (IntPtr)s; SHAppBarMessage(10, ref d); }
  // The window as it draws itself (PrintWindow, full content), cut to its
  // visible frame: no desktop overlay such as an activation notice.
  public static System.Drawing.Bitmap Capture(IntPtr h) {
    RECT w, v; GetWindowRect(h, out w); DwmGetWindowAttribute(h, 9, out v, 16);
    var all = new System.Drawing.Bitmap(w.r - w.l, w.b - w.t);
    using (var g = System.Drawing.Graphics.FromImage(all)) { var dc = g.GetHdc(); PrintWindow(h, dc, 2); g.ReleaseHdc(dc); }
    var vis = all.Clone(new System.Drawing.Rectangle(v.l - w.l, v.t - w.t, v.r - v.l, v.b - v.t), all.PixelFormat);
    all.Dispose(); return vis;
  }
  // The visible, titled top-level window of a process. MainWindowHandle can
  // name an auxiliary window (winit creates one) that PrintWindow shows black.
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern int GetWindowTextLength(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  public static IntPtr FindMain(uint pid) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid && IsWindowVisible(h) && GetWindowTextLength(h) > 0) { found = h; return false; } return true; }, IntPtr.Zero);
    return found;
  }
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hh, uint f);
  // Place the window so that its visible frame (without the invisible
  // resize borders) is this rectangle.
  public static void Place(IntPtr h, int x, int y, int cx, int cy) {
    ShowWindow(h, 1);
    for (int i = 0; i < 2; i++) {
      RECT w, v; GetWindowRect(h, out w); DwmGetWindowAttribute(h, 9, out v, 16);
      SetWindowPos(h, IntPtr.Zero, x - (v.l - w.l), y - (v.t - w.t), cx + (v.l - w.l) + (w.r - v.r), cy + (v.t - w.t) + (w.b - v.b), 0x4);
      System.Threading.Thread.Sleep(500);
    } }
  public static void Front(IntPtr h) { keybd_event(0x12, 0, 0, UIntPtr.Zero); keybd_event(0x12, 0, 2, UIntPtr.Zero); SetForegroundWindow(h); }
  // egui needs the pointer move, the press and the release in separate frames.
  public static void Click(int x, int y) {
    SetCursorPos(x, y); System.Threading.Thread.Sleep(300);
    mouse_event(2, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(150);
    mouse_event(4, 0, 0, 0, UIntPtr.Zero); }
}
"@ -ReferencedAssemblies System.Drawing

$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
if ($screen.Width -ne 1920 -or $screen.Height -ne 1080) {
    throw "screen is $($screen.Width)x$($screen.Height); set 1920x1080 first"
}
$samples = Join-Path $Root "samples"
$out = Join-Path $Root "out"
New-Item -ItemType Directory -Force $out | Out-Null

$script:proc = $null
$script:hwnd = [IntPtr]::Zero

function Front { [W]::Front($script:hwnd); Start-Sleep -Milliseconds 300 }

# Keys go to Text3 only: refuse when another window is in front.
function Keys([string]$k, [int]$ms = 500) {
    Front
    if ([W]::GetForegroundWindow() -ne $script:hwnd) { throw "Text3 is not in front; not typing" }
    [System.Windows.Forms.SendKeys]::SendWait($k)
    Start-Sleep -Milliseconds $ms
}

# Click a control by its accessible name (egui's AccessKit tree), or at
# its place in the maximised 1920x1080 window when the tree does not
# answer in time (it is built on the first request, now and then late).
function ClickNamed([string]$name, [int]$x, [int]$y) {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($script:hwnd)
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $name)
    # The accessibility tree is built on the first request: ask again.
    for ($i = 0; $i -lt 6; $i++) {
        $el = $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
        if ($el) { break }
        Start-Sleep -Milliseconds 500
    }
    if ($el) {
        $r = $el.Current.BoundingRectangle
        $x = [int]($r.X + $r.Width / 2); $y = [int]($r.Y + $r.Height / 2)
    }
    [W]::Click($x, $y)
    Start-Sleep -Milliseconds 400
}

function Start-Text3([string]$name, [string[]]$arguments) {
    $run = Join-Path $Root "run\$name"
    if (Test-Path $run) { Remove-Item -Recurse -Force $run }
    Copy-Item -Recurse (Join-Path $Root "scenes\$name") $run
    $env:TEXT3_CONFIG_DIR = Join-Path $run "config"
    $env:TEXT3_RECOVERY_DIR = Join-Path $run "state\recovery"
    $env:TEXT3_LOCALE = "en-US"  # the scenes are not localized yet
    $p = @{ FilePath = $Exe; PassThru = $true }
    if ($arguments) { $p.ArgumentList = $arguments }
    $script:proc = Start-Process @p
    $script:hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 100 -and $script:hwnd -eq [IntPtr]::Zero; $i++) {
        Start-Sleep -Milliseconds 100; $script:hwnd = [W]::FindMain([uint32]$script:proc.Id)
    }
    if ($script:hwnd -eq [IntPtr]::Zero) { throw "$name`: no window" }
    Start-Sleep -Seconds 5  # a restored session may still resize the window
    if ($script:trailer) { [W]::Place($script:hwnd, 0, 0, 1920, 960) }
    for ($i = 0; -not $script:trailer -and $i -lt 10 -and -not [W]::IsZoomed($script:hwnd); $i++) {
        [W]::ShowWindow($script:hwnd, 3) | Out-Null  # SW_MAXIMIZE
        Start-Sleep -Milliseconds 500
    }
    if (-not $script:trailer -and -not [W]::IsZoomed($script:hwnd)) { throw "$name`: window not maximised" }
    Front
    [W]::SetCursorPos(1000, 700) | Out-Null       # in the text, away from tool tips
    Start-Sleep -Seconds 1
    # The restored caret was scrolled into view for the first window size;
    # Left then Right leaves it in place and scrolls it into view again.
    Keys "{LEFT}" 200
    Keys "{RIGHT}" 200
}

# The window's image. PrintWindow now and then returns an all-black one:
# take it again.
function Grab([string]$name, [int]$height) {
    for ($i = 0; $i -lt 10; $i++) {
        $bmp = [W]::Capture($script:hwnd)
        if ($bmp.Width -ne 1920 -or $bmp.Height -ne $height) {
            throw "$name`: window is $($bmp.Width)x$($bmp.Height), want 1920x$height"
        }
        $seen = @{}
        foreach ($x in 100, 500, 960, 1400, 1800) { foreach ($y in 20, 300, 600, ($height - 20)) { $seen[$bmp.GetPixel($x, $y).ToArgb()] = 1 } }
        if ($seen.Count -gt 1) { return $bmp }
        $bmp.Dispose()
        [W]::RedrawWindow($script:hwnd, [IntPtr]::Zero, [IntPtr]::Zero, 0x85) | Out-Null  # INVALIDATE|ERASE|UPDATENOW
        [W]::SetCursorPos(1000 + $i, 700) | Out-Null; Start-Sleep -Seconds 1
    }
    throw "$name`: the window capture stays blank"
}

# Trailer: save the present state, shown for $seconds.
function Frame([double]$seconds) {
    $dir = Join-Path $out "trailer"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $file = "{0}-{1:d2}.png" -f $script:beat, $script:count++
    $bmp = Grab $file 960
    $bmp.Save((Join-Path $dir $file), [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    $line = [string]::Format([Globalization.CultureInfo]::InvariantCulture, "{0} {1}", $file, $seconds)
    Add-Content -Encoding Ascii (Join-Path $dir "$($script:beat).txt") $line
}

# Trailer: type one character at a time, one image for each (8 a second).
function TypeFrames([string]$text) {
    foreach ($c in $text.ToCharArray()) {
        Keys ([string]$c -replace '[+^%~(){}\[\]]', '{$0}') 150
        Frame 0.125
    }
}

function Shoot([string]$name) {
    if (-not [W]::IsZoomed($script:hwnd)) { [W]::ShowWindow($script:hwnd, 3) | Out-Null; Start-Sleep -Seconds 2 }
    [W]::SetCursorPos(1000, 700) | Out-Null
    Start-Sleep -Seconds 1
    $bmp = Grab $name 1080
    $file = Join-Path $out "$name.png"
    if ($env:TEXT3_SHOT_DEBUG) {
        $scr = New-Object System.Drawing.Bitmap 1920, 1080
        $g = [System.Drawing.Graphics]::FromImage($scr); $g.CopyFromScreen(0, 0, 0, 0, $scr.Size); $g.Dispose()
        $scr.Save((Join-Path $out "$name-screen.png"), [System.Drawing.Imaging.ImageFormat]::Png); $scr.Dispose()
    }
    $bmp.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Output "$name`: $file"
}

function Stop-Text3 {
    if ($script:proc -and -not $script:proc.HasExited) {
        $script:proc.CloseMainWindow() | Out-Null
        if (-not $script:proc.WaitForExit(5000)) { $script:proc.Kill() }
    }
}

# Open the src folder in the sidebar and go back to the text.
function OpenSrc([int]$y) {
    [W]::Click(27, $y); Start-Sleep -Milliseconds 500
    Keys "{ESC}"
    [W]::SetCursorPos(1000, 700) | Out-Null; Start-Sleep -Milliseconds 500
}

function OpenLog {
    Keys "^+p"; Keys "Open in Log Viewer"; Keys "{ENTER}" 200
    # Type the path only into the Open dialog (#32770), escaped for SendKeys.
    for ($i = 0; $i -lt 50 -and [W]::FrontClass() -ne "#32770"; $i++) { Start-Sleep -Milliseconds 200 }
    if ([W]::FrontClass() -ne "#32770") { throw "log: no Open dialog" }
    Start-Sleep -Milliseconds 500
    $path = (Join-Path $samples "server.log") -replace '[+^%~(){}\[\]]', '{$0}'
    [System.Windows.Forms.SendKeys]::SendWait($path)
    Start-Sleep -Milliseconds 500
    if ([W]::FrontClass() -ne "#32770") { throw "log: the Open dialog lost focus" }
    [System.Windows.Forms.SendKeys]::SendWait("{ENTER}")
    Start-Sleep -Seconds 2
}

$scenes = [ordered]@{
    "01-editor"   = @{ act = { OpenSrc 134 } }
    "02-markdown" = @{ act = { Keys "^+v" 1500 } }
    "03-folder"   = @{ act = { Keys "^+p"; Keys "Find in Folder"; Keys "{ENTER}" 1000; Keys "Selections" 300; Keys "{ENTER}" 1500 } }
    "04-csv"      = @{ act = { Keys "^+p"; Keys "Structured View"; Keys "{ENTER}" 1000 } }
    "05-compare"  = @{ args = @("--diff", (Join-Path $samples "release-notes.md"),
            (Join-Path $samples "release-notes-draft.md")) }
    # A filter that keeps every level, so all the level colours show.
    "06-log"      = @{ act = { OpenLog; Keys "^f"; Keys "auth" 1000 } }
    "07-palette"  = @{ act = { Keys "^+p"; Keys "code" 800 } }
    "08-find"     = @{ act = {
            Keys "^h"
            Keys "selection\w*"
            ClickNamed "Regular expression" 523 98
            ClickNamed "Replace with" 217 127
            Keys "range"
        } }
    # A restored split highlights only the focused pane until the other
    # one has had focus once: visit it and come back.
    "09-split"    = @{ act = { Keys "{F6}" 800; Keys "+{F6}" 800 } }
    "10-contrast" = @{}
    # The trailer. The last image of a scene stays until its time is full.
    "t1-goto"     = @{ act = {
            OpenSrc 141
            Frame 5
            Keys "^t" 1200; Frame 0.8
            TypeFrames "release"; Start-Sleep -Milliseconds 500; Frame 1.5
            Keys "{ENTER}" 1500; Frame 2
        } }
    "t2-carets"   = @{ act = {
            OpenSrc 141
            Frame 1.5
            foreach ($n in 1..3) { Keys "^d" 400; Frame 1 }
            TypeFrames "caret"; Start-Sleep -Milliseconds 800; Frame 2
        } }
    "t3-markdown" = @{ act = {
            Frame 2.5  # a Markdown file opens with its preview
            Keys "{ENTER}" 500; Frame 0.4
            TypeFrames "- [ ] Announce the release"; Start-Sleep -Milliseconds 800; Frame 2
        } }
    "t4-csv"      = @{ act = {
            Frame 1
            Keys "^+p" 800; Frame 0.4
            TypeFrames "Structured"; Frame 0.8
            Keys "{ENTER}" 1200; Frame 2
        } }
    "t5-log"      = @{ act = {
            OpenLog; Frame 1.5
            Keys "^f" 600; Frame 0.5
            TypeFrames "ERROR"; Start-Sleep -Milliseconds 1000; Frame 2
        } }
    "t6-light"    = @{ act = { OpenSrc 141; Frame 2.5 } }
    "t7-contrast" = @{ act = { OpenSrc 141; Frame 2.5 } }
}
$Scene = @($Scene | ForEach-Object { $_ -split ',' } | Where-Object { $_ })  # -File passes "a,b" as one string
if (-not $Scene) { $Scene = @($scenes.Keys | Where-Object { $_ -notlike "t*" }) }
if ("$Scene" -eq "trailer") { $Scene = @($scenes.Keys | Where-Object { $_ -like "t*" }) }
# After the first capture in a process, PrintWindow tends to return black
# images on this VM: give each scene a process of its own, with retries.
if ($Scene.Count -gt 1) {
    $ErrorActionPreference = "Continue"  # a failed try writes to stderr
    $failed = @()
    foreach ($name in $Scene) {
        for ($try = 1; $try -le 4; $try++) {
            & powershell -NoProfile -ExecutionPolicy Bypass -File $PSCommandPath `
                -Exe $Exe -Root $Root -Scene $name
            if ($LASTEXITCODE -eq 0) { break }
        }
        if ($LASTEXITCODE -ne 0) { $failed += $name }
    }
    if ($failed) { throw "failed: $($failed -join ', ')" }
    return
}

# A window that covers the whole screen alone is shown by direct flip, not
# composed, and PrintWindow then returns black. A nearly transparent 1x1
# window on top keeps composition on; it is not part of the capture.
$keep = New-Object System.Windows.Forms.Form
$keep.FormBorderStyle = "None"; $keep.ShowInTaskbar = $false; $keep.TopMost = $true
$keep.StartPosition = "Manual"; $keep.Location = New-Object System.Drawing.Point(0, 540)
$keep.Size = New-Object System.Drawing.Size(1, 1); $keep.MinimumSize = $keep.Size; $keep.Opacity = 0.01
$keep.Show(); [System.Windows.Forms.Application]::DoEvents()

$taskbar = [W]::TaskbarState()
[W]::SetTaskbarState(1)  # ABS_AUTOHIDE: the maximised window fills the screen
try {
    foreach ($name in $Scene) {
        $s = $scenes[$name]
        if (-not $s) { throw "unknown scene $name; scenes: $($scenes.Keys -join ', ')" }
        $script:trailer = $name -like "t*"
        $script:beat = $name; $script:count = 0
        if ($script:trailer) { Remove-Item (Join-Path $out "trailer\$name*") -ErrorAction SilentlyContinue }
        try {
            Start-Text3 $name $s.args
            if ($s.act) { & $s.act }
            Start-Sleep -Seconds 1
            if (-not $script:trailer) { Shoot $name }
        } finally { Stop-Text3 }
    }
} finally { [W]::SetTaskbarState($taskbar); $keep.Close() }
