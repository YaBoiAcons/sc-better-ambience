import { describe, expect, it } from "vitest";

import type { CatalogPlace, Trigger } from "./api";
import { SITUATIONS, spotOf, type SituationTab } from "./spots";

const catalog: CatalogPlace[] = [
  { name: "Stanton", kind: "system", parent: null },
  { name: "Pyro Gateway", kind: "gateway", parent: "Stanton" },
  { name: "Hurston", kind: "planet", parent: "Stanton" },
  { name: "Lorville", kind: "city", parent: "Hurston" },
  { name: "Nyx", kind: "system", parent: null },
  { name: "Pyro Gateway", kind: "gateway", parent: "Nyx" },
  { name: "Delamar", kind: "moon", parent: "Nyx" },
  { name: "Levski", kind: "city", parent: "Delamar" },
];
const at = (name: string, system?: string, id = ""): Trigger => ({
  kind: "place", place: { id, name }, ...(system && { system }),
});

describe("the spot of a rule", () => {
  it("is the planet that a place belongs to", () => {
    const spot = (trigger: Trigger) => spotOf(trigger, catalog);
    expect(spot(at("Lorville"))).toEqual({ page: "places", tab: "Stanton", world: "Hurston" });
    expect(spot(at("Hurston"))).toEqual({ page: "places", tab: "Stanton", world: "Hurston" });
    expect(spot(at("Stanton"))).toEqual({ page: "places", tab: "Stanton", world: "Stanton" });
    expect(spot(at("Levski"))).toEqual({ page: "places", tab: "Nyx", world: "Delamar" });
  });

  it("is the star system for a place without a planet", () => {
    expect(spotOf(at("Pyro Gateway", "Nyx"), catalog)).toEqual({
      page: "places", tab: "Nyx", world: "Nyx",
    });
  });

  it("is the list of visited places for a place that only the game knows", () => {
    const visited = { page: "places", tab: "visited" };
    expect(spotOf(at("HDMS-Edmond", undefined, "a"), catalog)).toEqual(visited);
    expect(spotOf(at("Lorville", undefined, "b"), catalog)).toEqual(visited);
    expect(spotOf(at("Forgotten"), catalog)).toEqual(visited);
  });

  it("is the tab of a situation", () => {
    for (const [tab, triggers] of Object.entries(SITUATIONS)) {
      for (const trigger of triggers) {
        expect(spotOf(trigger, catalog)).toEqual({ page: "situations", tab: tab as SituationTab });
      }
    }
    expect(spotOf({ kind: "cockpit" }, catalog)).toMatchObject({ tab: "controls" });
    expect(spotOf({ kind: "vehicle", text: "Cutlass" }, catalog)).toMatchObject({ tab: "vehicles" });
  });

  it("is the tab of a contract", () => {
    expect(spotOf({ kind: "mission", category: "bounty" }, catalog)).toMatchObject({ tab: "categories" });
    expect(spotOf({ kind: "any_mission" }, catalog)).toMatchObject({ tab: "categories" });
    expect(spotOf({ kind: "mission_title", text: "x" }, catalog)).toMatchObject({ tab: "titles" });
  });
});
