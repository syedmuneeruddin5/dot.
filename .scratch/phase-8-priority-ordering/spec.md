# Phase 8 — Priority and ordering

Status: ready-for-agent
Phase: 8
Design reference: Doop canvas "dot. Phase 8 — Priority" (frames 01–13) and the owner's answers in this spec.

## Problem Statement

Every Item in the list has the same weight. There is no way to say that one task matters more than another, so urgent work gets buried under everyday work. Checked Items also stay in the same places as active Items, so done work takes up the same space and attention as work still to do.

The day file already stores a `priority` number from 0 to 3, but nothing reads or sets it. The list remains one flat, manually ordered run of Items.

## Solution

Each Item gets a Priority: None, Low, Medium or High. A small coloured circle at the right of the Item's first line shows the Priority. The circle appears when the row is hovered or has the Caret. Clicking the circle, or pressing `Alt+P`, cycles the Priority: None → Low → Medium → High → None.

The list is shown in four Priority groups: High, Medium, Low, then None. Within each group unchecked Items come first, then checked Items. Checked Items sink to the bottom of their Priority group, and unchecking lands an Item at the bottom of its group's unchecked part. Each non-None Priority group is drawn as one faint rounded tint box, with a 10px gap between groups; there are no group headings.

The circle has three chosen looks — Flat, Satin and Coin — plus two quieter Coin variants for the owner to compare in the real app. The owner also chose three alternate colour themes — the existing Alternate, Twilight and Ember — beside the default Classic theme. Priority theme and circle style are config values, read at startup, so the owner can cycle through the candidates before confirming final defaults. They are the same keys a future settings page will use.

Everything remains undoable as one step, persists in the existing day file with no migration, and adds no chrome beyond the list.

## User Stories

1. As the owner, I want to give an Item a Priority, so that important work is visibly separate from everyday work.
2. As the owner, I want four Priority levels (None, Low, Medium, High), so that the list can show urgency without labels or extra controls.
3. As the owner, I want a small circle at the right of the Item, so that Priority is discoverable only when I need it.
4. As the owner, I want the Priority circle hidden until the row is hovered or has the Caret, so that the resting list stays quiet.
5. As the owner, I want the circle shown at 65% opacity until the circle itself is hovered, so that five coloured circles on screen never shout over the text.
6. As the owner, I want the circle to go to full colour when I hover it, so that I can see the exact Priority before clicking.
7. As the owner, I want the Priority circle to sit a little further left than the first preview, so that it does not feel pinned to the window edge.
8. As the owner, I want the circle aligned with the first line of a wrapped Item, so that long Items keep the circle in a predictable place.
9. As the owner, I want the Item text to stop before the circle's right-hand area, so that text and the circle never collide.
10. As the owner, I want a hollow ring for None, so that "no priority" is visible as a choice without adding a fourth colour.
11. As the owner, I want the None ring to use the checkbox outline style and a faint fill on hover, so that it feels consistent with the rest of the app.
12. As the owner, I want clicking the circle to cycle None → Low → Medium → High → None, so that one control sets all four states.
13. As the owner, I want clicking the circle to keep the Caret in the Item's text, so that setting Priority never interrupts typing.
14. As the owner, I want clicking the circle to not toggle the checkbox or start editing, so that the right-side pointer zones remain predictable.
15. As the owner, I want `Alt+P` to cycle Priority as well, so that the whole task works from the keyboard.
16. As the owner, I want the cycle key to come from the config file, so that a taken shortcut can be changed without a build.
17. As the owner, I want `Alt+P` ignored on an Item with no visible text, so that an empty state never gains Priority.
18. As the owner, I want an Item with no visible text to show no Priority circle, so that an empty row stays clean.
19. As the owner, I want the Priority circle to have an accessible name such as "Priority: High", so that its current value is available to assistive technology.
20. As the owner, I want the Priority circle to be a real button, so that pointer and assistive tools treat it as a control rather than decoration.
21. As the owner, I want each High, Medium and Low group drawn as one faint rounded tint box, so that the tint reads as a group instead of separate strips with gaps.
22. As the owner, I want checked Items to keep their Priority tint and circle, so that done work still belongs to its group.
23. As the owner, I want a 10px gap between Priority groups, so that the groups separate clearly without headings.
24. As the owner, I want no group heading or extra label, so that the list remains the only thing on screen.
25. As the owner, I want the hovered row to keep its own 8px rounded highlight, so that the row under the pointer is clear inside the group box.
26. As the owner, I want the list ordered High, Medium, Low, None, so that the most important work comes first.
27. As the owner, I want checked Items at the bottom of their own Priority group, so that done work sinks out of the active part of the list.
28. As the owner, I want checking an Item to move it to the bottom of the checked part of its group, so that it visibly sinks away.
29. As the owner, I want unchecking an Item to move it to the bottom of the unchecked part of its group, so that it returns to the active list in a sensible place.
30. As the owner, I want changing an Item's Priority to move it to the bottom of the matching part of its new group, so that a Priority change has one predictable landing place.
31. As the owner, I want a checked Item that changes Priority to stay checked and land at the bottom of the checked part of its new group, so that Priority changes never change checked state.
32. As the owner, I want `Enter` on a checked Item to create an unchecked Item that inherits its Priority, so that capturing a new thought after a done task keeps the same importance.
33. As the owner, I want the inherited unchecked Item to land at the bottom of the unchecked part of that group, so that it appears in the active part instead of under done work.
34. As the owner, I want `Enter` on an unchecked Item to create the new Item directly below it with the same Priority, so that normal split editing still feels immediate.
35. As the owner, I want multi-line paste to keep the same inheritance and landing rule, so that pasted lines do not jump to the None group.
36. As the owner, I want `Alt+Up` and `Alt+Down` to move an Item one displayed slot, so that the visible order is what the keys change.
37. As the owner, I want a move across a Priority group edge to give the moved Item the neighbour's Priority, so that it stays in the group it moved into.
38. As the owner, I want the neighbour across a group edge to keep its own Priority, so that moving one Item never changes the other Item's Priority.
39. As the owner, I want a move that would cross the checked/unchecked boundary inside a group to do nothing, so that `Alt+Up`/`Alt+Down` never change checked state.
40. As the owner, I want a group-edge move ignored if it would put a checked Item above an unchecked Item, so that the ordering rule always holds.
41. As the owner, I want moves at the first and last displayed slot to do nothing, so that edges need no special notice.
42. As the owner, I want every Priority cycle to be one undo step, so that a wrong click or key press costs one `Ctrl+Z`.
43. As the owner, I want undo to restore the Item's prior Priority and prior position, so that a cycle that moved it across groups is completely reversed.
44. As the owner, I want check, uncheck and move to stay undoable after the new ordering, so that the existing undo promise holds for the larger list.
45. As the owner, I want undo and redo to snap without motion, so that repeated presses are never queued behind animation.
46. As the owner, I want checking, unchecking and Priority changes to glide with the existing list curve, so that the list visibly settles instead of jumping.
47. As the owner, I want circle reveal, dim and group tint changes to use a short 120ms ease, so that the new controls feel alive without slowing typing.
48. As the owner, I want reduced-motion settings to skip the fade and glide, so that the app respects my Windows setting.
49. As the owner, I want the Circle style config to support Flat, Satin and Coin, so that I can compare my three chosen looks in the real window.
50. As the owner, I want a less saturated Coin variant and a darker Coin variant in config, so that I can choose a Coin that does not distract.
51. As the owner, I want the Coin variants to keep the same dark centre and metallic rim geometry, so that comparing them changes only the rim's weight.
52. As the owner, I want the Priority theme config to support Classic, the current Alternate, Twilight and Ember, so that I can compare my chosen palettes in the real window.
53. As the owner, I want Classic to remain the default theme and Flat to remain the initial default circle until I confirm, so that an unchanged config never changes appearance without my say.
54. As the owner, I want an unknown Priority theme, circle style or empty cycle binding to fall back to its default with a log note, so that a hand-edited config never breaks startup.
55. As the owner, I want the chosen Priority theme, circle style and cycle key printed in the startup log, so that I can verify what the running app used.
56. As the owner, I want changed Priority config values to apply after a restart, like the rest of the config, so that config stays simple and predictable.
57. As the owner, I want Priority saved in the existing day file, so that priority and ordering survive hide, reopen, restart and logical-day rollover with no migration.
58. As the owner, I want loaded days sorted into the display order on open, so that old or hand-edited files show groups correctly.
59. As the owner, I want undo history to keep the existing same-day and day-boundary rules, so that Phase 6 behaviour does not change.
60. As the owner, I want no extra button, label, toast, toolbar or settings window in this phase, so that the list stays the only surface.

## Implementation Decisions

### Vocabulary and data shape

- **Priority:** one of four levels: None, Low, Medium, High. Stored as the existing numeric `priority` field: `0` = None, `1` = Low, `2` = Medium, `3` = High. This follows the agreed cycle order None → Low → Medium → High → None and makes display order a descending Priority. Comment text that called values 1–3 red, yellow, green in array order is obsolete and must be corrected.
- **Priority group:** the contiguous run of displayed Items that share one Priority. Groups are ordered High, Medium, Low, None. There are no group headings.
- **Checked part / unchecked part:** within one Priority group, all unchecked Items come before all checked Items. Each part has one landing place: its bottom.
- Add **Priority** and **Priority group** to the glossary vocabulary.

### Ordering — one implementation

- The displayed order is the stored `items` array order. The store keeps the array in display order at all times and saves it in that order. There is no separate hidden manual-order list.
- The invariant is: higher `priority` first (3, 2, 1, 0); within equal `priority`, unchecked (`done = false`) before checked (`done = true`); within equal Priority and equal checked state, array order is the manual order.
- One pure ordering rule/helper drives every transition: load, check/uncheck, Priority cycle, split, paste and move. No React component computes its own sort.
- On load, filter blank Items as today, then stably sort into the invariant order. Items with the same Priority and checked state keep their file order. `schemaVersion` stays 1; storage already accepts 0–3 and no migration is added.
- The empty-state Item has Priority None. Text edits and caret navigation do not change order.

### Landing and Item operations

- **Check / uncheck:** an Item keeps its Priority. Checking lands it at the bottom of the checked part of its current group. Unchecking lands it at the bottom of the unchecked part of its current group. Both are one undo step and end a typing burst.
- **Priority cycle:** None → Low → Medium → High → None. The Item lands at the bottom of its new group's part that matches its current checked state: unchecked part if unchecked, checked part if checked. One cycle is one undo step and ends a typing burst. Ignored when the target Item is missing or has no visible text; an ignored press records no undo step. The Caret stays in the Item at the same offset.
- **Split (`Enter`):** the new Item starts unchecked and inherits the source Item's Priority. If the source is unchecked, the new Item is placed directly below the source as today. If the source is checked, the new Item is placed at the bottom of the unchecked part of the same Priority group, because it is unchecked; the source stays checked in the checked part. Caret goes to the start of the new Item as today.
- **Multi-line paste:** new Items start unchecked and inherit the source Item's Priority, following the same landing rule as split: directly after the source when the source is unchecked; at the bottom of the unchecked part of the group when the source is checked. Existing paste text-splitting rules are unchanged.
- **Move (`Alt+Up` / `Alt+Down`):** swaps the focused Item with its adjacent displayed Item, one slot in the pressed direction. If the neighbour has a different Priority, the moved Item adopts the neighbour's Priority; the neighbour keeps its own Priority. The move is a no-op with no undo step when:
  - the neighbour is in the same Priority group but has the opposite checked state (the checked/unchecked boundary inside a group is a wall);
  - adopting across a group edge would leave a checked Item above an unchecked Item in the resulting group (for example, an unchecked High Item moving down onto a checked Medium Item);
  - there is no adjacent displayed Item in that direction.
- Any allowed move stays one undo step and keeps the Caret in the moved Item at the same offset. The ordering invariant must hold after every move.
- **Undo/redo:** existing snapshot model covers Priority, checked state, and the reordered array because snapshots already hold the whole ordered Item list and Caret. Undo and redo restore the previous order and Priority as well as text and checked state. Existing 500ms typing chunks, 100-step cap, same-day persistence and logical-day clearing are unchanged.

### Circle, group boxes and geometry

- **Geometry tokens:** `--priority-size: 10px`, `--priority-hit: 24px`, `--priority-right: 16px`, `--priority-gap: 10px` (the owner's edited value), `--priority-tint: 4%`, `--priority-dim: 0.65`, `--priority-ring: 0.85`, `--priority-hover-fill: rgba(255, 255, 255, 0.06)`. Group radius reuses `--row-radius` (8px). All values live in the design token table, not in a component.
- **Circle position:** the 24×24 hit target is absolutely positioned 16px inside the row's right edge, top-aligned with the row's first text line. The 10px circle is centred in the hit target. On the 560px card this places the circle's centre 44px from the card's right edge. This is the agreed 8px shift left from the first preview.
- **Circle reveal and dim:** the control is hidden at rest. It appears when the row is hovered or the Item's text has the Caret. Coloured circle rests at 65% opacity and goes to full colour when the priority button itself is hovered. The None ring rests at 85% opacity.
- **None state:** a 10px hollow circle with a 1.5px outline using `--check-stroke`, no fill. On priority-button hover the outline becomes `--check-stroke-hover`, the fill becomes `--priority-hover-fill`, and opacity becomes 1. None has no group tint.
- **Hidden on blank:** an Item whose text has no visible characters shows no Priority button; `Alt+P` is ignored there.
- **Checked Items:** keep their Priority tint and Priority circle; only the existing checked text dim and check mark rules apply.
- **Priority group box:** wrap each contiguous Priority group in one box. High, Medium and Low boxes use `color-mix(in srgb, <theme hue> 4%, transparent)` as their background; the None group has no box tint. Boxes use the row box width: the existing 8px horizontal row bleed inside the 24px card padding, so the box spans from 16px inside the left edge to 16px inside the right edge on a 560px card. Corners are 8px (`--row-radius`). There is no per-row Priority background.
- **Group gap:** 10px between adjacent Priority groups, including before the None group. No extra gap between unchecked and checked parts inside one group.
- **Row hover:** a hovered Item draws its own 8px-rounded `--row-hover` highlight over the group box tint; border radius stays visible. Existing hover and checked-text colours are unchanged.
- **Pointer isolation:** the priority button handles its own pointer events before the row's pointer-zone handler. Clicking it cycles Priority once and never toggles the checkbox, moves the Caret, focuses the priority button, or starts text editing. The button carries a pointer cursor. The existing right-40% zone keeps toggling the checkbox everywhere else.

### Circle styles

- Config value `ui.priority_circle` selects one of: `flat` (default for now), `satin`, `coin`, `coin-muted`, `coin-dark`. These are the owner's chosen three looks plus both quiet Coin candidates to preview in the real app. Gloss, Pearl and Halo are not built.
- The style applies only to coloured Priorities (High, Medium, Low). None keeps the hollow ring in every style. Dim/full hover behaviour applies on top of every style.
- **Flat:** solid disc in the theme hue.
- **Satin:** 145° linear gradient from a highlight stop (58% theme hue + 42% white) through the pure hue to a shadow stop (60% theme hue + 40% black), with a subtle drop shadow (`0 1px 1.5px rgba(0, 0, 0, 0.4)`).
- **Coin:** a coloured metallic rim around a dark centre. The rim is a 140° linear gradient from a highlight stop (35% theme hue + 65% white) through the pure hue at 45% to a dark stop (45% theme hue + 55% black), with drop shadow (`0 1px 1.5px rgba(0, 0, 0, 0.45)`). The centre is inset 2px (6px diameter) with a radial dark fill from `#26262c` at 50% 32% to `#101013` at 70%, an inset dark shadow and a fine outer hairline (`rgba(255, 255, 255, 0.22)`).
- **Coin-muted:** same Coin geometry, dark centre, shadow and hairline; the rim's base colour is 68% theme hue mixed with 32% neutral grey `#8a8a8f`, then the same highlight-to-shadow gradient structure is built around that base.
- **Coin-dark:** same Coin geometry, dark centre, shadow and hairline; the rim's base colour is 55% theme hue mixed with 45% card tint `#0e0e0f`, then the same gradient structure is built around that base.
- The two Coin variant mixes are starting preview values; the owner will cycle them in the app and may ask for a tune. Initial default remains `flat` until the owner confirms a style, then the default may be changed in the follow-up.

### Priority themes

- Config value `ui.priority_theme` selects one of: `classic` (default), `alternate`, `twilight`, `ember`. The values are case-insensitive on input; the resolved value is canonical lowercase and applied as a root data attribute. Unknown values fall back to `classic` with a log note and the file is never rewritten. Changing the value needs a restart, like all config.
- The theme sets the three Priority hue tokens; every other token is shared:

| Value | High | Medium | Low | Notes |
| --- | --- | --- | --- | --- |
| `classic` (default) | `#e57f85` | `#ccae63` | `#82b68e` | Agreed baseline |
| `alternate` | `#b494da` | `#d99763` | `#6ab4ad` | Current Alternate, kept for comparison |
| `twilight` | `#b592ff` | `#d29a63` | `#62a8a0` | Owner selected |
| `ember` | `#f08072` | `#d9a35e` | `#7f9ec2` | Owner selected |

- Peony is not built. Group tint, circle colour, Coin/Satin highlights and all derived stops come from the active theme's hue, so adding a theme later only needs three values.

### Keyboard, button and accessibility

- New configurable keybinding `keybindings.cycle_priority`, default `Alt+P`, read with the existing binding payload and matched with the existing binding parser. Works while the Caret is in an Item's text; ignored when composing, when the Item has no visible text, or when no Item has the Caret. Empty value falls back to `Alt+P` with a log note like the other bindings.
- The priority circle is a real `<button type="button">` with `tabIndex={-1}`, accessible name `Priority: None`, `Priority: Low`, `Priority: Medium` or `Priority: High` as the current state changes. No tooltip, heading or extra chrome. The keyboard path is `Alt+P`.
- Clicking the button cycles Priority and does not change focus: if the Item's textarea had the Caret, the Caret and selection stay where they were; if nothing had focus, focus stays nothing. Use pointer-down suppression so the button never takes focus from the textarea.

### Motion

- Row reorder from check, uncheck, Priority cycle and manual move uses the existing Motion layout glide: 140ms with the existing `EASE` curve, no scale, lift or fade. Row movement is not queued: repeated keys/actions stay responsive.
- Circle reveal and dim transitions, and Priority tint/group tint changes, use 120ms ease.
- Undo, redo and reduced-motion mode snap: no glide, no fade delay. New rows from split/paste remain instant as today. Motion values live in the design token/motion table, not in a component.

### Persistence, config and startup

- No storage schema change: day files already store `priority` 0–3. The invariant order is saved in the existing item array order; loading an existing/hand-edited day sorts it into display order. Existing validation rejecting values outside 0–3 stays.
- Add three config keys to the shipped template and tracked dev config with comments listing allowed values and defaults:
  - `keybindings.cycle_priority = "Alt+P"`
  - `ui.priority_theme = "classic"` (`classic | alternate | twilight | ember`)
  - `ui.priority_circle = "flat"` (`flat | satin | coin | coin-muted | coin-dark`)
- The Rust config layer validates each new value. Unknown theme or circle style falls back to its default with a note; empty cycle binding falls back to `Alt+P` with a note. A missing key uses the default; a bad value never rewrites the file.
- The existing `get_keybindings` payload gains `cycle_priority`; the existing `get_ui` payload gains `priority_theme` and `priority_circle`. React reads them once at startup; failed IPC keeps the defaults. The window root receives data attributes for the selected theme and circle style so CSS can resolve tokens. The startup log line prints the resolved Priority theme, circle style and cycle binding alongside existing config values.
- The `docs/reference/keybindings.md` table gains the `Alt+P` → `p` row; no new key alias is needed because the parser already lowercases letters.

### Docs that move with this phase (propose to the owner; do not edit without approval)

- **PRD:** §5.1 add configurable `Alt+P` Priority cycle and clarify checked `Enter` landing; §5.2 record Priority circle/tint/group behaviour; §5.5 rewrite the ordering text around High/Medium/Low/None, group boxes, checked sinking, landing rules, move walls/adoption; §6.6 state the 0–3 mapping; §6.8 add the three config keys; §9 Phase 8 replace the `[Confirm]` text with the agreed rules and config-driven previews. §3 wording that names red/yellow/green may be updated to Priority levels with the Classic palette as default.
- **DESIGN.md:** add Priority colour table and the four theme palettes; Priority geometry/spacing/opacity tokens; the three chosen circle style recipes plus the two Coin variants; motion rows for 120ms reveal/tint/dim and 140ms priority/sink glide. Keep all other tokens unchanged.
- **GLOSSARY.md:** add **Priority** and **Priority group**.
- **PROGRESS.md:** update the Phase 8 row and close the Phase 8 open questions in the phase commit. Keep signed-off wording for the owner's sign-off.
- **Agent-written reference:** update the keybindings table for `Alt+P`; no owner approval needed for that reference file.

## Testing Decisions

**What makes a good test here.** Test the observable list state and displayed order through public store actions: seed Items, act, read `items`, `focus` and Priority/done values. No assertions on private helper names or call counts. A test should fail if ordering, a landing rule, inheritance, priority cycle undo or move behaviour silently breaks and would lose or misplace an Item. Visual gradients, motion feel, pointer zoning and focus behaviour are checked by hand in the real window.

**Highest seam — the list store.** Every Priority and ordering rule (load sort, check/uncheck landing, cycle order and landing, split/paste inheritance and landing, move slot adoption/walls, undo/redo snapshots, blank-Item ignore, stable manual order) is testable through the existing Zustand list store and its public actions. This is the same single seam used by the existing ordering/undo tests. Use the existing `seed`-style fixed IDs, fake timers and logical-day test keys; follow the prior art in the existing store tests.

**Supporting Rust config seam.** Add unit tests following the existing config test style: defaults include `cycle_priority = "Alt+P"`, `priority_theme = "classic"`, `priority_circle = "flat"`; shipped template parses to defaults; invalid theme/circle fall back with one note each; empty cycle binding falls back like the other keybindings. Keep existing bridge/storage validation tests; add or confirm storage round-trip preserving Priority values 1–3 and rejecting values outside 0–3 (existing tests already cover much of this).

**Representative behaviour cases to pin.**
- Load sorts mixed Priorities (3 → 2 → 1 → 0), unchecked before checked within each group, stable inside equal states, and drops blank Items.
- Checking sinks to the bottom of its group's checked part; unchecking lands at the bottom of its group's unchecked part; Priority is retained; undo restores order, checked state, Priority and Caret.
- Cycling goes None → Low → Medium → High → None; unchecked lands at bottom of the new unchecked part, checked at bottom of the new checked part; one cycle is one undo step; blank/missing Item ignores and records no step.
- Split on unchecked Item inserts below with inherited Priority and unchecked state; split on checked Item inserts at bottom of the unchecked part of the same group with inherited Priority; Caret lands at the new Item's start; paste follows the same landing/inheritance rule.
- Move within a section swaps adjacent slots; across a Priority edge adopts the neighbour's Priority while the neighbour keeps its own; first/last slot is a no-op; same-group checked/unchecked boundary is a no-op; a cross-edge move that would invert unchecked-before-checked is a no-op; allowed move is one undo step and keeps the Caret.
- Undo/redo still preserve the existing same-day stacks/day-boundary clear rules and snap (no `instant` regression for animated actions).

**Not tested automatically.** CSS gradient/circle recipes, theme colours, tint strength, group box radius, 120ms/140ms motion feel, reduced-motion visual result, pointer focus retention and accessible names are verified by hand/screenshots in the real window. Run the normal project checks (`pnpm test`, `pnpm lint`, `pnpm exec tsc --noEmit`, `pnpm build`, `cargo test`, `cargo fmt --check`) and verify the startup log on a release build with `--debug`, as the repo requires.

## Out of Scope

- Settings window or any settings UI; config keys are the only way to choose theme and circle style in this phase. A future settings page will reuse these keys.
- Gloss, Pearl and Halo circle styles; the Peony palette; any user-defined theme editor.
- Drag-to-reorder, per-Item timers, filtering, sorting by date, Priority labels/headers, keyboard focus stop or tooltip for the circle.
- Phase 9 History, copy-to-today, or any later phase.
- Changing existing hover colours beyond the agreed priority-row/group behaviour; the owner may request hover-colour tweaks after implementation.
- Storage schema migration, network requests, new dependencies, or changing the existing logical-day, save debounce, corrupt-file, undo chunking or capacity rules.
- Animating new rows from split/paste, or adding motion to undo/redo.

## Further Notes

- The Doop canvas `https://doop.design/c/l_BHhSMzt4` (canvas id `l_BHhSMzt4`) holds the approved-looking previews: frames 01–09 for lists and states in Classic/Alternate, frame 10 tokens/rules, frame 11 circle style candidates, frames 12–13 palette candidates. The owner selected Coin, Satin, Flat, the two quiet Coin variants for preview, and the Classic + current Alternate + Twilight + Ember themes; the spec above is the source of truth if the preview and spec disagree.
- The owner changed `--spacing-priority-gap` from 8px to 10px in Doop; `10px` is the agreed value. The circle was shifted 8px left from the first preview (16px inside the row box; 44px from card right edge on 560px width).
- Provisional defaults are deliberate: `ui.priority_theme = "classic"` and `ui.priority_circle = "flat"` until the owner cycles the selected candidates in the real app and confirms final defaults. The two Coin variants' mix percentages are preview starting points for visual tuning. After confirmation, update defaults/tokens if asked and add the owner's chosen values to the docs.
- This is a Phase 8 build with a phase gate. Build Phase 8 only, update `docs/PROGRESS.md` in the same phase commit, use a `phase(8): priority and ordering` commit with `Why:` and `How:`, run the project checks, and stop with the phase report. Ask the owner once for the proposed PRD/DESIGN/GLOSSARY edits; never edit those spec-like docs without their yes. Use pnpm only. No network requests. Rust owns config and storage; React owns rendering, keyboard, motion and undo. Verify logging on a release build with `--debug`.
- Owner checks at the phase report: cycle Priority by circle click and `Alt+P`; check and uncheck across groups; change Priority on checked and unchecked Items; split checked and unchecked Items; move up/down within a group, across group edges and into walls; undo each; compare Flat, Satin, Coin, Coin-muted and Coin-dark by changing config and restarting; compare Classic, current Alternate, Twilight and Ember; confirm the 10px group gaps, group boxes, 8px hover radius, shifted circle position, None ring, checked retention, reduced motion, and no caret loss on circle clicks.
