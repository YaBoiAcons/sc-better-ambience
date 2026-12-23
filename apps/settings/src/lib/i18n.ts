import { de } from "./texts.de";
import { en } from "./texts.en";
import { es } from "./texts.es";
import { fr } from "./texts.fr";
import { it } from "./texts.it";

export type TextKey = keyof typeof en;
export type Translate = (key: TextKey, values?: Record<string, string | number>) => string;

export const texts: Record<string, Record<TextKey, string>> = { en, de, es, fr, it };

/** Every language under its own name, in alphabetical order. */
export const languageNames = [
  ["de", "Deutsch"],
  ["en", "English"],
  ["es", "Español"],
  ["fr", "Français"],
  ["it", "Italiano"],
] as const;

export function translator(language: string): Translate {
  const table = texts[language] ?? en;
  const numbers = new Intl.NumberFormat(table === en ? "en" : language);
  return (key, values = {}) =>
    table[key].replace(/\{(\w+)\}/g, (_, name: string) => {
      const value = values[name] ?? "";
      return typeof value === "number" ? numbers.format(value) : value;
    });
}
