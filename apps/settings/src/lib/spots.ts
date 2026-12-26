/** Where each rule is in the window, so that the player bar can lead there. */

import type { CatalogPlace, Trigger } from "./api";
import { keyOf } from "./triggers";

export type MissionTab = "categories" | "titles";
export type SituationTab = "action" | "controls" | "surroundings" | "vehicles" | "general";

/** The situations in each tab. The cockpit radio and the rules for ships have their own cards. */
export const SITUATIONS: Record<SituationTab, Trigger[]> = {
  action: [
    { kind: "combat" },
    { kind: "downed" },
    { kind: "dead" },
    { kind: "weak" },
    { kind: "radiation" },
    { kind: "wanted" },
  ],
  controls: [
    { kind: "quantum_prepare" },
    { kind: "quantum_travel" },
    { kind: "quantum_arrival" },
    { kind: "activity", activity: "mining" },
    { kind: "activity", activity: "salvage" },
    { kind: "activity", activity: "refueling" },
    { kind: "activity", activity: "scanning" },
    { kind: "activity", activity: "turret" },
    { kind: "activity", activity: "stealth" },
  ],
  surroundings: [
    { kind: "space" },
    { kind: "atmosphere" },
    { kind: "landed" },
    { kind: "driving" },
    { kind: "on_foot" },
    { kind: "eva" },
    { kind: "cold" },
    { kind: "hot" },
    { kind: "armistice" },
  ],
  vehicles: [],
  general: [{ kind: "main_menu" }, { kind: "loading" }, { kind: "anywhere" }],
};

export type Spot =
  /** `world` is the entry in the list of planets. */
  | { page: "places"; tab: string; world?: string }
  | { page: "missions"; tab: MissionTab }
  | { page: "situations"; tab: SituationTab };

export function childrenOf(name: string, catalog: CatalogPlace[]): CatalogPlace[] {
  return catalog.filter(({ parent }) => parent === name);
}

/** Whether the place is in the list of planets. All others are shown as a part of one of these. */
export function isWorld({ name, kind }: CatalogPlace, catalog: CatalogPlace[]): boolean {
  return kind === "planet" || childrenOf(name, catalog).length > 0;
}

/** The places around this one, from the star system down. */
export function parentsOf({ parent }: CatalogPlace, catalog: CatalogPlace[]): CatalogPlace[] {
  const place = catalog.find(({ name }) => name === parent);
  return place ? [...parentsOf(place, catalog), place] : [];
}

export function spotOf(trigger: Trigger, catalog: CatalogPlace[]): Spot {
  switch (trigger.kind) {
    case "place": {
      const { place, system } = trigger;
      // Only places that the player found have an id.
      const known = place.id
        ? undefined
        : catalog.find(({ name, parent }) => name === place.name && (!system || parent === system));
      if (!known) return { page: "places", tab: "visited" };
      const [star = known, planet = star] = [...parentsOf(known, catalog), known];
      const world = isWorld(planet, catalog) ? planet : star;
      return { page: "places", tab: star.name, world: world.name };
    }
    case "jurisdiction":
      return { page: "places", tab: "jurisdictions" };
    case "mission":
    case "any_mission":
      return { page: "missions", tab: "categories" };
    case "mission_title":
      return { page: "missions", tab: "titles" };
    case "cockpit":
      return { page: "situations", tab: "controls" };
    case "vehicle":
      return { page: "situations", tab: "vehicles" };
    default: {
      const tabs = Object.keys(SITUATIONS) as SituationTab[];
      const holds = (tab: SituationTab) =>
        SITUATIONS[tab].some((other) => keyOf(other) === keyOf(trigger));
      return { page: "situations", tab: tabs.find(holds) ?? "general" };
    }
  }
}
