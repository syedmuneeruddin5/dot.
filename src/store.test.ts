import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type Item, type Priority, useList } from "./store";

/** Seeds the store with fixed ids so caret offsets can be asserted. */
function seed(...texts: string[]): Item[] {
  const items = texts.map((text, index) => ({
    id: `item-${index}`,
    text,
    done: false,
    priority: 0 as const,
    createdAt: "2026-12-01T00:00:00.000Z",
    updatedAt: "2026-12-01T00:00:00.000Z",
  }));
  useList.setState({ items, focus: null });
  return items;
}

/** Seeds ordered Items with fixed ids and explicit Priority and checked state. */
function seedWith(entries: Array<[text: string, priority?: Priority, done?: boolean]>): Item[] {
  const items = entries.map(([text, priority = 0, done = false], index) => ({
    id: `item-${index}`,
    text,
    done,
    priority,
    createdAt: "2026-12-01T00:00:00.000Z",
    updatedAt: "2026-12-01T00:00:00.000Z",
  }));
  useList.setState({ items, focus: null });
  return items;
}

const priorities = () => useList.getState().items.map((item) => item.priority);

const texts = () => useList.getState().items.map((item) => item.text);

/** 600 ms of fake time ends a 500 ms typing burst. */
const pause = () => vi.advanceTimersByTime(600);

let day = 0;
let currentDay = "";

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-12-14T09:00:00.000Z"));
  // A new day key clears the stacks, so one test never sees another's history.
  currentDay = `test-day-${++day}`;
  useList.getState().loadDay([], currentDay);
  seed("");
});

afterEach(() => {
  vi.useRealTimers();
});

describe("split", () => {
  it("splits at the caret and puts the caret at the start of the new Item", () => {
    const [first] = seed("reply to Sarah");

    useList.getState().split(first.id, 6);

    const state = useList.getState();
    expect(texts()).toEqual(["reply ", "to Sarah"]);
    expect(state.focus).toEqual({ id: state.items[1].id, offset: 0 });
  });

  it("removes the selected text when Enter splits across a selection", () => {
    const [item] = seed("hello world");

    useList.getState().split(item.id, 6, 11);

    const state = useList.getState();
    expect(texts()).toEqual(["hello ", ""]);
    expect(state.focus).toEqual({ id: state.items[1].id, offset: 0 });
  });

  it("ignores an unknown id", () => {
    seed("one");

    useList.getState().split("gone", 0);

    expect(texts()).toEqual(["one"]);
  });
});

describe("mergeIntoPrevious", () => {
  it("joins into the Item above and leaves the caret at the join", () => {
    const [first, second] = seed("reply to ", "Sarah");

    useList.getState().mergeIntoPrevious(second.id);

    expect(texts()).toEqual(["reply to Sarah"]);
    expect(useList.getState().focus).toEqual({ id: first.id, offset: 9 });
  });

  it("does nothing for the first Item", () => {
    const [first] = seed("one", "two");

    useList.getState().mergeIntoPrevious(first.id);

    expect(texts()).toEqual(["one", "two"]);
  });
});

describe("remove", () => {
  it("keeps the last Item, so the list is never empty", () => {
    const [only] = seed("");

    useList.getState().remove(only.id);

    expect(texts()).toEqual([""]);
  });

  it("puts the caret at the end of the Item above", () => {
    const [first, second, third] = seed("one", "two", "three");

    useList.getState().remove(second.id);

    expect(texts()).toEqual(["one", "three"]);
    expect(useList.getState().focus).toEqual({ id: first.id, offset: 3 });
    expect(third.id).toBe("item-2");
  });

  it("puts the caret at the start of the new first Item", () => {
    const [first, second] = seed("one", "two");

    useList.getState().remove(first.id);

    expect(texts()).toEqual(["two"]);
    expect(useList.getState().focus).toEqual({ id: second.id, offset: 0 });
  });
});

describe("paste", () => {
  it("keeps one line inside the Item and leaves the caret after it", () => {
    const [item] = seed("reply to  today");

    useList.getState().paste(item.id, "Sarah", 9, 9);

    expect(texts()).toEqual(["reply to Sarah today"]);
    expect(useList.getState().focus).toEqual({ id: item.id, offset: 14 });
  });

  it("puts the caret at the end of the last pasted line", () => {
    const [item] = seed("ab");

    useList.getState().paste(item.id, "one\ntwo", 1, 1);

    expect(texts()).toEqual(["aone", "twob"]);
    const state = useList.getState();
    expect(state.focus).toEqual({ id: state.items[1].id, offset: 3 });
  });

  it("ignores a paste that changes nothing and keeps the redo stack", () => {
    const [item] = seed("a");
    useList.getState().setText(item.id, "ab", 1, 2);
    useList.getState().undo();

    useList.getState().paste(item.id, "\n", 1, 1);
    useList.getState().redo();

    expect(texts()).toEqual(["ab"]);
  });
});

describe("toggle", () => {
  it("toggles a non-empty Item", () => {
    const [item] = seed("buy milk");

    useList.getState().toggle(item.id);

    expect(useList.getState().items[0].done).toBe(true);
  });

  it("refuses an empty or blank Item", () => {
    const [empty, blank] = seed("", "   ");

    useList.getState().toggle(empty.id);
    useList.getState().toggle(blank.id);

    expect(useList.getState().items.map((item) => item.done)).toEqual([false, false]);
  });
});

describe("loadDay", () => {
  it("replaces the list in order, keeping every field", () => {
    const loaded: Item[] = [
      {
        id: "b",
        text: "second first",
        done: true,
        priority: 3,
        createdAt: "2026-12-01T08:00:00.000Z",
        updatedAt: "2026-12-01T09:00:00.000Z",
      },
      {
        id: "a",
        text: "line one\nline two",
        done: false,
        priority: 1,
        createdAt: "2026-12-01T10:00:00.000Z",
        updatedAt: "2026-12-01T10:00:00.000Z",
      },
    ];

    useList.getState().loadDay(loaded);

    expect(useList.getState().items).toEqual(loaded);
  });

  it("loads the empty state for a day with no Items", () => {
    useList.getState().loadDay([]);

    const items = useList.getState().items;
    expect(items).toHaveLength(1);
    expect(items[0].text).toBe("");
    expect(items[0].done).toBe(false);
    expect(items[0].priority).toBe(0);
  });

  it("drops a trailing blank Item", () => {
    const loaded = seed("buy milk", "   ");

    useList.getState().loadDay(loaded);

    expect(texts()).toEqual(["buy milk"]);
  });

  it("drops a blank Item between Items", () => {
    const loaded = seed("one", "", "two");

    useList.getState().loadDay(loaded);

    expect(texts()).toEqual(["one", "two"]);
  });

  it("loads the empty state for a day of only blank Items", () => {
    useList.getState().loadDay(seed(" ", "\n"));

    const items = useList.getState().items;
    expect(items).toHaveLength(1);
    expect(items[0].text).toBe("");
  });

  it("keeps a day with no blank Item unchanged, with the same ids", () => {
    const loaded = seed("one", "two");

    useList.getState().loadDay(loaded);

    expect(useList.getState().items).toEqual(loaded);
    expect(useList.getState().items.map((item) => item.id)).toEqual(["item-0", "item-1"]);
  });
});

describe("resetOnShow", () => {
  it("puts the caret in a single empty Item", () => {
    seed("");

    useList.getState().resetOnShow();

    expect(useList.getState().focus).toEqual({ id: "item-0", offset: 0 });
  });

  it("leaves no caret when the list holds Items", () => {
    const [first] = seed("one", "two");
    useList.getState().focusItem(first.id, 2);

    useList.getState().resetOnShow();

    expect(useList.getState().focus).toBeNull();
  });
});

describe("undo and redo", () => {
  it("takes back a burst of typing as one step and returns the caret", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "b", 0, 1);
    useList.getState().setText(item.id, "bu", 1, 2);
    useList.getState().setText(item.id, "buy", 2, 3);
    useList.getState().undo();

    expect(texts()).toEqual([""]);
    expect(useList.getState().focus).toEqual({ id: item.id, offset: 0 });
  });

  it("puts the typing back on redo", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "buy", 0, 3);
    useList.getState().undo();
    useList.getState().redo();

    expect(texts()).toEqual(["buy"]);
  });

  it("restores the caret after redo", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "a", 0, 1);
    useList.getState().undo();
    useList.getState().redo();

    expect(useList.getState().focus).toEqual({ id: item.id, offset: 1 });
  });

  it("starts a new step after a 500 ms pause", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "one", 0, 3);
    pause();
    useList.getState().setText(item.id, "one two", 3, 7);

    useList.getState().undo();
    expect(texts()).toEqual(["one"]);
    useList.getState().undo();
    expect(texts()).toEqual([""]);
  });

  it("records a split as its own step and ends the burst", () => {
    const [item] = seed("ab");

    useList.getState().setText(item.id, "abc", 2, 3);
    useList.getState().split(item.id, 3);

    useList.getState().undo();
    expect(texts()).toEqual(["abc"]);
    useList.getState().undo();
    expect(texts()).toEqual(["ab"]);
  });

  it("ends a typing burst on show", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "a", 0, 1);
    useList.getState().resetOnShow();
    useList.getState().setText(item.id, "ab", 1, 2);

    useList.getState().undo();
    expect(texts()).toEqual(["a"]);
  });

  it("takes back a delete and puts the caret back in the Item", () => {
    const [, second] = seed("one", "two");

    useList.getState().remove(second.id, 2);
    expect(texts()).toEqual(["one"]);

    useList.getState().undo();

    expect(texts()).toEqual(["one", "two"]);
    expect(useList.getState().focus).toEqual({ id: second.id, offset: 2 });
  });

  it("takes back a merge and puts the caret at the join", () => {
    const [, second] = seed("reply to ", "Sarah");

    useList.getState().mergeIntoPrevious(second.id);
    expect(texts()).toEqual(["reply to Sarah"]);

    useList.getState().undo();

    expect(texts()).toEqual(["reply to ", "Sarah"]);
    expect(useList.getState().focus).toEqual({ id: second.id, offset: 0 });
  });

  it("takes back a multi-line paste as one step", () => {
    const [item] = seed("a");

    useList.getState().paste(item.id, "one\ntwo\nthree", 1, 1);
    expect(texts()).toEqual(["aone", "two", "three"]);

    useList.getState().undo();

    expect(texts()).toEqual(["a"]);
  });

  it("takes back a check and restores the caret", () => {
    const [item] = seed("buy milk");

    useList.getState().toggle(item.id, 4);
    expect(useList.getState().items[0].done).toBe(true);

    useList.getState().undo();

    expect(useList.getState().items[0].done).toBe(false);
    expect(useList.getState().focus).toEqual({ id: item.id, offset: 4 });
  });

  it("keeps the caret in another Item when toggling", () => {
    const [first, second] = seed("one", "two");
    useList.getState().noteCaret(first.id, 1);

    useList.getState().toggle(second.id);
    useList.getState().undo();

    expect(useList.getState().focus).toEqual({ id: first.id, offset: 1 });
  });

  it("restores where the caret was moved before undo when redoing", () => {
    const [item] = seed("");
    useList.getState().setText(item.id, "ab", 0, 2);
    useList.getState().noteCaret(item.id, 1);

    useList.getState().undo();
    useList.getState().redo();

    expect(useList.getState().focus).toEqual({ id: item.id, offset: 1 });
  });

  it("keeps the last caret for redo after a same-day reopen", () => {
    const [item] = seed("");
    useList.getState().setText(item.id, "buy", 0, 3);
    useList.getState().loadDay(useList.getState().items, currentDay);
    useList.getState().resetOnShow();

    useList.getState().undo();
    useList.getState().redo();

    expect(useList.getState().focus).toEqual({ id: item.id, offset: 3 });
  });

  it("puts the caret at the end of the last Item when the snapshot's Item is gone", () => {
    const [item] = seed("one");
    useList.getState().focusItem("missing", 5);

    useList.getState().toggle(item.id);
    useList.getState().undo();

    expect(useList.getState().focus).toEqual({ id: item.id, offset: 3 });
  });

  it("clears the redo stack when a new action records", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "a", 0, 1);
    useList.getState().undo();
    useList.getState().setText(item.id, "b", 0, 1);
    useList.getState().redo();

    expect(texts()).toEqual(["b"]);
  });

  it("keeps 100 steps and drops the oldest", () => {
    const [item] = seed("x");
    for (let n = 0; n < 101; n++) useList.getState().toggle(item.id, 0);

    for (let n = 0; n < 100; n++) useList.getState().undo();
    expect(useList.getState().items[0].done).toBe(true);

    useList.getState().undo();
    expect(useList.getState().items[0].done).toBe(true);
  });
});

describe("move", () => {
  it("swaps with the neighbour and keeps the caret in the Item", () => {
    const [, second] = seed("one", "two");

    useList.getState().move(second.id, -1, 2);

    expect(texts()).toEqual(["two", "one"]);
    expect(useList.getState().items[0].id).toBe(second.id);
    expect(useList.getState().focus).toEqual({ id: second.id, offset: 2 });
  });

  it("takes back a move", () => {
    const [, second] = seed("one", "two");

    useList.getState().move(second.id, -1, 2);
    useList.getState().undo();

    expect(texts()).toEqual(["one", "two"]);
  });

  it("does nothing and records nothing at the edges", () => {
    const [first, second] = seed("one", "two");

    useList.getState().move(first.id, -1, 0);
    useList.getState().move(second.id, 1, 3);
    expect(texts()).toEqual(["one", "two"]);

    useList.getState().undo();
    expect(texts()).toEqual(["one", "two"]);
  });
});

describe("day boundary", () => {
  it("keeps the stacks across a same-day reload", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "kept", 0, 4);
    useList.getState().loadDay(useList.getState().items, currentDay);
    useList.getState().undo();

    expect(texts()).toEqual([""]);
  });

  it("clears the stacks when the logical day changes", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "gone", 0, 4);
    useList.getState().loadDay([], "another-day");
    useList.getState().undo();

    expect(texts()).toEqual([""]);
  });

  it("clears the stacks when the load has no day key", () => {
    const [item] = seed("");

    useList.getState().setText(item.id, "gone", 0, 4);
    useList.getState().loadDay(useList.getState().items);
    useList.getState().undo();

    expect(texts()).toEqual(["gone"]);
  });
});

describe("priority ordering on load", () => {
  it("sorts None, High, Medium, Low, unchecked before checked, stable inside equal states and drops blanks", () => {
    const loaded = seedWith([
      ["low", 1],
      ["high", 3],
      ["none", 0],
      ["medium done", 2, true],
      ["medium", 2],
      ["high done", 3, true],
      ["   ", 3],
      ["high second", 3],
    ]);

    useList.getState().loadDay(loaded);

    expect(texts()).toEqual([
      "none",
      "high",
      "high second",
      "high done",
      "medium",
      "medium done",
      "low",
    ]);
  });

  it("puts unchecked before checked inside one Priority even when the file is reversed", () => {
    const loaded = seedWith([
      ["done", 2, true],
      ["open", 2],
    ]);

    useList.getState().loadDay(loaded);

    expect(texts()).toEqual(["open", "done"]);
  });
});

describe("priority toggle landing", () => {
  it("puts a checked Item at the top of its group's checked part and keeps its Priority", () => {
    const [a, , c] = seedWith([
      ["a", 3],
      ["b", 3],
      ["c", 3, true],
      ["d", 2],
    ]);

    useList.getState().toggle(a.id, 1);

    expect(texts()).toEqual(["b", "a", "c", "d"]);
    expect(priorities()).toEqual([3, 3, 3, 2]);
    expect(useList.getState().items[1].done).toBe(true);

    useList.getState().undo();
    expect(texts()).toEqual(["a", "b", "c", "d"]);
    expect(useList.getState().items[0].done).toBe(false);
    expect(useList.getState().focus).toEqual({ id: a.id, offset: 1 });
    expect(c.done).toBe(true);
  });

  it("returns an unchecked Item to the bottom of its group's unchecked part", () => {
    const [, , c] = seedWith([
      ["a", 3],
      ["b", 3, true],
      ["c", 3, true],
      ["d", 2],
    ]);

    useList.getState().toggle(c.id, 0);

    expect(texts()).toEqual(["a", "c", "b", "d"]);
    expect(priorities()).toEqual([3, 3, 3, 2]);
    expect(useList.getState().items[1].done).toBe(false);
  });

  it("puts a checked None Item at the top of the None group's checked part", () => {
    const [a] = seedWith([
      ["a", 0],
      ["b", 0],
      ["c", 0, true],
    ]);

    useList.getState().toggle(a.id, 0);

    expect(texts()).toEqual(["b", "a", "c"]);
  });
});

describe("priority cycle", () => {
  it("cycles None, Low, Medium, High, None and each cycle is one undo step", () => {
    const [item] = seedWith([["a", 0]]);

    for (const expected of [1, 2, 3, 0]) {
      useList.getState().cyclePriority(item.id);
      expect(priorities()).toEqual([expected]);
    }

    for (const expected of [3, 2, 1, 0]) {
      useList.getState().undo();
      expect(priorities()).toEqual([expected]);
    }
  });

  it("lands at the bottom of the matching part of its new group and keeps the caret", () => {
    const [none] = seedWith([
      ["none", 0],
      ["high", 3],
      ["medium", 2],
      ["medium done", 2, true],
      ["low", 1],
    ]);

    useList.getState().cyclePriority(none.id, 2);

    expect(texts()).toEqual(["high", "medium", "medium done", "low", "none"]);
    expect(priorities()).toEqual([3, 2, 2, 1, 1]);
    expect(useList.getState().focus).toBeNull();

    useList.getState().undo();
    expect(texts()).toEqual(["none", "high", "medium", "medium done", "low"]);
    expect(priorities()).toEqual([0, 3, 2, 2, 1]);
    expect(useList.getState().focus).toEqual({ id: none.id, offset: 2 });
  });

  it("lands a checked Item at the top of its new group's checked part", () => {
    const items = seedWith([
      ["high", 3],
      ["high done", 3, true],
      ["medium done", 2, true],
    ]);
    const checked = items[2];

    useList.getState().cyclePriority(checked.id, 0);

    expect(texts()).toEqual(["high", "medium done", "high done"]);
    expect(priorities()).toEqual([3, 3, 3]);
    expect(useList.getState().items[1].done).toBe(true);
  });

  it("ignores a blank or missing Item and records no undo step", () => {
    const loaded = seedWith([
      ["", 0],
      ["  ", 2],
      ["keep", 1],
    ]);

    useList.getState().cyclePriority(loaded[0].id, 0);
    useList.getState().cyclePriority(loaded[1].id, 0);
    useList.getState().cyclePriority("missing", 0);
    useList.getState().undo();

    expect(texts()).toEqual(["", "  ", "keep"]);
    expect(priorities()).toEqual([0, 2, 1]);
  });

  it("ends a typing burst and undoes as its own step", () => {
    const [item] = seedWith([["a", 0]]);

    useList.getState().setText(item.id, "ab", 0, 2);
    useList.getState().cyclePriority(item.id, 2);
    useList.getState().undo();

    expect(texts()).toEqual(["ab"]);
    expect(priorities()).toEqual([0]);

    useList.getState().undo();
    expect(texts()).toEqual(["a"]);
  });
});

describe("split and paste landing", () => {
  it("splits an unchecked Item directly below with the same Priority", () => {
    seedWith([
      ["high", 3],
      ["xy", 2],
      ["tail", 0],
    ]);
    const source = useList.getState().items[1];

    useList.getState().split(source.id, 1);

    const state = useList.getState();
    expect(texts()).toEqual(["high", "x", "y", "tail"]);
    expect(priorities()).toEqual([3, 2, 2, 0]);
    expect(state.items[2].done).toBe(false);
    expect(state.focus).toEqual({ id: state.items[2].id, offset: 0 });
  });

  it("lands a new Item from a checked source at the bottom of the unchecked part", () => {
    const [, , source] = seedWith([
      ["high", 3],
      ["open", 2],
      ["xy", 2, true],
      ["done", 2, true],
      ["tail", 0],
    ]);

    useList.getState().split(source.id, 1);

    const state = useList.getState();
    expect(texts()).toEqual(["high", "open", "y", "x", "done", "tail"]);
    expect(priorities()).toEqual([3, 2, 2, 2, 2, 0]);
    expect(state.items[1].done).toBe(false);
    expect(state.items[2].done).toBe(false);
    expect(state.items[3].done).toBe(true);
    expect(state.items[2].priority).toBe(2);
    expect(state.focus).toEqual({ id: state.items[2].id, offset: 0 });
  });

  it("puts a checked source's new Item at the start of the group when no unchecked part exists", () => {
    const [source] = seedWith([
      ["xy", 2, true],
      ["done", 2, true],
    ]);

    useList.getState().split(source.id, 1);

    expect(texts()).toEqual(["y", "x", "done"]);
    expect(useList.getState().items[0].done).toBe(false);
    expect(useList.getState().items[1].done).toBe(true);
  });

  it("inherits Priority and lands by the same rule for multi-line paste", () => {
    const [, , source] = seedWith([
      ["high", 3],
      ["open", 2],
      ["ab", 2, true],
      ["done", 2, true],
      ["tail", 0],
    ]);

    useList.getState().paste(source.id, "one\ntwo", 1, 1);

    const state = useList.getState();
    expect(texts()).toEqual(["high", "open", "twob", "aone", "done", "tail"]);
    expect(priorities()).toEqual([3, 2, 2, 2, 2, 0]);
    expect(state.items[2].done).toBe(false);
    expect(state.items[3].done).toBe(true);
    expect(state.focus).toEqual({ id: state.items[2].id, offset: 3 });
  });

  it("inserts pasted lines directly below an unchecked source with the same Priority", () => {
    const [, source] = seedWith([
      ["high", 3],
      ["ab", 2],
      ["tail", 0],
    ]);

    useList.getState().paste(source.id, "one\ntwo", 1, 1);

    expect(texts()).toEqual(["high", "aone", "twob", "tail"]);
    expect(priorities()).toEqual([3, 2, 2, 0]);
    expect(useList.getState().items[1].done).toBe(false);
    expect(useList.getState().items[2].done).toBe(false);
  });
});

describe("priority move", () => {
  it("swaps within a section and keeps both Priorities", () => {
    const [, second] = seedWith([
      ["one", 2],
      ["two", 2],
    ]);

    useList.getState().move(second.id, -1, 2);

    expect(texts()).toEqual(["two", "one"]);
    expect(priorities()).toEqual([2, 2]);
    expect(useList.getState().focus).toEqual({ id: second.id, offset: 2 });

    useList.getState().undo();
    expect(texts()).toEqual(["one", "two"]);
  });

  it("adopts the neighbour's Priority across a group edge while the neighbour keeps its own", () => {
    const [, medium] = seedWith([
      ["high", 3],
      ["medium", 2],
      ["low", 1],
    ]);

    useList.getState().move(medium.id, -1, 3);

    expect(texts()).toEqual(["medium", "high", "low"]);
    expect(priorities()).toEqual([3, 3, 1]);
    expect(useList.getState().items[0].id).toBe(medium.id);
    expect(useList.getState().focus).toEqual({ id: medium.id, offset: 3 });

    useList.getState().undo();
    expect(texts()).toEqual(["high", "medium", "low"]);
    expect(priorities()).toEqual([3, 2, 1]);

    useList.getState().redo();
    expect(priorities()).toEqual([3, 3, 1]);
  });

  it("does nothing across the checked unchecked boundary when no next group exists", () => {
    const [open, done] = seedWith([
      ["open", 2],
      ["done", 2, true],
    ]);

    useList.getState().move(open.id, 1, 0);
    useList.getState().move(done.id, -1, 0);

    expect(texts()).toEqual(["open", "done"]);
    expect(useList.getState().items.map((item) => item.done)).toEqual([false, true]);
    useList.getState().undo();
    expect(texts()).toEqual(["open", "done"]);
  });

  it("moves an unchecked Item down past its checked part into the next group", () => {
    const [, open, done] = seedWith([
      ["a", 3],
      ["b", 3],
      ["c", 3, true],
      ["d", 2],
      ["e", 2],
    ]);

    useList.getState().move(open.id, 1, 1);

    expect(texts()).toEqual(["a", "c", "b", "d", "e"]);
    expect(priorities()).toEqual([3, 3, 2, 2, 2]);
    expect(useList.getState().items.map((item) => item.done)).toEqual([
      false,
      true,
      false,
      false,
      false,
    ]);
    expect(useList.getState().focus).toEqual({ id: open.id, offset: 1 });
    expect(done.done).toBe(true);

    useList.getState().undo();
    expect(texts()).toEqual(["a", "b", "c", "d", "e"]);
    expect(priorities()).toEqual([3, 3, 3, 2, 2]);
  });

  it("moves a checked Item up past its unchecked part into the previous group", () => {
    const [medium, , done] = seedWith([
      ["m", 2],
      ["l1", 1],
      ["l2", 1, true],
    ]);

    useList.getState().move(done.id, -1, 0);

    expect(texts()).toEqual(["m", "l2", "l1"]);
    expect(priorities()).toEqual([2, 2, 1]);
    expect(useList.getState().items.map((item) => item.done)).toEqual([false, true, false]);
    expect(medium.done).toBe(false);
  });

  it("ignores a group-edge move that would put checked above unchecked", () => {
    const [high] = seedWith([
      ["high", 3],
      ["medium done", 2, true],
    ]);

    useList.getState().move(high.id, 1, 0);

    expect(texts()).toEqual(["high", "medium done"]);
    expect(priorities()).toEqual([3, 2]);
    expect(useList.getState().items[0].done).toBe(false);
    useList.getState().undo();
    expect(texts()).toEqual(["high", "medium done"]);
  });

  it("glides on reorder and snaps on undo and redo", () => {
    const [high] = seedWith([
      ["high", 3],
      ["low", 1],
    ]);

    useList.getState().cyclePriority(high.id, 0);
    expect(useList.getState().instant).toBe(false);

    useList.getState().undo();
    expect(useList.getState().instant).toBe(true);

    useList.getState().redo();
    expect(useList.getState().instant).toBe(true);
  });
});
