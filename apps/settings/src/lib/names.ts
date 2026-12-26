import contracts from "./contracts.txt?raw";
import ships from "./ships.txt?raw";

const lines = (text: string): readonly string[] => text.split("\n").filter(Boolean);

/**
 * Titles of contracts in Star Citizen Alpha 5.0. Names of persons and places that the game fills in
 * are left out.
 */
export const CONTRACTS = lines(contracts);

/** Ships and ground vehicles as the game calls them, and the names that several of them share. */
export const SHIPS = lines(ships);
