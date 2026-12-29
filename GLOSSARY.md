# dot.

A keyboard-first to-do window that shows one list per day and disappears when you are done. This is the vocabulary the code, tests, issues and commits use.

## Language

**Item**:
One unit of work in the list, checked or not; it may wrap or contain soft breaks, and it is the only unit of work the app has.
_Avoid_: Task, todo, entry, row

**Caret**:
The text insertion point inside an Item.
_Avoid_: Cursor, focus (when meaning the insertion point)

**Split**:
One Item becoming two at the caret, with the text after the caret moving to a new Item below.
_Avoid_: Break, newline (when meaning a new Item)

**Merge**:
An Item's text joining the Item above it, removing the lower Item.
_Avoid_: Join, combine

**Soft break**:
A newline inside an Item, made with `Shift+Enter`; it never creates a new Item.
_Avoid_: Line break, newline

**Empty state**:
The list's state when it has one empty Item, with the caret in it.
_Avoid_: Blank state, zero state

**Logical day**:
The calendar date of (local now − the day start hour), so work after midnight counts toward the previous day. It is the unit of storage, rollover and history.
_Avoid_: Calendar day, date, today (when meaning the stored unit)

**Today**:
The logical day currently open in the window. A UI state, never a stored thing.
_Avoid_: Current list, active day

**Day file**:
The stored form of one logical day.
_Avoid_: List file, daily file, save file

**History**:
Logical days before today, kept for 30 days and shown read-mostly.
_Avoid_: Archive, past lists, backup

**Rollover**:
The moment today's logical day stops matching the day file last opened, so a fresh list is loaded.
_Avoid_: Reset, midnight reset, daily wipe

**Flush**:
Writing the in-memory list to its day file immediately, skipping the debounce; happens on hide, on exit and on rollover.
_Avoid_: Save now, sync (when meaning a flush)

**Run mode**:
How much of the app stays resident while hidden: `warm`, `cold` or `hybrid`.
_Avoid_: Memory mode, startup mode

**Priority**:
An Item's importance level: None, Low, Medium or High. Stored as `priority` 0-3.
_Avoid_: Urgency, flag, importance (when meaning the Priority field)

**Priority group**:
The contiguous run of Items with the same Priority, in the order High, Medium, Low,
None. Each group shows unchecked Items before checked Items.
_Avoid_: Section, category, bucket

**Checkpoint**:
The end of a phase, where the agent stops, reports, and waits for the owner's approval before starting the next phase.
_Avoid_: Milestone, review, handoff

**Owner**:
The person the app is built for. The only one who decides a `[Confirm]` item and approves a checkpoint.
_Avoid_: User, client, stakeholder

**Spike**:
Throwaway code written to answer a question with a measurement. Never becomes product code.
_Avoid_: Prototype, experiment, POC

**dot.**:
The app's display name, with the full stop. Files, identifiers and the executable use `dot` without it.
_Avoid_: dot, Dot, DOT in prose

