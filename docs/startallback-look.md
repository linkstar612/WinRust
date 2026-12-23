# The StartAllBack look

A style of the bar and its Start menu that follows StartAllBack 3.9 with its classic, black setup: the same places, sizes, text and
colors at 100 % scaling. Choose it by writing the word `startallback` to `C:\ProgramData\WinRust\style.txt` and signing in again.

- **Bar:** 40 px, black, 58 px a button, a line under what runs, StartAllBack's tray, clock and tips.
- **Start:** programs and folders at the left, folders open in place; the search box; the user's folders, Control Panel, Settings and
  tools at the right, each with its menu; the account's picture; Sign out with the power menu.
- **Right clicks:** Start and Win+X, the bar, clock, bell, tray, network, sound, the bar's buttons, and in Start programs, folders and
  places. Shift with the click on Start, the bar or a button shows WinRust's own menu, "Close the bar" included. The bar's comes
  back for good once it is arranged in `topbar-barmenu.txt`.
- **Input methods:** the mode's letter beside the method's icon; a click on the letter turns a Japanese method on or off.
- **Folder windows:** WinRust's own, or with `ExplorerFolders` Explorer's, see [explorer-folders.md](explorer-folders.md).

## Where it differs

- The panels of the tray (hidden icons, network, quick settings, calendar, notifications) and the window previews are WinRust's.
- The bar's menu has no "Search" and no "Show Task View button": this look has neither button.
- The menus in Start have the shell's own entries only, not what other programs add, so that the bar never loads those programs' parts.
  "Properties" opens in a process of its own for the same reason.
- The pictures in the menu of Settings are Windows' symbols in the colors Settings uses.

`lab/` compares it with StartAllBack picture by picture, on runners only.
