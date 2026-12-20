/**
 * Pure editing math. Caret offsets are UTF-16 code units, the same as
 * `textarea.selectionStart`, so the store and the DOM agree without conversion.
 */

export function splitAt(
  text: string,
  caret: number,
  end = caret,
): { before: string; after: string } {
  const start = Math.max(0, Math.min(caret, text.length));
  const stop = Math.max(start, Math.min(end, text.length));
  return { before: text.slice(0, start), after: text.slice(stop) };
}

/** No separator: the join point is the caret after a merge (PRD §5.1). */
export function mergeText(previous: string, next: string): string {
  return previous + next;
}

/**
 * Plain text, one Item per line, split around the caret. One trailing newline is
 * dropped so a copied line never leaves a phantom empty Item (PRD §5.1).
 */
export function pasteToItems(pasted: string, before: string, after: string): string[] {
  const lines = pasted.replace(/\r\n?/g, "\n").replace(/\n$/, "").split("\n");
  if (lines.length === 1) return [before + lines[0] + after];
  return [before + lines[0], ...lines.slice(1, -1), lines[lines.length - 1] + after];
}
