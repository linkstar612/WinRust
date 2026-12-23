# What details.ps1 and use.ps1 share: where the Start panel is, how it is opened, and some documents to find in it.
$top = 28 # the Start panel's first pixel row on a 1080 px screen; its left edge is at x 8
$docs = [Environment]::GetFolderPath('MyDocuments')
foreach ($n in 'Alpha', 'Beta') { New-Item -ItemType Directory -Force "$docs\$n" | Out-Null; Set-Content "$docs\$n\inside.txt" 'x' }
Set-Content "$docs\notes.txt" 'x'; Set-Content "$docs\page.html" 'x'
function Open-Start { if (-not [Desk]::Up('topbar_fly')) { [void][Desk]::TimeStart('topbar_fly', 200, 28, 1060) }; Start-Sleep -Milliseconds 700 }
