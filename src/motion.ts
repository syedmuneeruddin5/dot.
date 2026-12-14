/**
 * DESIGN.md — Motion. The window open and the list share one curve and no
 * component owns a value. The durations are seconds, the unit Motion uses.
 */
export const EASE: [number, number, number, number] = [0.22, 1, 0.36, 1];

/** List / remove: the exiting row fades for this long while the gap closes. */
export const LIST_FADE = 0.1;

/** List / move: the row glides to its slot, and neighbours close the gap. */
export const LIST_MOVE = 0.14;

/** List / remove: undo, redo and reduced motion pass `instant`, so removals do not fade. */
export const LIST_EXIT = {
  exit: (instant: boolean) =>
    instant
      ? { opacity: 0, transition: { duration: 0 } }
      : { opacity: 0, transition: { duration: LIST_FADE, ease: EASE } },
};
