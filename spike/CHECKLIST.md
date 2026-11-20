# Phase 0 checklist

Throwaway instrument. Every number in `SPIKE-REPORT.md` comes from this exe.

## Already done (by the agent)

- Dependencies installed, release build made.
- Idle RAM measured for all three run modes.
- Acrylic corners checked over a white desktop at radius 0, 8 and 14; the seam disappeared at 0 and 8.
- `field-sizing: content`, shortcut registration and the log file checked.
- Window position fixed: centred horizontally, centre at 42% of the work-area height.

## What only you can judge

Five runs. Ten presses each. Use the exe that is already built — do not rebuild (it takes ~8 minutes).

```
cd spike
```

### Run 1 — warm, acrylic, shadow (likely the default)

```
.\src-tauri\target\release\spike.exe --mode warm
```

Press `Alt+Shift+N`, look, press `Esc`. Ten times. Then show it once more and press `Ctrl+Q`.

### Run 2 — warm, acrylic, no shadow

```
.\src-tauri\target\release\spike.exe --mode warm --shadow off
```

Same ten presses. Compare the corners with run 1.

### Run 3 — warm, solid (no acrylic)

```
.\src-tauri\target\release\spike.exe --mode warm --effect none
```

Same ten presses.

### Run 4 — cold

```
.\src-tauri\target\release\spike.exe --mode cold
```

Same ten presses. This one is meant to feel slow.

### Run 5 — hybrid

```
.\src-tauri\target\release\spike.exe --mode hybrid
```

Same ten presses. This one is meant to feel like run 1 while using less RAM.

## The HUD

The bottom line shows `mode · effect · presses · show · paint · p50 show/paint · p90 show/paint · focus · shortcut · Ctrl+.`.

- `show` and `paint` are milliseconds, measured from the moment the shortcut was pressed.
- `p50`/`p90` are the median and the 90th percentile, as `show/paint`.
- If it says `shortcut FAILED`, stop and tell me.
- `Ctrl+.` toggles the second item and the HUD says `ok`; that proves the check-done binding reaches the page.
- `Ctrl+Q` quits, but only while the window is showing.

Every number the HUD shows is also written to `%LOCALAPPDATA%\com.syedmuneeruddin.dot.spike\logs\dot-spike.log`, so you do not need to write anything down.

## Answer these five

1. **Corners.** In any run, is the edge clean, or do you see a square blurred backdrop behind the rounded corners? Is the shadow worth keeping?
2. **Focus.** Press the hotkey from Chrome, VS Code, Windows Terminal and one full-screen app. Does typing land in the field immediately, every time?
3. **`Ctrl+.`.** With the caret in the field, does the second item check and the HUD say `ok`?
4. **`Alt+Shift`.** After a few presses, is your keyboard layout still the one you started with?
5. **Position.** 560×420, centred horizontally, centre at 42% of the screen height. Higher, lower, or fine?

Optional: `.\ram.ps1` prints the process-tree RAM for whatever mode is running. Leave the app hidden for a minute first.
