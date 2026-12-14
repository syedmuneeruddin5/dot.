import { beforeEach, describe, expect, it } from "vitest";
import { type Item, useList } from "./store";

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

const texts = () => useList.getState().items.map((item) => item.text);

beforeEach(() => {
  seed("");
});

describe("split", () => {
  it("splits at the caret and puts the caret at the start of the new Item", () => {
    const [first] = seed("reply to Sarah");

    useList.getState().split(first.id, 6);

    const state = useList.getState();
    expect(texts()).toEqual(["reply ", "to Sarah"]);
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
