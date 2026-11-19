# Undo is an app-level stack of list snapshots

Native textarea undo cannot cross items, so deleting, splitting or moving an item would be unrecoverable. The list itself is snapshotted into one app-level undo stack covering edits, splits, merges, deletes, checks, moves and priority, with typing grouped into chunks by pause and by structural boundary. Native undo is suppressed so two stacks never compete, and the stack clears when the logical day changes.

Consequences: every mutating action must go through the same path or it becomes unundoable.
