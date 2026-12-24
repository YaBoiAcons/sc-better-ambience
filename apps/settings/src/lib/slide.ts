import { lasting } from "./motion";

/** The wheel moves the tiles four times as far as a page: 400 pixels for one notch, like in the RSI Launcher. */
const REACH = 4;
const DURATION = 420;

/** Lets the mouse wheel push a row of tiles sideways. Returns a function that ends it. */
export function slideWithWheel(row: HTMLElement): () => void {
  let from = 0;
  let target = 0;
  let start = 0;
  let frame = 0;

  function stop(): void {
    cancelAnimationFrame(frame);
    frame = 0;
  }

  function step(now: number): void {
    const duration = lasting(DURATION);
    const part = duration ? Math.min(Math.max(now - start, 0) / duration, 1) : 1;
    row.scrollLeft = from + (target - from) * (1 - (1 - part) ** 3);
    frame = part < 1 ? requestAnimationFrame(step) : 0;
  }

  function turn(event: WheelEvent): void {
    const end = row.scrollWidth - row.clientWidth;
    // A sideways swipe on a touchpad moves the tiles without help.
    if (end <= 0 || Math.abs(event.deltaX) >= Math.abs(event.deltaY)) return;
    event.preventDefault();
    const aim = (frame ? target : row.scrollLeft) + event.deltaY * REACH;
    stop();
    from = row.scrollLeft;
    target = Math.min(Math.max(aim, 0), end);
    start = performance.now();
    frame = requestAnimationFrame(step);
  }

  row.addEventListener("wheel", turn, { passive: false });
  // Whoever takes hold of the scroll bar is in charge.
  row.addEventListener("pointerdown", stop);
  return () => {
    stop();
    row.removeEventListener("wheel", turn);
    row.removeEventListener("pointerdown", stop);
  };
}
