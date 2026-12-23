# The tray with three input languages: English, Japanese and Chinese, each in the modes its input method has. Both shells take the same
# pictures: the bar's right end, the window in front is Notepad.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Input {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr LoadKeyboardLayoutW(string id, uint flags);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint flags, uint ms, out IntPtr r);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
  [DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(uint thread);
  [DllImport("user32.dll")] static extern int GetKeyboardLayoutList(int n, IntPtr[] l);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("imm32.dll")] static extern IntPtr ImmGetDefaultIMEWnd(IntPtr h);
  public static string Layouts() { var l = new IntPtr[16]; int n = GetKeyboardLayoutList(16, l); var s = ""; for (int i = 0; i < n; i++) s += l[i].ToInt64().ToString("x") + " "; return s; }
  public static void Switch(IntPtr h, string id) { PostMessageW(h, 0x50, IntPtr.Zero, LoadKeyboardLayoutW(id, 1)); }
  public static string Now(IntPtr h) { return GetKeyboardLayout(GetWindowThreadProcessId(h, IntPtr.Zero)).ToInt64().ToString("x"); }
  static long Ask(IntPtr h, int what, int value) { IntPtr r; return SendMessageTimeoutW(ImmGetDefaultIMEWnd(h), 0x283, (IntPtr)what, (IntPtr)value, 2, 500, out r) == IntPtr.Zero ? -1 : r.ToInt64(); }
  public static string Mode(IntPtr h, int open, int conversion) { Ask(h, 6, open); if (open != 0) Ask(h, 2, conversion); System.Threading.Thread.Sleep(300); return "open " + Ask(h, 5, 0) + ", conversion " + Ask(h, 1, 0); }
}
'@
function Add-Languages {
  $w = [Diagnostics.Stopwatch]::StartNew()
  foreach ($t in 'ja-JP', 'zh-CN') { try { $r = Add-WindowsCapability -Online -Name "Language.Basic~~~$t~0.0.1.0"; "$t added after $([math]::Round($w.Elapsed.TotalSeconds)) s, restart needed: $($r.RestartNeeded)" } catch { "$t not added: $($_.Exception.Message)" } }
  $l = New-WinUserLanguageList 'en-US'; $l.Add('ja-JP'); $l.Add('zh-Hans-CN'); Set-WinUserLanguageList $l -Force; Start-Sleep -Seconds 3
  "layouts: $([Input]::Layouts()); $((Get-WinUserLanguageList | ForEach-Object { "$($_.LanguageTag) $($_.InputMethodTips -join ',')" }) -join ' | ')"
}
function Save-Inputs {
  $pad = [Desk]::All() | Where-Object { $_.Class -eq 'Notepad' -and $_.Visible } | Select-Object -First 1
  [Desk]::Click($pad.R.L + 300, $pad.R.T + 10, $false); Start-Sleep -Milliseconds 800
  foreach ($c in @('en', '00000409', 0, 0), @('ja-a', '00000411', 0, 0), @('ja-hiragana', '00000411', 1, 0x19), @('ja-katakana', '00000411', 1, 0x1B), @('ja-half', '00000411', 1, 0x13), @('ja-wide', '00000411', 1, 0x18), @('zh-native', '00000804', 1, 0x401), @('zh-latin', '00000804', 1, 0x400)) {
    [Input]::Switch($pad.H, $c[1]); Start-Sleep -Milliseconds 1500
    $m = if ($c[0] -eq 'en') { '' } else { [Input]::Mode($pad.H, $c[2], $c[3]) }; Start-Sleep -Milliseconds 1500
    "input $($c[0]): layout $([Input]::Now($pad.H)) $m; in front: $([Input]::GetForegroundWindow() -eq $pad.H)"; Save-Picture "i-$($c[0])"
  }
}
