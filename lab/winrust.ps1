# WinRust as the shell on a throwaway machine: Explorer goes, rs-shell.exe takes over. Pictures and weights go to LAB_OUT.
# -Exes: the folder with topbar, reshell, rust-explorer, rs-shell, rs and rs-launcher. -Style: a name out of style.rs.
# -Use: only whether every kind of entry does what it shows (use.ps1). -Tray: only the tray with two input languages (input.ps1).
# -Clicks: only what right clicks and the tray open (clicks.ps1).
# -Ribbon: folders stay in Explorer's windows, with the ribbon StartAllBack gives them (docs\explorer-folders.md).
# -Weigh: only the weight, idle and after use, and once more with Windows' own Start and search hosts ended.
param([Parameter(Mandatory)][string]$Exes, [string]$Style = 'startallback', [string]$Label = "winrust-$Style", [switch]$Search, [switch]$Weigh, [switch]$Use, [switch]$Tray, [switch]$Clicks, [switch]$Ribbon)
. "$PSScriptRoot\desk.ps1"
[Desk]::Resize(1920, 1080); Start-Sleep -Seconds 2
. "$PSScriptRoot\look.ps1"
if ($Tray) { . "$PSScriptRoot\input.ps1"; Add-Languages }
$home2 = "$env:ProgramFiles\rust-explorer"; New-Item -ItemType Directory -Force $home2 | Out-Null; Copy-Item "$Exes\*.exe" $home2 -Force
New-Item -ItemType Directory -Force "$env:ProgramData\WinRust" | Out-Null
Set-Content "$env:ProgramData\WinRust\style.txt" $Style -NoNewline
if ($Clicks) { Set-Content "$env:APPDATA\topbar-lock.txt" '1' -NoNewline } # a new account's Windows has its taskbar locked: the menu's check mark
# folders open in its own file manager, registered as WinRust's installer does it
New-Item 'HKCU:\Software\rs-shell' -Force | Out-Null; New-ItemProperty 'HKCU:\Software\rs-shell' -Name ReplaceExplorer -Value 1 -PropertyType DWord -Force | Out-Null
if ($Ribbon) { Add-StartAllBack; New-ItemProperty 'HKCU:\Software\rs-shell' -Name ExplorerFolders -Value 1 -PropertyType DWord -Force | Out-Null }
else { foreach ($k in 'Directory', 'Folder', 'Drive') {
  $c = "HKCU:\Software\Classes\$k\shell\open\command"; New-Item $c -Force | Out-Null
  Set-Item $c "`"$home2\rust-explorer.exe`" `"%1`""; New-ItemProperty $c -Name DelegateExecute -Value '' -PropertyType String -Force | Out-Null
} }
New-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon' -Name AutoRestartShell -Value 0 -PropertyType DWord -Force | Out-Null
Start-Process notepad.exe; Start-Process mspaint.exe -ErrorAction SilentlyContinue; Start-Sleep -Seconds 3
$gone = 'explorer', 'StartMenuExperienceHost', 'SearchHost', 'ShellExperienceHost', 'ShellHost'
Stop-Process -Name $gone -Force -ErrorAction SilentlyContinue; Start-Sleep -Seconds 1; Stop-Process -Name $gone -Force -ErrorAction SilentlyContinue
$had = (Get-Process).Id
Start-Process "$home2\rs-shell.exe" -WorkingDirectory $home2
"bar up: $(Wait-Until { [Desk]::Up('topbar') } 40)"
$startX = @{ startallback = 28; win7 = 24; 'win11-dark' = 884 }[$Style]; if (-not $startX) { $startX = 884 }
# Escape closes a panel, a click on the empty desktop one that never got the keyboard (a scripted click gives no right to it)
$panel = { [Desk]::Up('topbar_fly') -or [Desk]::Up('topbar_trayfly') }
function Close-Fly { foreach ($i in 1..5) { if (-not (& $panel)) { return }; if ($i -lt 3) { [Desk]::Key(0x1B) } else { [Desk]::Click(1850, 420, $false) }; [void](Wait-Until { -not (& $panel) } 1) } }
$openFolder = if ($Ribbon) { { param($d) Start-Process $d } } else { { param($d) Start-Process "$home2\rust-explorer.exe" "`"$d`"" } }
if ($Use) { Start-Sleep -Seconds 12; . "$PSScriptRoot\use.ps1"; Get-Content "$env:LOCALAPPDATA\rs-shell\log.txt" -Tail 20; $n = [int]($script:good -ne $script:tried); "WINRUST-EXIT $n"; exit $n }
if ($Clicks) { Start-Sleep -Seconds 12; . "$PSScriptRoot\clicks.ps1"; Save-Clicks { Close-Fly; Open-Start }; Get-Content "$env:LOCALAPPDATA\rs-shell\log.txt" -Tail 20; 'WINRUST-EXIT 0'; exit 0 }
if ($Tray) { Start-Sleep -Seconds 12; Save-Inputs; Get-Content "$env:LOCALAPPDATA\rs-shell\log.txt" -Tail 20; 'WINRUST-EXIT 0'; exit 0 }
if ($Weigh) {
  $own = 'rs-shell.exe', 'topbar.exe', 'reshell.exe', 'rust-explorer.exe', 'ShellAppRuntime.exe'
  Weigh-Shell $Label ($own + $script:shellNames) $openFolder { param([bool]$see) if ($see) { [Desk]::SeeStart($startX, 1060, 400, 700) } else { [Desk]::TimeStart('topbar_fly', 200, $startX, 1060) }; Start-Sleep -Milliseconds 500; Close-Fly; Start-Sleep -Milliseconds 300 }
  Stop-Process -Name StartMenuExperienceHost, SearchHost -Force -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 40; Measure-Shell "$Label-hosts-ended" ($own + $script:shellNames) 20
  [void][Desk]::TimeStart('topbar_fly', 200, $startX, 1060); Start-Sleep -Seconds 1; Close-Fly; Start-Process ms-settings:about; Start-Sleep -Seconds 12
  Measure-Shell "$Label-hosts-later" ($own + $script:shellNames) 5
  'WINRUST-EXIT 0'; exit 0
}
Start-Sleep -Seconds 12
Save-Picture "$Label-desktop"
"-- started since"; Get-Process | Where-Object { $had -notcontains $_.Id } | Format-Table ProcessName, Id, @{ n = 'commitMB'; e = { [math]::Round($_.PrivateMemorySize64 / 1MB, 1) } }, Path -AutoSize | Out-String -Width 200 | Write-Host
Show-Windows $Label (Get-Process topbar, reshell, rust-explorer, rs-shell -ErrorAction SilentlyContinue).Id
$names = @('rs-shell.exe', 'topbar.exe', 'reshell.exe', 'rust-explorer.exe', 'ShellAppRuntime.exe') + $script:shellNames
Measure-Shell $Label $names
if ($Ribbon) {
  Measure-Folders "$Label-ribbon" $names $openFolder; "explorer.exe a moment later: $(@(Get-Process explorer -ErrorAction SilentlyContinue).Count)"
  [Desk]::Click(87, 1060, $false); "the bar's File Explorer: $(Wait-Until { [Desk]::Up('CabinetWClass') } 12)"; Start-Sleep -Seconds 2; Save-Picture 'r-pin'
  Show-Windows 'after the File Explorer button' $null
  [Desk]::All() | Where-Object { $_.Visible -and $_.Class -eq 'CabinetWClass' } | ForEach-Object { [Desk]::Close($_.H) }; Start-Sleep -Seconds 1
  . "$PSScriptRoot\start.ps1"; Open-Start; foreach ($c in 'NOTE'.ToCharArray()) { [Desk]::Key([byte][char]$c); Start-Sleep -Milliseconds 120 }; Start-Sleep -Seconds 1
  [Desk]::Click(80, 969, $false); $more = Wait-Until { [Desk]::All() | Where-Object { $_.Visible -and $_.Class -eq 'CabinetWClass' -and $_.Title -like 'note*' } } 12; "See more results: $more"; Start-Sleep -Seconds 3; Save-Picture 'r-results'
  Show-Windows 'after See more results' $null; if (-not $more) { 'WINRUST-EXIT 1'; exit 1 }; 'WINRUST-EXIT 0'; exit 0
}
Measure-Folders $Label $names $openFolder
$t = foreach ($i in 1..8) { $ms = [Desk]::TimeStart('topbar_fly', 200, $startX, 1060); Start-Sleep -Milliseconds 900; if ($i -eq 2) { Save-Picture "$Label-start" }; Close-Fly; Start-Sleep -Milliseconds 400; [math]::Round($ms, 1) }
"Start opens in ms: $($t -join ', ')"
[void][Desk]::TimeStart('topbar_fly', 200, $startX, 1060); Start-Sleep -Milliseconds 700
foreach ($c in 'NOTE'.ToCharArray()) { [Desk]::Key([byte][char]$c); Start-Sleep -Milliseconds 120 }
Start-Sleep -Seconds 2; Save-Picture "$Label-search"; Close-Fly; Close-Fly
Measure-Shell "$Label-used" $names # after Start was opened: its icons are loaded now
if ($Style -eq 'startallback') { . "$PSScriptRoot\details.ps1" }
if ($Search) {
  Start-Process "$home2\rs.exe" -ArgumentList '-d', 'C', '--serve' -WindowStyle Hidden
  Start-Process "$home2\rs-launcher.exe" -WorkingDirectory $home2
  Start-Sleep -Seconds 45
  Measure-Shell 'winrust-search' @('rs.exe', 'rs-launcher.exe')
  "files on C: (MFT records) $((& fsutil fsinfo ntfsinfo C: | Select-String 'Mft Valid Data Length'))"
}
Get-Content "$env:LOCALAPPDATA\rs-shell\log.txt" -Tail 30 -ErrorAction SilentlyContinue
'WINRUST-EXIT 0'
