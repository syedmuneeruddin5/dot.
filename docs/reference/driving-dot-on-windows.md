# Driving `dot.` from a shell on Windows

Verified 2026-11-22 on Windows 11, release build. Every command here was run from PowerShell in the agent shell.

Build first: `pnpm tauri build`. A bare `cargo build --release` loads `localhost:1420` and no frontend code runs (see `tauri-windows.md`).

## Dev preview

For UI work, `pnpm tauri dev` is the preview. A standalone `pnpm dev` is not: it has no
window, and its Vite survives as an orphan on port 1420 that blocks the next
`pnpm tauri dev`. Verified 2026-11-29.

```powershell
pnpm tauri dev   # background; compiles, then starts hidden in hybrid mode
$ok = $false
for ($i = 0; $i -lt 60; $i++) {
  try { Invoke-WebRequest 'http://localhost:1420' -UseBasicParsing -TimeoutSec 1 | Out-Null; $ok = $true; break }
  catch { Start-Sleep -Seconds 1 }
}
$ok              # true = Vite is up; the window exists a moment later
```

The port is the readiness signal; the background shell never exits, so there is no
completion notice to wait for. Then press `Alt+Shift+N`, or start the debug exe a
second time to show it. The recipes below find, key, screenshot and measure that
window.

Stop it with `dot.exe --quit`, or close the dev shell. If port 1420 stays held, find
the owner with `Get-NetTCPConnection -LocalPort 1420 -State Listen`. Before quitting
or killing a `dot`, check `Get-Process dot` and the log: it may be the owner's own
release build.

Opening `localhost:1420` in a plain browser is not a preview. `listen()` throws
`transformCallback` because the Tauri runtime is absent; the error is expected.

## Show, hide, quit

```powershell
$exe = ".\src-tauri\target\release\dot.exe"
Start-Process $exe -ArgumentList "--debug"   # start with a console attached
& $exe                                        # second launch: single instance forwards and shows the window
& $exe --quit                                 # stop the running instance
```

A second launch is the way to trigger a show without the global hotkey. It logs `show_ms` and `paint_ms`.

## Read the log

```powershell
Get-Content "$env:APPDATA\dot\logs\dot.log" -Tail 8
```

`paint_ms` is the honest number; `show_ms` is only dispatch. A `paint: no show in flight` line at startup is normal — the webview reports its first frame before any show.

## Send a key

```powershell
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class K { [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo); }
"@
[K]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero)   # Esc down
[K]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)   # Esc up
```

Send it 400–800 ms after a show. The key goes to the focused window, which is `dot.` right after a show — the agent shell does not need focus.

## Find the window

```powershell
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public class W {
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr l);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  public delegate bool EnumWindowsProc(IntPtr h, IntPtr l);
}
"@
$cb = [W+EnumWindowsProc]{ param($h,$l)
  $sb = New-Object System.Text.StringBuilder 256; [W]::GetWindowTextW($h,$sb,256) | Out-Null
  if ($sb.ToString() -eq 'dot.') { $r = New-Object W+RECT; [W]::GetWindowRect($h,[ref]$r) | Out-Null
    "hwnd=$h visible=$([W]::IsWindowVisible($h)) rect=$($r.Left),$($r.Top),$($r.Right),$($r.Bottom)" }
  return $true }
[W]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
```

A hidden `dot.` window is normal in `warm` and `hybrid`. In `cold` it does not exist at all until the next show.

## Screenshot

```powershell
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
$bmp.Save("$env:TEMP\dot-screen.png", [System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
```

Capture the window rect from above rather than the whole screen when the goal is the window — a full 1920×1080 image costs a lot of context for one look. Screenshot only when the log is silent; the log answers most questions.

## Measure memory

```powershell
$dot = (Get-Process dot).WorkingSet64
$wv = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -match 'dot' }
$wvws = ($wv | ForEach-Object { (Get-Process -Id $_.ProcessId).WorkingSet64 } | Measure-Object -Sum).Sum
"dot=$([math]::Round($dot/1MB,1)) MB webview=$([math]::Round($wvws/1MB,1)) MB procs=$($wv.Count)"
```

Measure at least 60 s after a hide; WebView2 releases memory on its own schedule, so an early reading overstates `hybrid`.

## Change the config

A dev build reads the tracked `config.dev.toml` at the repo root (defaults live in `src-tauri/config.template.toml`); a release build reads `%APPDATA%\dot\config.toml`. Either is read once at startup, so edit, then `--quit` and start again. Local edits to the dev file show in `git diff`.

## Gotchas

- `GetForegroundWindow()` returning `0` means the agent shell has no focus. It does **not** mean the desktop is unreachable; retry after a show.
- A `show` right after a `hide` can log `show_ms=0.5` — the window was still mapped. Trust `paint_ms`.
- `cargo build --release` produces a dev build. See the top.
