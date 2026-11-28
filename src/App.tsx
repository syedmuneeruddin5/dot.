import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { motion, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";

const EASE: [number, number, number, number] = [0.22, 1, 0.36, 1];

const SAMPLE = [
  { id: 1, text: "Reply to Sarah about the invoice", checked: false },
  { id: 2, text: "Book the dentist for next week", checked: false },
  {
    id: 4,
    text: "Review the pull request for the persistence layer before the standup tomorrow",
    checked: false,
  },
  { id: 3, text: "Ship the settings page", checked: true },
  // { id: 5, text: "Buy coffee beans", checked: false },
  // { id: 6, text: "Cancel the unused Notion subscription", checked: false },
  // { id: 7, text: "Send the Q4 numbers to finance", checked: true },
  // { id: 8, text: "Read the Tauri window docs", checked: false },
  // { id: 9, text: "Fix the broken link on the pricing page", checked: false },
  // { id: 10, text: "Call the landlord about the heating", checked: false },
  // { id: 11, text: "Plan next week on Sunday evening", checked: false },
  // { id: 12, text: "Water the plants", checked: false },
];

export default function App() {
  const reduce = useReducedMotion();
  const [showId, setShowId] = useState(0);
  const [scrolling, setScrolling] = useState(false);
  const scrollRef = useRef<HTMLElement>(null);
  const thumbRef = useRef<HTMLDivElement>(null);
  const hideTimer = useRef<number | undefined>(undefined);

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

    report();
    const unlisten = listen("window-shown", () => {
      setShowId((n) => n + 1);
      report();
    });

    return () => {
      alive = false;
      unlisten.then((stop) => stop());
    };
  }, []);

  // Escape hides, Ctrl+Q quits.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "q") {
        event.preventDefault();
        invoke("quit");
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        invoke("hide_window");
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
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
          {/* Hardcoded until Phase 4; the empty branch is the real empty state. */}
          {SAMPLE.length === 0 ? (
            <div className="dot-item">
              <span className="dot-check" />
              <span className="dot-caret" />
            </div>
          ) : (
            SAMPLE.map((item) => (
              <div key={item.id} className="dot-item" data-checked={item.checked}>
                <span className="dot-check">
                  <CheckMark />
                </span>
                <span className="dot-text">{item.text}</span>
              </div>
            ))
          )}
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
