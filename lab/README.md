# lab

The test bench of the `startallback` branch. It runs on throwaway Windows Server 2025 runners (`.github/workflows/lab.yml`), never on a PC in use.

- `reference.ps1 -Phase stock|sab|details|weigh`: stock Explorer, or Explorer with StartAllBack set up like `sab-settings.json`. Pictures, weights and how fast Start opens.
- `winrust.ps1 -Exes <folder> [-Style startallback] [-Search] [-Weigh] [-Use]`: the same for this branch's bar, Start menu, desktop and folder windows. `details.ps1` adds the close pictures of the startallback look. `use.ps1` then clicks one entry of every kind and checks that the right window comes up.
- `start.ps1`: what those two share. `desk.ps1`: helpers (screen size, pictures, keys, clicks, memory and CPU readings).
- `look.ps1`: the theme, accent color and Explorer settings both sides share, out of `sab-settings.json`.
- `sab-settings.json`: the look settings of the StartAllBack setup this branch copies (no license data).

Tags in a commit message choose what runs: `[check]` only compiles, `[ref]` adds stock Windows and StartAllBack, `[weigh]` takes only the weights, on three machines for each shell, `[search]` builds rust-search too, `[details]` (on `lab-ref`) takes only StartAllBack's close pictures.
