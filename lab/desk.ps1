# Helpers for the shell bench: screen size, pictures, keys, window timing, memory and CPU readings.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
public static class Desk {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
    public ushort dmSpecVersion, dmDriverVersion, dmSize, dmDriverExtra; public uint dmFields;
    public int dmPositionX, dmPositionY; public uint dmDisplayOrientation, dmDisplayFixedOutput;
    public short dmColor, dmDuplex, dmYResolution, dmTTOption, dmCollate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
    public ushort dmLogPixels; public uint dmBitsPerPel, dmPelsWidth, dmPelsHeight, dmDisplayFlags, dmDisplayFrequency;
    public uint dmICMMethod, dmICMIntent, dmMediaType, dmDitherType, dmReserved1, dmReserved2, dmPanningWidth, dmPanningHeight;
  }
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string d, int m, ref DEVMODE dm);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref DEVMODE dm, uint f);
  [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int n);
  [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte sc, uint f, UIntPtr e);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  public static bool Up(string cls) { foreach (var w in All()) if (w.Class == cls && w.Visible) return true; return false; }
  public static void Aware() { SetThreadDpiAwarenessContext((IntPtr)(-4)); }
  public static string Resize(uint w, uint h) {
    var dm = new DEVMODE(); dm.dmSize = (ushort)Marshal.SizeOf(typeof(DEVMODE));
    if (!EnumDisplaySettings(null, -1, ref dm)) return "no display";
    dm.dmPelsWidth = w; dm.dmPelsHeight = h; dm.dmFields = 0x80000 | 0x100000;
    int r = ChangeDisplaySettings(ref dm, 0);
    return "resize " + w + "x" + h + " -> " + r + ", now " + GetSystemMetrics(0) + "x" + GetSystemMetrics(1);
  }
  public class Win { public IntPtr H; public string Class, Title; public uint Pid; public RECT R; public bool Visible, Cloaked; }
  public static List<Win> All() {
    var o = new List<Win>();
    EnumWindows((h, l) => {
      var c = new StringBuilder(256); GetClassName(h, c, 256); var t = new StringBuilder(256); GetWindowText(h, t, 256);
      RECT r; GetWindowRect(h, out r); uint p; GetWindowThreadProcessId(h, out p); int k; DwmGetWindowAttribute(h, 14, out k, 4);
      o.Add(new Win { H = h, Class = c.ToString(), Title = t.ToString(), Pid = p, R = r, Visible = IsWindowVisible(h), Cloaked = k != 0 }); return true;
    }, IntPtr.Zero);
    return o;
  }
  public static void Key(params byte[] vks) {
    foreach (var v in vks) keybd_event(v, 0, 0, UIntPtr.Zero);
    for (int i = vks.Length - 1; i >= 0; i--) keybd_event(vks[i], 0, 2, UIntPtr.Zero);
  }
  public static void Click(int x, int y, bool right) {
    SetCursorPos(x, y); System.Threading.Thread.Sleep(60);
    mouse_event(right ? 8u : 2u, 0, 0, 0, UIntPtr.Zero); mouse_event(right ? 16u : 4u, 0, 0, 0, UIntPtr.Zero);
  }
  // Presses the Windows key and returns the ms until a window of class `cls` taller than `minH` is on screen (-1: never in 5 s).
  public static double TimeStart(string cls, int minH) {
    var sw = Stopwatch.StartNew(); Key(0x5B);
    while (sw.ElapsedMilliseconds < 5000) {
      foreach (var w in All()) if (w.Class == cls && w.Visible && !w.Cloaked && w.R.B - w.R.T > minH) return sw.Elapsed.TotalMilliseconds;
      System.Threading.Thread.Sleep(1);
    }
    return -1;
  }
}
'@
[Desk]::Aware()
$script:out = $env:LAB_OUT; if (-not $script:out) { $script:out = "$PSScriptRoot\out" }
New-Item -ItemType Directory -Force $script:out | Out-Null

function Save-Picture([string]$name) {
  $w = [Desk]::GetSystemMetrics(0); $h = [Desk]::GetSystemMetrics(1)
  $b = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($b)
  try { $g.CopyFromScreen(0, 0, 0, 0, $b.Size) } catch { "picture ${name}: $($_.Exception.Message)" }
  $g.Dispose(); $b.Save("$script:out\$name.png", [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose()
}
function Show-Windows([string]$note, [int[]]$procIds) {
  "-- windows: $note"
  foreach ($w in [Desk]::All()) {
    if (-not $w.Visible) { continue }
    if ($procIds -and $procIds -notcontains $w.Pid) { continue }
    '   {0,-34} pid {1,-6} {2},{3} {4}x{5}{6} "{7}"' -f $w.Class, $w.Pid, $w.R.L, $w.R.T, ($w.R.R - $w.R.L), ($w.R.B - $w.R.T), $(if ($w.Cloaked) { ' cloaked' } else { '' }), $w.Title
  }
}
# Size and CPU time of the named programs over `seconds` of an idle desktop (Win32_PerfFormattedData, Process.TotalProcessorTime).
function Measure-Shell([string]$label, [string[]]$names, [int]$seconds = 30) {
  $bare = $names | ForEach-Object { $_ -replace '\.exe$', '' }
  $cpu = { $t = @{}; Get-Process -Name $bare -ErrorAction SilentlyContinue | ForEach-Object { $t[$_.Id] = $_.TotalProcessorTime.TotalMilliseconds }; $t }
  $before = & $cpu; $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep -Seconds $seconds; $after = & $cpu; $s = $clock.Elapsed.TotalSeconds
  $perf = @{}; foreach ($p in Get-CimInstance Win32_PerfFormattedData_PerfProc_Process) { $perf[[int]$p.IDProcess] = $p }
  $rows = foreach ($p in Get-Process -Name $bare -ErrorAction SilentlyContinue) {
    $c = if ($before.ContainsKey($p.Id) -and $after.ContainsKey($p.Id)) { $after[$p.Id] - $before[$p.Id] } else { 0 }
    [pscustomobject]@{ shell = $label; name = $p.ProcessName; pid = $p.Id; privateWsMB = [math]::Round($perf[$p.Id].WorkingSetPrivate / 1MB, 1)
      wsMB = [math]::Round($p.WorkingSet64 / 1MB, 1); commitMB = [math]::Round($p.PrivateMemorySize64 / 1MB, 1); threads = $p.Threads.Count; handles = $p.HandleCount; cpuMsPerS = [math]::Round($c / $s, 2) }
  }
  $rows | Sort-Object commitMB -Descending | Format-Table shell, name, pid, privateWsMB, wsMB, commitMB, threads, handles, cpuMsPerS -AutoSize | Out-String -Width 200 | Write-Host
  $add = { param($f) [math]::Round(($rows | Measure-Object $f -Sum).Sum, 1) }
  $sum = [pscustomobject]@{ shell = $label; processes = @($rows).Count; privateWsMB = & $add privateWsMB; commitMB = & $add commitMB; cpuMsPerS = & $add cpuMsPerS }
  Write-Host ("TOTAL {0}: {1} processes, private working set {2} MB, commit {3} MB, CPU {4} ms/s" -f $label, $sum.processes, $sum.privateWsMB, $sum.commitMB, $sum.cpuMsPerS)
  @{ label = $label; rows = $rows; total = $sum } | ConvertTo-Json -Depth 5 | Set-Content "$script:out\weight-$label.json"
}
function Wait-Until([scriptblock]$ready, [int]$maxSeconds) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while (-not (& $ready)) { if ($clock.Elapsed.TotalSeconds -gt $maxSeconds) { return $false }; Start-Sleep -Milliseconds 100 }
  $true
}
function Restart-Explorer {
  Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
  if (-not (Wait-Until { [Desk]::Up('Shell_TrayWnd') } 4)) { Start-Process explorer.exe; [void](Wait-Until { [Desk]::Up('Shell_TrayWnd') } 20) }
  Start-Sleep -Seconds 4 # icons and the tray settle
}
$script:shellNames = 'explorer.exe', 'StartMenuExperienceHost.exe', 'SearchHost.exe', 'SearchApp.exe', 'SearchIndexer.exe', 'SearchProtocolHost.exe', 'SearchFilterHost.exe', 'ShellExperienceHost.exe', 'ShellHost.exe', 'TextInputHost.exe', 'RuntimeBroker.exe'
