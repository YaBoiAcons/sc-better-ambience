import { describe, expect, it } from "vitest";

import type { Config, Trigger } from "./api";
import { translator } from "./i18n";
import { de } from "./texts.de";
import { en } from "./texts.en";
import { fileName, hintOf, isWebLink, keyOf, labelOf, newScene, sceneOf } from "./triggers";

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

  it("use the same placeholders in both languages", () => {
    const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const key of Object.keys(en) as (keyof typeof en)[]) {
      expect(placeholders(de[key]), key).toEqual(placeholders(en[key]));
    }
  });

  it("fall back to English and fill in values", () => {
    expect(translator("fr")("card.many", { count: 3 })).toBe("3 entries");
  });
});

it("accepts only links to web pages", () => {
  expect(isWebLink("https://www.youtube.com/playlist?list=PL123_-x&index=2")).toBe(true);
  for (const link of ["", "http://example.com", "https://", "https://a.b c", 'https://a.b"&c']) {
    expect(isWebLink(link), link).toBe(false);
  }
});

it("shortens paths to the file name", () => {
  expect(fileName("C:\\Music\\Battle\\")).toBe("Battle");
  expect(fileName("C:\\Music\\Song.mp3")).toBe("Song.mp3");
});
