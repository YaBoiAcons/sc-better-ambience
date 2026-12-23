//! Guesses the kind of a contract.
//!
//! The game sends the title and the current objective of the tracked contract, but no category.
//! The texts are matched against keywords instead. A title counts more than an objective, because
//! objectives of any contract can mention travel, packages or hostiles.
//!
//! The objective also tells when a contract turns into a fight.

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

/// Keywords in lower case, one line per language: English, German, French, Spanish, Italian. A
/// word that several languages share stands only once. On a tie the earlier category wins, so the
/// more intense one comes first. A space makes a keyword start or end with a whole word.
#[rustfmt::skip]
const KEYWORDS: &[(MissionCategory, &[&str])] = &[
    (MissionCategory::Bounty, &[
        "bounty", "track down", "put a stop to", "cease and desist", "gang leader", "most wanted",
        "kill target", " wanted by ",
        "kopfgeld", "zielperson",
        " prime ", " primes ", " traque",
        "recompensa", " se busca por ", "rastrea a",
        " taglia ", " taglie ",
    ]),
    (MissionCategory::Combat, &[
        "hostile", "reprisal", "retake", "eliminat", "neutrali", "threat", "attack", "gauntlet",
        "strike group", "defend", "security sweep", "patrol", "ambush", "call to arms",
        "criminal", "establishing security", "support ship", "raid", "assault", "hijack",
        "destroy", "pirate", "nine tails", "combat", "mercenary",
        "feind", "angriff", "verteidig", "eliminier", "ausschalten", "bedrohung", "patrouill",
        "überfall", "kampf", "söldner", " pirat ",
        "ennemi", "attaqu", "défend", "défense", "élimin", " eliminer", " eliminez", "menace",
        "embuscade", "assaut", "détrui", "criminel", "mercenaire",
        "hostil", "enemig", " ataque", " atac", "defiend", "defend", "defensa", " elimina ",
        " eliminar ", "amenaza", "patrulla", "emboscada", "asalto", "destru", "mercenari",
        " pirata ", " piratas ",
        " ostil", "nemic", "attacc", "difend", "difes", "minacci", "pattugli", "imboscata",
        "assalto", "distrugg", " pirati ",
    ]),
    (MissionCategory::Rescue, &[
        "distress", "rescue", "medical", "evacuat", "search and rescue",
        "rettung", "notruf", " in not ", "evakuier", "medizin",
        "détresse", "secours", "sauvetage", "médic", "évacu",
        "rescate", "rescat", "socorro", "auxilio", " apuros ", "evacua",
        "soccors", "salvataggio", " medic", " difficoltà ",
    ]),
    (MissionCategory::Salvage, &[
        "salvage", "wreck", "scrap", "ucm order", "derelict",
        "bergung", "wrack", "schrott",
        "recyclage", "recycleur", "épave", "ferraille",
        "reciclad", "reciclaje", "chatarra", " pecio",
        "relitt", "rottam", "recuperator",
    ]),
    (MissionCategory::Mining, &[
        "mining", " mine ", " miner", " ore ", "mineral", "refined", "quantanium", "harvest",
        "bergbau", "abbau", " erz", "raffinier", "schürf",
        "minage", " minier", "raffiné", "récolte",
        "minería", " refinad", "extracción", "cosecha",
        "estrazion", " raffinat",
    ]),
    (MissionCategory::Racing, &[
        "racing", " race ", "time trial", "checkpoint run",
        "rennen", "zeitfahren",
        " course de ", " de course ", " la course ", " courses ", "contre la montre",
        " carrera ", " carreras ", "contrarreloj",
        " gara ", " gare ", " corsa ", " corse ",
    ]),
    (MissionCategory::Delivery, &[
        "deliver", "courier", "package", "parcel",
        "liefer", "paket", "kurier",
        "livraison", " livrer ", " livrez ", " colis ", "coursier",
        "entrega", "paquete", "mensajer",
        "consegn", " pacco ", " pacchi ", "corriere",
    ]),
    (MissionCategory::Hauling, &[
        "haul", "cargo", "freight", "supply", "supplies", "shipment",
        "fracht", "transport", "ladung", "versorgung",
        " fret ", "cargaison", "marchandise", "approvisionnement", "ravitaillement",
        " carga ", " cargas ", "cargamento", "suministro", "abastec", "mercancía", " envío",
        " carico ", " carichi ", "trasport", "fornitur", "riforniment", "spedizion", " merce ",
        " merci ",
    ]),
    (MissionCategory::Investigation, &[
        "investigat", "missing", "locate", " intel ", " data ", "dossier", "search for",
        "ermittl", "vermisst", "untersuch", "daten", "aufspüren",
        "enquêt", " disparu", " localis", " données ", "renseignement",
        " investiga", "desaparecid", " localiza", " datos ",
        " indag", " scompars", " mancante ", " dati ", "rintracci", "localizz",
    ]),
    // Words with several meanings. They only count if nothing above fits as well: "cargo pilot
    // wanted" is no bounty, and "recupero" stands for salvage as well as for picking things up.
    (MissionCategory::Bounty, &[
        " wanted ", " gesucht ", " recherché ", " se busca ", " ricercato ",
    ]),
    (MissionCategory::Salvage, &[" recupero "]),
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

/// Beginnings of words that ask for a fight, in English, German, French, Spanish and Italian.
#[rustfmt::skip]
const FIGHT: &[&str] = &[
    "neutrali", "elimin", "defeat", "defend", "protect", "kill",
    "beseitig", "besieg", "verteidig", "schutz", "schütz", "beschütz", "töte",
    "élimin", "vaincre", "vainque", "défend", "protég", "protèg", "tuer", "tuez",
    "derrot", "defiend", "proteg", "protej", "mata",
    "sconfigg", "difend", "uccid",
];

/// Beginnings of words that ask for a fight only together with one of [`ENEMIES`].
#[rustfmt::skip]
const CLEAR: &[&str] = &[
    "clear", "destroy", "surviv", "engage", "remain", "left",
    "säuber", "räum", "zerstör", "vernicht", "überleb", "verbleib", "übrig",
    "nettoy", "débarrass", "détrui", "restant",
    "limpi", "despej", "destru", "sobreviv",
    "cancell", "ripuli", "distrugg", "sopravviv", "rimanent", "rimast",
];

#[rustfmt::skip]
const ENEMIES: &[&str] = &[
    "hostile", "enem", "attacker", "ambush", "pirate", "outlaw", "target",
    "feind", "gegner", "angreifer", "hinterhalt", "pirat", "ziel",
    "ennemi", "assaillant", "embuscade", "cible",
    "hostil", "atacante", "emboscada", "objetivo",
    "ostil", "nemic", "aggressor", "imboscata", "bersagli",
];

/// Whether an objective asks the player to fight, such as "Neutralize Target".
///
/// The word that asks for it comes first, or last in German ("Ziel neutralisieren"). Anywhere
/// else it only describes the way there: "Locate criminals and neutralize any encountered".
pub fn is_fight(objective: &str) -> bool {
    const LABELS: &[&str] = &["optional", "optionnel", "opcional", "opzionale", "facoltativo"];
    let objective = searchable(objective);
    // The end may be a counter, as in "Hostiles Remaining: 3".
    let words: Vec<&str> = objective
        .trim_end_matches(|c: char| c.is_numeric() || c == ' ')
        .split_whitespace()
        .skip_while(|word| LABELS.contains(word))
        .collect();
    let any = |word: &str, starts: &[&str]| starts.iter().any(|start| word.starts_with(start));
    let (Some(first), Some(last)) = (words.first(), words.last()) else { return false };
    let asks_for = |starts| any(first, starts) || any(last, starts);
    asks_for(FIGHT) || (asks_for(CLEAR) && words.iter().any(|word| any(word, ENEMIES)))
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
    fn french_spanish_and_italian_titles_are_recognised() {
        use MissionCategory::*;
        for (title, expected) in [
            ("Prime certifiée : Nom d'exemple", Bounty),
            ("Éliminer un problème", Combat),
            ("Droits de recyclage", Salvage),
            ("Besoin de transporter une cargaison moyenne", Hauling),
            ("Se busca: Nombre de ejemplo", Bounty),
            ("Entrega de carga", Delivery),
            ("Se necesita piloto de carga independiente", Hauling),
            ("Asistencia médica", Rescue),
            ("Ricercato: Nome di esempio", Bounty),
            ("Lavoro di recupero: piccolo", Salvage),
            ("Recupero carico a basso rischio", Hauling),
            ("Sbandata", Other),
        ] {
            assert_eq!(classify(title, ""), expected, "{title}");
        }
    }

    #[test]
    fn words_with_several_meanings_give_way() {
        assert_eq!(classify("Unabhängiger Frachtpilot gesucht", ""), MissionCategory::Hauling);
        assert_eq!(classify("Efficient Miners Wanted", ""), MissionCategory::Mining);
        assert_eq!(classify("Gesucht: Beispielname", ""), MissionCategory::Bounty);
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
    fn fights_are_told_from_the_way_there() {
        for fight in [
            "Neutralize Target",
            "Neutralize Example Name",
            "Defeat Hostile Ships",
            "Eliminate the Ambushers",
            "Protect the Ship",
            "Defend Site",
            "Clear ArcCorp Security Post 033 of All Hostiles",
            "Hostiles Remaining: 5",
            "OPTIONAL: Neutralize Ace Pilot Before They Escape",
            "Ziel neutralisieren",
            "Verteidige die Tranquility",
            "Éliminer les hostiles",
            "Ennemis restants : 4",
            "Neutraliza el objetivo",
            "Difendi il sito",
            "Unità ostili rimanenti: 3/5",
        ] {
            assert!(is_fight(fight), "{fight}");
        }
        for calm in [
            "",
            "Go to an asteroid mining base to find the Target.",
            "Scan for all targets",
            "Prepare to Engage Targets",
            "Locate CrimeStat rated criminals and neutralize any encountered. Criminals part of \
             paid contract work do not qualify.",
            "Patrol the designated area to clear it of any hostiles.",
            "Exterminate Kopion on Hurston",
            "Destroy Server Racks",
            "Deliver 3/5 SCU of Processed Food to Pyro System",
            "Localiser la cible",
            "Ir a la zona de patrulla",
            "Raggiungi il bersaglio",
        ] {
            assert!(!is_fight(calm), "{calm}");
        }
    }

    #[test]
    fn unknown_texts_are_other() {
        assert_eq!(classify("", ""), MissionCategory::Other);
        assert_eq!(classify("Project Hyperion", ""), MissionCategory::Other);
    }
}
