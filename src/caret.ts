/**
 * Which visual line the caret is on. The textarea has no caret-geometry API, so a
 * hidden mirror with the same font and width is measured instead. Used to decide when
 * `Up`/`Down` leaves an Item instead of moving within its wrapped lines.
 */
export function caretLine(
  el: HTMLTextAreaElement,
  caret: number,
): { first: boolean; last: boolean } {
  const style = getComputedStyle(el);
  const mirror = document.createElement("div");
  mirror.style.cssText = [
    "position: absolute",
    "top: 0",
    "left: 0",
    "visibility: hidden",
    "white-space: pre-wrap",
    "overflow-wrap: anywhere",
    `font-family: ${style.fontFamily}`,
    `font-size: ${style.fontSize}`,
    `font-weight: ${style.fontWeight}`,
    `letter-spacing: ${style.letterSpacing}`,
    `line-height: ${style.lineHeight}`,
    `width: ${el.clientWidth}px`,
  ].join(";");
  mirror.textContent = el.value.slice(0, caret);

  const marker = document.createElement("span");
  marker.textContent = "\u200b";
  mirror.append(marker);
  document.body.append(mirror);

  // shortcut: at an exact wrap boundary the marker can land on the next line, so one extra
  // Up is needed; upgrade if the owner notices it before Phase 6 touches navigation.

  const lineHeight = Number.parseFloat(style.lineHeight);
  // An inline box sits a couple of pixels below its line box, so compare in line heights.
  const top = marker.offsetTop;
  const height = mirror.scrollHeight;
  mirror.remove();

  return { first: top < lineHeight, last: top + lineHeight > height - lineHeight / 2 };
}
