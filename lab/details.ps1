# Close pictures of the StartAllBack look, the same ones reference.ps1 -Phase details takes of StartAllBack.
$top = 28 # the Start panel's first pixel row on a 1080 px screen; its left edge is at x 8
$docs = [Environment]::GetFolderPath('MyDocuments')
foreach ($n in 'Alpha', 'Beta') { New-Item -ItemType Directory -Force "$docs\$n" | Out-Null; Set-Content "$docs\$n\inside.txt" 'x' }
Set-Content "$docs\notes.txt" 'x'; Set-Content "$docs\page.html" 'x'
function Open-Start { if (-not [Desk]::Up('topbar_fly')) { [void][Desk]::TimeStart('topbar_fly', 200, 28, 1060) }; Start-Sleep -Milliseconds 700 }
function Shot($name, $x, $y, [switch]$click, [int]$wait = 700) { if ($click) { [Desk]::Click($x, $y, $false) } else { [void][Desk]::SetCursorPos($x, $y); Start-Sleep -Milliseconds 60; [void][Desk]::SetCursorPos($x + 1, $y) }; Start-Sleep -Milliseconds $wait; Save-Picture $name }
Open-Start; Shot 'd-row-hover' 100 ($top + 6 + 22 * 6 + 11)
Shot 'd-folder-hover' 100 572; Shot 'd-folder-open' 100 572 -click; Close-Fly
Close-Fly; Open-Start; [Desk]::Wheel(100, 572, 40); Shot 'd-list-end' 100 572; Close-Fly
Close-Fly; Open-Start; Shot 'd-docs' 360 ($top + 87 + 16) -click -wait 1500; Show-Windows 'documents menu' $null
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-user' 360 ($top + 52 + 16) -click -wait 1500
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-cpl' 360 ($top + 265 + 16) -click -wait 2000
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-settings' 360 ($top + 300 + 16) -click -wait 1500
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-tools' 360 ($top + 370 + 16) -click -wait 2000
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-signout-hover' 320 1008; Shot 'd-power-menu' 356 1008 -click -wait 1000
[Desk]::Key(0x1B); Close-Fly; Open-Start; Shot 'd-signout-ask' 320 1008 -click
Close-Fly; Close-Fly; Open-Start; Shot 'd-back-hover' 70 970; Shot 'd-back' 70 970 -click
Close-Fly; Start-Process "$home2\rust-explorer.exe" 'C:\Windows'; Start-Process "$home2\rust-explorer.exe" 'C:\Users'; Start-Sleep -Seconds 4
Shot 'd-group' 900 500
foreach ($k in 1..5) { Shot "d-button-hover-$k" (87 + 58 * ($k - 1)) 1060 -wait 900 }
Shot 'd-start-hover' 28 1060
foreach ($k in 1..5) { Shot "d-tray-hover-$k" (1800 - 32 * ($k - 1)) 1060 }
Shot 'd-clock-hover' 1845 1060; Shot 'd-bell-hover' 1897 1060; Shot 'd-desk-hover' 1917 1060
