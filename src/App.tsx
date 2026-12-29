import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { parseDay } from "./bridge";
import { caretLine } from "./caret";
import { matchesBinding } from "./keybindings";
import { EASE, LIST_EXIT, LIST_MOVE } from "./motion";
import { type Item, type Priority, useList } from "./store";

const DEFAULT_CHECK_BINDING = "Ctrl+.";
const DEFAULT_MOVE_UP = "Alt+Up";
const DEFAULT_MOVE_DOWN = "Alt+Down";
const DEFAULT_CYCLE_PRIORITY = "Alt+P";
const CLICK_DEBOUNCE_MS = 400;
/** Preview-only live switching; removed before sign-off. */
const PRIORITY_THEMES = ["classic", "aurora", "twilight", "ember"];
const PRIORITY_CIRCLES = ["flat", "satin", "coin", "coin-muted", "coin-dark"];
const DOUBLE_CLICK_MS = 500;
const DOUBLE_CLICK_PX = 8;
/** In the right 40% of the Item width, a click checks; the rest edits. */
const EMPTY_ZONE = 0.4;
const PRIORITY_NAMES: Record<Priority, string> = {
  0: "None",
  1: "Low",
  2: "Medium",
  3: "High",
};

const nextInCycle = (values: string[], current: string) =>
  values[(values.indexOf(current) + 1) % values.length];
const previewLabel = (value: string) =>
  value.replace(/-/g, " ").replace(/\b\w/g, (letter) => letter.toUpperCase());

type Keybindings = {
  toggle_done: string;
  move_up: string;
  move_down: string;
  cycle_priority: string;
};
type Ui = {
  spellcheck: boolean;
  priority_theme: string;
  priority_circle: string;
  right_zone_check: boolean;
};
type WindowLook = { tint: string; tint_opacity: number; acrylic: boolean };

export default function App() {
  const reduce = useReducedMotion();
  const items = useList((state) => state.items);
  const instant = useList((state) => state.instant);
  const [showId, setShowId] = useState(0);
  const [hydrated, setHydrated] = useState(false);
  const [scrolling, setScrolling] = useState(false);
  const [checkBinding, setCheckBinding] = useState(DEFAULT_CHECK_BINDING);
  const [moveUp, setMoveUp] = useState(DEFAULT_MOVE_UP);
  const [moveDown, setMoveDown] = useState(DEFAULT_MOVE_DOWN);
  const [cyclePriorityKey, setCyclePriorityKey] = useState(DEFAULT_CYCLE_PRIORITY);
  const [spellcheck, setSpellcheck] = useState(false);
  const [priorityTheme, setPriorityTheme] = useState("classic");
  const [priorityCircle, setPriorityCircle] = useState("flat");
  const [rightZoneCheck, setRightZoneCheck] = useState(false);
  const scrollRef = useRef<HTMLElement>(null);
  const thumbRef = useRef<HTMLDivElement>(null);
  const hideTimer = useRef<number | undefined>(undefined);
  const swapping = useRef(false);

  // The native bar is hidden; this 5px thumb appears only while the list moves.
  const showScrollbar = () => {
    const el = scrollRef.current;
    const thumb = thumbRef.current;
    if (!el || !thumb) return;
    const track = el.clientHeight - 8;
    if (el.scrollHeight <= el.clientHeight) return;
    const height = Math.max(28, (track * track) / el.scrollHeight);
    const top = (el.scrollTop / (el.scrollHeight - el.clientHeight)) * (track - height);
    thumb.style.height = `${height}px`;
    thumb.style.transform = `translateY(${top}px)`;
    setScrolling(true);
    window.clearTimeout(hideTimer.current);
    hideTimer.current = window.setTimeout(() => setScrolling(false), 700);
  };

  useEffect(() => () => window.clearTimeout(hideTimer.current), []);

  // Rust owns the config; this reads the screen settings once, like the rest of it.
  useEffect(() => {
    invoke<Keybindings>("get_keybindings")
      .then((keys) => {
        setCheckBinding(keys.toggle_done);
        setMoveUp(keys.move_up);
        setMoveDown(keys.move_down);
        setCyclePriorityKey(keys.cycle_priority);
      })
      .catch(() => {});
    invoke<Ui>("get_ui")
      .then((ui) => {
        setSpellcheck(ui.spellcheck);
        setPriorityTheme(ui.priority_theme);
        setPriorityCircle(ui.priority_circle);
        setRightZoneCheck(ui.right_zone_check);
      })
      .catch(() => {});
    // Acrylic is the default look only once Rust reports it applied; otherwise solid.
    invoke<WindowLook>("get_window_look")
      .then((look) => {
        const html = document.documentElement;
        html.style.setProperty("--tint", look.tint);
        html.style.setProperty("--tint-opacity", String(look.tint_opacity));
        html.dataset.acrylic = look.acrylic ? "true" : "false";
      })
      .catch(() => {
        document.documentElement.dataset.acrylic = "false";
      });
  }, []);

  // Priority and pointer settings are data attributes on the window root.
  useEffect(() => {
    const html = document.documentElement;
    html.dataset.priorityTheme = priorityTheme;
    html.dataset.priorityCircle = priorityCircle;
    html.dataset.rightZoneCheck = String(rightZoneCheck);
  }, [priorityTheme, priorityCircle, rightZoneCheck]);

  useEffect(() => {
    let alive = true;

    // Rust owns the press timestamp; this only says a frame was painted. Cold mode has no
    // listener yet when the show starts, so the first mount reports too.
    const report = () =>
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          if (alive) invoke("painted").catch(() => {});
        }),
      );

    // Rust owns the day; this swaps in whatever it loaded, and a bad answer opens the empty
    // state. Nothing is saved while the answer is in flight: the store still holds the last
    // list, and a save from that gap would land it on the day Rust has already swapped in.
    // `epoch` drops an older answer when two shows overlap.
    let epoch = 0;
    const hydrate = () => {
      const mine = ++epoch;
      swapping.current = true;
      return invoke("get_today")
        .then(parseDay)
        .catch((error) => {
          console.error("get_today failed", error);
          return null;
        })
        .then((day) => {
          if (!alive || mine !== epoch) return;
          // A load is not an edit, so the save subscription below ignores it.
          useList.getState().loadDay(day ? day.items : [], day?.day);
          swapping.current = false;
          useList.getState().resetOnShow();
          setHydrated(true);
        });
    };

    report();
    hydrate();
    const unlisten = listen("window-shown", () => {
      // A hidden window keeps its DOM focus; PRD §5.2 says an open list has no caret.
      if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
      setShowId((n) => n + 1);
      // Nothing from the last open may be painted while the day is re-read.
      setHydrated(false);
      report();
      hydrate();
    });

    return () => {
      alive = false;
      unlisten.then((stop) => stop());
    };
  }, []);

  // Rust debounces and stamps the day; every real edit sends the whole list.
  useEffect(
    () =>
      useList.subscribe((state, previous) => {
        if (swapping.current || state.items === previous.items) return;
        invoke("save_day", { items: state.items }).catch(() => {});
      }),
    [],
  );

  // Undo, redo, Escape, Ctrl+Q, and a keystroke with no caret starts editing the last Item.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.isComposing) return;
      if (event.ctrlKey && event.key.toLowerCase() === "q") {
        event.preventDefault();
        invoke("quit");
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        invoke("hide_window");
        return;
      }
      // Preview branch: cycle Priority theme and circle style live without saving config.
      if (matchesBinding(event, "Ctrl+Alt+T")) {
        event.preventDefault();
        setPriorityTheme((current) => nextInCycle(PRIORITY_THEMES, current));
        return;
      }
      if (matchesBinding(event, "Ctrl+Alt+C")) {
        event.preventDefault();
        setPriorityCircle((current) => nextInCycle(PRIORITY_CIRCLES, current));
        return;
      }
      // The day is still loading: an edit or undo would land on the old list and be lost.
      if (swapping.current) return;
      // Undo and redo are fixed, and work with or without a caret (PRD §5.1).
      if (matchesBinding(event, "Ctrl+Z")) {
        event.preventDefault();
        useList.getState().undo();
        return;
      }
      if (matchesBinding(event, "Ctrl+Shift+Z") || matchesBinding(event, "Ctrl+Y")) {
        event.preventDefault();
        useList.getState().redo();
        return;
      }
      if (document.activeElement instanceof HTMLTextAreaElement) return;
      // The checkbox is a button: Space and Enter activate it, so they must not start editing.
      if (
        document.activeElement instanceof HTMLButtonElement &&
        (event.key === " " || event.key === "Enter")
      ) {
        return;
      }

      const list = useList.getState();
      const last = list.items[list.items.length - 1];

      if (event.key === "Enter") {
        event.preventDefault();
        list.focusItem(last.id, last.text.length);
        return;
      }
      if (event.key.length === 1 && !event.ctrlKey && !event.altKey && !event.metaKey) {
        event.preventDefault();
        list.insertText(last.id, event.key, last.text.length, last.text.length);
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // With no caret, a paste appends to the last Item, the same rule as typing (PRD §5.1).
  useEffect(() => {
    const onPaste = (event: ClipboardEvent) => {
      if (swapping.current) {
        event.preventDefault();
        return;
      }
      if (document.activeElement instanceof HTMLTextAreaElement) return;
      const pasted = event.clipboardData?.getData("text/plain");
      if (!pasted) return;
      event.preventDefault();
      const list = useList.getState();
      const last = list.items[list.items.length - 1];
      list.paste(last.id, pasted, last.text.length, last.text.length);
    };

    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, []);

  // Load both faces up front so the first paint never shows a fallback.
  useEffect(() => {
    document.fonts.load('16px "Instrument Sans"').catch(() => {});
    document.fonts.load('20px "Instrument Serif"').catch(() => {});
  }, []);

  return (
    <>
      <motion.main
        key={showId}
        ref={scrollRef}
        className="dot-scroll"
        onScroll={showScrollbar}
        initial={reduce ? false : { opacity: 0, y: 6 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: reduce ? 0 : 0.16, ease: EASE }}
      >
        <h1 className="dot-heading">Today</h1>
        <div className="dot-list">
          {hydrated && (
            <AnimatePresence mode="popLayout" initial={false} custom={instant || reduce === true}>
              {items.map((item, index) => {
                const groupStart = index === 0 || items[index - 1].priority !== item.priority;
                const groupEnd =
                  index === items.length - 1 || items[index + 1].priority !== item.priority;
                return (
                  <Row
                    key={item.id}
                    item={item}
                    checkBinding={checkBinding}
                    moveUp={moveUp}
                    moveDown={moveDown}
                    cycleBinding={cyclePriorityKey}
                    spellcheck={spellcheck}
                    rightZoneCheck={rightZoneCheck}
                    reduce={reduce}
                    instant={instant}
                    groupStart={groupStart}
                    groupEnd={groupEnd}
                    gapBefore={groupStart && index > 0}
                  />
                );
              })}
            </AnimatePresence>
          )}
        </div>
      </motion.main>
      <motion.div
        ref={thumbRef}
        className="dot-scrollbar"
        animate={{ opacity: scrolling ? 1 : 0 }}
        transition={{ duration: 0.2, ease: "easeOut" }}
      />
      <div className="dot-preview-status" aria-live="polite">
        Theme: {previewLabel(priorityTheme)} · Circle: {previewLabel(priorityCircle)}
      </div>
    </>
  );
}

function Row({
  item,
  checkBinding,
  moveUp,
  moveDown,
  cycleBinding,
  spellcheck,
  rightZoneCheck,
  reduce,
  instant,
  groupStart,
  groupEnd,
  gapBefore,
}: {
  item: Item;
  checkBinding: string;
  moveUp: string;
  moveDown: string;
  cycleBinding: string;
  spellcheck: boolean;
  rightZoneCheck: boolean;
  reduce: boolean | null;
  instant: boolean;
  groupStart: boolean;
  groupEnd: boolean;
  gapBefore: boolean;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const checkRef = useRef<HTMLButtonElement>(null);
  const lastClick = useRef(-Infinity);
  const caret = useRef(0);
  const restoreFocus = useRef<(() => void) | null>(null);
  const circleClick = useRef<{ at: number; x: number; y: number } | null>(null);
  const blockClick = useRef(0);
  const focus = useList((state) => state.focus);

  // A row move blurs its focused control; put focus and the selection back after the DOM moves.
  useLayoutEffect(() => {
    const restore = restoreFocus.current;
    if (!restore) return;
    restoreFocus.current = null;
    restore();
  });

  const keepFocus = useCallback(() => {
    const el = ref.current;
    const check = checkRef.current;
    const active = document.activeElement;
    if (active === el && el) {
      const start = el.selectionStart;
      const end = el.selectionEnd;
      restoreFocus.current = () => {
        el.focus();
        el.setSelectionRange(start, end);
      };
    } else if (active === check && check) {
      restoreFocus.current = () => check.focus();
    }
  }, []);

  // The store asks for a caret; this puts it there, scrolls it into view and clears the ask.
  useEffect(() => {
    if (focus?.id !== item.id) return;
    const el = ref.current;
    if (!el) return;
    el.focus();
    el.setSelectionRange(focus.offset, focus.offset);
    el.scrollIntoView({ block: "nearest" });
    useList.getState().clearFocus();
  }, [focus, item.id]);

  // The whole Item height is the hit area: only the x position picks the zone.
  const zoneAt = (clientX: number, row: HTMLElement): "check" | "text" | "empty" => {
    const el = ref.current;
    if (!el) return "text";
    if (!rightZoneCheck) return "text";
    if (clientX < el.getBoundingClientRect().left) return "check";
    const box = row.getBoundingClientRect();
    return clientX >= box.right - box.width * EMPTY_ZONE ? "empty" : "text";
  };

  // A double click can land on another row after the first click moves this one.
  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      const last = circleClick.current;
      if (!last) return;
      const now = performance.now();
      const near = Math.hypot(event.clientX - last.x, event.clientY - last.y) <= DOUBLE_CLICK_PX;
      if (event.button !== 0 || now - last.at > DOUBLE_CLICK_MS || !near) {
        circleClick.current = null;
        blockClick.current = 0;
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      circleClick.current = { at: now, x: event.clientX, y: event.clientY };
      blockClick.current = now;
      keepFocus();
      const el = ref.current;
      const caret = el && document.activeElement === el ? el.selectionStart : undefined;
      useList.getState().cyclePriority(item.id, caret);
    };
    const onClick = (event: MouseEvent) => {
      if (!blockClick.current || performance.now() - blockClick.current > 1000) {
        blockClick.current = 0;
        return;
      }
      blockClick.current = 0;
      event.preventDefault();
      event.stopPropagation();
    };
    window.addEventListener("pointerdown", onPointerDown, true);
    window.addEventListener("click", onClick, true);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown, true);
      window.removeEventListener("click", onClick, true);
    };
  }, [item.id, keepFocus]);

  const onRowPointerDown = (event: React.PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    // The Priority button cycles through its own click handler and never moves focus.
    if ((event.target as Element).closest(".dot-priority")) {
      lastClick.current = -Infinity;
      return;
    }
    // The checkbox button toggles through its own click handler.
    if ((event.target as Element).closest(".dot-check")) {
      lastClick.current = -Infinity;
      return;
    }
    const el = ref.current;
    const zone = zoneAt(event.clientX, event.currentTarget);
    if (zone === "text") {
      lastClick.current = -Infinity;
      // A click inside the textarea keeps the native caret and selection.
      if (event.target === el) return;
      event.preventDefault();
      if (!el) return;
      el.focus({ preventScroll: true });
      el.setSelectionRange(el.value.length, el.value.length);
      return;
    }

    // The checkbox column and the empty part toggle without focusing the text.
    event.preventDefault();
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    if (zone === "empty") {
      // A quick double click on the empty part must not undo the check or enter edit mode.
      const now = performance.now();
      const rapid = now - lastClick.current <= CLICK_DEBOUNCE_MS;
      lastClick.current = now;
      if (rapid) return;
    } else {
      lastClick.current = -Infinity;
    }
    useList.getState().toggle(item.id);
  };

  const onRowPointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    if ((event.target as Element).closest(".dot-priority")) return;
    const zone = zoneAt(event.clientX, event.currentTarget);
    event.currentTarget.style.cursor =
      zone === "check" ? "pointer" : zone === "text" ? "text" : "default";
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.nativeEvent.isComposing) return;
    const el = event.currentTarget;
    const list = useList.getState();

    if (event.key === "Enter") {
      event.preventDefault();
      if (event.shiftKey) list.insertText(item.id, "\n", el.selectionStart, el.selectionEnd);
      else list.split(item.id, el.selectionStart, el.selectionEnd);
      return;
    }

    if (
      event.key === "Backspace" &&
      el.selectionStart === el.selectionEnd &&
      el.selectionStart === 0
    ) {
      event.preventDefault();
      if (item.text.trim() === "") list.remove(item.id, el.selectionStart);
      else list.mergeIntoPrevious(item.id);
      return;
    }

    if (
      (event.key === "ArrowUp" || event.key === "ArrowDown") &&
      !event.shiftKey &&
      !event.altKey &&
      !event.ctrlKey &&
      !event.metaKey
    ) {
      const direction = event.key === "ArrowUp" ? -1 : 1;
      // With a selection the browser collapses it; jumping Items there would be a surprise.
      if (el.selectionStart !== el.selectionEnd) return;
      const line = caretLine(el, el.selectionStart);
      if (direction === -1 ? !line.first : !line.last) return;

      event.preventDefault();
      const state = useList.getState();
      const at = state.items.findIndex((entry) => entry.id === item.id);
      const target = state.items[at + direction];
      if (target) state.focusItem(target.id, direction === -1 ? target.text.length : 0);
      return;
    }

    if (matchesBinding(event.nativeEvent, checkBinding)) {
      event.preventDefault();
      lastClick.current = -Infinity;
      if (item.text.trim() !== "") {
        keepFocus();
        list.toggle(item.id, el.selectionStart);
      }
      return;
    }

    if (matchesBinding(event.nativeEvent, moveUp)) {
      event.preventDefault();
      if (el.selectionStart === el.selectionEnd) list.move(item.id, -1, el.selectionStart);
      return;
    }
    if (matchesBinding(event.nativeEvent, moveDown)) {
      event.preventDefault();
      if (el.selectionStart === el.selectionEnd) list.move(item.id, 1, el.selectionStart);
      return;
    }

    if (matchesBinding(event.nativeEvent, cycleBinding)) {
      event.preventDefault();
      lastClick.current = -Infinity;
      if (item.text.trim() !== "") {
        keepFocus();
        list.cyclePriority(item.id, el.selectionStart);
      }
      return;
    }
  };

  const onPaste = (event: React.ClipboardEvent<HTMLTextAreaElement>) => {
    const pasted = event.clipboardData.getData("text/plain");
    if (!pasted) return;
    event.preventDefault();
    const el = event.currentTarget;
    useList.getState().paste(item.id, pasted, el.selectionStart, el.selectionEnd);
  };

  return (
    <motion.div
      layout={reduce ? false : "position"}
      initial={false}
      variants={LIST_EXIT}
      exit="exit"
      transition={{ layout: { duration: reduce || instant ? 0 : LIST_MOVE, ease: EASE } }}
      className={`dot-item${gapBefore ? " dot-item-gap" : ""}`}
      data-checked={item.done}
      data-priority={item.priority}
      data-group-start={groupStart}
      data-group-end={groupEnd}
      onPointerDown={onRowPointerDown}
      onPointerMove={onRowPointerMove}
    >
      {/* biome-ignore lint/a11y/useSemanticElements: the box holds the design's SVG check mark; role + aria-checked keep it a checkbox */}
      <button
        ref={checkRef}
        type="button"
        role="checkbox"
        aria-checked={item.done}
        aria-label={item.done ? "Uncheck item" : "Check item"}
        tabIndex={-1}
        className="dot-check"
        onClick={() => {
          lastClick.current = -Infinity;
          if (item.text.trim() !== "") {
            keepFocus();
            useList.getState().toggle(item.id);
          }
        }}
      >
        <CheckMark />
      </button>
      <textarea
        ref={ref}
        className="dot-text"
        rows={1}
        spellCheck={spellcheck}
        aria-label={item.done ? "Completed item text" : "Item text"}
        value={item.text}
        onBeforeInput={(event) => {
          caret.current = event.currentTarget.selectionStart;
        }}
        onChange={(event) =>
          useList
            .getState()
            .setText(item.id, event.target.value, caret.current, event.target.selectionStart)
        }
        onKeyDown={onKeyDown}
        onSelect={(event) =>
          useList.getState().noteCaret(item.id, event.currentTarget.selectionStart)
        }
        onPaste={onPaste}
      />
      {item.text.trim() !== "" && (
        <button
          type="button"
          tabIndex={-1}
          className="dot-priority"
          data-priority={item.priority}
          aria-label={`Priority: ${PRIORITY_NAMES[item.priority]}`}
          onPointerDown={(event) => event.stopPropagation()}
          onMouseDown={(event) => event.preventDefault()}
          onClick={(event) => {
            lastClick.current = -Infinity;
            const el = ref.current;
            const caret = el && document.activeElement === el ? el.selectionStart : undefined;
            keepFocus();
            useList.getState().cyclePriority(item.id, caret);
            circleClick.current = {
              at: performance.now(),
              x: event.clientX,
              y: event.clientY,
            };
          }}
        >
          <span className="dot-priority-dot" />
        </button>
      )}
    </motion.div>
  );
}

function CheckMark() {
  return (
    <svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden="true">
      <path
        d="M2 5.25 4.25 7.5 8 3"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
