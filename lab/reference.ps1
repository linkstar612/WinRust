# One phase: stock Explorer (-Phase stock), Explorer with StartAllBack set up like lab\sab-settings.json (-Phase sab),
# close pictures of that setup's menus and highlights (-Phase details), its tray with three input languages (-Phase input), or only its
# weight, idle and after use (-Phase weigh).
# Pictures and weights go to LAB_OUT.
param([ValidateSet('stock', 'sab', 'details', 'input', 'weigh')][string]$Phase = 'sab')
. "$PSScriptRoot\desk.ps1"
[Desk]::Resize(1920, 1080); Start-Sleep -Seconds 3
"session: $((Get-Process -Id $PID).SessionId), user $env:USERNAME, os $([Environment]::OSVersion.Version)"
Get-Process | Where-Object { $_.ProcessName -match 'explorer|StartMenu|Search|Shell|TextInput|sihost|dwm' } | Format-Table ProcessName, Id, SessionId -AutoSize | Out-String | Write-Host
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe; [void](Wait-Until { [Desk]::Up('Shell_TrayWnd') } 20) }
. "$PSScriptRoot\look.ps1"
if ($Phase -eq 'input') { . "$PSScriptRoot\input.ps1"; Add-Languages }
# some windows, so the bar has running buttons
Start-Process notepad.exe; Start-Process mspaint.exe -ErrorAction SilentlyContinue; Start-Sleep -Seconds 3
if ($Phase -eq 'stock') {
Restart-Explorer
Save-Picture 'a-stock'
Show-Windows 'stock' (Get-Process explorer -ErrorAction SilentlyContinue).Id
Measure-Shell 'stock' $script:shellNames
Measure-Folders 'stock' $script:shellNames { param($d) Start-Process explorer.exe $d }
'REFERENCE-EXIT 0'; exit 0
}

$setup = "$env:RUNNER_TEMP\sab-setup.exe"
Invoke-WebRequest 'https://startisback.sfo3.cdn.digitaloceanspaces.com/StartAllBack_3.9.30_setup.exe' -OutFile $setup
$h = (Get-FileHash $setup -Algorithm SHA256).Hash
if ($h -ne 'DB8D24EA0BF06B471A03A05E453BDDF08DE9CAA77410EEC72808D84C61311E48') { throw "StartAllBack setup has another hash: $h" }
$p = Start-Process $setup -ArgumentList '/allusers', '/silent' -PassThru; $p.WaitForExit(120000) | Out-Null
"StartAllBack setup exit $($p.ExitCode)"
Set-Values 'HKCU:\Software\StartIsBack' $s.dwords
foreach ($p in $s.strings.PSObject.Properties) { New-ItemProperty 'HKCU:\Software\StartIsBack' -Name $p.Name -Value $p.Value -PropertyType String -Force | Out-Null }
Restart-Explorer
$top = 28 # the Start panel's first pixel row on a 1080 px screen; its left edge is at x 8
function Open-Start { if (-not [Desk]::Up('DV2ControlHost')) { [void][Desk]::TimeStart('DV2ControlHost', 200) }; Start-Sleep -Milliseconds 600 }
function Close-Start { foreach ($i in 1..4) { if (-not [Desk]::Up('DV2ControlHost')) { return }; [Desk]::Key(0x1B); [void](Wait-Until { -not [Desk]::Up('DV2ControlHost') } 1) } }
if ($Phase -eq 'weigh') {
  Weigh-Shell 'startallback' $script:shellNames { param($d) Start-Process explorer.exe $d } { param([bool]$see) if ($see) { [Desk]::SeeStart(28, 1060, 400, 700) } else { [Desk]::TimeStart('DV2ControlHost', 200, 28, 1060) }; Start-Sleep -Milliseconds 500; Close-Start; Start-Sleep -Milliseconds 300 }
  'REFERENCE-EXIT 0'; exit 0
}
if ($Phase -eq 'input') { Save-Inputs; 'REFERENCE-EXIT 0'; exit 0 }
if ($Phase -eq 'details') {
  $docs = [Environment]::GetFolderPath('MyDocuments')
  foreach ($n in 'Alpha', 'Beta') { New-Item -ItemType Directory -Force "$docs\$n" | Out-Null; Set-Content "$docs\$n\inside.txt" 'x' }
  Set-Content "$docs\notes.txt" 'x'; Set-Content "$docs\page.html" 'x'
  function Shot($name, $x, $y, [switch]$click, [int]$wait = 700) { if ($click) { [Desk]::Click($x, $y, $false) } else { [void][Desk]::SetCursorPos($x, $y) }; Start-Sleep -Milliseconds $wait; Save-Picture $name }
  Open-Start; Shot 'd-row-hover' 100 ($top + 6 + 22 * 6 + 11)
  Shot 'd-folder-hover' 100 572
  Shot 'd-folder-open' 100 572 -click
  Close-Start; Open-Start; [Desk]::Wheel(100, 572, 40); Shot 'd-list-end' 100 572
  # a folder in a folder: the outer one is the row below 7-Zip
  Close-Start; Open-Start; [Desk]::Wheel(100, 572, -60); Start-Sleep -Milliseconds 400; Shot 'd-nest' 100 594 -click; Shot 'd-nest-first' 100 616 -click
  Close-Start; Open-Start; Shot 'd-nest-again' 100 594 -click; Shot 'd-nest-second' 100 638 -click
  Close-Start; Open-Start; Shot 'd-two' 100 572 -click; Shot 'd-two-open' 100 638 -click; Shot 'd-two-closed' 100 572 -click
  Close-Start; Open-Start; Shot 'd-top' 100 572
  "-- Windows' own Start menu folders: name on disk, attributes, what is in them"
  foreach ($r in "$env:ProgramData\Microsoft\Windows\Start Menu\Programs", "$env:APPDATA\Microsoft\Windows\Start Menu\Programs") {
    Get-ChildItem $r -Force | Where-Object { $_.Name -match '^(Acc|Adm|Sys|Win|Star|Main)' } | ForEach-Object { "$($_.FullName.Substring($r.Length - 20)) [$($_.Attributes)] $(if ($_.PSIsContainer) { (Get-ChildItem $_.FullName -Recurse -Force | ForEach-Object { $_.FullName.Substring($_.FullName.IndexOf('Programs') + 9) }) -join ' | ' })" }
  }
  Close-Start; Open-Start; Shot 'd-docs' 360 ($top + 87 + 16) -click -wait 1500
  Show-Windows 'documents cascade' $null
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-user' 360 ($top + 52 + 16) -click -wait 1500
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-cpl' 360 ($top + 265 + 16) -click -wait 2500
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-settings' 360 ($top + 300 + 16) -click -wait 2500
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-tools' 360 ($top + 370 + 16) -click -wait 2500
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-signout-hover' 320 1008
  Shot 'd-power-menu' 356 1008 -click -wait 1200
  [Desk]::Key(0x1B); Close-Start; Open-Start; Shot 'd-back-hover' 70 970; Shot 'd-back' 70 970 -click
  Close-Start; Start-Process explorer.exe 'C:\Windows'; Start-Process explorer.exe 'C:\Users'; Start-Sleep -Seconds 4
  Shot 'd-group' 900 500
  $x = 58 + 29; foreach ($k in 1..5) { Shot "d-button-hover-$k" ($x + 58 * ($k - 1)) 1060 -wait 1200 }
  Shot 'd-start-hover' 28 1060
  $x = 1800; foreach ($k in 1..5) { Shot "d-tray-hover-$k" ($x - 32 * ($k - 1)) 1060 }
  Shot 'd-clock-hover' 1845 1060; Shot 'd-bell-hover' 1897 1060; Shot 'd-desk-hover' 1917 1060
  # where the list stands when Start is opened again, at once and a minute later
  Open-Start; [Desk]::Wheel(100, 572, 5); Shot 'd-scroll' 100 572; Close-Start; Open-Start; Shot 'd-scroll-again' 100 572; Close-Start; Start-Sleep -Seconds 60; Open-Start; Shot 'd-scroll-later' 100 572; Close-Start
  'REFERENCE-EXIT 0'; exit 0
}
Save-Picture 'b-sab-desktop'
Show-Windows 'StartAllBack' (Get-Process explorer -ErrorAction SilentlyContinue).Id
Measure-Shell 'startallback' $script:shellNames
Measure-Folders 'startallback' $script:shellNames { param($d) Start-Process explorer.exe $d }
$t = foreach ($i in 1..8) { $ms = [Desk]::TimeStart('DV2ControlHost', 200, 28, 1060); Start-Sleep -Milliseconds 500; if ($i -eq 1) { Save-Picture 'b-sab-start' }; Close-Start; Start-Sleep -Milliseconds 300; [math]::Round($ms, 1) }
"Start opens in ms: $($t -join ', ')"
[void][Desk]::TimeStart('DV2ControlHost', 200); Start-Sleep -Milliseconds 900
$start = [Desk]::All() | Where-Object { $_.Class -eq 'DV2ControlHost' -and $_.Visible } | Select-Object -First 1
if ($start) {
  "Start window $($start.R.L),$($start.R.T) to $($start.R.R),$($start.R.B)"
  $x = $start.R.R - 90
  foreach ($k in 1..14) {
    $y = $start.R.T + 60 + ($k - 1) * 44
    if ($y -gt $start.R.B - 20) { break }
    [void][Desk]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 700
    if ($k -in 2, 5, 9) { Save-Picture "b-sab-start-hover-$k" }
  }
}
[Desk]::Key(0x1B); [Desk]::Key(0x1B); Start-Sleep -Milliseconds 600
[void][Desk]::TimeStart('DV2ControlHost', 200); Start-Sleep -Milliseconds 700
foreach ($c in 'note'.ToUpper().ToCharArray()) { [Desk]::Key([byte][char]$c); Start-Sleep -Milliseconds 120 }
Start-Sleep -Seconds 3; Save-Picture 'b-sab-search'
[Desk]::Key(0x1B); [Desk]::Key(0x1B); Start-Sleep -Milliseconds 600
[Desk]::Click(28, 1060, $true); Start-Sleep -Seconds 1; Save-Picture 'b-sab-winx'; [Desk]::Key(0x1B)
Start-Sleep -Milliseconds 400; [Desk]::Click(1200, 1060, $true); Start-Sleep -Seconds 1; Save-Picture 'b-sab-barmenu'; [Desk]::Key(0x1B)
'REFERENCE-EXIT 0'
