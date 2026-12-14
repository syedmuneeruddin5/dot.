import { create } from "zustand";
import { mergeText, pasteToItems, splitAt } from "./editing";

/** 0 = none, 1–3 = red, yellow, green (Phase 8). Stored from v1 so no migration is needed. */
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

const now = () => new Date().toISOString();

function makeItem(text = ""): Item {
  const at = now();
  return { id: crypto.randomUUID(), text, done: false, priority: 0, createdAt: at, updatedAt: at };
}

type List = {
  items: Item[];
  focus: FocusRequest;
  setText: (id: string, text: string) => void;
  insertText: (id: string, text: string, start: number, end: number) => void;
  split: (id: string, caret: number) => void;
  mergeIntoPrevious: (id: string) => void;
  remove: (id: string) => void;
  paste: (id: string, pasted: string, start: number, end: number) => void;
  toggle: (id: string) => void;
  loadDay: (items: Item[]) => void;
  focusItem: (id: string, offset: number) => void;
  clearFocus: () => void;
  resetOnShow: () => void;
};

/** The last Item is never deleted, so the list always holds at least one. */
export const useList = create<List>((set) => ({
  items: [makeItem()],
  focus: null,

  setText: (id, text) =>
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id ? { ...item, text, updatedAt: now() } : item,
      ),
    })),

  insertText: (id, text, start, end) =>
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id
          ? {
              ...item,
              text: item.text.slice(0, start) + text + item.text.slice(end),
              updatedAt: now(),
            }
          : item,
      ),
      focus: { id, offset: start + text.length },
    })),

  split: (id, caret) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1) return {};

      const { before, after } = splitAt(state.items[index].text, caret);
      const created = makeItem(after);
      const items = [...state.items];
      items[index] = { ...items[index], text: before, updatedAt: now() };
      items.splice(index + 1, 0, created);
      return { items, focus: { id: created.id, offset: 0 } };
    }),

  mergeIntoPrevious: (id) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index <= 0) return {};

      const previous = state.items[index - 1];
      const merged = {
        ...previous,
        text: mergeText(previous.text, state.items[index].text),
        updatedAt: now(),
      };
      const items = [...state.items];
      items.splice(index - 1, 2, merged);
      return { items, focus: { id: previous.id, offset: previous.text.length } };
    }),

  remove: (id) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1 || state.items.length === 1) return {};

      const items = state.items.filter((item) => item.id !== id);
      const target = index > 0 ? items[index - 1] : items[0];
      return { items, focus: { id: target.id, offset: index > 0 ? target.text.length : 0 } };
    }),

  paste: (id, pasted, start, end) =>
    set((state) => {
      const index = state.items.findIndex((item) => item.id === id);
      if (index === -1) return {};

      const item = state.items[index];
      const after = item.text.slice(end);
      const lines = pasteToItems(pasted, item.text.slice(0, start), after);
      const created = lines.slice(1).map((line) => makeItem(line));
      const items = [...state.items];
      items[index] = { ...item, text: lines[0], updatedAt: now() };
      items.splice(index + 1, 0, ...created);

      const last = created.length > 0 ? created[created.length - 1] : items[index];
      return { items, focus: { id: last.id, offset: last.text.length - after.length } };
    }),

  toggle: (id) =>
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id && item.text.trim() !== ""
          ? { ...item, done: !item.done, updatedAt: now() }
          : item,
      ),
    })),

  focusItem: (id, offset) => set({ focus: { id, offset } }),

  // A loaded day drops blank Items; one left with no visible text opens as the empty state.
  loadDay: (items) => {
    const filled = items.filter((item) => item.text.trim() !== "");
    set({ items: filled.length > 0 ? filled : [makeItem()], focus: null });
  },

  clearFocus: () => set({ focus: null }),

  // An empty list opens with the caret in its only Item; a list with Items opens with none.
  resetOnShow: () =>
    set((state) => ({
      focus:
        state.items.length === 1 && state.items[0].text === ""
          ? { id: state.items[0].id, offset: 0 }
          : null,
    })),
}));
