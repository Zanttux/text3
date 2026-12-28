# Runs the editor comparison (scripts/bench/editors.py) on your own Windows
# PC, to measure Text³ with a real graphics card next to Notepad++, Sublime
# Text, VS Code and Notepad.
#
#   powershell -ExecutionPolicy Bypass -File run-windows.ps1
#
# It downloads, into %TEMP%\text3-bench, the Text³ nightly build and the
# harness at the same commit, plus portable Notepad++, Sublime Text and VS
# Code, each checked against a SHA-256. It installs nothing, and leaves
# your own settings alone: every editor runs with a scratch profile. It
# needs Python 3 (python.org or `winget install Python.Python.3.13`).
#
# Each step prints a line, so a cached run never looks hung. Preparing takes
# 1-5 minutes; then, while it runs (about 25-35 minutes) it opens editor windows and types
# into them: do not touch the mouse or keyboard. Close Notepad, VS Code,
# Notepad++, Sublime Text and Text³ first; the script stops if they are
# open. Notepad's restored tabs are backed up and put back afterwards.
#
# Results: text3-bench\editors-windows.md (readable) and .json.

param([string[]]$Only)  # e.g. -Only start,type for a quick check
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'  # Invoke-WebRequest is slow with it
$repo = 'Zanttux/text3'
$root = Join-Path $env:TEMP 'text3-bench'
New-Item -ItemType Directory -Force $root | Out-Null

$py = $null
foreach ($cand in 'py -3', 'python') {
    $c = $cand -split ' '
    if (Get-Command $c[0] -ErrorAction SilentlyContinue) {
        & $c[0] @($c[1..9]) -c 'import sys; sys.exit(sys.version_info < (3, 9))' 2>$null
        if ($LASTEXITCODE -eq 0) { $py = $c; break }
    }
}
if (-not $py) { throw 'Python 3.9 or newer is needed: winget install Python.Python.3.13' }

$busy = Get-Process -Name notepad, Code, 'notepad++', sublime_text, text3 -ErrorAction SilentlyContinue
if ($busy) {
    throw ('Close these first (the comparison stops them by name): ' +
           (($busy | Select-Object -ExpandProperty ProcessName -Unique) -join ', '))
}

function Get-Checked($name, $url, $sha, $dir) {
    $file = Join-Path $root ([IO.Path]::GetFileName($url))
    $ok = $false
    if (Test-Path $file) {
        Write-Host "[$name] checking the cached download (SHA-256)..."
        $ok = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLower() -eq $sha
    }
    if (-not $ok) {
        Write-Host "[$name] downloading $url"
        Invoke-WebRequest $url -OutFile $file
        $sum = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLower()
        if ($sum -ne $sha) { throw "checksum mismatch for ${url}: $sum" }
    }
    $dest = Join-Path $root $dir
    # The marker holds the hash of the zip that was unpacked into $dest, so a
    # cached folder is reused only when it came from this exact zip.
    $marker = Join-Path $dest '.text3-bench-sha256'
    if ((Test-Path $marker) -and ((Get-Content $marker -Raw).Trim() -eq $sha)) {
        Write-Host "[$name] already unpacked, reusing it"
        return $dest
    }
    if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
    Write-Host "[$name] unpacking (VS Code is about 1 GB and can take a few minutes)..."
    Expand-Archive $file -DestinationPath $dest
    Set-Content -Path $marker -Value $sha -NoNewline
    return $dest
}

Write-Host 'Text³ editor comparison: preparing downloads (about 1-5 minutes with a warm cache, longer on first run); the measuring itself then takes 25-35 minutes.'
# Text³ nightly and the harness from the commit it was built from.
Write-Host '[Text³] looking up the nightly build...'
$commit = (Invoke-RestMethod "https://api.github.com/repos/$repo/git/ref/tags/nightly").object.sha
$rel = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/tags/nightly"
$zip = $rel.assets | Where-Object { $_.name -like '*-windows-x86_64-portable.zip' } | Select-Object -First 1
$sha = ((Invoke-RestMethod "$($zip.browser_download_url).sha256") -split '\s+')[0].ToLower()
$t3 = Get-Checked 'Text³' $zip.browser_download_url $sha 'text3'
$exe = Get-ChildItem $t3 -Recurse -Filter text3.exe | Select-Object -First 1
Write-Host '[harness] fetching editors.py, workloads.py and report.py...'
$bench = Join-Path $root 'bench'
New-Item -ItemType Directory -Force $bench | Out-Null
foreach ($f in 'editors.py', 'workloads.py', 'report.py') {
    Invoke-WebRequest "https://raw.githubusercontent.com/$repo/$commit/scripts/bench/$f" -OutFile (Join-Path $bench $f)
}

# The same pinned editors as the CI job (.github/workflows/editors.yml).
$npp = Get-Checked 'Notepad++' https://github.com/notepad-plus-plus/notepad-plus-plus/releases/download/v8.9.9.1/npp.8.9.9.1.portable.x64.zip cbcefa34677e10fe6dd19802f7d6b3b9860cd6de62afeaae7680e09c51b47779 npp
$subl = Get-Checked 'Sublime Text' https://download.sublimetext.com/sublime_text_build_4215_x64.zip 14f9d6190d5d118bd61a7067a6b00e27e6a82f5f42a94e675792ec7734e09aca subl
New-Item -ItemType Directory -Force (Join-Path $subl 'Data') | Out-Null
$code = Get-Checked 'VS Code' https://vscode.download.prss.microsoft.com/dbazure/download/stable/661626d0e72f97806550790a98fb87116c9db825/VSCode-win32-x64-1.148.0.zip 56ee0e1f9bd36c55c84bfc435971c9a95802a80197f7cc13c009bf686187abc7 vscode

$gpu = (Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join ' + '
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name).Trim()
$note = "Owner's Windows PC: $cpu, $gpu"

# The harness clears Notepad's restored tabs between runs; keep yours.
$tabs = Join-Path $env:LOCALAPPDATA 'Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState'
$saved = Join-Path $root 'notepad-tabstate'
if (Test-Path $tabs) {
    if (Test-Path $saved) { Remove-Item -Recurse -Force $saved }
    Copy-Item -Recurse $tabs $saved
}
try {
    Write-Host "Measuring Text³ $($commit.Substring(0, 7)) on: $note"
    Write-Host 'Do not touch the mouse or keyboard until it finishes.'
    $env:PYTHONIOENCODING = 'utf-8'
    & $py[0] @($py[1..9]) (Join-Path $bench 'editors.py') --text3 $exe.FullName `
        --npp (Join-Path $npp 'notepad++.exe') --subl (Join-Path $subl 'sublime_text.exe') `
        --code (Join-Path $code 'Code.exe') --text3-wgpu --commit $commit.Substring(0, 7) --note $note `
        --json (Join-Path $root 'editors-windows.json') --md (Join-Path $root 'editors-windows.md') `
        @(if ($Only) { '--only'; $Only })
    if ($LASTEXITCODE -ne 0) { throw "editors.py failed ($LASTEXITCODE)" }
} finally {
    if (Test-Path $saved) {
        Get-Process -Name notepad -ErrorAction SilentlyContinue | Stop-Process -Force
        if (Test-Path $tabs) { Remove-Item -Recurse -Force $tabs }
        Copy-Item -Recurse $saved $tabs
    }
}
Write-Host "`nDone. Results: $root\editors-windows.md"
Start-Process notepad.exe (Join-Path $root 'editors-windows.md')
