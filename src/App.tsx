import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";

export default function App() {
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
    const unlisten = listen("window-shown", report);

    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        invoke("hide_window");
      } else if (event.ctrlKey && event.key.toLowerCase() === "q") {
        event.preventDefault();
        invoke("quit");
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
    <main className="h-full bg-dot-bg px-6 pt-5">
      <h1 className="text-[15px] font-medium text-dot-muted">Today</h1>
    </main>
  );
}
