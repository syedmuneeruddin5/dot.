# spike

Phase 0 instrument for `dot.`. Answers six questions with measurements; see `CHECKLIST.md` to run it and `../SPIKE-REPORT.md` for the numbers.

It is throwaway: no persistence, no real list, no design. It is deleted in the Phase 1 commit.

```
pnpm install
pnpm tauri dev                                   # development
pnpm tauri build --no-bundle                     # release exe in src-tauri/target/release
.\src-tauri\target\release\spike.exe --mode warm # warm | cold | hybrid
  --effect acrylic|none   --shadow on|off   --debug   --selftest
```
