# Phases A and B: stock Explorer, then Explorer with StartAllBack set up like lab\sab-settings.json. Pictures and weights go to LAB_OUT.
. "$PSScriptRoot\desk.ps1"
[Desk]::Resize(1920, 1080); Start-Sleep -Seconds 3
"session: $((Get-Process -Id $PID).SessionId), user $env:USERNAME, os $([Environment]::OSVersion.Version)"
Get-Process | Where-Object { $_.ProcessName -match 'explorer|StartMenu|Search|Shell|TextInput|sihost|dwm' } | Format-Table ProcessName, Id, SessionId -AutoSize | Out-String | Write-Host
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe; Start-Sleep -Seconds 15 }
$s = Get-Content "$PSScriptRoot\sab-settings.json" -Raw | ConvertFrom-Json
function Set-Values($key, $values) {
  if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
  foreach ($p in $values.PSObject.Properties) { New-ItemProperty $key -Name $p.Name -Value ([int]$p.Value) -PropertyType DWord -Force | Out-Null }
}
Set-Values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' $s.advanced
Set-Values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' $s.personalize
$a = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
if (-not (Test-Path $a)) { New-Item $a -Force | Out-Null }
New-ItemProperty $a -Name AccentPalette -Value ([byte[]]$s.accentPalette) -PropertyType Binary -Force | Out-Null
foreach ($n in 'accentColorMenu', 'startColorMenu') { New-ItemProperty $a -Name $n -Value ([BitConverter]::ToInt32([BitConverter]::GetBytes([uint32]$s.$n), 0)) -PropertyType DWord -Force | Out-Null }
# some windows, so the bar has running buttons
Start-Process notepad.exe; Start-Process mspaint.exe -ErrorAction SilentlyContinue; Start-Sleep -Seconds 3
Restart-Explorer
Save-Picture 'a-stock'
Show-Windows 'stock' (Get-Process explorer -ErrorAction SilentlyContinue).Id
Measure-Shell 'stock' $script:shellNames

$setup = "$env:RUNNER_TEMP\sab-setup.exe"
Invoke-WebRequest 'https://startisback.sfo3.cdn.digitaloceanspaces.com/StartAllBack_3.9.30_setup.exe' -OutFile $setup
$h = (Get-FileHash $setup -Algorithm SHA256).Hash
if ($h -ne 'DB8D24EA0BF06B471A03A05E453BDDF08DE9CAA77410EEC72808D84C61311E48') { throw "StartAllBack setup has another hash: $h" }
$p = Start-Process $setup -ArgumentList '/allusers', '/silent' -PassThru; $p.WaitForExit(120000) | Out-Null
"StartAllBack setup exit $($p.ExitCode)"
Set-Values 'HKCU:\Software\StartIsBack' $s.dwords
foreach ($p in $s.strings.PSObject.Properties) { New-ItemProperty 'HKCU:\Software\StartIsBack' -Name $p.Name -Value $p.Value -PropertyType String -Force | Out-Null }
Restart-Explorer
Save-Picture 'b-sab-desktop'
Show-Windows 'StartAllBack' (Get-Process explorer -ErrorAction SilentlyContinue).Id
Measure-Shell 'startallback' $script:shellNames
$t = foreach ($i in 1..8) { $ms = [Desk]::TimeStart('DV2ControlHost', 200); Start-Sleep -Milliseconds 700; if ($i -eq 1) { Save-Picture 'b-sab-start' }; [Desk]::Key(0x1B); Start-Sleep -Milliseconds 700; [math]::Round($ms, 1) }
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
