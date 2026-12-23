# The tray with two input languages, English and Japanese with its method's modes, and with a program that uses the microphone. Both
# shells take the same pictures; the window in front is Notepad.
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
  public static string Mode(IntPtr h, int open, int conversion) { if (open >= 0) Ask(h, 6, open); if (open > 0) Ask(h, 2, conversion); System.Threading.Thread.Sleep(300); return "open " + Ask(h, 5, 0) + ", conversion " + Ask(h, 1, 0); }
}
'@
function Add-Languages {
  # Google's Japanese input method: Windows' own is part of a language pack, and that was not there after 15 minutes
  $ProgressPreference = 'SilentlyContinue'; $w = [Diagnostics.Stopwatch]::StartNew(); $msi = "$env:RUNNER_TEMP\input.msi"
  Invoke-WebRequest 'https://edgedl.me.gvt1.com/edgedl/release2/misc/adgy2mhczyv34wo6gkbhvii3lkuq_2.30.5620.0/GoogleJapaneseInput64-2.30.5620.0.msi' -OutFile $msi -UseBasicParsing
  $h = (Get-FileHash $msi -Algorithm SHA256).Hash
  if ($h -ne '0EF20E403A4560A9ABBDD4ED21CF976B056CA6DC6330E805E35188A5A9D4EA10') { throw "the input method's setup has another hash: $h" }
  $p = Start-Process msiexec -ArgumentList "/i `"$msi`" /qn /norestart" -PassThru -Wait
  $l = New-WinUserLanguageList 'en-US'; $l.Add('ja-JP'); $l[1].InputMethodTips.Clear()
  $l[1].InputMethodTips.Add('0411:{D5A86FD5-5308-47EA-AD16-9C4EB160EC3C}{773EB24E-CA1D-4B1B-B420-FA985BB0B80D}'); Set-WinUserLanguageList $l -Force; Start-Sleep -Seconds 3
  "input method: setup exit $($p.ExitCode) after $([math]::Round($w.Elapsed.TotalSeconds)) s; layouts: $([Input]::Layouts()); $((Get-WinUserLanguageList | ForEach-Object { "$($_.LanguageTag) $($_.InputMethodTips -join ',')" }) -join ' | ')"
}
# What Windows writes when a program starts to use the microphone, and when it stops.
function Set-Recording([string]$exe, [bool]$on) {
  $k = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey("Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\NonPackaged\$($exe -replace '\\', '#')")
  $now = [DateTime]::UtcNow.ToFileTimeUtc()
  if ($on) { $k.SetValue('LastUsedTimeStart', $now, 'QWord'); $k.SetValue('LastUsedTimeStop', [long]0, 'QWord') } else { $k.SetValue('LastUsedTimeStop', $now, 'QWord') }
  $k.Close()
}
function Save-Inputs {
  $pad = [Desk]::All() | Where-Object { $_.Class -eq 'Notepad' -and $_.Visible } | Select-Object -First 1
  [Desk]::Click($pad.R.L + 60, $pad.R.T + 10, $false); Start-Sleep -Milliseconds 800 # Paint covers the rest of its title
  $mode = { [Input]::Mode($pad.H, -1, 0) }
  foreach ($c in @('en', '00000409'), @('ja-a', '00000411')) {
    [Input]::Switch($pad.H, $c[1]); Start-Sleep -Milliseconds 2500
    "input $($c[0]): layout $([Input]::Now($pad.H)), $(& $mode); in front: $([Input]::GetForegroundWindow() -eq $pad.H)"; Save-Picture "i-$($c[0])"
  }
  # the way a person changes the mode, by the Japanese keyboard's keys: on or off, katakana, hiragana, letters. Then "ka", to see what comes of it
  foreach ($k in @('on', 0x19), @('katakana', 0xF1), @('hiragana', 0xF2), @('letters', 0xF0), @('off', 0x19)) {
    [Desk]::Key($k[1]); Start-Sleep -Milliseconds 1200; "key $($k[0]): $(& $mode)"; Save-Picture "i-key-$($k[0])"
    [Desk]::Key(0x4B); Start-Sleep -Milliseconds 60; [Desk]::Key(0x41); Start-Sleep -Milliseconds 700; Save-Picture "i-typed-$($k[0])"; [Desk]::Key(0x0D); Start-Sleep -Milliseconds 300
  }
  # right to left: quick settings, the method, its mode, the microphone, the network, the volume
  "mode before a click: $(& $mode)"; [Desk]::Click(1729, 1060, $false); Start-Sleep -Milliseconds 1500; "after it: $(& $mode)"; Save-Picture 'i-click'
  [Desk]::Click(1729, 1060, $false); Start-Sleep -Milliseconds 1500; "after another: $(& $mode)"
  foreach ($k in @('mode', 1729), @('method', 1761)) { [void][Desk]::SetCursorPos($k[1], 1060); Start-Sleep -Milliseconds 60; [void][Desk]::SetCursorPos($k[1] + 1, 1060); Start-Sleep -Milliseconds 1200; Save-Picture "i-tip-$($k[0])" }
  $exe = (Get-Process -Id $pad.Pid).Path; Set-Recording $exe $true; Start-Sleep -Milliseconds 6500; Save-Picture 'i-mic'
  [void][Desk]::SetCursorPos(1697, 1060); Start-Sleep -Milliseconds 60; [void][Desk]::SetCursorPos(1698, 1060); Start-Sleep -Milliseconds 1200; Save-Picture 'i-tip-mic'
  [void][Desk]::SetCursorPos(900, 500); Set-Recording $exe $false; Start-Sleep -Milliseconds 1500; Save-Picture 'i-mic-off'
}
