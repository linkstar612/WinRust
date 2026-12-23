# The owner-side look settings (dark, no search box on the bar) for the current user, out of sab-settings.json, and a Start menu folder
# with a folder in it. Its shortcuts lead to programs no other shortcut has: Windows Tools shows two of one program as one.
$nest = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\A Lab"; New-Item -ItemType Directory -Force "$nest\Inner" | Out-Null
$shell = New-Object -ComObject WScript.Shell
foreach ($n in 'Outer One', 'Inner\Inner One', 'Inner\Inner Two') { $l = $shell.CreateShortcut("$nest\$n.lnk"); $l.TargetPath = "$env:SystemRoot\System32\$(@{ 'Outer One' = 'winver'; 'Inner\Inner One' = 'dxdiag'; 'Inner\Inner Two' = 'eudcedit' }[$n]).exe"; $l.Save() }
$s = Get-Content "$PSScriptRoot\sab-settings.json" -Raw | ConvertFrom-Json
function Set-Values($key, $values) {
  if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
  foreach ($p in $values.PSObject.Properties) { New-ItemProperty $key -Name $p.Name -Value ([int]$p.Value) -PropertyType DWord -Force | Out-Null }
}
Set-Values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' $s.advanced
Set-Values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' $s.personalize
Set-Values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' $s.search
$a = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
if (-not (Test-Path $a)) { New-Item $a -Force | Out-Null }
New-ItemProperty $a -Name AccentPalette -Value ([byte[]]$s.accentPalette) -PropertyType Binary -Force | Out-Null
foreach ($n in 'accentColorMenu', 'startColorMenu') { New-ItemProperty $a -Name $n -Value ([BitConverter]::ToInt32([BitConverter]::GetBytes([uint32]$s.$n), 0)) -PropertyType DWord -Force | Out-Null }
# StartAllBack 3.9.30 with the look settings of sab-settings.json.
function Add-StartAllBack {
  $setup = "$env:RUNNER_TEMP\sab-setup.exe"
  Invoke-WebRequest 'https://startisback.sfo3.cdn.digitaloceanspaces.com/StartAllBack_3.9.30_setup.exe' -OutFile $setup
  $h = (Get-FileHash $setup -Algorithm SHA256).Hash
  if ($h -ne 'DB8D24EA0BF06B471A03A05E453BDDF08DE9CAA77410EEC72808D84C61311E48') { throw "StartAllBack setup has another hash: $h" }
  $p = Start-Process $setup -ArgumentList '/allusers', '/silent' -PassThru; $p.WaitForExit(120000) | Out-Null
  "StartAllBack setup exit $($p.ExitCode)"
  Set-Values 'HKCU:\Software\StartIsBack' $s.dwords
  foreach ($p in $s.strings.PSObject.Properties) { New-ItemProperty 'HKCU:\Software\StartIsBack' -Name $p.Name -Value $p.Value -PropertyType String -Force | Out-Null }
}
