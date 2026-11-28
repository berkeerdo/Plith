# Usage: pwsh -File make-firn.ps1 -In <folder holding face.png and bands.png> -Out <new folder>
# Cuts the Firn theme art (see README.md next to this script):
#   floor-{1x,2x}.png    the snow face, 640x420 and 1280x840, 256 colour palette PNG
#   band-K-{1x,2x}.png   stratum K (1 top .. 3 bottom) of bands.png: the line with a feathered
#                        ledge below it, the snow around it transparent, bottom anchored, mirror
#                        padded to Wide DIP so the overshoot island never shows an end
# Prints every number the README records: line rows, rects, zone luminance, contrast per ink,
# toning, seams, the collapsed stops from the comp pill, sizes against the budget.
param(
    [string]$In,
    [string]$Out,
    [string]$Pill = "$PSScriptRoot\..\r2\firn-pill.jpg",
    # Text zone (DIP, open island top left): x, y, w, h. The floor's left edge sits 10 DIP left of
    # the island, so the zone checked is the union of the zone at floor x 30 and at x 40.
    [int[]]$Zone = @(30, 12, 566, 368),
    [double]$FloorX = 10,
    # The pack's floor.reserve_bottom: the bottom art lives in these DIP, no text reaches them.
    [double]$Gap = 40,
    # Line centres of band 1..3 in DIP above the island's bottom edge.
    [double[]]$LineAt = @(35, 22, 9),
    # Band alpha: 0 at Up DIP above the line, 1 within 0.5 DIP of it, 0 at Ledge DIP below.
    [double]$Up = 3,
    [double]$Ledge = 9,
    # Strip width in DIP (ruling B15: at least 664, the 651 DIP overshoot island plus margin).
    [int]$Wide = 664,
    # The shortest open page with the reserve: the outputs view with no output, text ending at
    # 86, grown by pages::reserve::clear to 86 + 40.
    [int]$Shortest = 126
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\cut-kit.ps1"
Add-Type -TypeDefinition @'
using System;
public static class Firn {
    // Row centre of the three darkest row-mean dips below row y0 (the strata lines), each the
    // darkness-weighted centroid of its +-3 rows, top first.
    public static double[] Lines(byte[] px, int w, int h, int y0) {
        var m = new double[h];
        // Luma of the gamma values is enough to find the dips.
        for (int y = 0; y < h; y++) { double s = 0; for (int x = 0; x < w; x++) { int i = (y * w + x) * 4; s += 0.0722 * px[i] + 0.7152 * px[i + 1] + 0.2126 * px[i + 2]; } m[y] = s / w; }
        double baseL = 0; int n = 0; for (int y = y0 - 200; y < y0; y++) { baseL += m[y]; n++; } baseL /= n;
        var used = new bool[h]; var found = new double[3];
        for (int k = 0; k < 3; k++) {
            int best = -1;
            for (int y = y0; y < h; y++) if (!used[y] && (best < 0 || m[y] < m[best])) best = y;
            double sw = 0, sy = 0;
            for (int y = Math.Max(0, best - 3); y <= Math.Min(h - 1, best + 3); y++) { double d = Math.Max(0, baseL - m[y]); sw += d; sy += d * y; }
            found[k] = sy / sw;
            for (int y = Math.Max(0, best - 30); y < Math.Min(h, best + 30); y++) used[y] = true;
        }
        Array.Sort(found);
        return found;
    }
    // Alpha of a band at offset o DIP below its line centre: 0 at up DIP above, 1 within 0.5 DIP
    // of the line, back to 0 at ledge DIP below (the shaded ledge), smoothstep ramps.
    static double Profile(double o, double up, double ledge) {
        Func<double, double> ss = t => { t = Math.Max(0, Math.Min(1, t)); return t * t * (3 - 2 * t); };
        if (o < -0.5) return ss((o + up) / (up - 0.5));
        if (o <= 0.5) return 1;
        return ss((ledge - o) / (ledge - 0.5));
    }
    // One band on a canvas cw x ch (2x px): rows of src (the 2x bands raster) around its line at
    // row lineSrc, sampled so the line centre lands at canvas row lineCanvas; alpha by Profile.
    public static byte[] Band(byte[] src, int w, int h, double lineSrc, int ch, double lineCanvas, double up, double ledge) {
        var o = new byte[w * ch * 4];
        for (int y = 0; y < ch; y++) {
            double off = y + 0.5 - lineCanvas;
            double sy = lineSrc + off - 0.5;
            int y0 = (int)Math.Floor(sy); double f = sy - y0;
            int ya = Math.Max(0, Math.Min(h - 1, y0)), yb = Math.Max(0, Math.Min(h - 1, y0 + 1));
            byte a = (byte)Math.Round(255 * Profile(off / 2.0, up, ledge));
            for (int x = 0; x < w; x++) {
                int d = (y * w + x) * 4, ia = (ya * w + x) * 4, ib = (yb * w + x) * 4;
                for (int c = 0; c < 3; c++) o[d + c] = (byte)Math.Round(src[ia + c] * (1 - f) + src[ib + c] * f);
                o[d + 3] = a;
            }
        }
        return o;
    }
}
'@

New-Item -ItemType Directory -Path $Out | Out-Null
$inks = @(
    @{ name = 'ink'; hex = '0E1A2B'; bar = 7.0 }, @{ name = 'muted'; hex = '34465E'; bar = 4.5 },
    @{ name = 'faint'; hex = '52647C'; bar = 3.0 }, @{ name = 'flow'; hex = '1C5D99'; bar = 3.0 })
$sw = 0; $sh = 0
$face = [Cut]::Load("$In\face.png", [ref]$sw, [ref]$sh)
$bw = 0; $bh = 0
$bands = [Cut]::Load("$In\bands.png", [ref]$bw, [ref]$bh)
"source face ${sw}x${sh}, bands ${bw}x${bh}; 1 DIP = 3 source px, y scaled by 420 / $sh like Halka"
"face mean {0}, bands.png mean of rows 0..850 {1}" -f [Cut]::Mean($face, $sw, $sh), [Cut]::Mean([Cut]::Crop($bands, $bw, 0, 0, $bw, 850), $bw, 850)

"--- floor"
$floors = @{}
foreach ($m in 1, 2) {
    $fw = 640 * $m; $fh = 420 * $m
    $px = [Cut]::Resize($face, $sw, $sh, $fw, $fh)
    $rect = @(($Zone[0] * $m), ($Zone[1] * $m), (($Zone[0] + $Zone[2] + $FloorX) * $m), (($Zone[1] + $Zone[3]) * $m))
    $r = Save-Floor $px $fw $fh $rect $inks "$Out\floor-${m}x.png"
    $floors[$m] = $r[0]
    "floor-${m}x.png ${fw}x${fh}; zone checked px ($($rect[0]),$($rect[1]))-($($rect[2]),$($rect[3])); required L {0:0.0000}..{1:0.0000}" -f $r[3][0], $r[3][1]
    $r[2]
    $z = $r[1]
    "  zone L min {0:0.0000} ({1}) max {2:0.0000} ({3}) mean {4:0.0000}" -f $z[0], [Cut]::Hex($r[0], [int]$z[3]), $z[1], [Cut]::Hex($r[0], [int]$z[4]), $z[2]
    $t = [Cut]::Zone($r[0], $fw, ($Zone[0] * $m), ($Zone[1] * $m), (($Zone[0] + $Zone[2]) * $m), (($Zone[1] + $Zone[3]) * $m))
    "  (test rect at floor x $($Zone[0]): L {0:0.0000}..{1:0.0000})" -f $t[0], $t[1]
    Write-Contrast $inks $z[0] $z[1] "${m}x"
    "  seams: " + [Cut]::Seams($r[0], $fw, $fh)
}
"floor mean colour (1x, whole raster): " + [Cut]::Mean($floors[1], 640, 420)

"--- bands"
$lines = [Firn]::Lines($bands, $bw, $bh, 850)
"line centres in bands.png (source rows): {0:0.00}, {1:0.00}, {2:0.00}; spacing {3:0.0} and {4:0.0} px" -f $lines[0], $lines[1], $lines[2], ($lines[1] - $lines[0]), ($lines[2] - $lines[1])
$pad = [int](($Wide - 640) / 2)
$w2 = $Wide * 2
$b2 = [Cut]::PadX([Cut]::Resize($bands, $bw, $bh, 1280, 840), 1280, 840, $pad * 2)
"bands mirror padded by $pad DIP on each side to $Wide DIP; band alpha 0 at $Up DIP above the line, 0 at $Ledge DIP below"
$ch = [int]($Gap * 2)
$layers = @()
for ($k = 0; $k -lt 3; $k++) {
    $src2 = ($lines[$k] + 0.5) * 840 / $bh
    $canvas = [Firn]::Band($b2, $w2, 840, $src2, $ch, (($Gap - $LineAt[$k]) * 2), $Up, $Ledge)
    $one = [Cut]::Half($canvas, $w2, $ch)
    $box = [Cut]::Box($one, $Wide, [int]$Gap, 2)
    $name = "band-$($k + 1)"
    $p1 = [Cut]::Crop($one, $Wide, $box[0], $box[1], $box[2], $box[3])
    [Cut]::Save($p1, $box[2], $box[3], "$Out\$name-1x.png")
    $p2 = [Cut]::Crop($canvas, $w2, $box[0] * 2, $box[1] * 2, $box[2] * 2, $box[3] * 2)
    [Cut]::Save($p2, $box[2] * 2, $box[3] * 2, "$Out\$name-2x.png")
    $ox = $box[0] - $Wide / 2; $oy = $box[1] - $Gap
    "{0}: line at {1} DIP above the bottom; 1x {2}x{3}, 2x {4}x{5}; overlay.{0}=bottom,{6},{7}" -f $name, $LineAt[$k], $box[2], $box[3], ($box[2] * 2), ($box[3] * 2), $ox, $oy
    $layers += @{ name = $name; one = $p1; w = $box[2]; h = $box[3]; two = $p2; x = $ox; y = $oy }
}

"--- collapsed stops (comp pill)"
$pw = 0; $ph = 0
$pillPx = [Cut]::Load($Pill, [ref]$pw, [ref]$ph)
$stops = [Cut]::PillStops($pillPx, $pw, $ph)
"$($stops[2]); collapsed.floor.color=$($stops[0]) (top third median), collapsed.floor.color_high=$($stops[1]) (bottom third median)"

"--- composites (not shipped): the tallest page and the shortest ($Shortest, see README)"
foreach ($hgt in 420, $Shortest) {
    $one = @($layers | ForEach-Object { @{ px = $_.one; w = $_.w; h = $_.h; x = $_.x; y = $_.y } })
    Save-Composite $floors[1] 640 420 $FloorX $one 620 $hgt 1 "$Out\composite-1x-620x$hgt" ([int]$Gap)
    $two = @($layers | ForEach-Object { @{ px = $_.two; w = $_.w * 2; h = $_.h * 2; x = $_.x; y = $_.y } })
    Save-Composite $floors[2] 1280 840 $FloorX $two 620 $hgt 2 "$Out\composite-2x-620x$hgt" ([int]$Gap)
    "composite-1x-620x$hgt.png, composite-2x-620x$hgt.png (and -ticks copies)"
}
"--- budget"
Write-Budget $Out
