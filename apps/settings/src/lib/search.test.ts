import { describe, expect, it } from "vitest";
import { CONTRACTS } from "./contracts";
import { searchIn, typosBetween } from "./search";

const search = searchIn(CONTRACTS);
const first = (typed: string): string | undefined => search(typed, 8)[0]?.text;

describe("typing errors", () => {
  it("count a missing, an extra, a wrong and two swapped letters once each", () => {
    for (const typed of ["bunty", "bouunty", "baunty", "bonuty"]) {
      expect(typosBetween(typed, "bounty").whole, typed).toBe(1);
    }
    expect(typosBetween("boun", "bounty")).toEqual({ whole: 2, begun: 0 });
  });
});

describe("the contract search", () => {
  it("answers from the first letters on", () => {
    expect(first("pil")).toMatch(/^Pilot/);
    expect(first("pilot in d")).toBe("Pilot in Distress");
  });

  it("finds a title in spite of typing errors", () => {
    for (const typed of [
      "Pilot in Distres",
      "pilto in distress",
      "plot in distress",
      "pilott in disstress",
      "pilotin distress",
      "pi lot in distress",
      "distress pilot",
    ]) {
      expect(first(typed), typed).toBe("Pilot in Distress");
    }
    expect(first("blakcbox retreival")).toBe("Blackbox Retrieval");
    expect(first("black box retrieval")).toBe("Blackbox Retrieval");
  });

  it("puts exact words before similar ones", () => {
    const titles = searchIn(["Cargo Hail", "Cargo Haul", "Long Cargo Haul"]);
    expect(titles("cargo haul", 3).map(({ text }) => text)).toEqual([
      "Cargo Haul", "Long Cargo Haul", "Cargo Hail",
    ]);
  });

  it("takes no notice of accents, apostrophes and signs", () => {
    const titles = searchIn(["Someone Else’s Mess", "Détresse – Niveau 1"]);
    expect(titles("someone elses", 1)[0]?.text).toBe("Someone Else’s Mess");
    expect(titles("detresse niveau", 1)[0]?.text).toBe("Détresse – Niveau 1");
  });

  it("offers the closest titles if no title has all words", () => {
    expect(first("verified bounty pyro")).toBe("Verified Bounty");
    expect(first("rettung pilot")).toMatch(/Pilot/);
    expect(search("rettung pilot", 1)[0]?.complete).toBe(false);
    expect(search("pilto in distress", 1)[0]?.complete).toBe(true);
    expect(search("xqzzwv", 8)).toEqual([]);
    expect(search(" - ", 8)).toEqual([]);
  });

  it("doesn't take another word for a typing error", () => {
    expect(search("racing", 8).filter(({ text }) => text.startsWith("Taking"))).toEqual([]);
  });

  it("marks the words that fit", () => {
    const [match] = searchIn(["Pilot in Distress"])("distres", 1);
    expect(match?.parts).toEqual([
      { text: "Pilot in ", hit: false },
      { text: "Distress", hit: true },
    ]);
  });

  it("knows every title once and without placeholders", () => {
    expect(new Set(CONTRACTS.map((title) => title.toLowerCase())).size).toBe(CONTRACTS.length);
    expect(CONTRACTS.filter((title) => /[~[\]\\]|^\s|\s$/.test(title))).toEqual([]);
  });
});
