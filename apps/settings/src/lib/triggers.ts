import type { Config, Scene, Trigger } from "./api";
import type { Translate } from "./i18n";

/** A text that is equal for equal triggers. */
export function keyOf(trigger: Trigger): string {
  switch (trigger.kind) {
    case "place":
      return `place:${trigger.place.id}:${trigger.place.name}:${trigger.system ?? ""}`;
    case "jurisdiction":
      return `jurisdiction:${trigger.place.id}:${trigger.place.name}`;
    case "mission":
      return `mission:${trigger.category}`;
    case "mission_title":
    case "vehicle":
      return `${trigger.kind}:${trigger.text}`;
    case "activity":
      return `activity:${trigger.activity}`;
    default:
      return trigger.kind;
  }
}

export function sceneOf(config: Config, trigger: Trigger): Scene | undefined {
  const key = keyOf(trigger);
  return config.scenes.find((scene) => keyOf(scene.trigger) === key);
}

export function newScene(trigger: Trigger): Scene {
  // The same default as `Scene::is_combat_only` on the Rust side.
  const combat_only =
    trigger.kind === "mission" && ["bounty", "combat"].includes(trigger.category);
  return { trigger, enabled: true, music: [], shuffle: true, volume: 1, combat_only };
}

export function isContract(trigger: Trigger): boolean {
  return ["mission", "mission_title", "any_mission"].includes(trigger.kind);
}

export function labelOf(trigger: Trigger, t: Translate): string {
  switch (trigger.kind) {
    case "place":
      return trigger.system ? `${trigger.place.name} (${trigger.system})` : trigger.place.name;
    case "jurisdiction":
      return trigger.place.name;
    case "mission":
      return t(`mission.${trigger.category}`);
    case "mission_title":
      return t("quote", { text: trigger.text });
    case "vehicle":
      return trigger.text;
    case "activity":
      return t(`activity.${trigger.activity}`);
    default:
      return t(`situation.${trigger.kind}`);
  }
}

/** The explanation below the name, if there is one. */
export function hintOf(trigger: Trigger, t: Translate): string {
  switch (trigger.kind) {
    case "place":
      return t("hint.place");
    case "jurisdiction":
      return t("hint.jurisdiction");
    case "mission":
      return t("hint.mission");
    case "mission_title":
      return t("hint.mission_title");
    case "activity":
      if (trigger.activity === "turret") return t("hint.turret");
      return t(trigger.activity === "stealth" ? "hint.stealth" : "hint.activity");
    case "vehicle":
      return t("hint.vehicle");
    default:
      return t(`hint.${trigger.kind}`);
  }
}

export function fileName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
}
