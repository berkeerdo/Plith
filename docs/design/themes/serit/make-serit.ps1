# Usage: pwsh -File make-serit.ps1 -In <folder holding tape.png> -Out <new folder>
# Cuts the Serit theme art (see README.md next to this script):
#   floor-{1x,2x}.png   the cream tape, twice the island's width for the feed slide: 1240x420 and
#                       2480x840, 256 colour palette PNG. No overlays (feed drives none).
# tape.png is 3744 px wide; the target is 3720 (1240 DIP x 3), so the script crops 12 px from each
# side (no scaling in x beyond the 1/3 every pack uses). The text zone's rows are checked and toned
# over the whole tape width, since the tape slides under the text. Prints every number.
param(
    [string]$In,
    [string]$Out,
    [string]$Pill = "$PSScriptRoot\..\r2\serit-pill.jpg",
    [int[]]$Zone = @(30, 12, 566, 394),
    [int]$TargetW = 3720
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
