import { create } from "zustand";
import { mergeText, pasteToItems, splitAt } from "./editing";

/** 0 = None, 1 = Low, 2 = Medium, 3 = High. Stored from v1 so no migration is needed. */
export type Priority = 0 | 1 | 2 | 3;

/** The §6.6 Item, in memory only until Phase 5. */
export type Item = {
  id: string;
  text: string;
  done: boolean;
  priority: Priority;
  createdAt: string;
  updatedAt: string;
};

/** A pending caret placement; the focused Item picks it up and clears it. */
export type FocusRequest = { id: string; offset: number } | null;

/** One undo step: the list and the Caret as they were before the change. */
type Snapshot = { items: Item[]; focus: FocusRequest };

const now = () => Date.now();
const stamp = () => new Date(now()).toISOString();

/** A pause longer than this starts a new typing step. */
const CHUNK_MS = 500;
/** The oldest step is dropped beyond this, so memory stays small without a notice. */
const CAPACITY = 100;

const undoStack: Snapshot[] = [];
const redoStack: Snapshot[] = [];
/** When the open typing burst last grew; 0 means no burst is open. */
let chunkAt = 0;
/** The logical day the stacks belong to; a different day starts a clean history. */
let loadedDay: string | undefined;
/** The Caret the last change left behind; the redo step restores it. */
let liveCaret: FocusRequest = null;

function makeItem(text = ""): Item {
  const at = stamp();
  return { id: crypto.randomUUID(), text, done: false, priority: 0, createdAt: at, updatedAt: at };
}

/** Display rank of each stored Priority: High, Medium, Low, None. */
const PRIORITY_RANK: Record<Priority, number> = { 3: 0, 2: 1, 1: 2, 0: 3 };

function priorityRank(priority: Priority): number {
  return PRIORITY_RANK[priority];
}

/** Display order: High, Medium, Low, None; unchecked before checked; equal Items keep their order. */
function byDisplayOrder(a: Item, b: Item): number {
  return priorityRank(a.priority) - priorityRank(b.priority) || Number(a.done) - Number(b.done);
}

function ordered(items: Item[]): Item[] {
  return [...items].sort(byDisplayOrder);
}

/** True when the list already follows the display order. */
function inOrder(items: Item[]): boolean {
  return items.every((item, index) => index === 0 || byDisplayOrder(items[index - 1], item) <= 0);
}

/** The boundary between the unchecked and checked parts of `item`'s Priority group. */
function landingSlot(items: Item[], item: Item): number {
  const rank = priorityRank(item.priority);
  const start = items.findIndex((other) => priorityRank(other.priority) >= rank);
  if (start === -1) return items.length;
  if (items[start].priority !== item.priority) return start;
  let slot = start;
  while (slot < items.length && items[slot].priority === item.priority && !items[slot].done) {
    slot++;
  }
  return slot;
}

function pushStep(stack: Snapshot[], step: Snapshot) {
  stack.push(step);
  if (stack.length > CAPACITY) stack.shift();
}

function pushUndo(step: Snapshot) {
  pushStep(undoStack, step);
  redoStack.length = 0;
}

/** The first edit of a burst records; edits inside the pause join it. */
function recordTyping(step: Snapshot) {
  const at = now();
  if (at - chunkAt > CHUNK_MS) pushUndo(step);
  chunkAt = at;
}

/** A structural change is its own step and ends any burst. */
function recordOnce(step: Snapshot) {
  pushUndo(step);
  chunkAt = 0;
}

/** The Caret's Item, or the end of the last Item when that Item is gone. */
function caretFor(step: Snapshot): FocusRequest {
  const last = step.items[step.items.length - 1];
  const focus = step.focus;
  if (focus) {
    const item = step.items.find((entry) => entry.id === focus.id);
    if (item) return { id: item.id, offset: Math.min(focus.offset, item.text.length) };
  }
  return { id: last.id, offset: last.text.length };
}

type List = {
  items: Item[];
  focus: FocusRequest;
  /** True when the list must place itself without motion: undo, redo, a new row. */
  instant: boolean;
  setText: (id: string, text: string, caret: number, caretAfter: number) => void;
  insertText: (id: string, text: string, start: number, end: number) => void;
  split: (id: string, caret: number, end?: number) => void;
  mergeIntoPrevious: (id: string) => void;
  remove: (id: string, caret?: number) => void;
  paste: (id: string, pasted: string, start: number, end: number) => void;
  toggle: (id: string, caret?: number) => void;
  cyclePriority: (id: string, caret?: number) => void;
  move: (id: string, direction: -1 | 1, caret: number) => void;
  undo: () => void;
  redo: () => void;
  loadDay: (items: Item[], day?: string) => void;
  focusItem: (id: string, offset: number) => void;
  noteCaret: (id: string, offset: number) => void;
  clearFocus: () => void;
  resetOnShow: () => void;
};

/** The last Item is never deleted, so the list always holds at least one. */
export const useList = create<List>((set) => ({
  items: [makeItem()],
  focus: null,
  instant: false,

  setText: (id, text, caret, caretAfter) =>
    set((state) => {
      const item = state.items.find((entry) => entry.id === id);
      if (!item || item.text === text) return {};
      recordTyping({ items: state.items, focus: { id, offset: caret } });
      liveCaret = { id, offset: caretAfter };
      return {
        items: state.items.map((entry) =>
          entry.id === id ? { ...entry, text, updatedAt: stamp() } : entry,
        ),
        instant: false,
      };
    }),

  insertText: (id, text, start, end) =>
    set((state) => {
      if (!state.items.some((item) => item.id === id)) return {};
      recordTyping({ items: state.items, focus: { id, offset: start } });
      const focus = { id, offset: start + text.length };
      liveCaret = focus;
      return {
        items: state.items.map((item) =>
          item.id === id
            ? {
                ...item,
                text: item.text.slice(0, start) + text + item.text.slice(end),
                updatedAt: stamp(),
              }
            : item,
        ),
        focus,
        instant: false,
      };
    }),

  split: (id, caret, end = caret) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1) return {};

      recordOnce({ items: state.items, focus: { id, offset: caret } });
      const { before, after } = splitAt(state.items[index].text, caret, end);
      const created = { ...makeItem(after), priority: state.items[index].priority };
      const items = [...state.items];
      items[index] = { ...items[index], text: before, updatedAt: stamp() };
      if (!state.items[index].done) items.splice(index + 1, 0, created);
      else items.splice(landingSlot(items, created), 0, created);
      const focus = { id: created.id, offset: 0 };
      liveCaret = focus;
      return { items, focus, instant: true };
    }),

  mergeIntoPrevious: (id) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index <= 0) return {};

      recordOnce({ items: state.items, focus: { id, offset: 0 } });
      const previous = state.items[index - 1];
      const merged = {
        ...previous,
        text: mergeText(previous.text, state.items[index].text),
        updatedAt: stamp(),
      };
      const items = [...state.items];
      items.splice(index - 1, 2, merged);
      const focus = { id: previous.id, offset: previous.text.length };
      liveCaret = focus;
      return { items, focus, instant: false };
    }),

  remove: (id, caret) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1 || state.items.length === 1) return {};

      recordOnce({ items: state.items, focus: { id, offset: caret ?? 0 } });
      const items = state.items.filter((item) => item.id !== id);
      const target = index > 0 ? items[index - 1] : items[0];
      const focus = { id: target.id, offset: index > 0 ? target.text.length : 0 };
      liveCaret = focus;
      return { items, focus, instant: false };
    }),

  paste: (id, pasted, start, end) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1) return {};

      const item = state.items[index];
      const after = item.text.slice(end);
      const lines = pasteToItems(pasted, item.text.slice(0, start), after);
      // Nothing changed, so no undo step and no cleared redo stack.
      if (lines.length === 1 && lines[0] === item.text) return {};
      recordOnce({ items: state.items, focus: { id, offset: start } });
      const created = lines
        .slice(1)
        .map((line) => ({ ...makeItem(line), priority: item.priority }));
      const items = [...state.items];
      items[index] = { ...item, text: lines[0], updatedAt: stamp() };
      if (created.length > 0) {
        if (!item.done) items.splice(index + 1, 0, ...created);
        else items.splice(landingSlot(items, created[0]), 0, ...created);
      }

      const last = created.length > 0 ? created[created.length - 1] : items[index];
      const focus = { id: last.id, offset: last.text.length - after.length };
      liveCaret = focus;
      return { items, focus, instant: true };
    }),

  toggle: (id, caret) =>
    set((state) => {
      const item = state.items.find((entry) => entry.id === id);
      if (!item || item.text.trim() === "") return {};

      recordOnce({
        items: state.items,
        focus: caret !== undefined ? { id, offset: caret } : (liveCaret ?? state.focus),
      });
      if (caret !== undefined) liveCaret = { id, offset: caret };
      const updated = { ...item, done: !item.done, updatedAt: stamp() };
      const rest = state.items.filter((entry) => entry.id !== id);
      rest.splice(landingSlot(rest, updated), 0, updated);
      return { items: rest, instant: false };
    }),

  cyclePriority: (id, caret) =>
    set((state) => {
      const item = state.items.find((entry) => entry.id === id);
      if (!item || item.text.trim() === "") return {};

      // Cycle order: None, High, Medium, Low, None.
      const priority = ((item.priority + 3) % 4) as Priority;
      recordOnce({
        items: state.items,
        focus: caret !== undefined ? { id, offset: caret } : (liveCaret ?? state.focus),
      });
      if (caret !== undefined) liveCaret = { id, offset: caret };
      const updated = { ...item, priority, updatedAt: stamp() };
      const rest = state.items.filter((entry) => entry.id !== id);
      rest.splice(landingSlot(rest, updated), 0, updated);
      return { items: rest, instant: false };
    }),

  move: (id, direction, caret) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      const target = index + direction;
      if (index === -1 || target < 0 || target >= state.items.length) return {};

      const item = state.items[index];
      const neighbour = state.items[target];
      let moved: Item;
      let items: Item[];

      if (neighbour.priority === item.priority && neighbour.done !== item.done) {
        // An unchecked Item above the checked part, or a checked Item below the
        // unchecked part, can only move down or up by joining the adjacent group.
        const rank = priorityRank(item.priority);
        if (direction === 1 && !item.done) {
          const targetItem = state.items.find((entry) => priorityRank(entry.priority) > rank);
          if (!targetItem) return {};
          moved = { ...item, priority: targetItem.priority, updatedAt: stamp() };
          items = state.items.filter((entry) => entry.id !== id);
          items.splice(items.indexOf(targetItem), 0, moved);
        } else if (direction === -1 && item.done) {
          let targetItem: Item | undefined;
          for (let at = state.items.length - 1; at >= 0; at--) {
            if (priorityRank(state.items[at].priority) < rank) {
              targetItem = state.items[at];
              break;
            }
          }
          if (!targetItem) return {};
          moved = { ...item, priority: targetItem.priority, updatedAt: stamp() };
          items = state.items.filter((entry) => entry.id !== id);
          items.splice(items.indexOf(targetItem) + 1, 0, moved);
        } else {
          return {};
        }
      } else {
        moved =
          neighbour.priority === item.priority
            ? item
            : { ...item, priority: neighbour.priority, updatedAt: stamp() };
        items = [...state.items];
        items[index] = neighbour;
        items[target] = moved;
      }
      if (!inOrder(items)) return {};

      recordOnce({ items: state.items, focus: { id, offset: caret } });
      const focus = { id, offset: caret };
      liveCaret = focus;
      return { items, focus, instant: false };
    }),

  undo: () =>
    set((state) => {
      const step = undoStack.pop();
      if (!step) return {};
      redoStack.push({ items: state.items, focus: liveCaret ?? state.focus });
      const focus = caretFor(step);
      chunkAt = 0;
      liveCaret = focus;
      return { items: step.items, focus, instant: true };
    }),

  redo: () =>
    set((state) => {
      const step = redoStack.pop();
      if (!step) return {};
      pushStep(undoStack, { items: state.items, focus: liveCaret ?? state.focus });
      const focus = caretFor(step);
      chunkAt = 0;
      liveCaret = focus;
      return { items: step.items, focus, instant: true };
    }),

  focusItem: (id, offset) => {
    liveCaret = { id, offset };
    set({ focus: liveCaret });
  },

  noteCaret: (id, offset) => {
    liveCaret = { id, offset };
  },

  // A loaded day drops blank Items; one left with no visible text opens as the empty state.
  // A different logical day starts clean; a same-day reload keeps the undo stacks. With no
  // day key the load cannot be trusted as the same day, so the stacks clear too.
  loadDay: (items, day) => {
    if (day === undefined || day !== loadedDay) {
      undoStack.length = 0;
      redoStack.length = 0;
      chunkAt = 0;
      liveCaret = null;
      loadedDay = day;
    }
    const filled = items.filter((item) => item.text.trim() !== "");
    const sorted = ordered(filled);
    set({ items: sorted.length > 0 ? sorted : [makeItem()], focus: null, instant: false });
  },

  clearFocus: () => set({ focus: null }),

  // An empty list opens with the caret in its only Item; a list with Items opens with none.
  // A show follows a hide, and hiding ends a typing burst.
  resetOnShow: () =>
    set((state) => {
      chunkAt = 0;
      const focus =
        state.items.length === 1 && state.items[0].text === ""
          ? { id: state.items[0].id, offset: 0 }
          : null;
      // Keep the last caret across a same-day reopen, so redo still returns to it.
      if (focus) liveCaret = focus;
      return { focus };
    }),
}));
