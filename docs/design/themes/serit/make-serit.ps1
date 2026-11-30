# Usage: pwsh -File make-serit.ps1 -In <folder holding tape.png> -Out <new folder>
# Cuts the Serit theme art (see README.md next to this script):
#   floor-{1x,2x}.png   the cream tape, twice the island's width for the feed slide: 1240x420 and
#                       2480x840, 256 colour palette PNG. No overlays (feed drives none).
#   edge-{1x,2x}.png    the site's telegraph tape on the bottom edge strip: 1260x40 and 2520x80,
#                       feed and data holes on a band, slid with the floor by the renderer.
# tape.png is 3744 px wide; the target is 3720 (1240 DIP x 3), so the script crops 12 px from each
# side (no scaling in x beyond the 1/3 every pack uses). The text zone's rows are checked and toned
# over the whole tape width, since the tape slides under the text. Prints every number.
param(
    [string]$In,
    [string]$Out,
    [string]$Pill = "$PSScriptRoot\..\r2\serit-pill.jpg",
    [int[]]$Zone = @(30, 12, 566, 368),
    [int]$TargetW = 3720,
    [int]$EdgeH = 40
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\cut-kit.ps1"

New-Item -ItemType Directory -Path $Out | Out-Null
# Punch packs draw levels as holes in ink, so flow is not a separate colour (spec 4.2).
$inks = @(
    @{ name = 'ink'; hex = '1E1610'; bar = 7.0 }, @{ name = 'muted'; hex = '574634'; bar = 4.5 },
    @{ name = 'faint'; hex = '7A6650'; bar = 3.0 })
$sw = 0; $sh = 0
$tape = [Cut]::Load("$In\tape.png", [ref]$sw, [ref]$sh)
$cx = [int](($sw - $TargetW) / 2)
"source tape ${sw}x${sh}; cropped to x $cx..$($cx + $TargetW) ($TargetW px = $($TargetW / 3) DIP); 1 DIP = 3 source px, y scaled by 420 / $sh like Halka"
"  source seams: " + [Cut]::Seams($tape, $sw, $sh)
$crop = [Cut]::Crop($tape, $sw, $cx, 0, $TargetW, $sh)
"  cropped seams: " + [Cut]::Seams($crop, $TargetW, $sh)

"--- floor"
$dw = [int]($TargetW / 3)
$floors = @{}
foreach ($m in 1, 2) {
    $fw = $dw * $m; $fh = 420 * $m
    $px = [Cut]::Resize($crop, $TargetW, $sh, $fw, $fh)
    $rect = @(0, ($Zone[1] * $m), $fw, (($Zone[1] + $Zone[3]) * $m))
    $r = Save-Floor $px $fw $fh $rect $inks "$Out\floor-${m}x.png"
    $floors[$m] = $r[0]
    "floor-${m}x.png ${fw}x${fh}; zone checked px ($($rect[0]),$($rect[1]))-($($rect[2]),$($rect[3])) (every column); required L {0:0.0000}..{1:0.0000}" -f $r[3][0], $r[3][1]
    $r[2]
    $z = $r[1]
    "  zone L min {0:0.0000} ({1}) max {2:0.0000} ({3}) mean {4:0.0000}" -f $z[0], [Cut]::Hex($r[0], [int]$z[3]), $z[1], [Cut]::Hex($r[0], [int]$z[4]), $z[2]
    $t = [Cut]::Zone($r[0], $fw, ($Zone[0] * $m), ($Zone[1] * $m), (($Zone[0] + $Zone[2]) * $m), (($Zone[1] + $Zone[3]) * $m))
    "  (test rect at floor x $($Zone[0]): L {0:0.0000}..{1:0.0000})" -f $t[0], $t[1]
    Write-Contrast $inks $z[0] $z[1] "${m}x"
    "  seams: " + [Cut]::Seams($r[0], $fw, $fh)
}
"floor mean colour (1x, whole raster): " + [Cut]::Mean($floors[1], $dw, 420)

"--- collapsed stops (comp pill)"
$pw = 0; $ph = 0
$pillPx = [Cut]::Load($Pill, [ref]$pw, [ref]$ph)
$stops = [Cut]::PillStops($pillPx, $pw, $ph)
"$($stops[2]); collapsed.floor.color=$($stops[0]) (top third median), collapsed.floor.color_high=$($stops[1]) (bottom third median)"

"--- edge strip (the site's telegraph tape along the bottom)"
# The tape of plith-site `WorldStyles.astro` (.p-serit i), in DIP: a #EFD9B2 band with a hairline
# at its top (ink .18) and bottom (ink .12); feed holes r 1.6 at pitch 14 on the middle row
# (ink .55); data holes r 3.4 at pitch 28 on the upper row and pitch 42 on the lower (ink .7).
# Each hole is solid to r and fades out by r + 0.8, as the site's radial gradient does. Centres
# sit at half a pitch (7 + 14k, 14 + 28k, 21 + 42k), and the raster is 1260 DIP, a multiple of
# 84 (14, 28, 42), so every row is symmetric about both ends: the renderer's mirror past either
# end and the feed slide never break a row's pitch.
Add-Type -AssemblyName System.Drawing
$EdgeW = 1260
$rows = @(
    @{ y = 20.0; r = 1.6; pitch = 14; a = 0.55 },
    @{ y = 11.0; r = 3.4; pitch = 28; a = 0.70 },
    @{ y = 29.0; r = 3.4; pitch = 42; a = 0.70 })
foreach ($m in 1, 2) {
    $ew = $EdgeW * $m; $eh = $EdgeH * $m
    $band = [System.Drawing.Color]::FromArgb(255, 0xEF, 0xD9, 0xB2)
    $px = New-Object 'byte[]' ($ew * $eh * 4)
    for ($y = 0; $y -lt $eh; $y++) {
        $line = if ($y -lt $m) { 0.18 } elseif ($y -ge $eh - $m) { 0.12 } else { 0.0 }
        for ($x = 0; $x -lt $ew; $x++) {
            $a = $line
            foreach ($row in $rows) {
                $p = $row.pitch * $m; $half = $p / 2
                $dx = (($x + 0.5) % $p) - $half
                $dy = ($y + 0.5) - $row.y * $m
                $dist = [Math]::Sqrt($dx * $dx + $dy * $dy) / $m
                $cover = [Math]::Min(1.0, [Math]::Max(0.0, ($row.r + 0.8 - $dist) / 0.8))
                $a = [Math]::Max($a, $cover * $row.a)
            }
            $i = ($y * $ew + $x) * 4
            $px[$i] = [byte][Math]::Round($band.B + (0x10 - $band.B) * $a)
            $px[$i + 1] = [byte][Math]::Round($band.G + (0x16 - $band.G) * $a)
            $px[$i + 2] = [byte][Math]::Round($band.R + (0x1E - $band.R) * $a)
            $px[$i + 3] = 255
        }
    }
    $bmp = [System.Drawing.Bitmap]::new($ew, $eh, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $rect = [System.Drawing.Rectangle]::new(0, 0, $ew, $eh)
    $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $bmp.PixelFormat)
    [System.Runtime.InteropServices.Marshal]::Copy($px, 0, $data.Scan0, $px.Length)
    $bmp.UnlockBits($data)
    $bmp.Save("$Out\edge-${m}x.png", [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    "edge-${m}x.png ${ew}x${eh}; band #EFD9B2, rows (y DIP, r, pitch, ink alpha): 11/3.4/28/.70, 20/1.6/14/.55, 29/3.4/42/.70"
}

"--- composites (not shipped): rest (tape x 0), mid slide (x 310) and feed start (x 620)"
foreach ($hgt in 420, 112) {
    foreach ($at in 0, 310, 620) {
        Save-Composite $floors[1] $dw 420 $at @() 620 $hgt 1 "$Out\composite-1x-620x$hgt-at$at"
        Save-Composite $floors[2] ($dw * 2) 840 $at @() 620 $hgt 2 "$Out\composite-2x-620x$hgt-at$at"
    }
    "composite-{1x,2x}-620x$hgt-at{0,310,620}.png (and -ticks copies)"
}
"--- budget"
Write-Budget $Out
