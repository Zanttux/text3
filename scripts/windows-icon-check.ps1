# Measures which icon Windows shows for the Text3 installer (#313).
# Run in PowerShell on the Windows machine:
#   powershell -ExecutionPolicy Bypass -File windows-icon-check.ps1 [-Path setup.exe]
# Without -Path it downloads the latest release installer to %TEMP%.
# Output: icon resources inside the .exe, the shell icon at 16/32/48/256 px
# (what Explorer and the browser download list use), PNGs and a summary.
param([string]$Path, [string]$Out = "$env:TEMP\text3-icon-check")

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
if (-not $Path) {
    # /releases/latest 404s while every release is a pre-release, so list them.
    $rels = Invoke-RestMethod 'https://api.github.com/repos/Zanttux/text3/releases?per_page=5'
    $asset = $rels | ForEach-Object { $_.assets } | Where-Object { $_.name -like '*windows-x86_64-setup.exe' } | Select-Object -First 1
    if (-not $asset) { throw 'No setup.exe found in the latest releases; pass -Path.' }
    $Path = Join-Path $Out $asset.name
    Invoke-WebRequest $asset.browser_download_url -OutFile $Path
}
if (-not $Path -or -not (Test-Path $Path)) { throw "Setup file not found: '$Path'" }
$Path = (Resolve-Path $Path).Path
"File: $Path ($([int]((Get-Item $Path).Length/1KB)) KB)"
"Signature: " + (Get-AuthenticodeSignature $Path).Status

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Drawing; using System.Collections.Generic;
public static class IconProbe {
  // Managed PE resource walk (no native calls): lists RT_GROUP_ICON entries.
  static byte[] D; static int RsrcRva, RsrcOff; static int[] SecRva = new int[96], SecRaw = new int[96], SecVs = new int[96]; static int NSec;
  static int U16(int o) { return BitConverter.ToUInt16(D, o); }
  static int I32(int o) { return BitConverter.ToInt32(D, o); }
  static int Off(int rva) { for (int i = 0; i < NSec; i++) if (rva >= SecRva[i] && rva < SecRva[i] + Math.Max(SecVs[i], 1)) return rva - SecRva[i] + SecRaw[i]; return -1; }
  static List<int[]> Dir(int dirOff) { // [id, target, isDir]
    var l = new List<int[]>(); int n = U16(dirOff + 12) + U16(dirOff + 14);
    for (int i = 0; i < n; i++) { int o = dirOff + 16 + 8 * i; int id = I32(o); int t = I32(o + 4);
      l.Add(new int[]{ id, RsrcOff + (t & 0x7fffffff), (t < 0) ? 1 : 0 }); }
    return l;
  }
  static int DataOff(int dirOff) { // first leaf's data offset
    var e = Dir(dirOff)[0]; return e[2] == 1 ? DataOff(e[1]) : e[1]; }
  public static string Resources(string file) {
    D = System.IO.File.ReadAllBytes(file);
    int pe = I32(0x3c); bool p64 = U16(pe + 24) == 0x20b; int ns = U16(pe + 6); int opt = pe + 24, so = opt + U16(pe + 20);
    NSec = ns;
    for (int i = 0; i < ns; i++) { int o = so + 40 * i; SecVs[i] = I32(o + 8); SecRva[i] = I32(o + 12); SecRaw[i] = I32(o + 20); }
    int rrva = I32(opt + (p64 ? 112 : 96) + 16); if (rrva == 0) return "no resource section at all (no icon)";
    RsrcRva = rrva; RsrcOff = Off(rrva);
    var sb = new System.Text.StringBuilder();
    Func<int, int[]> leaf = (dOff) => { int d = DataOff(dOff); return new int[]{ Off(I32(d)), I32(d + 4) }; };
    int groups = 0, icons = 0;
    var types = Dir(RsrcOff);
    var gi = types.Find(t => t[0] == 14); var ic = types.Find(t => t[0] == 3);
    if (ic != null) icons = Dir(ic[1]).Count;
    if (gi == null) return "RT_GROUP_ICON: none (no icon resource). RT_ICON entries: " + icons;
    foreach (var g in Dir(gi[1])) {
      groups++; var lf = leaf(g[1]); int b = lf[0]; int cnt = U16(b + 4);
      sb.Append("  group " + g[0] + ":");
      for (int i = 0; i < cnt; i++) { int o = b + 6 + 14 * i; int w = D[o]; if (w == 0) w = 256; sb.Append(" " + w + "px/" + U16(o + 6) + "bit"); }
      sb.AppendLine();
    }
    return "RT_GROUP_ICON groups: " + groups + ", RT_ICON entries: " + icons + "\n" + sb.ToString();
  }
  [ComImport, Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface IShellItemImageFactory { [PreserveSig] int GetImage(SIZE size, int flags, out IntPtr hbm); }
  [StructLayout(LayoutKind.Sequential)] struct SIZE { public int cx, cy; }
  [DllImport("shell32", CharSet=CharSet.Unicode, PreserveSig=false)]
  static extern void SHCreateItemFromParsingName(string p, IntPtr bc, ref Guid riid, [MarshalAs(UnmanagedType.Interface)] out IShellItemImageFactory f);
  [DllImport("gdi32")] static extern bool DeleteObject(IntPtr o);
  public static string Shell(string file, int px, string png) {
    Guid g = new Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b");
    IShellItemImageFactory f; SHCreateItemFromParsingName(file, IntPtr.Zero, ref g, out f);
    IntPtr hbm; int hr = f.GetImage(new SIZE{cx=px,cy=px}, 0x4 /*ICONONLY*/, out hbm);
    if (hr != 0) return "GetImage failed 0x" + hr.ToString("x");
    using (var bmp = Image.FromHbitmap(hbm)) { bmp.Save(png); }
    DeleteObject(hbm);
    using (var bmp = new Bitmap(png)) {
      long a = 0, n = 0; var set = new HashSet<int>();
      for (int y = 0; y < bmp.Height; y += 2) for (int x = 0; x < bmp.Width; x += 2) { var c = bmp.GetPixel(x, y); if (c.A > 0) { a++; set.Add(c.ToArgb()); } n++; }
      return "opaque " + (100 * a / n) + "%, " + set.Count + " colours";
    }
  }
}
'@

""
"== Icon resources in the file =="
[IconProbe]::Resources($Path)
"== Shell icon (what Explorer / download lists ask for) =="
foreach ($px in 16, 32, 48, 256) {
    $png = Join-Path $Out "shell-$px.png"
    "{0,4} px: {1}  -> {2}" -f $px, [IconProbe]::Shell($Path, $px, $png), $png
}
""
"== Mark of the Web (browser downloads) =="
try { Get-Content "$Path`:Zone.Identifier" } catch { "none (not downloaded by a browser)" }
""
"== Icon cache =="
"Delete %LOCALAPPDATA%\IconCache.db and restart Explorer if the icon differs from the PNGs above."
"PNGs: $Out"
