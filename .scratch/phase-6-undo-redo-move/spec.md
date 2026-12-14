# Phase 6 — Undo, redo and move

Status: ready-for-agent
Phase: 6 (v0.1 milestone)
Decision record: ADR 0002, plus the owner's answers in this spec.

## Problem Statement

Every edit in dot is final. Emptying a row, merging two rows with `Backspace`, a multi-line paste over the wrong place, checking the wrong Item, or splitting a line in the wrong spot cannot be taken back, because the native textarea undo cannot cross Items. There is also no way to reorder the list after typing it: the order you typed is the only order you get, so the first thought ends up buried under later ones.

## Solution

`Ctrl+Z` takes back the last change, `Ctrl+Shift+Z` and `Ctrl+Y` put it back. One undo step is one thought: a burst of typing, a split, a merge, a delete, a paste, a check or a move. The Caret returns to where the change started, so an undo never makes you hunt for your place.

`Alt+Up` and `Alt+Down` move the focused Item one slot. The row glides, so the key visibly did something. A removal fades while its neighbours close the gap, so the list never jumps.

Nothing else appears on screen: no toolbar, no toast, no undo button.

## User Stories

1. As the owner, I want `Ctrl+Z` to undo my last change, so that a slip costs one keystroke instead of retyping.
2. As the owner, I want `Ctrl+Shift+Z` to redo an undone change, so that taking back an undo costs no retyping.
3. As the owner, I want `Ctrl+Y` to redo as well, so that the Windows habit works.
4. As the owner, I want each burst of typing to undo as one step, so that a typo fix does not need forty presses.
5. As the owner, I want a pause of about half a second to end a burst, so that I can undo one sentence and keep the one before it.
6. As the owner, I want `Enter` to end a burst, so that splitting is always its own undo step.
7. As the owner, I want `Backspace` (merge or delete) to end a burst, so that a merge is always its own undo step.
8. As the owner, I want a paste to be one undo step, so that a long paste comes out whole.
9. As the owner, I want check and uncheck to be undoable, so that the wrong keypress costs nothing.
10. As the owner, I want a move to be undoable, so that `Alt+Up` pressed too often is reversible.
11. As the owner, I want an undo to clear what I can redo, so that the two stacks never disagree with the list.
12. As the owner, I want the Caret to return to where the undone change happened, so that I can continue typing immediately.
13. As the owner, I want the Caret fallback to the end of a sensible Item when the original is gone, so that undo never leaves the Caret nowhere.
14. As the owner, I want undo to work with no Caret, right after the window opens, so that a mistake from before a hide is still recoverable.
15. As the owner, I want undo to survive hide and show inside the same logical day, so that hiding the window is never a "save point".
16. As the owner, I want undo to be gone when the logical day changes, so that a new day starts clean.
17. As the owner, I want undo to be gone after quitting, so that a restart does not replay old intentions.
18. As the owner, I want at least 100 undo steps in a day, so that the stack is never the limit.
19. As the owner, I want the oldest step dropped when the stack is full, so that memory stays small with no notice.
20. As the owner, I want undo ignored while an IME is composing, so that a composition is never stranded or lost.
21. As the owner, I want `Alt+Up` to move the focused Item up one slot, so that the list can be reordered by keyboard.
22. As the owner, I want `Alt+Down` to move it down one slot, so that the same works in both directions.
23. As the owner, I want the move keys to come from the config file, so that a taken shortcut can be changed without a build.
24. As the owner, I want `Alt+Up` on the first Item to do nothing at all, so that the edge needs no special memory.
25. As the owner, I want a checked Item to move like any other, so that Phase 8 ordering is the only thing that re-sorts.
26. As the owner, I want the moved row to glide to its new slot, so that the key visibly did something.
27. As the owner, I want the Caret to stay with the moved Item, so that I can keep typing after a move.
28. As the owner, I want a removed row to fade while the gap closes, so that the list never jumps under my eyes.
29. As the owner, I want to keep typing during that fade, so that motion never waits for me.
30. As the owner, I want new rows (split, paste) to appear with no motion, so that the Caret is usable at once.
31. As the owner, I want undo and redo to snap, so that repeated presses are not queued behind animation.
32. As the owner, I want the Caret's row scrolled into view instantly after a move or undo, so that I never lose the place I am working on.
33. As the owner, I want motion off when Windows animations are off, so that the app respects my system setting.
34. As the owner, I want no blank Items after a reopen, so that the list does not grow junk rows.
35. As the owner, I want no undo or redo chrome, so that nothing sits on screen that is not the list.
36. As the owner, I want the keys to work while the window is being shown, so that a fast undo never needs a second press.

## Implementation Decisions

**Undo record.** One stack of list snapshots: the whole ordered Items array plus the Caret at the moment before the change. Covers text edits, splits, merges, deletes, pastes, checks and moves. Native textarea undo stays suppressed, so only one stack exists. The snapshot copies references, not text, so a step is cheap.

**One recording path.** Every mutating action of the list store records before it changes anything. Loading a day and resetting the view after a show do not record, because neither is an edit.

**Chunking.** Typing is grouped by a 500 ms pause. The first edit of a chunk records; edits inside the window join the chunk and record nothing. A structural action (split, merge, delete, paste, check, move) records at once and closes the chunk. Hiding closes the chunk. Undo and redo close the chunk. The clock is the store's existing `now` function, so tests can drive it.

**Stacks.** Two arrays in module scope, outside React state, so a push does not re-render. Both cleared on a logical-day change. Kept across a same-day load. A new recorded action clears the redo stack. Capacity 100; the oldest step is dropped first. After undo or redo, the list save path already writes the new state; no extra save code.

**Caret.** A snapshot carries `{ Item id, offset }`. Undo restores it. If that Item is gone (for example a blank Item dropped at load), the Caret goes to the end of the last Item. Moving keeps the Caret in the same Item at the same offset.

**Day boundary.** The load that follows a rollover clears both stacks; a load of the same logical day keeps them. The comparison uses the logical day key Rust already returns.

**Move.** One store action taking a direction: swap the Item with its neighbour in array order. No special cases for checked Items, Caret position or soft breaks. At the first or last position the action does nothing and records nothing, so the edge needs no animation. `move_up` and `move_down` join the existing configurable keybindings, defaults `Alt+Up` and `Alt+Down`, read through the existing keybinding payload and matched by the existing binding parser.

**Keys.** Undo and redo are fixed: `Ctrl+Z`, `Ctrl+Shift+Z` and `Ctrl+Y`. They are not configurable, because the PRD config table does not list them. They work anywhere in the shown window, not only when a textarea has focus. Both are ignored while an input method composition is active.

**Motion.** New rows (split, paste) appear with no motion. A removal fades over 100 ms while its neighbours close the gap over 140 ms, the exiting row out of the layout from the start of the fade (pop layout, so the gap closes during the fade rather than after it). A move is a 140 ms glide of the row to its new slot, using Motion's layout support; no scale, no lift, no fade. Undo and redo do not animate. All new motion uses the curve already used by the window's open: `cubic-bezier(0.22, 1, 0.36, 1)`. The checkbox keeps its 120 ms colour transition; changing it is not part of this phase. Under reduced motion the removal and the move snap; the checkbox colour stays.

**Values are design tokens.** The two durations and the curve join the existing motion table as a "List" group, so no component owns a value.

**Blank Items.** Produced by an earlier `Backspace`, by an empty-day load or by an interior paste line, they are dropped at load. A day whose Items are all blank opens as the empty state. That rule lands as its own `fix(5)` commit before this phase, so the undo stack never sees blank Items from disk.

**Docs that move with this phase.** The PRD phase line says "animations for add, remove and move"; it becomes "remove and move", since a split or paste that animates would delay the Caret. §6.7 gains the chunk length, the caret rule, the capacity and the same-day rule. §5.2 gains the blank-Item rule. §5.1 already lists both key groups.

## Testing Decisions

**What a good test checks here.** The store's external behaviour: call an action, read `items` and `focus`. No React, no timers beyond the fake clock, no assertions on internal stacks or call counts. A test that would still pass with the undo stack removed is not a Phase 6 test.

**One seam.** The list store. Every undoable action already goes through it, so undo, redo, chunking, capacity, caret restore, move edges and the day-boundary clear are all testable without the window. Fake timers drive the 500 ms pause.

**Supporting seams, already present.**
- The binding parser, for `Ctrl+Shift+Z` and `Ctrl+Y`, and for the configured move keys.
- The Rust config, for the two new defaults and a broken or missing value falling back without a rewrite.
- The day payload schema, unchanged by this phase.

**Prior art.** `src/store.test.ts` pins split, merge, delete, paste, toggle and load with caret offsets; `src/keybindings.test.ts` pins the binding parser; the Rust config tests pin defaults and fallbacks. New tests follow those shapes and names.

**Not tested.** The fade, the glide and the reduced-motion snap are judged by eye at the phase report. React wiring (which handler calls which action) is verified by hand in the real window, as in earlier phases.

## Out of Scope

Priority and its ordering (Phase 8), including checked Items sinking. History as the product calls it: past logical days, copy-to-today and retention (Phase 9). Persisting undo across a quit. Configuring undo or redo. Drag to reorder. Animating splits and pastes. Changing the checkbox easing. Any new dependency, any network request. Replacing `Alt+Up` if Windows or the WebView swallows it is a binding question for the phase report, not this spec.

## Further Notes

ADR 0002 warned that every mutating action must go through the same path or it becomes unundoable. This phase is where that debt is paid: eight actions, one recorder, one test list. Any action added later (priority in Phase 8) must record too.

Owner checks at the phase report: undo across a delete, a split, a paste and a check; redo after each; typing chunk boundaries by pause and by `Enter`; hide and reopen, then undo; `Alt+Up` and `Alt+Down` including at both edges and on a checked Item; the fade while typing; the glide while holding the key; reduced motion; and whether `Alt+Up` reaches the page at all in the packaged window.
