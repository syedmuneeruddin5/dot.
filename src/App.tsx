import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { motion, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { parseDay } from "./bridge";
import { caretLine } from "./caret";
import { matchesBinding } from "./keybindings";
import { type Item, useList } from "./store";

const EASE: [number, number, number, number] = [0.22, 1, 0.36, 1];
const DEFAULT_CHECK_BINDING = "Ctrl+.";

type Keybindings = { toggle_done: string };
type Ui = { spellcheck: boolean };

export default function App() {
  const reduce = useReducedMotion();
  const items = useList((state) => state.items);
  const [showId, setShowId] = useState(0);
  const [hydrated, setHydrated] = useState(false);
  const [scrolling, setScrolling] = useState(false);
  const [checkBinding, setCheckBinding] = useState(DEFAULT_CHECK_BINDING);
  const [spellcheck, setSpellcheck] = useState(false);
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
      .then((keys) => setCheckBinding(keys.toggle_done))
      .catch(() => {});
    invoke<Ui>("get_ui")
      .then((ui) => setSpellcheck(ui.spellcheck))
      .catch(() => {});
  }, []);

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

    // Rust owns the day; this swaps in whatever it loaded, and a bad answer opens the empty state.
    const hydrate = () =>
      invoke("get_today")
        .then(parseDay)
        .catch((error) => {
          console.error("get_today failed", error);
          return null;
        })
        .then((day) => {
          if (!alive) return;
          // A load is not an edit, so the save subscription below ignores it.
          swapping.current = true;
          useList.getState().loadDay(day ? day.items : []);
          swapping.current = false;
          useList.getState().resetOnShow();
          setHydrated(true);
        });

    report();
    hydrate();
    const unlisten = listen("window-shown", () => {
      // A hidden window keeps its DOM focus; PRD §5.2 says an open list has no caret.
      if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
      setShowId((n) => n + 1);
      // Nothing from the last open may be painted or edited while the day is re-read; a save
      // from that gap would land yesterday's Items on the day Rust has already swapped in.
      setHydrated(false);
      swapping.current = true;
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

  // Escape hides, Ctrl+Q quits, and a keystroke with no caret starts editing the last Item.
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
      if (document.activeElement instanceof HTMLTextAreaElement) return;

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
          {hydrated &&
            items.map((item) => (
              <Row key={item.id} item={item} checkBinding={checkBinding} spellcheck={spellcheck} />
            ))}
        </div>
      </motion.main>
      <motion.div
        ref={thumbRef}
        className="dot-scrollbar"
        animate={{ opacity: scrolling ? 1 : 0 }}
        transition={{ duration: 0.2, ease: "easeOut" }}
      />
    </>
  );
}

function Row({
  item,
  checkBinding,
  spellcheck,
}: {
  item: Item;
  checkBinding: string;
  spellcheck: boolean;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const focus = useList((state) => state.focus);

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

  const onKeyDown = (event: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.nativeEvent.isComposing) return;
    const el = event.currentTarget;
    const list = useList.getState();

    if (event.key === "Enter") {
      event.preventDefault();
      if (event.shiftKey) list.insertText(item.id, "\n", el.selectionStart, el.selectionEnd);
      else list.split(item.id, el.selectionStart);
      return;
    }

    if (
      event.key === "Backspace" &&
      el.selectionStart === el.selectionEnd &&
      el.selectionStart === 0
    ) {
      event.preventDefault();
      if (item.text === "") list.remove(item.id);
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
      list.toggle(item.id);
      return;
    }

    // Undo arrives in Phase 6; native textarea undo would fight the store (ADR 0002).
    if ((event.ctrlKey || event.metaKey) && ["z", "y"].includes(event.key.toLowerCase())) {
      event.preventDefault();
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
    <div className="dot-item" data-checked={item.done}>
      {/* biome-ignore lint/a11y/useSemanticElements: the box holds the design's SVG check mark; role + aria-checked keep it a checkbox */}
      <button
        type="button"
        role="checkbox"
        aria-checked={item.done}
        aria-label={item.done ? "Uncheck item" : "Check item"}
        tabIndex={-1}
        className="dot-check"
        onClick={() => useList.getState().toggle(item.id)}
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
        onChange={(event) => useList.getState().setText(item.id, event.target.value)}
        onKeyDown={onKeyDown}
        onPaste={onPaste}
      />
    </div>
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
