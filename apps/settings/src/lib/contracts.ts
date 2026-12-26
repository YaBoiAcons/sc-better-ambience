import list from "./contracts.txt?raw";

/**
 * Titles of contracts in Star Citizen Alpha 5.0, one per line. Names of persons and places that
 * the game fills in are left out.
 */
export const CONTRACTS: readonly string[] = list.split("\n").filter(Boolean);
