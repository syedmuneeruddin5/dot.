# One textarea per item, no editor framework

A flat list of short lines needs six behaviours — split, merge, navigate, wrap, check, reorder — and nothing a document model provides. So each item is one auto-growing `<textarea>` with custom focus and caret handling, and no editor framework (Tiptap, Lexical, ProseMirror, BlockNote) is used.

Considered options: an editor framework would bring its own schema, keymap and undo, and would fight the app-level undo stack in ADR-0002.

Consequences: caret maths for Up/Down across wrapped lines and for Enter splits are ours to get right, and any future rich-text need reopens this.
