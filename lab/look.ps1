# The owner-side look settings (dark, no search box on the bar) for the current user, out of sab-settings.json, and a Start menu folder
# with a folder in it.
$nest = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\A Lab"; New-Item -ItemType Directory -Force "$nest\Inner" | Out-Null
$shell = New-Object -ComObject WScript.Shell
foreach ($n in 'Outer One', 'Inner\Inner One', 'Inner\Inner Two') { $l = $shell.CreateShortcut("$nest\$n.lnk"); $l.TargetPath = "$env:SystemRoot\System32\$(@{ 'Outer One' = 'charmap'; 'Inner\Inner One' = 'dxdiag'; 'Inner\Inner Two' = 'mstsc' }[$n]).exe"; $l.Save() }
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
