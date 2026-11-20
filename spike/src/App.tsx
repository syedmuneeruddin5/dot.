import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Summary = {
  mode: string;
  effect: string;
  shadow: boolean;
  radius: number;
  shortcut_ok: boolean;
  presses: number;
  last_show_ms: number | null;
  last_paint_ms: number | null;
  p50_show_ms: number | null;
  p90_show_ms: number | null;
  p50_paint_ms: number | null;
  p90_paint_ms: number | null;
  pending: boolean;
  last_focus: boolean | null;
  source: string | null;
};

const ms = (value: number | null) => (value === null ? "—" : value.toFixed(1));

export default function App() {
  const [summary, setSummary] = useState<Summary | null>(null);
  const [toggled, setToggled] = useState(false);
  const field = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    let alive = true;

    // Rust owns the press timestamp; this only says "a frame was painted".
    const report = () =>
      requestAnimationFrame(() => {
        if (!alive) return;
        invoke<Summary>("report_paint", { focused: document.hasFocus() }).then(setSummary);
        const el = field.current;
        if (el) {
          el.focus();
          el.setSelectionRange(el.value.length, el.value.length);
        }
      });

    report();
    const unlisten = listen("spike:show", report);

    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        invoke("spike_hide");
      }
      if (event.ctrlKey && event.key.toLowerCase() === "q") {
        event.preventDefault();
        invoke("spike_quit");
      }
      // Proves the replacement check-done binding reaches the page instead of the OS.
      if (event.ctrlKey && event.key === ".") {
        event.preventDefault();
        setToggled((value) => !value);
      }
    };
    window.addEventListener("keydown", onKey);

    return () => {
      alive = false;
      unlisten.then((stop) => stop());
      window.removeEventListener("keydown", onKey);
    };
  }, []);

  return (
    <div
      className="card"
      data-effect={summary?.effect ?? "acrylic"}
      style={{ borderRadius: `${summary?.radius ?? 8}px` }}
    >
      <h1>Today</h1>

      <ul className="list">
        <li className="done">
          <span className="box checked" aria-hidden />
          Ship the spike
        </li>
        <li className={toggled ? "done" : undefined}>
          <span className={`box${toggled ? " checked" : ""}`} aria-hidden />
          Measure the acrylic corners
        </li>
        <li>
          <span className="box" aria-hidden />
          Check focus from a full-screen app
        </li>
      </ul>

      <textarea
        ref={field}
        spellCheck={false}
        defaultValue="Type here to test field-sizing: content. This line is deliberately long so it has to wrap onto several lines, and the box should grow with the text instead of scrolling."
      />

      <div className="hud">
        {summary ? (
          <>
            <span>{summary.mode}</span>
            <span>
              {summary.effect}
              {summary.shadow ? "+shadow" : " no-shadow"}
            </span>
            <span>
              {summary.presses} press{summary.presses === 1 ? "" : "es"}
            </span>
            <span>show {ms(summary.last_show_ms)}</span>
            <span>paint {ms(summary.last_paint_ms)}</span>
            <span>
              p50 {ms(summary.p50_show_ms)}/{ms(summary.p50_paint_ms)}
            </span>
            <span>
              p90 {ms(summary.p90_show_ms)}/{ms(summary.p90_paint_ms)}
            </span>
            <span>
              focus{" "}
              {summary.last_focus === null ? "—" : summary.last_focus ? "yes" : "no"}
            </span>
            <span>shortcut {summary.shortcut_ok ? "ok" : "FAILED"}</span>
            <span>Ctrl+. {toggled ? "ok" : "press it"}</span>
            <span>Ctrl+Q quits</span>
          </>
        ) : (
          <span>starting</span>
        )}
      </div>
    </div>
  );
}
