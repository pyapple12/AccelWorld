# 应用图标生成（PL035）：单一 SVG 母版 → Windows 图标六件套
# 母版 source.svg：星环 + 表盘 + 双针 + 右上星（内盘透明）
# ICO 帧序：64/48/32/24/16/128/256（首帧 64，防止任务栏放大发糊）
# 依赖：ImageMagick（仅开发期重生成需要；生成物已入库，正常构建不调用）
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$icons = $PSScriptRoot
$rsRoot = Split-Path -Parent (Split-Path -Parent $icons)
$repoRoot = Split-Path -Parent $rsRoot
$tmp = Join-Path $repoRoot ".temp\icons-build"
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

if (-not (Get-Command magick -ErrorAction SilentlyContinue)) {
    throw "未找到 ImageMagick（magick）。图标已入库，只有修改 SVG 后重生成才需要安装。"
}

$sourceSvg = Join-Path $icons "source.svg"
if (-not (Test-Path $sourceSvg)) { throw "缺少母版: $sourceSvg" }

function Render-Svg([int]$size, [string]$out) {
    & magick -background none $sourceSvg -resize "${size}x${size}" $out
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $out)) { throw "渲染失败: $sourceSvg -> $out" }
}

# —— 1. 渲染全部尺寸 ——
$sizes = @(16, 24, 32, 48, 64, 128, 256, 512)
foreach ($s in $sizes) { Render-Svg $s (Join-Path $tmp "icon-$s.png") }

# —— 2. 入库五 PNG（32/64/128/256/512）——
Copy-Item (Join-Path $tmp "icon-32.png") (Join-Path $icons "32x32.png") -Force
Copy-Item (Join-Path $tmp "icon-64.png") (Join-Path $icons "64x64.png") -Force
Copy-Item (Join-Path $tmp "icon-128.png") (Join-Path $icons "128x128.png") -Force
Copy-Item (Join-Path $tmp "icon-256.png") (Join-Path $icons "128x128@2x.png") -Force
Copy-Item (Join-Path $tmp "icon-512.png") (Join-Path $icons "icon.png") -Force

# —— 3. 多尺寸 ICO（PNG 负载；首帧 64）——
$frames = @(64, 48, 32, 24, 16, 128, 256)
$blobs = @()
foreach ($s in $frames) {
    $bytes = [System.IO.File]::ReadAllBytes((Join-Path $tmp "icon-$s.png"))
    $blobs += ,@{ Size = $s; Bytes = $bytes }
}

$icoPath = Join-Path $icons "icon.ico"
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$blobs.Count)
$offset = 6 + 16 * $blobs.Count
foreach ($b in $blobs) {
    $dim = if ($b.Size -ge 256) { 0 } else { $b.Size }
    $bw.Write([Byte]$dim); $bw.Write([Byte]$dim); $bw.Write([Byte]0); $bw.Write([Byte]0)
    $bw.Write([UInt16]1); $bw.Write([UInt16]32)
    $bw.Write([UInt32]$b.Bytes.Length); $bw.Write([UInt32]$offset)
    $offset += $b.Bytes.Length
}
foreach ($b in $blobs) { $bw.Write($b.Bytes) }
$bw.Flush(); $bw.Dispose(); $fs.Dispose()

# —— 4. 校验 ICO 首帧 / 帧序 ——
$bytes = [System.IO.File]::ReadAllBytes($icoPath)
$frameCount = [BitConverter]::ToUInt16($bytes, 4)
$order = @()
for ($i = 0; $i -lt $frameCount; $i++) {
    $o = 6 + $i * 16
    $dim = $bytes[$o]
    if ($dim -eq 0) { $dim = 256 }
    $order += $dim
}
if (($order -join ",") -ne ($frames -join ",")) {
    throw "ICO 帧序不符: $($order -join '/')；期望 $($frames -join '/')"
}

# —— 5. 预览图（浅底/深底实尺寸 + 16/24/32 放大 8x）——
$show = @(16, 24, 32, 48, 64, 128)
$font = New-Object System.Drawing.Font 'Consolas', 10
$brushDark = [System.Drawing.Brushes]::Black
$brushLight = [System.Drawing.Brushes]::White
$w = 1000; $h = 640
$bmp = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.Clear([System.Drawing.Color]::White)

function Draw-Row([int]$top, [System.Drawing.Color]$bg, [System.Drawing.Brush]$labelBrush) {
    $g.FillRectangle((New-Object System.Drawing.SolidBrush $bg), 0, $top, $w, 190)
    $x = 24
    foreach ($s in $show) {
        $img = [System.Drawing.Image]::FromFile((Join-Path $tmp "icon-$s.png"))
        $g.DrawImage($img, (New-Object System.Drawing.Rectangle $x, ($top + 150 - $s), $s, $s))
        $g.DrawString("$s", $font, $labelBrush, $x, ($top + 8))
        $img.Dispose()
        $x += [Math]::Max($s, 44) + 18
    }
}

Draw-Row 0 ([System.Drawing.Color]::FromArgb(255, 245, 245, 247)) $brushDark
Draw-Row 200 ([System.Drawing.Color]::FromArgb(255, 29, 29, 31)) $brushLight

$g.DrawString("16/24/32 @8x", $font, $brushDark, 24, 404)
$x = 24
foreach ($s in @(16, 24, 32)) {
    $img = [System.Drawing.Image]::FromFile((Join-Path $tmp "icon-$s.png"))
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
    $g.DrawImage($img, (New-Object System.Drawing.Rectangle $x, 430, ($s * 8), ($s * 8)))
    $img.Dispose()
    $x += ($s * 8) + 30
}
$g.Dispose()
$preview = Join-Path $tmp "preview.png"
$bmp.Save($preview, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()

Write-Output ("icon.ico 帧序 = {0}（首帧 {1}）" -f ($order -join "/"), $order[0])
Write-Output ("预览: {0}" -f $preview)
