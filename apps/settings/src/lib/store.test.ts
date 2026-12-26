import { expect, test, vi } from "vitest";
import type { Api, Request, Setup, Status } from "./api";
import { Store } from "./store.svelte";

test("a slow answer never replaces a newer one", async () => {
  vi.useFakeTimers();
  let previewing = true;
  const ask = async (request: Request): Promise<Status> => {
    if (request.command === "stop_preview") previewing = false;
    const status = { previewing, snapshot: { places: [] } } as unknown as Status;
    // The regular question for the status takes longer than the click.
    const delay = request.command === "status" ? 100 : 1;
    return new Promise((answer) => setTimeout(() => answer(status), delay));
  };
  const api = { ask, beforeClose: async () => {}, visited: async () => [] } as unknown as Api;
  const setup = { config: { language: "en" }, visited: [], settingsReadable: true };
  const store = new Store(api, setup as unknown as Setup);

  const stopped = store.ask({ command: "stop_preview" });
  await vi.advanceTimersByTimeAsync(200);
  await stopped;
  expect(store.status?.previewing).toBe(false);
  vi.useRealTimers();
});

test("clicks while the player starts share one player, and the last one wins", async () => {
  vi.useFakeTimers();
  let running = false;
  const previews: (string | undefined)[] = [];
  const startService = vi.fn(async () => {
    await new Promise((started) => setTimeout(started, 1_500));
    running = true;
  });
  const ask = async (request: Request): Promise<Status | null> => {
    if (!running) return null;
    if (request.command === "preview") previews.push(request.track);
    return { snapshot: { places: [] } } as unknown as Status;
  };
  const api = {
    ask, startService, save: async () => {}, beforeClose: async () => {}, visited: async () => [],
  } as unknown as Api;
  const setup = { config: { language: "en" }, visited: [], settingsReadable: true };
  const store = new Store(api, setup as unknown as Setup);

  const first = store.preview({ kind: "combat" }, "first.mp3");
  await vi.advanceTimersByTimeAsync(700);
  const second = store.preview({ kind: "combat" }, "second.mp3");
  await vi.advanceTimersByTimeAsync(3_000);
  await Promise.all([first, second]);
  expect(startService).toHaveBeenCalledTimes(1);
  expect(previews).toEqual(["first.mp3", "second.mp3"]);
  vi.useRealTimers();
});
