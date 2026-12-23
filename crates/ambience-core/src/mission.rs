//! Guesses the kind of a contract.
//!
//! The game sends the title and the current objective of the tracked contract, but no category.
//! The texts are matched against keywords instead. A title counts more than an objective, because
//! objectives of any contract can mention travel, packages or hostiles.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionCategory {
    Bounty,
    Combat,
    Rescue,
    Salvage,
    Mining,
    Racing,
    Delivery,
    Hauling,
    Investigation,
    #[default]
    Other,
}

const TITLE_WEIGHT: usize = 3;
const OBJECTIVE_WEIGHT: usize = 1;

/// Keywords in lower case, English and German. On a tie the earlier category wins, so the more
/// intense one comes first. A trailing or leading space makes a keyword match whole words only.
const KEYWORDS: &[(MissionCategory, &[&str])] = &[
    (
        MissionCategory::Bounty,
        &[
            "bounty",
            "track down",
            "put a stop to",
            "cease and desist",
            "gang leader",
            "most wanted",
            "kill target",
            "kopfgeld",
            "gesucht",
            "zielperson",
        ],
    ),
    (
        MissionCategory::Combat,
        &[
            "hostile",
            "reprisal",
            "retake",
            "eliminate",
            "neutralize",
            "neutralise",
            "threat",
            "attack",
            "gauntlet",
            "strike group",
            "defend",
            "security sweep",
            "patrol",
            "ambush",
            "call to arms",
            "criminal",
            "establishing security",
            "support ship",
            "raid",
            "assault",
            "hijack",
            "destroy",
            "pirate",
            "nine tails",
            "combat",
            "mercenary",
            "feind",
            "angriff",
            "verteidig",
            "eliminier",
            "ausschalten",
            "bedrohung",
            "patrouille",
            "überfall",
            "kampf",
            "söldner",
            "pirat",
        ],
    ),
    (
        MissionCategory::Rescue,
        &[
            "distress",
            "rescue",
            "medical",
            "evacuat",
            "search and rescue",
            "rettung",
            "notruf",
            "in not",
            "evakuier",
            "medizin",
        ],
    ),
    (
        MissionCategory::Salvage,
        &["salvage", "wreck", "scrap", "ucm order", "derelict", "bergung", "wrack", "schrott"],
    ),
    (
        MissionCategory::Mining,
        &[
            "mining",
            "mine ",
            "miner",
            " ore ",
            "mineral",
            "refined",
            "quantanium",
            "harvest",
            "bergbau",
            "abbau",
            " erz",
            "raffinier",
            "schürf",
        ],
    ),
    (
        MissionCategory::Racing,
        &["racing", " race ", "time trial", "checkpoint run", "rennen", "zeitfahren"],
    ),
    (
        MissionCategory::Delivery,
        &["delivery", "deliver", "courier", "package", "parcel", "liefer", "paket", "kurier"],
    ),
    (
        MissionCategory::Hauling,
        &[
            "haul",
            "cargo",
            "freight",
            "supply",
            "supplies",
            "shipment",
            "fracht",
            "transport",
            "ladung",
            "versorgung",
        ],
    ),
    (
        MissionCategory::Investigation,
        &[
            "investigat",
            "missing",
            "locate",
            "intel",
            "data",
            "dossier",
            "search for",
            "ermittl",
            "vermisst",
            "untersuch",
            "daten",
            "aufspüren",
        ],
    ),
];

/// Returns the category whose keywords fit best, or [`MissionCategory::Other`].
pub fn classify(title: &str, objective: &str) -> MissionCategory {
    let title = searchable(title);
    let objective = searchable(objective);
    let mut best = (MissionCategory::Other, 0);
    for (category, keywords) in KEYWORDS {
        let hits = |text: &str| keywords.iter().filter(|word| text.contains(*word)).count();
        let score = hits(&title) * TITLE_WEIGHT + hits(&objective) * OBJECTIVE_WEIGHT;
        if score > best.1 {
            best = (*category, score);
        }
    }
    best.0
}

/// Lower case with every separator as a space and a space at both ends.
fn searchable(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    out.extend(
        text.chars()
            .flat_map(char::to_lowercase)
            .map(|c| if c.is_alphanumeric() { c } else { ' ' }),
    );
    out.push(' ');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_from_the_game_get_the_expected_category() {
        use MissionCategory::*;
        for (title, expected) in [
            ("RSI Disc. Month: Important Supply Haul", Hauling),
            ("RSI Disc. Month: Ling Small Haul", Hauling),
            ("RSI Disc. Month: Ling Supply Delivery", Delivery),
            ("RSI Disc. Month: Courier Run (Exp. E)", Delivery),
            ("RSI Disc. Month: Package Recovery (Exp. S)", Delivery),
            ("RSI Disc. Month: UCM Order (M)", Salvage),
            ("RSI Disc. Month: Procure Refined Iron", Mining),
            ("RSI Disc. Month: Yellow Lvl. - Support Ship", Combat),
            ("RSI Disc. Month: Clear Hostiles from Site", Combat),
            ("RSI Disc. Month: Orange Lvl. - Neutralize Threats", Combat),
            ("RSI Disc. Month: Recover Package from Hijackers", Combat),
            ("Tactical Strike Group Needed", Combat),
            ("Retake Platforms From Nine Tails", Combat),
            ("Combat Gauntlet - Scenario #5", Combat),
            ("RSI Disc. Month: Take Out Gang Leader", Bounty),
            ("Track Down Example Name", Bounty),
            ("Cease and Desist - (Example Name)", Bounty),
            ("Pilot in Distress", Rescue),
            ("Retrieve Additional Smuggler Intel", Investigation),
            ("Jorrit Dossier: Updated Seismic Data", Investigation),
        ] {
            assert_eq!(classify(title, ""), expected, "{title}");
        }
    }

    #[test]
    fn german_titles_are_recognised() {
        assert_eq!(classify("Kopfgeld: Beispielname", ""), MissionCategory::Bounty);
        assert_eq!(classify("Frachttransport nach Area18", ""), MissionCategory::Hauling);
        assert_eq!(classify("Bergung eines Wracks", ""), MissionCategory::Salvage);
    }

    #[test]
    fn the_title_outweighs_the_objective() {
        let category = classify("Small Cargo Haul", "Destroy nothing, deliver 3/5 boxes");
        assert_eq!(category, MissionCategory::Hauling);
    }

    #[test]
    fn the_objective_decides_when_the_title_says_nothing() {
        assert_eq!(classify("A Favour", "Defeat hostile ships"), MissionCategory::Combat);
    }

    #[test]
    fn unknown_texts_are_other() {
        assert_eq!(classify("", ""), MissionCategory::Other);
        assert_eq!(classify("Project Hyperion", ""), MissionCategory::Other);
    }
}
