import { z } from "zod";
import type { Item } from "./store";

/** One stored logical day, as `get_today` returns it. */
export type Day = { day: string; items: Item[] };

// TypeScript types alone are not trusted at the bridge (PRD §6.1).
const daySchema = z.object({
  day: z.string(),
  items: z.array(
    z.object({
      id: z.string(),
      text: z.string(),
      done: z.boolean(),
      priority: z.union([z.literal(0), z.literal(1), z.literal(2), z.literal(3)]),
      createdAt: z.string(),
      updatedAt: z.string(),
    }),
  ),
});

/** A malformed payload is logged and refused, so it can never reach the store. */
export function parseDay(payload: unknown): Day | null {
  const parsed = daySchema.safeParse(payload);
  if (!parsed.success) {
    console.error("get_today returned a malformed day", parsed.error);
    return null;
  }
  return parsed.data;
}
