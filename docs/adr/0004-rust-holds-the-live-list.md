# Rust holds the live list and owns every save

The window can go away in the same frame it is hidden: cold mode destroys the webview on dismiss, and hybrid destroys it after its idle minutes. A list owned by the frontend therefore races its own destruction, and the last edit is the one most likely to be in flight. So Rust keeps the newest list snapshot, receives the whole list after every mutation, debounces the disk write, and flushes its own copy on hide, on exit and on rollover. React edits and renders; it never decides which logical day it is and never holds the only copy.

Considered options: the frontend owning its data and debouncing its own writes, sending a final save on hide — loses the last edit whenever the webview is destroyed first, and has to include the day in the payload. Sending per-item operations rather than the whole list — more protocol for no gain, because the list is a few kilobytes at most.

Consequences: every mutating frontend action must reach the save path or it is not persisted, so the store's actions are the boundary to watch. Two copies of the list exist while the window is up; the Rust copy is authoritative and the frontend reloads from it whenever the window opens.
