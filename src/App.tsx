import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";

export default function App() {
  useEffect(() => {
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
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <main className="h-full bg-dot-bg px-6 pt-5">
      <h1 className="text-[15px] font-medium text-dot-muted">Today</h1>
    </main>
  );
}
