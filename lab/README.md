# lab

The test bench of the `startallback` branch. It runs on throwaway Windows Server 2025 runners (`.github/workflows/lab.yml`), never on a PC in use.

- `reference.ps1 -Phase stock|sab|details|input|clicks|weigh`: stock Explorer, or Explorer with StartAllBack set up like `sab-settings.json`. Pictures, weights and how fast Start opens.
- `winrust.ps1 -Exes <folder> [-Style startallback] [-Search] [-Weigh|-Use|-Tray|-Clicks|-Ribbon]`: the same for this branch's bar, Start menu, desktop and folder windows. `details.ps1` adds the close pictures of the startallback look.
- `use.ps1` (`-Use`): clicks one entry of every kind and checks that the right window comes up.
- `input.ps1` (`-Phase input`, `-Tray`): the tray with two input languages, the modes of the Japanese method, and a program that uses the microphone.
- `clicks.ps1` (`-Phase clicks`, `-Clicks`): the right-click menus of the bar and of Start, the buttons' lists and the tray's panels.
- `start.ps1`: what those share. `desk.ps1`: helpers (screen size, pictures, keys, clicks, memory and CPU readings).
- `look.ps1`: the theme, accent color and Explorer settings both sides share, out of `sab-settings.json`.
- `sab-settings.json`: the look settings of the StartAllBack setup this branch copies (no license data).

Tags in a commit message choose what runs: `[check]` only compiles, `[ref]` adds stock Windows and StartAllBack, `[weigh]` takes only the weights, on three machines for each shell, `[search]` builds rust-search too, `[details]` (on `lab-ref`) takes only StartAllBack's close pictures and its tray with two input languages.
