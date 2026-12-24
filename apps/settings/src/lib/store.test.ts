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
