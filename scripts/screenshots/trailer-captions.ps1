# Caption bands and end cards of the Microsoft Store trailer (#1076).
#
# Runs on Windows, because the captions use Segoe UI and the Windows fonts
# for Chinese, Japanese and Korean. -Texts holds <lang>\trailer.txt (nine
# lines) and lockup.png (assets/brand/text3-lockup.svg, 900 px wide).
# Writes -Out\<lang>\1.png ... 8.png (1920x120) and card.png (1920x1080).
param([Parameter(Mandatory = $true)][string]$Texts, [Parameter(Mandatory = $true)][string]$Out)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
$fonts = @{ "ja-JP" = "Yu Gothic UI"; "ko-KR" = "Malgun Gothic"; "zh-CN" = "Microsoft YaHei UI"; "zh-TW" = "Microsoft JhengHei UI" }
$paper = [System.Drawing.ColorTranslator]::FromHtml("#F4F4F4")
$ink = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml("#25251F"))
$rule = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml("#D4D4D4"))
$fmt = New-Object System.Drawing.StringFormat
$fmt.Alignment = "Center"; $fmt.LineAlignment = "Center"
$lockup = [System.Drawing.Image]::FromFile((Join-Path $Texts "lockup.png"))

function Draw([string]$file, [int]$h, [string]$text, [string]$family, [int]$px, [System.Drawing.RectangleF]$box, [bool]$card) {
    $bmp = New-Object System.Drawing.Bitmap 1920, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.TextRenderingHint = "AntiAlias"; $g.Clear($paper)
    if ($card) { $g.DrawImage($lockup, [int]((1920 - $lockup.Width) / 2), [int](470 - $lockup.Height / 2), $lockup.Width, $lockup.Height) }
    else { $g.FillRectangle($rule, 0, 0, 1920, 2) }
    $font = New-Object System.Drawing.Font($family, $px, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
    if ($font.Name -ne $family) { throw "font $family is not installed" }
    if ($g.MeasureString($text, $font).Width -gt 1840) {
        $font = New-Object System.Drawing.Font($family, 44, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
        Write-Output "$file`: smaller text"
    }
    $g.DrawString($text, $font, $ink, $box, $fmt)
    $g.Dispose(); $bmp.Save($file, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}

foreach ($dir in Get-ChildItem $Texts -Directory) {
    $lines = @([IO.File]::ReadAllLines((Join-Path $dir.FullName "trailer.txt"), [Text.Encoding]::UTF8) | Where-Object { $_.Trim() })
    if ($lines.Count -ne 9) { throw "$($dir.Name): $($lines.Count) lines, want 9" }
    $family = if ($fonts[$dir.Name]) { $fonts[$dir.Name] } else { "Segoe UI" }
    $to = Join-Path $Out $dir.Name
    New-Item -ItemType Directory -Force $to | Out-Null
    foreach ($n in 1..8) { Draw (Join-Path $to "$n.png") 120 $lines[$n - 1] $family 52 (New-Object System.Drawing.RectangleF 40, 2, 1840, 118) $false }
    Draw (Join-Path $to "card.png") 1080 $lines[8] $family 56 (New-Object System.Drawing.RectangleF 40, 620, 1840, 120) $true
}
