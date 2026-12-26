/** A text that fits what was typed. */
export interface Match {
  text: string;
  /** The text in pieces, so that the page can stress the words that fit. */
  parts: { text: string; hit: boolean }[];
  /** All typed words are there, apart from typing errors. Otherwise it's only the closest text. */
  complete: boolean;
}

interface Word {
  text: string;
  start: number;
  end: number;
}

/** How well a typed word fits a word of a text. Lower is better. */
interface Fit {
  typos: number;
  /** Only the beginning of the word was typed so far. */
  begun: boolean;
}

/** From these lengths on, a word may have one and two typing errors. */
const ONE_TYPO = 4;
const TWO_TYPOS = 8;
/** What a typed word costs that a text lacks, in typing errors. */
const MISSING = 3;

/** Lowercase words without accents and apostrophes, and where they stand in the text. */
function wordsOf(text: string): Word[] {
  return [...text.matchAll(/[\p{L}\p{N}\p{M}]+(?:['’‘][\p{L}\p{N}\p{M}]+)*/gu)].map((found) => ({
    text: found[0].normalize("NFD").replace(/[\p{M}'’‘]/gu, "").toLowerCase(),
    start: found.index,
    end: found.index + found[0].length,
  }));
}

/**
 * The typing errors between two words (Damerau-Levenshtein distance). A missing, an extra and a
 * wrong letter count as one, and so do two swapped letters. `begun` compares with the best
 * beginning of the word instead of the whole word.
 */
export function typosBetween(typed: string, word: string): { whole: number; begun: number } {
  const at = (row: number[], index: number): number => row[index] ?? Infinity;
  let before: number[] = [];
  let last = Array.from({ length: word.length + 1 }, (_, index) => index);
  for (let row = 1; row <= typed.length; row++) {
    const next = [row];
    for (let column = 1; column <= word.length; column++) {
      const same = typed[row - 1] === word[column - 1];
      let cost = Math.min(
        at(last, column) + 1,
        at(next, column - 1) + 1,
        at(last, column - 1) + (same ? 0 : 1),
      );
      const swapped =
        row > 1 &&
        column > 1 &&
        typed[row - 1] === word[column - 2] &&
        typed[row - 2] === word[column - 1];
      if (swapped) cost = Math.min(cost, at(before, column - 2) + 1);
      next.push(cost);
    }
    before = last;
    last = next;
  }
  return { whole: at(last, word.length), begun: Math.min(...last) };
}

function fitOf(typed: string, word: string, generous: boolean): Fit | null {
  if (word === typed) return { typos: 0, begun: false };
  if (word.startsWith(typed)) return { typos: 0, begun: true };
  let most = typed.length >= TWO_TYPOS ? 2 : typed.length >= ONE_TYPO ? 1 : 0;
  if (generous && typed.length >= ONE_TYPO) most++;
  if (!most || word.length < typed.length - most) return null;
  // Letters far behind the typed ones can't change the result.
  const { whole, begun } = typosBetween(typed, word.slice(0, typed.length + most + 1));
  const complete = word.length <= typed.length + most && whole <= begun;
  // The first letter is rarely wrong, so another one usually means another word.
  const typos = (complete ? whole : begun) + (typed[0] === word[0] ? 0 : 1);
  return typos <= most ? { typos, begun: !complete } : null;
}

interface Entry {
  text: string;
  words: Word[];
  /** Pairs of neighbours, for a forgotten space. */
  pairs: Word[];
}

/** Lower numbers at the front count more. */
type Rank = [number, number, number, number];

function compare(a: Rank, b: Rank): number {
  return a[0] - b[0] || a[1] - b[1] || a[2] - b[2] || a[3] - b[3];
}

/**
 * Prepares a search in short texts such as titles. It answers while the user types, so the
 * beginning of a word is enough, and it forgives typing errors in longer words. If nothing fits
 * that way, it returns the texts that come closest.
 */
export function searchIn(texts: readonly string[]): (typed: string, limit: number) => Match[] {
  const entries: Entry[] = texts.map((text) => {
    const words = wordsOf(text);
    const pairs = words.flatMap((word, index) => {
      const next = words[index + 1];
      return next ? [{ text: word.text + next.text, start: word.start, end: next.end }] : [];
    });
    return { text, words, pairs };
  });

  function rank(
    entry: Entry,
    typed: string[],
    fits: (typed: string, word: string) => Fit | null,
  ): { hits: Word[]; missing: number; rank: Rank } {
    const hits: Word[] = [];
    let typos = 0;
    let begun = 0;
    let jumps = 0;
    let missing = 0;
    let previous = -1;
    for (const wanted of typed) {
      let best: { rank: Rank; index: number; word: Word; fit: Fit } | null = null;
      const consider = (word: Word, index: number, extra: number): void => {
        if (hits.includes(word)) return;
        const fit = fits(wanted, word.text);
        if (!fit) return;
        const total = { ...fit, typos: fit.typos + extra };
        const jump = index === previous + 1 ? 0 : 1;
        const candidate: Rank = [total.typos, total.begun ? 1 : 0, jump, index];
        if (!best || compare(candidate, best.rank) < 0) {
          best = { rank: candidate, index, word, fit: total };
        }
      };
      entry.words.forEach((word, index) => consider(word, index, 0));
      entry.pairs.forEach((pair, index) => {
        if (wanted.length > (entry.words[index]?.text.length ?? 0)) consider(pair, index, 1);
      });
      const found = best as { rank: Rank; index: number; word: Word; fit: Fit } | null;
      if (!found) {
        missing++;
        continue;
      }
      hits.push(found.word);
      typos += found.fit.typos;
      begun += found.fit.begun ? 1 : 0;
      jumps += found.rank[2];
      previous = found.index;
    }
    const cost = typos + missing * MISSING;
    return { hits, missing, rank: [cost, jumps, begun, entry.words.length] };
  }

  /** All texts that fit one of the readings, each with its best rank. */
  function find(readings: string[][], generous: boolean) {
    const known = new Map<string, Map<string, Fit | null>>();
    const fits = (typed: string, word: string): Fit | null => {
      let row = known.get(typed);
      if (!row) known.set(typed, (row = new Map()));
      let fit = row.get(word);
      if (fit === undefined) row.set(word, (fit = fitOf(typed, word, generous)));
      return fit;
    };
    return entries.flatMap((entry) => {
      const [best] = readings
        .map((words) => ({ words, ...rank(entry, words, fits) }))
        .filter(({ words, missing }) => (generous ? missing * 2 <= words.length : !missing))
        .filter(({ hits }) => hits.length > 0)
        .sort((a, b) => compare(a.rank, b.rank));
      return best ? [{ entry, hits: best.hits, rank: best.rank }] : [];
    });
  }

  return (typed, limit) => {
    const words = wordsOf(typed).map(({ text }) => text);
    if (!words.length) return [];
    // One space less, for a word that was torn apart.
    const joined = words
      .slice(1)
      .map((word, index) => [
        ...words.slice(0, index),
        `${words[index]}${word}`,
        ...words.slice(index + 2),
      ]);
    let found = find([words], false);
    if (!found.length) found = find(joined, false);
    const complete = found.length > 0;
    if (!complete) found = find([words, ...joined], true);
    return found
      .sort((a, b) => compare(a.rank, b.rank))
      .slice(0, limit)
      .map(({ entry, hits }) => ({
        text: entry.text,
        parts: partsOf(entry.text, hits),
        complete,
      }));
  };
}

function partsOf(text: string, hits: Word[]): Match["parts"] {
  const parts: Match["parts"] = [];
  let at = 0;
  for (const { start, end } of [...hits].sort((a, b) => a.start - b.start)) {
    if (end <= at) continue;
    if (start > at) parts.push({ text: text.slice(at, start), hit: false });
    parts.push({ text: text.slice(Math.max(start, at), end), hit: true });
    at = end;
  }
  if (at < text.length) parts.push({ text: text.slice(at), hit: false });
  return parts;
}
