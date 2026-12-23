# What a right click opens on Start, on the bar, on its buttons, on the tray and in Start, what a click on the tray opens, and the
# preview over a button. The places are the same in both shells.
. "$PSScriptRoot\start.ps1"
function Save-Clicks([scriptblock]$openStart) {
  $away = { foreach ($i in 1..3) { [Desk]::Key(0x1B); Start-Sleep -Milliseconds 150 }; [Desk]::Click(1850, 420, $false); Start-Sleep -Milliseconds 1000 }
  $rest = { param($x, $y, $ms) [void][Desk]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 60; [void][Desk]::SetCursorPos($x + 1, $y); Start-Sleep -Milliseconds $ms }
  foreach ($k in @('start', 28, 120, 985), @('bar', 1200, 1270, 880), @('pin', 87, 120, 985), @('running', 261, 220, 985), @('clock', 1845), @('volume', 1729), @('network', 1761), @('quick', 1793), @('hidden', 1697), @('bell', 1897)) {
    [Desk]::Click($k[1], 1060, $true); Start-Sleep -Milliseconds 1500; Save-Picture "c-$($k[0])"; Show-Windows "right click: $($k[0])" $null
    if ($k[2]) { & $rest $k[2] $k[3] 1000; Save-Picture "c-$($k[0])-open" }
    & $away
  }
  [Desk]::Click(1850, 420, $false); [Desk]::Key(0x5B, 0x58); Start-Sleep -Milliseconds 1500
  if (-not [Desk]::Up('#32768')) { [Desk]::Tell('topbar', 0x8011); Start-Sleep -Milliseconds 1000 } # WinRust's bar takes Win+X from a real keyboard only: what its hook sends
  Save-Picture 'c-winx'; Show-Windows 'Win+X' $null; & $away
  foreach ($k in @('row', 100, 122), @('program', 100, 287), @('folder', 100, 572), @('place', 360, 131)) {
    & $openStart; [Desk]::Click($k[1], $k[2], $true); Start-Sleep -Milliseconds 1500; Save-Picture "c-start-$($k[0])"; & $away
  }
  foreach ($k in @('hidden', 1697), @('network', 1761), @('quick', 1793), @('clock', 1845), @('bell', 1897)) {
    [Desk]::Click($k[1], 1060, $false); Start-Sleep -Milliseconds 2500; Save-Picture "c-panel-$($k[0])"; Show-Windows "click: $($k[0])" $null; & $away
  }
  & $rest 261 1060 1800; Save-Picture 'c-preview'; & $rest 900 500 300
}
