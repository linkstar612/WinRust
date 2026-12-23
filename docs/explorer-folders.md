# Explorer's folder windows under the WinRust shell

With `ReplaceExplorer=1` folders open in rust-explorer. `ExplorerFolders=1` leaves them to Explorer's own windows while the bar, Start
and the desktop stay WinRust's. It is for a setup that restyles those windows: the ribbon StartAllBack gives them, for one, is the same
as before. rust-explorer still draws the desktop.

```powershell
New-Item 'HKCU:\Software\rs-shell' -Force | Out-Null
New-ItemProperty 'HKCU:\Software\rs-shell' -Name ExplorerFolders -PropertyType DWord -Value 1 -Force
'Directory', 'Folder', 'Drive' | ForEach-Object { Remove-Item "HKCU:\Software\Classes\$_\shell\open" -Recurse -ErrorAction SilentlyContinue }
```

The last line takes back what the installer registered for the current user; with the switch set, an update does not register it again.
Sign out and in again afterwards.

explorer.exe then runs only while a folder window is open.
