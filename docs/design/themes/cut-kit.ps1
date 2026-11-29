# Shared helpers for make-firn.ps1, make-kablo.ps1 and make-serit.ps1 (dot-sourced, not run alone).
# Pixels are BGRA byte arrays, straight alpha. The heavy loops live in C# so a pack cuts in seconds.
# WCAG relative luminance throughout; the quantizer is make-halka.ps1's median cut, unchanged.
[System.Threading.Thread]::CurrentThread.CurrentCulture = [System.Globalization.CultureInfo]::InvariantCulture
Add-Type -AssemblyName System.Drawing
# Touching GDI+ loads the private assemblies the Bitmap types live in on newer .NET.
([System.Drawing.Bitmap]::new(1, 1)).Dispose()
$gdi = @("System.Drawing", "System.Drawing.Primitives", "System.Drawing.Common", "System.Collections") + @([AppDomain]::CurrentDomain.GetAssemblies() | Where-Object { $_.GetName().Name -like "System.Private.Windows.*" } | ForEach-Object { $_.Location })
Add-Type -ReferencedAssemblies $gdi -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class Cut {
    static readonly double[] Lut = MakeLut();
    static double[] MakeLut() {
        var t = new double[256];
        for (int i = 0; i < 256; i++) { double c = i / 255.0; t[i] = c <= 0.03928 ? c / 12.92 : Math.Pow((c + 0.055) / 1.055, 2.4); }
        return t;
    }
    public static double Lin(int c) { return Lut[c]; }
    public static byte ToSrgb(double l) {
        l = Math.Max(0, Math.Min(1, l));
        double v = l <= 0.0031308 ? 12.92 * l : 1.055 * Math.Pow(l, 1 / 2.4) - 0.055;
        return (byte)Math.Max(0, Math.Min(255, Math.Round(v * 255)));
    }
    public static double L(byte[] p, int i) { return 0.2126 * Lut[p[i + 2]] + 0.7152 * Lut[p[i + 1]] + 0.0722 * Lut[p[i]]; }
    public static double LHex(string hex) {
        int r = Convert.ToInt32(hex.Substring(0, 2), 16), g = Convert.ToInt32(hex.Substring(2, 2), 16), b = Convert.ToInt32(hex.Substring(4, 2), 16);
        return 0.2126 * Lut[r] + 0.7152 * Lut[g] + 0.0722 * Lut[b];
    }
    public static string Hex(byte[] p, int i) { return string.Format("#{0:X2}{1:X2}{2:X2}", p[i + 2], p[i + 1], p[i]); }

    public static byte[] ReadBmp(Bitmap b) {
        var d = b.LockBits(new Rectangle(0, 0, b.Width, b.Height), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
        var px = new byte[b.Width * b.Height * 4];
        for (int y = 0; y < b.Height; y++) Marshal.Copy(d.Scan0 + y * d.Stride, px, y * b.Width * 4, b.Width * 4);
        b.UnlockBits(d);
        return px;
    }
    public static Bitmap ToBmp(byte[] px, int w, int h) {
        var b = new Bitmap(w, h, PixelFormat.Format32bppArgb);
        var d = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
        for (int y = 0; y < h; y++) Marshal.Copy(px, y * w * 4, d.Scan0 + y * d.Stride, w * 4);
        b.UnlockBits(d);
        return b;
    }
    public static byte[] Load(string path, out int w, out int h) {
        using (var b = new Bitmap(path)) { w = b.Width; h = b.Height; return ReadBmp(b); }
    }
    // Saves a 32 bit PNG. A fully transparent pixel's colour is never seen (the renderer
    // premultiplies), so it is written as black: the noise left there only cost bytes.
    public static void Save(byte[] px, int w, int h, string path) {
        var o = (byte[])px.Clone();
        for (int j = 0; j < w * h; j++) if (o[j * 4 + 3] == 0) { o[j * 4] = 0; o[j * 4 + 1] = 0; o[j * 4 + 2] = 0; }
        using (var b = ToBmp(o, w, h)) b.Save(path, ImageFormat.Png);
    }

    // Opaque resize, high quality bicubic, edges mirrored so the border columns keep their colour.
    public static byte[] Resize(byte[] px, int w, int h, int sw, int sh) {
        var src = (byte[])px.Clone();
        for (int j = 3; j < src.Length; j += 4) src[j] = 255;
        using (var b = ToBmp(src, w, h))
        using (var o = new Bitmap(sw, sh, PixelFormat.Format32bppArgb))
        using (var g = Graphics.FromImage(o))
        using (var ia = new ImageAttributes()) {
            ia.SetWrapMode(WrapMode.TileFlipXY);
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.CompositingQuality = CompositingQuality.HighQuality;
            g.CompositingMode = CompositingMode.SourceCopy;
            g.DrawImage(b, new Rectangle(0, 0, sw, sh), 0, 0, w, h, GraphicsUnit.Pixel, ia);
            return ReadBmp(o);
        }
    }
    // Resize of a straight-alpha layer: colour and alpha resized apart (as make-halka.ps1 does).
    public static byte[] ResizeLayer(byte[] px, int w, int h, int sw, int sh) {
        var col = Resize(px, w, h, sw, sh);
        var a = new byte[px.Length];
        for (int j = 0; j < w * h; j++) { byte v = px[j * 4 + 3]; a[j * 4] = v; a[j * 4 + 1] = v; a[j * 4 + 2] = v; a[j * 4 + 3] = 255; }
        var al = Resize(a, w, h, sw, sh);
        for (int j = 0; j < sw * sh; j++) col[j * 4 + 3] = al[j * 4 + 1];
        return col;
    }
    public static byte[] Crop(byte[] px, int w, int x0, int y0, int cw, int ch) {
        var o = new byte[cw * ch * 4];
        for (int y = 0; y < ch; y++) Array.Copy(px, ((y + y0) * w + x0) * 4, o, y * cw * 4, cw * 4);
        return o;
    }
    // The image widened by pad columns on each side, mirrored past its ends (ruling B15: a strip
    // must outreach the overshoot island).
    public static byte[] PadX(byte[] px, int w, int h, int pad) {
        int ow = w + 2 * pad;
        var o = new byte[ow * h * 4];
        for (int y = 0; y < h; y++) for (int x = 0; x < ow; x++) {
            int sx = x - pad;
            if (sx < 0) sx = -sx - 1; else if (sx >= w) sx = 2 * w - sx - 1;
            Array.Copy(px, (y * w + sx) * 4, o, (y * ow + x) * 4, 4);
        }
        return o;
    }
    // Exact half size of a straight-alpha layer: 2x2 boxes, colour weighted by alpha.
    public static byte[] Half(byte[] px, int w, int h) {
        int hw = w / 2, hh = h / 2;
        var o = new byte[hw * hh * 4];
        for (int y = 0; y < hh; y++) for (int x = 0; x < hw; x++) {
            double sa = 0, sb = 0, sg = 0, sr = 0, pb = 0, pg = 0, pr = 0;
            for (int k = 0; k < 4; k++) {
                int i = (((2 * y + k / 2) * w) + 2 * x + k % 2) * 4;
                double a = px[i + 3];
                sa += a; sb += a * px[i]; sg += a * px[i + 1]; sr += a * px[i + 2];
                pb += px[i]; pg += px[i + 1]; pr += px[i + 2];
            }
            int d = (y * hw + x) * 4;
            if (sa > 0) { o[d] = (byte)Math.Round(sb / sa); o[d + 1] = (byte)Math.Round(sg / sa); o[d + 2] = (byte)Math.Round(sr / sa); }
            else { o[d] = (byte)Math.Round(pb / 4); o[d + 1] = (byte)Math.Round(pg / 4); o[d + 2] = (byte)Math.Round(pr / 4); }
            o[d + 3] = (byte)Math.Round(sa / 4);
        }
        return o;
    }
    // Bounding box (x, y, w, h) of alpha above min.
    public static int[] Box(byte[] px, int w, int h, int min) {
        int x0 = w, y0 = h, x1 = -1, y1 = -1;
        for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) if (px[(y * w + x) * 4 + 3] > min) {
            if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
        }
        return new[] { x0, y0, x1 - x0 + 1, y1 - y0 + 1 };
    }

    // Luminance over the rect [x0, x1) x [y0, y1): min, max, mean, and the pixel index of min and max.
    public static double[] Zone(byte[] px, int w, int x0, int y0, int x1, int y1) {
        double lo = 9, hi = -1, sum = 0; int li = 0, hiI = 0; long n = 0;
        for (int y = y0; y < y1; y++) for (int x = x0; x < x1; x++) {
            int i = (y * w + x) * 4; double l = L(px, i);
            sum += l; n++;
            if (l < lo) { lo = l; li = i; }
            if (l > hi) { hi = l; hiI = i; }
        }
        return new[] { lo, hi, sum / n, li, hiI };
    }
    // Tones every pixel of the rect whose luminance is outside [lo, hi]: a dark pixel moves toward
    // white, a light one toward black, each by the least amount that lands it on the bound (spec 11).
    // Returns the pixel count and, through maxShift, the largest channel change in levels.
    public static int Tone(byte[] px, int w, int x0, int y0, int x1, int y1, double lo, double hi, out int maxShift) {
        int n = 0; maxShift = 0;
        for (int y = y0; y < y1; y++) for (int x = x0; x < x1; x++) {
            int i = (y * w + x) * 4; double l = L(px, i);
            if (l >= lo && l <= hi) continue;
            n++;
            for (int c = 0; c < 3; c++) {
                double v = Lut[px[i + c]];
                v = l < lo ? 1 - (1 - v) * (1 - lo) / (1 - l) : v * hi / l;
                byte nb = ToSrgb(v);
                maxShift = Math.Max(maxShift, Math.Abs(nb - px[i + c]));
                px[i + c] = nb;
            }
        }
        return n;
    }
    // Mean colour of the whole image.
    public static string Mean(byte[] px, int w, int h) {
        double r = 0, g = 0, b = 0; int n = w * h;
        for (int j = 0; j < n; j++) { b += px[j * 4]; g += px[j * 4 + 1]; r += px[j * 4 + 2]; }
        return string.Format("#{0:X2}{1:X2}{2:X2}", (int)Math.Round(r / n), (int)Math.Round(g / n), (int)Math.Round(b / n));
    }
    // Column seams: wrap (first vs last column), neighbour columns (median and max with its x),
    // and the mean luminance of the outer 5 percent on each side against the whole image.
    public static string Seams(byte[] px, int w, int h) {
        Func<int, int, double> diff = (xa, xb) => {
            double s = 0;
            for (int y = 0; y < h; y++) for (int c = 0; c < 3; c++) s += Math.Abs(px[(y * w + xa) * 4 + c] - px[(y * w + xb) * 4 + c]);
            return s / (h * 3.0);
        };
        var adj = new double[w - 1];
        int maxX = 0;
        for (int x = 0; x < w - 1; x++) { adj[x] = diff(x, x + 1); if (adj[x] > adj[maxX]) maxX = x; }
        var sorted = (double[])adj.Clone(); Array.Sort(sorted);
        int band = Math.Max(1, w / 20);
        Func<int, int, double> meanL = (xa, xb) => { double s = 0; for (int y = 0; y < h; y++) for (int x = xa; x < xb; x++) s += L(px, (y * w + x) * 4); return s / (h * (xb - xa)); };
        return string.Format("wrap (col 0 vs col {0}) {1:0.00} levels; neighbour columns median {2:0.00}, max {3:0.00} at x {4}; mean L left 5% {5:0.0000}, all {6:0.0000}, right 5% {7:0.0000}",
            w - 1, diff(0, w - 1), sorted[sorted.Length / 2], adj[maxX], maxX, meanL(0, band), meanL(0, w), meanL(w - band, w));
    }
    // Collapsed stops from a comp pill: the pill is every pixel brighter than the black backdrop
    // (any channel above 24); its body is the middle half in x and 15..85 percent in y; the stops
    // are the per-channel medians of that body's top third (color) and bottom third (color_high).
    public static string[] PillStops(byte[] px, int w, int h) {
        int x0 = w, y0 = h, x1 = -1, y1 = -1;
        for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
            int i = (y * w + x) * 4;
            if (Math.Max(px[i], Math.Max(px[i + 1], px[i + 2])) > 24) { if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; }
        }
        int bw = x1 - x0 + 1, bh = y1 - y0 + 1;
        int bx0 = x0 + bw / 4, bx1 = x0 + 3 * bw / 4;
        int by0 = y0 + (int)(bh * 0.15), by1 = y0 + (int)(bh * 0.85);
        int third = (by1 - by0) / 3;
        Func<int, int, string> med = (ya, yb) => {
            var ch = new List<int>[3]; for (int c = 0; c < 3; c++) ch[c] = new List<int>();
            for (int y = ya; y < yb; y++) for (int x = bx0; x < bx1; x++) for (int c = 0; c < 3; c++) ch[c].Add(px[(y * w + x) * 4 + c]);
            for (int c = 0; c < 3; c++) ch[c].Sort();
            int m = ch[0].Count / 2;
            return string.Format("#{0:X2}{1:X2}{2:X2}", ch[2][m], ch[1][m], ch[0][m]);
        };
        return new[] { med(by0, by0 + third), med(by1 - third, by1), string.Format("pill box ({0},{1}) {2}x{3}, body x {4}..{5}, y {6}..{7}", x0, y0, bw, bh, bx0, bx1, by0, by1) };
    }
    // Straight-alpha layer over an opaque image, the layer's top-left at (ox, oy).
    public static void Over(byte[] dst, int dw, int dh, byte[] src, int sw, int sh, int ox, int oy) {
        for (int y = 0; y < sh; y++) for (int x = 0; x < sw; x++) {
            int dx = x + ox, dy = y + oy;
            if (dx < 0 || dy < 0 || dx >= dw || dy >= dh) continue;
            int s = (y * sw + x) * 4, d = (dy * dw + dx) * 4; double a = src[s + 3] / 255.0;
            for (int c = 0; c < 3; c++) dst[d + c] = (byte)Math.Round(dst[d + c] * (1 - a) + src[s + c] * a);
        }
    }

    // Median-cut quantizer of make-halka.ps1: an opaque 8 bit indexed bitmap, 256 colours, no
    // dithering. Returns the mean absolute error per channel through err.
    public static Bitmap Quantize(byte[] px, int w, int h, out double err) {
        int n = w * h;
        var cnt = new int[32768];
        var sum = new long[32768 * 3];
        for (int j = 0; j < n; j++) {
            int b = px[j * 4], g = px[j * 4 + 1], r = px[j * 4 + 2];
            int key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
            cnt[key]++; sum[key * 3] += r; sum[key * 3 + 1] += g; sum[key * 3 + 2] += b;
        }
        var boxes = new List<List<int>>();
        var all = new List<int>();
        for (int k = 0; k < 32768; k++) if (cnt[k] > 0) all.Add(k);
        boxes.Add(all);
        while (boxes.Count < 256) {
            int bi = -1; double bs = 0;
            for (int i = 0; i < boxes.Count; i++) {
                if (boxes[i].Count < 2) continue;
                long c = 0; foreach (int k in boxes[i]) c += cnt[k];
                int[] lo = { 31, 31, 31 }, hi = { 0, 0, 0 };
                foreach (int k in boxes[i]) { int[] v = { k >> 10, (k >> 5) & 31, k & 31 };
                    for (int a = 0; a < 3; a++) { if (v[a] < lo[a]) lo[a] = v[a]; if (v[a] > hi[a]) hi[a] = v[a]; } }
                double s = c * (double)Math.Max(hi[0] - lo[0], Math.Max(hi[1] - lo[1], hi[2] - lo[2]) + 1);
                if (s > bs) { bs = s; bi = i; }
            }
            if (bi < 0) break;
            var bx = boxes[bi];
            int[] lo2 = { 31, 31, 31 }, hi2 = { 0, 0, 0 };
            foreach (int k in bx) { int[] v = { k >> 10, (k >> 5) & 31, k & 31 };
                for (int a = 0; a < 3; a++) { if (v[a] < lo2[a]) lo2[a] = v[a]; if (v[a] > hi2[a]) hi2[a] = v[a]; } }
            int axis = 0; for (int a = 1; a < 3; a++) if (hi2[a] - lo2[a] > hi2[axis] - lo2[axis]) axis = a;
            int sh = axis == 0 ? 10 : axis == 1 ? 5 : 0;
            bx.Sort((p, q) => ((p >> sh) & 31).CompareTo((q >> sh) & 31));
            long total = 0; foreach (int k in bx) total += cnt[k];
            long acc = 0; int cut = 1;
            for (int i = 0; i < bx.Count - 1; i++) { acc += cnt[bx[i]]; cut = i + 1; if (acc * 2 >= total) break; }
            boxes[bi] = bx.GetRange(0, cut); boxes.Add(bx.GetRange(cut, bx.Count - cut));
        }
        var pal = new int[boxes.Count * 3];
        for (int i = 0; i < boxes.Count; i++) {
            long c = 0, r = 0, g = 0, b = 0;
            foreach (int k in boxes[i]) { c += cnt[k]; r += sum[k * 3]; g += sum[k * 3 + 1]; b += sum[k * 3 + 2]; }
            pal[i * 3] = (int)Math.Round((double)r / c); pal[i * 3 + 1] = (int)Math.Round((double)g / c); pal[i * 3 + 2] = (int)Math.Round((double)b / c);
        }
        var bmp = new Bitmap(w, h, PixelFormat.Format8bppIndexed);
        var cp = bmp.Palette;
        for (int i = 0; i < 256; i++) cp.Entries[i] = i < boxes.Count ? Color.FromArgb(255, pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2]) : Color.Black;
        bmp.Palette = cp;
        var d = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.WriteOnly, PixelFormat.Format8bppIndexed);
        var idx = new byte[d.Stride * h];
        var cache = new int[1 << 24]; for (int i = 0; i < cache.Length; i++) cache[i] = -1;
        double e = 0;
        for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
            int j = y * w + x;
            int b = px[j * 4], g = px[j * 4 + 1], r = px[j * 4 + 2];
            int key = (r << 16) | (g << 8) | b;
            int best = cache[key];
            if (best < 0) {
                int bd = int.MaxValue; best = 0;
                for (int i = 0; i < boxes.Count; i++) {
                    int dr = r - pal[i * 3], dg = g - pal[i * 3 + 1], db = b - pal[i * 3 + 2];
                    int dd = dr * dr + dg * dg + db * db;
                    if (dd < bd) { bd = dd; best = i; }
                }
                cache[key] = best;
            }
            idx[y * d.Stride + x] = (byte)best;
            e += (Math.Abs(r - pal[best * 3]) + Math.Abs(g - pal[best * 3 + 1]) + Math.Abs(b - pal[best * 3 + 2])) / 3.0;
        }
        Marshal.Copy(idx, 0, d.Scan0, idx.Length);
        bmp.UnlockBits(d);
        err = e / n;
        return bmp;
    }
}
'@

# Luminance bounds a floor pixel must keep so every ink passes its bar: a darker ink needs the
# floor at least bar * (Li + 0.05) - 0.05, a lighter ink at most (Li + 0.05) / bar - 0.05.
function Get-Bounds([object[]]$Inks, [double]$FloorL) {
    $lo = 0.0; $hi = 1.0
    foreach ($k in $Inks) {
        $li = [Cut]::LHex($k.hex)
        if ($li -lt $FloorL) { $lo = [Math]::Max($lo, $k.bar * ($li + 0.05) - 0.05) }
        else { $hi = [Math]::Min($hi, ($li + 0.05) / $k.bar - 0.05) }
    }
    return @($lo, $hi)
}

# The worst contrast of each ink over a zone whose luminance runs from lo to hi.
function Write-Contrast([object[]]$Inks, [double]$Lo, [double]$Hi, [string]$Label) {
    foreach ($k in $Inks) {
        $li = [Cut]::LHex($k.hex)
        $r = if ($li -lt $Lo) { ($Lo + 0.05) / ($li + 0.05) } else { ($li + 0.05) / ($Hi + 0.05) }
        $mark = if ($r -ge $k.bar) { 'pass' } else { 'FAIL' }
        "  {0} {1,-6} #{2}: worst {3:0.00}:1 (bar {4}) {5}" -f $Label, $k.name, $k.hex, $r, $k.bar, $mark
    }
}

# Tones the zone of a floor, quantizes it to a 256 colour PNG and checks again; the headroom
# grows until the quantized floor passes. Returns @(bitmap bytes of what ships, zone stats, log).
function Save-Floor([byte[]]$Px, [int]$W, [int]$H, [int[]]$Rect, [object[]]$Inks, [string]$Path) {
    $mean = [Cut]::Zone($Px, $W, $Rect[0], $Rect[1], $Rect[2], $Rect[3])
    $b = Get-Bounds $Inks $mean[2]
    $log = @()
    foreach ($room in 0.0, 0.01, 0.02, 0.04, 0.08) {
        $work = [byte[]]$Px.Clone()
        $shift = 0
        $n = [Cut]::Tone($work, $W, $Rect[0], $Rect[1], $Rect[2], $Rect[3], $b[0] * (1 + $room) + 0.0005, $b[1] * (1 - $room), [ref]$shift)
        $err = 0.0
        $q = [Cut]::Quantize($work, $W, $H, [ref]$err)
        $shipped = [Cut]::ReadBmp($q)
        $z = [Cut]::Zone($shipped, $W, $Rect[0], $Rect[1], $Rect[2], $Rect[3])
        $ok = $z[0] -ge $b[0] -and $z[1] -le $b[1]
        $log += "  headroom {0:0.00}: toned {1} px (largest channel shift {2} levels), quantization error {3:0.00} levels per channel, zone L {4:0.0000}..{5:0.0000} {6}" -f $room, $n, $shift, $err, $z[0], $z[1], ($(if ($ok) { 'pass' } else { 'fail' }))
        if ($ok) { $q.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png); $q.Dispose(); return , @($shipped, $z, $log, $b) }
        $q.Dispose()
    }
    throw "floor $Path does not pass even with 8 percent headroom"
}

# An open rest at scale M: the floor with its column FloorX at the island's left edge, then each
# bottom overlay @{ px; w; h; x; y } (DIP from the island centre and bottom edge) on a W x H DIP
# island. Writes <Path>.png, plus a copy with 1 px ticks at both sides on the text zone's top (12)
# and the lowest text (H - Tick: the reserve, or 14 for the audio footer without one). Not shipped.
function Save-Composite([byte[]]$Floor, [int]$Fw, [int]$Fh, [double]$FloorX, [object[]]$Layers, [int]$W, [int]$H, [int]$M, [string]$Path, [int]$Tick = 14) {
    $cw = $W * $M; $ch = $H * $M
    $c = [Cut]::Crop($Floor, $Fw, [int]($FloorX * $M), 0, $cw, $ch)
    foreach ($l in $Layers) { [Cut]::Over($c, $cw, $ch, $l.px, $l.w, $l.h, [int][Math]::Round(($W / 2 + $l.x) * $M), [int][Math]::Round(($H + $l.y) * $M)) }
    [Cut]::Save($c, $cw, $ch, "$Path.png")
    foreach ($ty in 12, ($H - $Tick)) { for ($x = 0; $x -lt 6 * $M; $x++) { foreach ($xx in $x, ($cw - 1 - $x)) {
        $i = (($ty * $M) * $cw + $xx) * 4; $c[$i] = 255; $c[$i + 1] = 0; $c[$i + 2] = 255 } } }
    [Cut]::Save($c, $cw, $ch, "$Path-ticks.png")
}

# Sizes of the shipped files in Out (every *-1x.png and *-2x.png): bytes, and RGBA bytes at 2x.
function Write-Budget([string]$Out) {
    $emb = 0; $dec = 0
    Get-ChildItem $Out -Filter *.png | Where-Object { $_.Name -match '-(1|2)x\.png$' } | Sort-Object Name | ForEach-Object {
        $emb += $_.Length
        $b = [System.Drawing.Bitmap]::new($_.FullName); $wh = "$($b.Width)x$($b.Height)"
        if ($_.Name -match '-2x\.png$') { $dec += $b.Width * $b.Height * 4 }
        $b.Dispose()
        "  {0,-18} {1,-10} {2,9} bytes" -f $_.Name, $wh, $_.Length
    }
    "  embedded (all PNG bytes, 1x + 2x): {0:N0} bytes against 1,048,576 ({1})" -f $emb, ($(if ($emb -le 1048576) { 'within' } else { 'OVER' }))
    # Ruling B14 (2026-11-29): 9 MB decoded at 2x per pack.
    "  decoded at 2x (RGBA of the 2x files): {0:N0} bytes against 9,437,184 ({1})" -f $dec, ($(if ($dec -le 9437184) { 'within' } else { 'OVER' }))
}
