# Usage: pwsh -File make-kablo.ps1 -In <folder holding face.png, taut.png and slack.png> -Out <new folder>
# Cuts the Kablo theme art (see README.md next to this script):
#   floor-{1x,2x}.png        the gutta-percha face, 640x420 and 1280x840, 256 colour palette PNG
#   wire-taut-{1x,2x}.png    the straight copper core and steel armour of taut.png, cut out with alpha
#   wire-slack-{1x,2x}.png   the same cable of slack.png, in a shallow wave, cut out with alpha
# The cables are found per column, straightened, scaled with their aspect kept until they are
# CableDip thick, tiled along the twist's own period to the floor's width, and (slack) bent back
# into a wave of Wave DIP, all inside the Gap DIP below the text zone. Prints every number.
param(
    [string]$In,
    [string]$Out,
    [string]$Pill = "$PSScriptRoot\..\r2\kablo-pill.jpg",
    [int[]]$Zone = @(30, 12, 566, 368),
    [double]$FloorX = 10,
    # The pack's floor.reserve_bottom: the bottom art lives in these DIP, no text reaches them.
    [double]$Gap = 40,
    # Cable thickness, the slack wave's height (peak to peak) and the cable centre above the bottom edge, DIP.
    [double]$CableDip = 30,
    [double]$Wave = 7,
    [double]$CentreAt = 18.5,
    # Strip width in DIP (ruling B15: at least 664, the 651 DIP overshoot island plus margin).
    [int]$Wide = 664,
    # The shortest open page with the reserve: the outputs view with no output, 86 + 40.
    [int]$Shortest = 126,
    # A column belongs to the cable where a channel differs from the face colour by more than this.
    [int]$Threshold = 45
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\cut-kit.ps1"
Add-Type -TypeDefinition @'
using System;
public static class Wire {
    static double Luma(byte[] p, int i) { return 0.0722 * p[i] + 0.7152 * p[i + 1] + 0.2126 * p[i + 2]; }
    static int Dist(byte[] p, int i, int[] bg) { return Math.Max(Math.Abs(p[i] - bg[0]), Math.Max(Math.Abs(p[i + 1] - bg[1]), Math.Abs(p[i + 2] - bg[2]))); }
    // Face colour: per-channel median of rows 200..900, every 7th pixel.
    public static int[] Background(byte[] p, int w) {
        var ch = new System.Collections.Generic.List<int>[3];
        for (int c = 0; c < 3; c++) ch[c] = new System.Collections.Generic.List<int>();
        for (int y = 200; y < 900; y += 7) for (int x = 3; x < w; x += 7) for (int c = 0; c < 3; c++) ch[c].Add(p[(y * w + x) * 4 + c]);
        var o = new int[3];
        for (int c = 0; c < 3; c++) { ch[c].Sort(); o[c] = ch[c][ch[c].Count / 2]; }
        return o;
    }
    static double[] Smooth(double[] v, int r, bool median) {
        var o = new double[v.Length];
        for (int x = 0; x < v.Length; x++) {
            var win = new System.Collections.Generic.List<double>();
            for (int k = Math.Max(0, x - r); k <= Math.Min(v.Length - 1, x + r); k++) win.Add(v[k]);
            if (median) { win.Sort(); o[x] = win[win.Count / 2]; } else { double s = 0; foreach (var d in win) s += d; o[x] = s / win.Count; }
        }
        return o;
    }
    // Per column: the cable's top row (first of two rows past the threshold below y0) and its
    // bottom row (the last such row within 160 rows), each median smoothed over 7 columns.
    public static double[][] Edges(byte[] p, int w, int h, int y0, int[] bg, int thr) {
        var top = new double[w]; var bot = new double[w];
        for (int x = 0; x < w; x++) {
            int t = -1;
            for (int y = y0; y < h - 1; y++) if (Dist(p, (y * w + x) * 4, bg) > thr && Dist(p, ((y + 1) * w + x) * 4, bg) > thr) { t = y; break; }
            int b = t;
            for (int y = t; y >= 0 && y < Math.Min(h, t + 160); y++) if (Dist(p, (y * w + x) * 4, bg) > thr) b = y;
            top[x] = t; bot[x] = b;
        }
        return new[] { Smooth(top, 3, true), Smooth(bot, 3, true) };
    }
    public static double[] Centre(double[] top, double[] bot) {
        var c = new double[top.Length];
        for (int x = 0; x < c.Length; x++) c[x] = (top[x] + bot[x]) / 2;
        return Smooth(Smooth(c, 40, true), 40, false);
    }
    // The cable straightened into a strip of height t + 2m: column x is sampled around its centre,
    // alpha 1 between the column's own edges with 1.5 px ramps.
    public static byte[] Straighten(byte[] p, int w, int h, double[] top, double[] bot, double[] cen, int t, int m) {
        int sh = t + 2 * m;
        var o = new byte[w * sh * 4];
        for (int x = 0; x < w; x++) for (int y = 0; y < sh; y++) {
            double s = cen[x] - sh / 2.0 + y + 0.5;
            int y0 = (int)Math.Floor(s - 0.5); double f = s - 0.5 - y0;
            int ya = Math.Max(0, Math.Min(h - 1, y0)), yb = Math.Max(0, Math.Min(h - 1, y0 + 1));
            int d = (y * w + x) * 4;
            for (int c = 0; c < 3; c++) o[d + c] = (byte)Math.Round(p[(ya * w + x) * 4 + c] * (1 - f) + p[(yb * w + x) * 4 + c] * f);
            double e0 = top[x] - 0.5, e1 = Math.Min(h, bot[x] + 0.5);
            double a = Math.Max(0, Math.Min(1, (s - e0) / 1.5 + 0.5)) * Math.Max(0, Math.Min(1, (e1 - s) / 1.5 + 0.5));
            o[d + 3] = (byte)Math.Round(255 * a);
        }
        return o;
    }
    // Normalized correlation of the strip's luma columns with the columns lag to the right.
    public static double Corr(byte[] s, int w, int sh, int lag, int x0) {
        double sum = 0, na = 0, nb = 0; int n = 0;
        double mean = 0; for (int x = x0; x < w; x++) for (int y = 0; y < sh; y++) { mean += Luma(s, (y * w + x) * 4); n++; }
        mean /= n;
        for (int x = x0; x + lag < w; x++) for (int y = 0; y < sh; y++) {
            double a = Luma(s, (y * w + x) * 4) - mean, b = Luma(s, (y * w + x + lag) * 4) - mean;
            sum += a * b; na += a * a; nb += b * b;
        }
        return sum / Math.Sqrt(na * nb);
    }
    // The twist's period: the best correlation past the first dip, lags 6..200.
    public static int Period(byte[] s, int w, int sh, int x0) {
        var c = new double[201]; int dip = -1, best = -1;
        for (int lag = 6; lag <= 200; lag++) {
            c[lag] = Corr(s, Math.Min(w, x0 + 900), sh, lag, x0);
            if (dip < 0 && lag > 6 && c[lag] > c[lag - 1]) dip = lag - 1;
            if (dip > 0 && (best < 0 || c[lag] > c[best])) best = lag;
        }
        return best;
    }
    // Repeats columns x0 .. x0 + lag of the strip to outW columns; the last f columns of each
    // repeat fade into the columns one lag to the left, so every seam joins the next start.
    public static byte[] Tile(byte[] s, int w, int sh, int x0, int lag, int f, int outW) {
        var o = new byte[outW * sh * 4];
        for (int x = 0; x < outW; x++) {
            int u = x % lag; double t = u >= lag - f ? (u - (lag - f) + 0.5) / f : 0;
            for (int y = 0; y < sh; y++) {
                int a = (y * w + x0 + u) * 4, b = (y * w + x0 + u - lag) * 4, d = (y * outW + x) * 4;
                for (int c = 0; c < 4; c++) o[d + c] = (byte)Math.Round(s[a + c] * (1 - t) + (t > 0 ? s[b + c] * t : 0));
            }
        }
        return o;
    }
    // Places the strip on a w x ch canvas with its centre at row cy + wave[x] (bilinear in y).
    public static byte[] Bend(byte[] s, int w, int sh, double[] wave, int ch, double cy) {
        var o = new byte[w * ch * 4];
        for (int x = 0; x < w; x++) for (int y = 0; y < ch; y++) {
            double sy = y + 0.5 - (cy + wave[x] - sh / 2.0) - 0.5;
            int y0 = (int)Math.Floor(sy); double f = sy - y0;
            int d = (y * w + x) * 4;
            for (int c = 0; c < 4; c++) {
                double va = y0 >= 0 && y0 < sh ? s[(y0 * w + x) * 4 + c] : (c == 3 ? 0 : s[(Math.Max(0, Math.Min(sh - 1, y0)) * w + x) * 4 + c]);
                double vb = y0 + 1 >= 0 && y0 + 1 < sh ? s[((y0 + 1) * w + x) * 4 + c] : (c == 3 ? 0 : s[(Math.Max(0, Math.Min(sh - 1, y0 + 1)) * w + x) * 4 + c]);
                o[d + c] = (byte)Math.Round(va * (1 - f) + vb * f);
            }
        }
        return o;
    }
}
'@

New-Item -ItemType Directory -Path $Out | Out-Null
$inks = @(
    @{ name = 'ink'; hex = 'F3E6DA'; bar = 7.0 }, @{ name = 'muted'; hex = 'C4AE9E'; bar = 4.5 },
    @{ name = 'faint'; hex = '9C8574'; bar = 3.0 }, @{ name = 'flow'; hex = 'E0874A'; bar = 3.0 })
$sw = 0; $sh = 0
$face = [Cut]::Load("$In\face.png", [ref]$sw, [ref]$sh)
"source face ${sw}x${sh}; 1 DIP = 3 source px, y scaled by 420 / $sh like Halka; face mean $([Cut]::Mean($face, $sw, $sh))"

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

"--- wires"
$ch = [int]($Gap * 2); $cy = ($Gap - $CentreAt) * 2; $t2 = [int]($CableDip * 2)
$layers = @()
foreach ($name in 'wire-slack', 'wire-taut') {
    $file = if ($name -eq 'wire-slack') { 'slack.png' } else { 'taut.png' }
    $ww = 0; $wh = 0
    $src = [Cut]::Load("$In\$file", [ref]$ww, [ref]$wh)
    $bg = [Wire]::Background($src, $ww)
    $e = [Wire]::Edges($src, $ww, $wh, 950, $bg, $Threshold)
    $cen = [Wire]::Centre($e[0], $e[1])
    $thick = @(for ($x = 0; $x -lt $ww; $x++) { $e[1][$x] - $e[0][$x] + 1 }) | Sort-Object
    $tsrc = [int]$thick[[int]($ww / 2)]
    $cmin = ($cen | Measure-Object -Minimum).Minimum; $cmax = ($cen | Measure-Object -Maximum).Maximum
    "{0}: face #{1:X2}{2:X2}{3:X2}; cable {4} px thick (median), centre rows {5:0.0}..{6:0.0} (wave {7:0.0} px peak to peak)" -f $file, $bg[2], $bg[1], $bg[0], $tsrc, $cmin, $cmax, ($cmax - $cmin)
    $mgn = 4
    $strip = [Wire]::Straighten($src, $ww, $wh, $e[0], $e[1], $cen, $tsrc, $mgn)
    $ssh = $tsrc + 2 * $mgn
    $per = [Wire]::Period($strip, $ww, $ssh, 100)
    $s2 = $t2 / $tsrc
    $cw2 = $Wide * 2
    $need = [int][Math]::Ceiling($cw2 / $s2) + 8
    $fade = [int][Math]::Max(4, $per / 2)
    $k = [int][Math]::Floor(($ww - $fade - 8) / $per)
    $lag = $per * $k
    $best = $lag; $bc = -2.0
    for ($l = $lag - [int]($per / 2); $l -le [Math]::Min($ww - $fade - 8, $lag + [int]($per / 2)); $l++) {
        $c = [Wire]::Corr($strip, $ww, $ssh, $l, $fade + 4); if ($c -gt $bc) { $bc = $c; $best = $l } }
    "  twist period {0} px; repeat {1} px ({2} periods, seam correlation {3:0.000}, fade {4} px); scale {5:0.0000} to {6} px at 2x" -f $per, $best, $k, $bc, $fade, $s2, $t2
    $tiled = [Wire]::Tile($strip, $ww, $ssh, $fade + 4, $best, $fade, $need)
    $h2 = [int][Math]::Round($ssh * $s2)
    $w2 = [int][Math]::Round($need * $s2)
    # The tiled twist runs on past 640 DIP to Wide (a mirror would turn the helix round); the
    # slack wave spans the floor's 640 DIP and is mirrored into the padding.
    $small = [Cut]::Crop([Cut]::ResizeLayer($tiled, $need, $ssh, $w2, $h2), $w2, 0, 0, $cw2, $h2)
    $bend = [double[]]::new($cw2)
    $padPx = ($cw2 - 1280) / 2
    if ($name -eq 'wire-slack') {
        for ($x = 0; $x -lt $cw2; $x++) {
            $u = $x - $padPx
            if ($u -lt 0) { $u = -$u - 1 } elseif ($u -ge 1280) { $u = 2 * 1280 - $u - 1 }
            $sx = [Math]::Min($ww - 1, [int](($u + 0.5) * $ww / 1280))
            $bend[$x] = ($cen[$sx] - ($cmax + $cmin) / 2) / ($cmax - $cmin) * $Wave * 2 }
    }
    $canvas = [Wire]::Bend($small, $cw2, $h2, $bend, $ch, $cy)
    $one = [Cut]::Half($canvas, $cw2, $ch)
    $box = [Cut]::Box($one, $Wide, [int]$Gap, 2)
    $p1 = [Cut]::Crop($one, $Wide, $box[0], $box[1], $box[2], $box[3])
    [Cut]::Save($p1, $box[2], $box[3], "$Out\$name-1x.png")
    $p2 = [Cut]::Crop($canvas, $cw2, $box[0] * 2, $box[1] * 2, $box[2] * 2, $box[3] * 2)
    [Cut]::Save($p2, $box[2] * 2, $box[3] * 2, "$Out\$name-2x.png")
    $ox = $box[0] - $Wide / 2; $oy = $box[1] - $Gap
    "  {0}: 1x {1}x{2}, 2x {3}x{4}; overlay.{0}=bottom,{5},{6}" -f $name, $box[2], $box[3], ($box[2] * 2), ($box[3] * 2), $ox, $oy
    $layers += @{ name = $name; one = $p1; w = $box[2]; h = $box[3]; two = $p2; x = $ox; y = $oy }
}

"--- collapsed stops (comp pill)"
$pw = 0; $ph = 0
$pillPx = [Cut]::Load($Pill, [ref]$pw, [ref]$ph)
$stops = [Cut]::PillStops($pillPx, $pw, $ph)
"$($stops[2]); collapsed.floor.color=$($stops[0]) (top third median), collapsed.floor.color_high=$($stops[1]) (bottom third median)"

"--- composites (not shipped): the rest shows wire-taut; the slack copies show the start of the motion"
foreach ($hgt in 420, $Shortest) {
    foreach ($pick in 'wire-taut', 'wire-slack') {
        $sel = @($layers | Where-Object { $_.name -eq $pick })
        $one = @($sel | ForEach-Object { @{ px = $_.one; w = $_.w; h = $_.h; x = $_.x; y = $_.y } })
        $two = @($sel | ForEach-Object { @{ px = $_.two; w = $_.w * 2; h = $_.h * 2; x = $_.x; y = $_.y } })
        $tag = $pick.Substring(5)
        Save-Composite $floors[1] 640 420 $FloorX $one 620 $hgt 1 "$Out\composite-1x-620x$hgt-$tag" ([int]$Gap)
        Save-Composite $floors[2] 1280 840 $FloorX $two 620 $hgt 2 "$Out\composite-2x-620x$hgt-$tag" ([int]$Gap)
        "composite-1x-620x$hgt-$tag.png, composite-2x-620x$hgt-$tag.png (and -ticks copies)"
    }
}
"--- budget"
Write-Budget $Out
