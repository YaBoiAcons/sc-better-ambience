import { describe, expect, it } from "vitest";

import type { Config, Trigger } from "./api";
import { languageNames, texts, translator } from "./i18n";
import { en } from "./texts.en";
import { fileName, hintOf, keyOf, labelOf, newScene, sceneOf } from "./triggers";

const lorville: Trigger = { kind: "place", place: { id: "", name: "Lorville" } };
const law: Trigger = { kind: "jurisdiction", place: { id: "", name: "Lorville" } };
const combat: Trigger = { kind: "combat" };

describe("scenes", () => {
  it("are found by an equal trigger", () => {
    const config = { scenes: [newScene(law), newScene(combat)] } as Config;
    expect(sceneOf(config, { kind: "combat" })?.trigger).toEqual(combat);
    expect(sceneOf(config, lorville)).toBeUndefined();
  });

  it("wait for the fight when the contract is about fighting", () => {
    expect(newScene({ kind: "mission", category: "bounty" }).combat_only).toBe(true);
    expect(newScene({ kind: "mission", category: "hauling" }).combat_only).toBe(false);
    expect(newScene(combat).combat_only).toBe(false);
  });

  it("keep a place and a jurisdiction of the same name apart", () => {
    expect(keyOf(lorville)).not.toBe(keyOf(law));
  });

  it("keep gateways of the same name in two star systems apart", () => {
    const gateway = (system: string): Trigger => ({
      kind: "place", place: { id: "", name: "Stanton Gateway" }, system,
    });
    expect(keyOf(gateway("Pyro"))).not.toBe(keyOf(gateway("Nyx")));
    expect(labelOf(gateway("Pyro"), translator("en"))).toBe("Stanton Gateway (Pyro)");
  });
});

describe("texts", () => {
  it("name and explain every kind of trigger", () => {
    const t = translator("en");
    const triggers: Trigger[] = [
      lorville,
      law,
      combat,
      { kind: "mission", category: "bounty" },
      { kind: "mission_title", text: "Rescue" },
      { kind: "activity", activity: "mining" },
    ];
    for (const trigger of triggers) {
      expect(labelOf(trigger, t)).toBeTruthy();
      expect(hintOf(trigger, t)).toBeTruthy();
    }
  });

  it.each(languageNames)("are complete in %s", (code) => {
    const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const key of Object.keys(en) as (keyof typeof en)[]) {
      const text = texts[code]?.[key] ?? "";
      expect(text.trim(), key).toBeTruthy();
      expect(placeholders(text), key).toEqual(placeholders(en[key]));
    }
  });

  it("never break a French line before a punctuation mark", () => {
    for (const [key, text] of Object.entries(texts.fr ?? {})) {
      expect(text, key).not.toMatch(/ [:;?!»]|« /);
    }
  });

  it("fall back to English and fill in values", () => {
    expect(translator("nl")("card.many", { count: 3 })).toBe("3 entries");
  });

  it("write numbers like the language does", () => {
    expect(translator("de")("settings.seconds", { value: 1.5 })).toContain("1,5");
  });
});

it("shortens paths to the file name", () => {
  expect(fileName("C:\\Music\\Battle\\")).toBe("Battle");
  expect(fileName("C:\\Music\\Song.mp3")).toBe("Song.mp3");
});
