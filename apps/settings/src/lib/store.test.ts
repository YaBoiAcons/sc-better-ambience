import { expect, test, vi } from "vitest";
import type { Api, Request, Setup, Status } from "./api";
import { Store } from "./store.svelte";

/** A player that needs a moment to start, like the real one. */
function open(changes: Partial<Setup> = {}, onClose = "tray") {
  const player = { running: false, paused: false };
  const startService = vi.fn(async () => {
    await new Promise((started) => setTimeout(started, 300));
    player.running = true;
  });
  const ask = async (request: Request): Promise<Status | null> => {
    if (!player.running) return null;
    if (request.command === "set_paused") player.paused = request.paused;
    if (request.command === "quit") player.running = false;
    return { paused: player.paused, snapshot: { places: [] } } as unknown as Status;
  };
  let close = async () => {};
  const api = {
    ask, startService, save: async () => {}, visited: async () => [], findUpdate: async () => null,
    beforeClose: async (action: () => Promise<void>) => void (close = action),
  } as unknown as Api;
  const config = { language: "en", on_close: onClose };
  const setup = { config, visited: [], settingsReadable: true, firstRun: false, ...changes };
  const store = new Store(api, setup as unknown as Setup);
  return { player, startService, store, close: () => close() };
}

test("the music starts when the window opens and goes on when it closes", async () => {
  vi.useFakeTimers();
  const { player, startService, store, close } = open();
  await vi.advanceTimersByTimeAsync(400);
  expect(player).toEqual({ running: true, paused: false });
  expect(store.status?.paused).toBe(false);

  await close();
  expect(player).toEqual({ running: true, paused: false });
  expect(startService).toHaveBeenCalledTimes(1);
  vi.useRealTimers();
});

test("a window that closes at once leaves the music on as well", async () => {
  vi.useFakeTimers();
  const { player, startService, close } = open();
  const closed = close();
  await vi.advanceTimersByTimeAsync(400);
  await closed;
  expect(player).toEqual({ running: true, paused: false });
  expect(startService).toHaveBeenCalledTimes(1);
  vi.useRealTimers();
});

test("the music that the user paused stays paused", async () => {
  vi.useFakeTimers();
  const { player, store, close } = open();
  await vi.advanceTimersByTimeAsync(400);
  await store.ask({ command: "set_paused", paused: true });
  await close();
  expect(player).toEqual({ running: true, paused: true });
  vi.useRealTimers();
});

test("quitting ends a player that has only just started", async () => {
  vi.useFakeTimers();
  const { player, startService, close } = open({}, "quit");
  const closed = close();
  await vi.advanceTimersByTimeAsync(400);
  await closed;
  expect(startService).toHaveBeenCalledTimes(1);
  expect(player.running).toBe(false);
  vi.useRealTimers();
});

test("on the first start, the music waits for the end of the welcome", async () => {
  vi.useFakeTimers();
  const { player, startService, store } = open({ firstRun: true });
  await vi.advanceTimersByTimeAsync(2_000);
  expect(startService).not.toHaveBeenCalled();

  void store.finishWelcome();
  await vi.advanceTimersByTimeAsync(400);
  expect(store.firstRun).toBe(false);
  expect(player).toEqual({ running: true, paused: false });
  vi.useRealTimers();
});

test("starting the music hides no warning about the settings", async () => {
  vi.useFakeTimers();
  const { player, store } = open({ settingsReadable: false });
  await vi.advanceTimersByTimeAsync(400);
  expect(player.running).toBe(true);
  expect(store.failure).toBe("settings_unreadable");
  vi.useRealTimers();
});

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
  // The first start leaves the player alone, so nothing else asks in between.
  const setup = { config: { language: "en" }, visited: [], settingsReadable: true, firstRun: true };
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
    findUpdate: async () => null,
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
