# Does the StartAllBack look do what it shows? One entry of every kind is clicked, and a new window of the right kind has to
# come up.
. "$PSScriptRoot\start.ps1"
$script:good = 0; $script:tried = 0
$script:shellOnly = 'topbar', 'topbar_fly', 'topbar_trayfly', 'topbar_tip', 'topbar_preview', '#32768', 'Static', 'tooltips_class32'
function Get-Fresh($had) { [Desk]::All() | Where-Object { $_.Visible -and -not $_.Cloaked -and $had -notcontains $_.H -and $script:shellOnly -notcontains $_.Class -and $_.R.R - $_.R.L -gt 150 } }
function Add-Result([string]$name, [bool]$ok, [double]$ms, [string]$what) {
  $script:tried++; if ($ok) { $script:good++ } else { Save-Picture "use-fail-$($name -replace '\W+', '-')" }
  "USE $(if ($ok) { 'ok  ' } else { 'FAIL' }) ${name}: $what ($([math]::Round($ms)) ms)"
}
function Use-Start([string]$name, [string]$want, [scriptblock]$do, [switch]$NoStart) {
  Close-Fly; if (-not $NoStart) { Open-Start }
  $had = [Desk]::All() | ForEach-Object { $_.H }; $w = [Diagnostics.Stopwatch]::StartNew(); & $do
  $ok = Wait-Until { @(Get-Fresh $had | Where-Object { "$($_.Class) $($_.Title)" -match $want }).Count } 12; $ms = $w.Elapsed.TotalMilliseconds
  $new = @(Get-Fresh $had); Add-Result $name ([bool]$ok) $ms (($new | ForEach-Object { "$($_.Class) '$($_.Title)'" }) -join '; ')
  $new | ForEach-Object { [Desk]::Close($_.H) }; Start-Sleep -Milliseconds 400
}
function Select-MenuRow([int]$row) {
  Start-Sleep -Milliseconds 900; $m = [Desk]::All() | Where-Object { $_.Class -eq '#32768' -and $_.Visible } | Select-Object -First 1
  if ($m) { [Desk]::Click($m.R.L + 70, $m.R.T + 4 + 22 * $row + 11, $false) } else { 'no menu came up' }
}
function Send-Text([string]$t) { foreach ($c in $t.ToUpper().ToCharArray()) { [Desk]::Key([byte][char]$c); Start-Sleep -Milliseconds 80 }; Start-Sleep -Milliseconds 1000 }
[Desk]::All() | Where-Object { $_.Visible -and $_.Class -in 'RustExplorer', 'CabinetWClass' } | ForEach-Object { [Desk]::Close($_.H) }; Start-Sleep -Seconds 1 # left by the pictures
$place = { param($y) [Desk]::Click(360, $top + $y + 16, $false) }
Use-Start 'search, Enter' '^Notepad ' { Send-Text 'notepad'; [Desk]::Key(0x0D) }
Use-Start 'search, See more results' '^(RustExplorer search: note|CabinetWClass note)' { Send-Text 'note'; [Desk]::Click(80, 969, $false) }
Use-Start 'list, a program' 'Calculator' { [Desk]::Click(100, $top + 6 + 22 * 2 + 11, $false) }
Use-Start 'list, a folder and the first program in it' '7-Zip' { [Desk]::Click(100, 572, $false); Start-Sleep -Milliseconds 700; [Desk]::Click(120, 594, $false) }
Use-Start 'Documents, two quick clicks' '^RustExplorer ' { & $place 87; & $place 87 }
Use-Start 'Documents menu, a file' '^Notepad .*notes' { & $place 87; Select-MenuRow 3 }
Use-Start 'Control Panel menu, a dialog' 'Date and Time' { & $place 265; Select-MenuRow 4 }
Use-Start 'Control Panel menu, a page' 'Power Options' { & $place 265; Select-MenuRow 19 }
Use-Start 'Control Panel menu, Fonts' '^(CabinetWClass|RustExplorer) .*Fonts|Settings' { & $place 265; Select-MenuRow 10 }
Use-Start 'Settings menu, System' 'Settings' { & $place 300; Select-MenuRow 7 }
Use-Start 'Devices and Printers' '.' { & $place 335 }
Use-Start 'Windows Tools menu, its first entry' 'Character Map' { & $place 370; Select-MenuRow 0 }
Use-Start 'Command Prompt' '^(ConsoleWindowClass|CASCADIA_HOSTING_WINDOW_CLASS) ' { & $place 405 }
Use-Start 'Terminal' '^CASCADIA_HOSTING_WINDOW_CLASS ' { & $place 440 }
Use-Start 'Run' '\bRun$' { & $place 475 }
Use-Start 'the bar, File Explorer' '^RustExplorer ' { [Desk]::Click(87, 1060, $false) } -NoStart
foreach ($p in @('hidden icons', 1699), @('network', 1761), @('quick settings', 1793), @('clock', 1845), @('notifications', 1897)) {
  # a click soon after a panel has closed counts as the one that closed it
  Close-Fly; Start-Sleep -Milliseconds 1200; $w = [Diagnostics.Stopwatch]::StartNew(); [Desk]::Click($p[1], 1060, $false)
  Add-Result "the bar, $($p[0])" ([bool](Wait-Until { [Desk]::Up('topbar_fly') -or [Desk]::Up('topbar_trayfly') } 4)) $w.Elapsed.TotalMilliseconds 'its panel'
}
# right clicks: on Start, on the bar, on the clock, and on Notepad's button; the menus stand on the pointer, a list 8 px over the bar
$right = { param($x, $rowX, $rowY) [Desk]::Click($x, 1060, $true); Start-Sleep -Milliseconds 900; [Desk]::Click($rowX, $rowY, $false) }
# inside Start the menu's upper left corner is at the pointer
Use-Start "right click on Start's folder, Open" '7-Zip' { [Desk]::Click(100, 572, $true); Start-Sleep -Milliseconds 700; [Desk]::Click(140, 619, $false) }
Use-Start "right click on Documents, Properties" 'Documents Properties' { [Desk]::Click(360, 131, $true); Start-Sleep -Milliseconds 700; [Desk]::Click(400, 202, $false) }
Use-Start 'right click on Start, Run' '\bRun$' { & $right 28 120 951 } -NoStart
Use-Start 'right click on Start, Computer Management' 'Computer Management' { & $right 28 120 748 } -NoStart
Use-Start 'right click on the bar, Properties' '.' { & $right 1200 1260 1042 } -NoStart
Use-Start 'right click on the clock, Adjust date/time' 'Date and Time' { & $right 1845 1730 881 } -NoStart
Use-Start 'right click on the network, Network Connections' 'Network Connections' { & $right 1761 1730 1014 } -NoStart
Use-Start "a button's list, the program" '^Notepad ' { & $right 261 220 957 } -NoStart
Close-Fly; Open-Start; [Desk]::Key(0x1B); Add-Result 'Escape closes Start' ([bool](Wait-Until { -not [Desk]::Up('topbar_fly') } 3)) 0 'closed'
"USE $script:good of $script:tried"
