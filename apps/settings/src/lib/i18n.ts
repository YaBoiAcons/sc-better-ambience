import { de } from "./texts.de";
import { en } from "./texts.en";

export type TextKey = keyof typeof en;
export type Translate = (key: TextKey, values?: Record<string, string | number>) => string;

const texts: Record<string, Record<TextKey, string>> = { en, de };

export function translator(language: string): Translate {
  const table = texts[language] ?? en;
  return (key, values = {}) =>
    table[key].replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? ""));
}
