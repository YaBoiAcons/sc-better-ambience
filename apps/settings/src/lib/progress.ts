import type { Status } from "./api";

/** Where a song was at a moment of the clock of the window. */
export interface Progress {
  path: string | null;
  position: number;
  at: number;
  moving: boolean;
}

/** Answers take a different time each. Following such small differences would make the time jump. */
const TOLERANCE_MS = 500;

/** The position in the song. The player tells it only once a second, the time goes on in between. */
export function positionAt(progress: Progress, now: number): number {
  return progress.position + (progress.moving ? Math.max(now - progress.at, 0) : 0);
}

export function follow(before: Progress | null, status: Status, now: number): Progress {
  const { path, position_ms: position } = status;
  const moving = !!path && !status.paused;
  const continues = before && before.path === path && before.moving && moving;
  if (continues && Math.abs(positionAt(before, now) - position) < TOLERANCE_MS) return before;
  return { path, position, at: now, moving };
}

/** Milliseconds as `3:07` or `1:02:03`. */
export function clock(time: number): string {
  const seconds = Math.floor(time / 1000);
  const parts = [Math.floor(seconds / 60) % 60, seconds % 60];
  const hours = Math.floor(seconds / 3600);
  if (hours) parts.unshift(hours);
  return parts.map((part, index) => (index ? String(part).padStart(2, "0") : part)).join(":");
}
