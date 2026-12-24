const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** The length of an animation in milliseconds: none for players who turned them off in Windows. */
export function lasting(duration: number): number {
  return calm.matches ? 0 : duration;
}
