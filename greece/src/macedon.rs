//! Macedon: Philip and his son Alexander, by his words and his deeds, by
//! which (as Cicero held) men are judged. Each deed and each word is cited
//! to its passage: Arrian's Anabasis first, the main source, written from
//! Ptolemy's and Aristobulus' memoirs; Plutarch's Life, Diodorus' book 17
//! and Curtius where Arrian is silent. What was said is in our own
//! rendering, not a modern translator's.

use crate::Source;
use crate::{ΑΘΗΝΑ, ΑΜΜΩΝ, ΑΡΙΣΤΟΤΕΛΗΣ, ΑΧΙΛΛΕΥΣ, ΖΕΥΣ, ΗΡΑΚΛΗΣ, ΝΗΡΗΙΔΕΣ, ΠΟΣΕΙΔΩΝ, ΠΡΩΤΕΣΙΛΑΟΣ};

use std::sync::Arc;

use daemon::ArcDaemon;
use daemon::BoxDaemon;
use daemon::Daemon;
use daemon::Deed;

const ΦΙΛΙΠΠΟΣ: &Daemon<Source> = &Daemon {
    names: &[name::Name::Φίλιππος],
    words: &[],
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

/// Alexandros, "defender of men".
pub const ΑΛΕΞΑΝΔΡΟΣ: &Daemon<Source> = &Daemon {
    names: &[name::Name::Ἀλέξανδρος],
    words: WORDS,
    deeds: DEEDS,

    father: Some(ΦΙΛΙΠΠΟΣ),
    mother: None,
    teacher: Some(ΑΡΙΣΤΟΤΕΛΗΣ),

    predecessor: Some(ΦΙΛΙΠΠΟΣ),
};

const fn deed(desc: &'static str, srcs: &'static [Source]) -> Deed<'static, Source> {
    Deed { desc, srcs, daemons: &[] }
}

/// A deed that touched the gods or heroes: those he sacrificed to or
/// honoured in the passages cited.
const fn rite(desc: &'static str, srcs: &'static [Source], daemons: &'static [&'static Daemon<'static, Source>]) -> Deed<'static, Source> {
    Deed { desc, srcs, daemons }
}

// Macedonia and Greece, 336–335 BC.
pub const ACCESSION: Deed<Source> = deed("Philip II is murdered in the theatre at Aegae; Alexander, twenty, is king", &[Source::diodorus(16, 94), Source::arrian(1, 1)]);
pub const THE_THRONE: Deed<Source> = deed("At Pella he secures the throne", &[Source::arrian(1, 1), Source::plutarch(11)]);
pub const HEGEMON: Deed<Source> = deed("The League of Corinth names him hegemon for the war on Persia", &[Source::arrian(1, 1), Source::diodorus(17, 4)]);
pub const NORTH: Deed<Source> = deed("From Amphipolis he marches north against the Thracians", &[Source::arrian(1, 1)]);
pub const THE_WAGONS: Deed<Source> = deed("The Thracians roll wagons down the pass; the phalanx opens ranks or lies under its shields", &[Source::arrian(1, 1)]);
pub const THE_DANUBE: Deed<Source> = deed("He crosses the Danube by night on hide floats and scatters the Getae", &[Source::arrian(1, 4)]);
pub const PELIUM: Deed<Source> = deed("He breaks the Illyrians at a mountain fortress", &[Source::arrian(1, 5), Source::arrian(1, 6)]);
pub const THEBES: Deed<Source> = deed("Thebes revolts on a rumour of his death; he razes it, sparing Pindar's house", &[Source::arrian(1, 9), Source::plutarch(11)]);

// Asia Minor, 334–333 BC.
// Before setting out, the sacrifice to Olympian Zeus; at Elaeus to
// Protesilaus; mid-strait a bull to Poseidon and the Nereids; ashore,
// altars to Zeus of safe landings, Athena and Heracles.
pub const THE_HELLESPONT: Deed<Source> = rite("The army crosses the Hellespont to Asia", &[Source::arrian(1, 11)], &[ΖΕΥΣ, ΠΡΩΤΕΣΙΛΑΟΣ, ΠΟΣΕΙΔΩΝ, ΝΗΡΗΙΔΕΣ, ΑΘΗΝΑ, ΗΡΑΚΛΗΣ]);
pub const ACHILLES_TOMB: Deed<Source> = rite("At Ilion he honours Achilles' tomb and takes a shield from Athena's temple", &[Source::arrian(1, 11), Source::arrian(1, 12)], &[ΑΧΙΛΛΕΥΣ, ΑΘΗΝΑ]);
// Three hundred Persian panoplies sent to Athena on the Acropolis (1.16).
pub const THE_GRANICUS: Deed<Source> = rite("His first battle with the Persians: he leads the Companions across the river", &[Source::arrian(1, 14), Source::arrian(1, 15), Source::arrian(1, 16), Source::plutarch(16)], &[ΑΘΗΝΑ]);
pub const SARDIS: Deed<Source> = deed("The Lydian capital surrenders", &[Source::arrian(1, 17)]);
pub const EPHESUS: Deed<Source> = deed("He restores Ephesus' democracy", &[Source::arrian(1, 17)]);
pub const MILETUS: Deed<Source> = deed("Miletus is taken by storm while his fleet holds the harbour", &[Source::arrian(1, 19)]);
pub const HALICARNASSUS: Deed<Source> = deed("A long siege of Halicarnassus; Memnon escapes by sea. He disbands his fleet", &[Source::arrian(1, 20), Source::arrian(1, 23)]);
pub const LYCIA: Deed<Source> = deed("Lycia's cities come over", &[Source::arrian(1, 24)]);
pub const MOUNT_CLIMAX: Deed<Source> = deed("Wintering at Phaselis; on the march out, the sea draws back at Mount Climax", &[Source::arrian(1, 24), Source::arrian(1, 26)]);
pub const PERGE: Deed<Source> = deed("Pamphylia submits", &[Source::arrian(1, 26)]);
pub const ASPENDOS: Deed<Source> = deed("Aspendos reneges on its terms and pays double", &[Source::arrian(1, 27)]);
pub const SIDE: Deed<Source> = deed("A garrison left at Side", &[Source::arrian(1, 26)]);
pub const SAGALASSOS: Deed<Source> = deed("He storms the Pisidians' hill", &[Source::arrian(1, 28)]);
pub const CELAENAE: Deed<Source> = deed("The citadel of Celaenae surrenders; Antigonus is made satrap of Phrygia", &[Source::arrian(1, 29)]);
// Thunder and lightning that night; he sacrificed to Zeus the King (2.3).
pub const THE_KNOT: Deed<Source> = rite("At Gordium he cuts, or unties, the Gordian knot", &[Source::arrian(2, 3), Source::plutarch(18), Source::curtius(3, 1)], &[ΖΕΥΣ]);
pub const ANCYRA: Deed<Source> = deed("Paphlagonia submits at Ancyra", &[Source::arrian(2, 4)]);
pub const THE_CILICIAN_GATES: Deed<Source> = deed("The Cilician Gates are abandoned to him", &[Source::arrian(2, 4)]);
pub const THE_CYDNUS: Deed<Source> = deed("At Tarsus a swim in the Cydnus nearly kills him with fever", &[Source::arrian(2, 4), Source::plutarch(19)]);
pub const SOLI: Deed<Source> = deed("Soli is fined for its Persian sympathies", &[Source::arrian(2, 5)]);
pub const ISSUS: Deed<Source> = deed("He routs Darius III himself, and takes his mother, wife and daughters", &[Source::arrian(2, 10), Source::arrian(2, 11), Source::arrian(2, 12)]);

// The Levant and Egypt, 332–331 BC.
pub const TERMS_REFUSED: Deed<Source> = deed("At Marathus Darius writes offering terms; he refuses", &[Source::arrian(2, 14)]);
pub const BYBLOS: Deed<Source> = deed("The Phoenician cities open their gates", &[Source::arrian(2, 15)]);
pub const THE_GARDENER: Deed<Source> = deed("At Sidon he sets a gardener of the royal line on its throne", &[Source::curtius(4, 1), Source::diodorus(17, 47)]);
// The siege began when Tyre refused him the temple of Heracles (2.16);
// it ended with his sacrifice and procession to Heracles (2.24).
pub const TYRE: Deed<Source> = rite("Seven months' siege of Tyre; he builds a mole half a mile into the sea", &[Source::arrian(2, 16), Source::arrian(2, 18), Source::arrian(2, 24)], &[ΗΡΑΚΛΗΣ]);
pub const GAZA: Deed<Source> = deed("Two months' siege of Gaza; he is wounded in the shoulder", &[Source::arrian(2, 26), Source::arrian(2, 27)]);
pub const PELUSIUM: Deed<Source> = deed("Egypt welcomes him from Persian rule", &[Source::arrian(3, 1)]);
pub const PHARAOH: Deed<Source> = deed("At Memphis he sacrifices to Apis, and is held to be pharaoh", &[Source::arrian(3, 1)]);
pub const ALEXANDRIA: Deed<Source> = deed("He lays out Alexandria, marking its walls in barley meal", &[Source::arrian(3, 1), Source::arrian(3, 2)]);
pub const INTO_THE_DESERT: Deed<Source> = deed("West along the coast to Paraetonium, then south into the desert", &[Source::arrian(3, 3)]);
// He went "partly to emulate Perseus and Heracles", who had consulted the
// oracle, being descended from both (3.3).
pub const AMMON: Deed<Source> = rite("At Siwa the oracle of Ammon greets him as the god's son", &[Source::arrian(3, 3), Source::arrian(3, 4), Source::plutarch(27)], &[ΑΜΜΩΝ, ΗΡΑΚΛΗΣ]);
pub const EGYPT_SETTLED: Deed<Source> = deed("Back at Memphis he settles Egypt's government", &[Source::arrian(3, 5)]);
pub const TYRE_GAMES: Deed<Source> = rite("Games and sacrifices at Tyre before the march east", &[Source::arrian(3, 6)], &[ΗΡΑΚΛΗΣ]);

// Mesopotamia and Persis, 331–330 BC.
pub const THE_EUPHRATES: Deed<Source> = deed("At Thapsacus he crosses the Euphrates on bridges", &[Source::arrian(3, 7)]);
pub const GAUGAMELA: Deed<Source> = deed("1 October: at Gaugamela Darius flees again; the Persian empire is his", &[Source::arrian(3, 11), Source::arrian(3, 15), Source::plutarch(33)]);
pub const ARBELA: Deed<Source> = deed("At Arbela he takes Darius's baggage and treasure", &[Source::arrian(3, 15)]);
pub const BABYLON: Deed<Source> = deed("Babylon opens its gates; a month's rest", &[Source::arrian(3, 16), Source::curtius(5, 1)]);
pub const SUSA: Deed<Source> = deed("At Susa, fifty thousand talents of silver", &[Source::arrian(3, 16)]);
pub const THE_PERSIAN_GATES: Deed<Source> = deed("Ariobarzanes holds the Persian Gates until a herdsman shows him a way round", &[Source::arrian(3, 18), Source::curtius(5, 4)]);
pub const PERSEPOLIS: Deed<Source> = deed("He takes the treasury of Persepolis; months later the palace burns", &[Source::arrian(3, 18), Source::plutarch(38)]);
pub const PASARGADAE: Deed<Source> = deed("Cyrus's tomb at Pasargadae, and more treasure", &[Source::arrian(3, 18)]);

// The pursuit of Darius and the upper satrapies, 330–329 BC.
pub const ECBATANA: Deed<Source> = deed("At Ecbatana he discharges the Greek allies and pursues Darius", &[Source::arrian(3, 19)]);
pub const RHAGAE: Deed<Source> = deed("Eleven days' forced march to Rhagae; five days' rest", &[Source::arrian(3, 20)]);
pub const BESSUS_SEIZES: Deed<Source> = deed("At the Caspian Gates, news that Bessus has seized Darius", &[Source::arrian(3, 20), Source::arrian(3, 21)]);
pub const DARIUS_DIES: Deed<Source> = deed("Darius is found dying in a cart, murdered by Bessus", &[Source::arrian(3, 21), Source::plutarch(43)]);
pub const HYRCANIA: Deed<Source> = deed("In Hyrcania Darius's Greek mercenaries surrender", &[Source::arrian(3, 23), Source::arrian(3, 24)]);
pub const SATIBARZANES: Deed<Source> = deed("Satibarzanes of Aria submits, then revolts", &[Source::arrian(3, 25)]);
pub const ARTACOANA: Deed<Source> = deed("He crushes Satibarzanes' revolt and founds Alexandria in Aria", &[Source::arrian(3, 25)]);
pub const PHILOTAS: Deed<Source> = deed("The Philotas affair: Philotas is executed, Parmenion killed", &[Source::arrian(3, 26), Source::curtius(6, 7)]);
pub const ARACHOSIA: Deed<Source> = deed("Alexandria in Arachosia, on the road to India", &[Source::arrian(3, 28)]);
pub const THROUGH_THE_SNOW: Deed<Source> = deed("North through the snow", &[Source::arrian(3, 28)]);
pub const CAUCASUS: Deed<Source> = deed("He founds Alexandria in the Caucasus at the foot of the Hindu Kush", &[Source::arrian(3, 28)]);
pub const THE_HINDU_KUSH: Deed<Source> = deed("Over the Hindu Kush in spring, the army eating its pack animals", &[Source::arrian(3, 28), Source::curtius(7, 3)]);

// Bactria and Sogdiana, 329–327 BC.
pub const DRAPSAKA: Deed<Source> = deed("The army comes down out of the mountains at Drapsaka", &[Source::arrian(3, 29)]);
pub const AORNOS_BACTRIA: Deed<Source> = deed("Aornos, a Bactrian fort, is taken", &[Source::arrian(3, 29)]);
pub const BACTRA: Deed<Source> = deed("Bactra falls; Bessus flees across the Oxus", &[Source::arrian(3, 29)]);
pub const THE_OXUS: Deed<Source> = deed("Five days crossing the Oxus on stuffed hides; Bessus is handed over", &[Source::arrian(3, 29), Source::arrian(3, 30)]);
pub const MARACANDA: Deed<Source> = deed("Maracanda, the Sogdian capital", &[Source::arrian(3, 30)]);
pub const CYROPOLIS: Deed<Source> = deed("He enters Cyropolis by a dry riverbed and is hit by a stone", &[Source::arrian(4, 3)]);
pub const THE_FARTHEST: Deed<Source> = deed("He founds Alexandria \"the Farthest\", crosses the Jaxartes and routs the Scythians", &[Source::arrian(4, 1), Source::arrian(4, 4)]);
pub const CLEITUS: Deed<Source> = deed("Drunk, he kills Cleitus, who saved his life at the Granicus", &[Source::arrian(4, 8), Source::arrian(4, 9), Source::plutarch(51)]);
pub const NAUTAKA: Deed<Source> = deed("Winter quarters at Nautaka", &[Source::arrian(4, 18)]);
pub const THE_SOGDIAN_ROCK: Deed<Source> = deed("Three hundred climbers scale the Sogdian Rock by night; there he meets Roxana", &[Source::arrian(4, 18), Source::arrian(4, 19)]);
pub const CHORIENES: Deed<Source> = deed("He fills a ravine to reach the Rock of Chorienes; Chorienes surrenders", &[Source::arrian(4, 21)]);
pub const ROXANA: Deed<Source> = deed("He marries Roxana; the pages' plot; Callisthenes arrested", &[Source::arrian(4, 13), Source::arrian(4, 14), Source::plutarch(47)]);

// India, 327–326 BC.
pub const TOWARD_INDIA: Deed<Source> = deed("Back over the Hindu Kush toward India", &[Source::arrian(4, 22)]);
pub const THE_ARMY_DIVIDED: Deed<Source> = deed("He splits the army; Hephaestion takes the road to the Indus", &[Source::arrian(4, 22)]);
pub const MASSAGA: Deed<Source> = deed("The Assacenians' stronghold at Massaga; he is wounded in the ankle", &[Source::arrian(4, 26), Source::arrian(4, 27)]);
pub const BAZIRA: Deed<Source> = deed("Bazira, in the Swat valley", &[Source::arrian(4, 27), Source::arrian(4, 28)]);
pub const ORA: Deed<Source> = deed("Ora, in the Swat valley", &[Source::arrian(4, 27)]);
pub const AORNOS: Deed<Source> = deed("He takes Aornos, the rock Heracles failed to take", &[Source::arrian(4, 28), Source::arrian(4, 30)]);
pub const THE_INDUS: Deed<Source> = deed("He crosses the Indus on Hephaestion's bridge of boats", &[Source::arrian(5, 3)]);
pub const TAXILA: Deed<Source> = deed("At Taxila King Omphis welcomes him with elephants", &[Source::arrian(5, 3), Source::arrian(5, 8)]);
pub const THE_HYDASPES: Deed<Source> = deed("He crosses the Hydaspes in a storm and defeats Porus and his elephants; Bucephalus dies", &[Source::arrian(5, 12), Source::arrian(5, 18), Source::arrian(5, 19)]);
pub const THE_ACESINES: Deed<Source> = deed("A flooded crossing of the Acesines", &[Source::arrian(5, 20)]);
pub const SANGALA: Deed<Source> = deed("Sangala, the Cathaeans' city, stormed", &[Source::arrian(5, 22), Source::arrian(5, 24)]);
pub const THE_HYPHASIS: Deed<Source> = deed("At the Hyphasis the army will go no further. He sulks three days, raises twelve altars, and turns back", &[Source::arrian(5, 25), Source::arrian(5, 28), Source::arrian(5, 29)]);

// The return, 326–323 BC.
pub const THE_FLEET: Deed<Source> = deed("On the Hydaspes he builds a fleet and sails downriver", &[Source::arrian(6, 1), Source::arrian(6, 2)]);
pub const THE_MALLI: Deed<Source> = deed("First over the Mallian wall, he is shot through the lung", &[Source::arrian(6, 9), Source::arrian(6, 10), Source::plutarch(63)]);
pub const THE_OCEAN: Deed<Source> = deed("From Patala in the Indus delta he sails out onto the Ocean", &[Source::arrian(6, 18), Source::arrian(6, 19)]);
pub const GEDROSIA: Deed<Source> = deed("Across the Gedrosian desert to Pura: much of the army dies of thirst. Offered a helmet of water, he pours it out", &[Source::arrian(6, 24), Source::arrian(6, 26)]);
pub const CARMANIA: Deed<Source> = deed("In Carmania Nearchus' fleet comes in safe; a week of revels", &[Source::arrian(6, 28), Source::plutarch(67)]);
pub const CYRUS_TOMB: Deed<Source> = deed("He finds Cyrus's tomb robbed and has it restored", &[Source::arrian(6, 29)]);
pub const PERSEPOLIS_AGAIN: Deed<Source> = deed("Back past the ruin of the palace at Persepolis", &[Source::arrian(6, 30)]);
pub const THE_WEDDINGS: Deed<Source> = deed("At Susa, mass weddings: his officers marry Persian noblewomen", &[Source::arrian(7, 4)]);
pub const OPIS: Deed<Source> = deed("The army mutinies at Opis; he reconciles with it at a banquet", &[Source::arrian(7, 8), Source::arrian(7, 11)]);
pub const HEPHAESTION: Deed<Source> = deed("At Ecbatana Hephaestion dies", &[Source::arrian(7, 14)]);
pub const DEATH: Deed<Source> = deed("He dies at Babylon in Nebuchadnezzar's palace in June, aged thirty-two", &[Source::arrian(7, 25), Source::arrian(7, 28), Source::plutarch(76)]);

/// Every deed, in the order he did them.
pub const DEEDS: &[Deed<Source>] = &[
    ACCESSION, THE_THRONE, HEGEMON, NORTH, THE_WAGONS, THE_DANUBE, PELIUM, THEBES,
    THE_HELLESPONT, ACHILLES_TOMB, THE_GRANICUS, SARDIS, EPHESUS, MILETUS, HALICARNASSUS, LYCIA, MOUNT_CLIMAX,
    PERGE, ASPENDOS, SIDE, SAGALASSOS, CELAENAE, THE_KNOT, ANCYRA, THE_CILICIAN_GATES, THE_CYDNUS, SOLI, ISSUS,
    TERMS_REFUSED, BYBLOS, THE_GARDENER, TYRE, GAZA, PELUSIUM, PHARAOH, ALEXANDRIA, INTO_THE_DESERT, AMMON, EGYPT_SETTLED, TYRE_GAMES,
    THE_EUPHRATES, GAUGAMELA, ARBELA, BABYLON, SUSA, THE_PERSIAN_GATES, PERSEPOLIS, PASARGADAE,
    ECBATANA, RHAGAE, BESSUS_SEIZES, DARIUS_DIES, HYRCANIA, SATIBARZANES, ARTACOANA, PHILOTAS, ARACHOSIA, THROUGH_THE_SNOW, CAUCASUS, THE_HINDU_KUSH,
    DRAPSAKA, AORNOS_BACTRIA, BACTRA, THE_OXUS, MARACANDA, CYROPOLIS, THE_FARTHEST, CLEITUS, NAUTAKA, THE_SOGDIAN_ROCK, CHORIENES, ROXANA,
    TOWARD_INDIA, THE_ARMY_DIVIDED, MASSAGA, BAZIRA, ORA, AORNOS, THE_INDUS, TAXILA, THE_HYDASPES, THE_ACESINES, SANGALA, THE_HYPHASIS,
    THE_FLEET, THE_MALLI, THE_OCEAN, GEDROSIA, CARMANIA, CYRUS_TOMB, PERSEPOLIS_AGAIN, THE_WEDDINGS, OPIS, HEPHAESTION, DEATH,
];

/// What he said, each where it's told, in order of when.
pub const WORDS: &[Source] = &[
    // At Corinth, 336, to those who wondered at his admiring the Cynic
    // who had asked him only to stand out of his sun.
    Source::plutarch(14).said("Were I not Alexander, I would be Diogenes"),
    // At Ilion, 334.
    Source::arrian(1, 12).said("Happy Achilles, who had Homer to proclaim him"),
    // At Gordium, 333, of the knot (Curtius; Arrian gives both versions).
    Source::curtius(3, 1).said("It makes no difference how it is loosed"),
    // At Tyre, 332, to Parmenion, who would take Darius's terms.
    Source::arrian(2, 25).said("So would I, were I Parmenion"),
    // Before Gaugamela, 331, to Parmenion, who urged a night attack.
    Source::arrian(3, 10).said("I will not steal a victory"),
    // At the Hydaspes, 326, to Porus, taken; Porus answered: as a king.
    Source::arrian(5, 19).said("How would you have me treat you?"),
    // At the Hyphasis, 326, to the army that would go no further.
    Source::arrian(5, 26).said("For a man of spirit there is no end to labours, but the noble deeds they lead to"),
    // At Opis, 324, to the army in mutiny.
    Source::arrian(7, 9).said("Philip found you wanderers in hides, herding a few sheep on the mountains"),
    // At Babylon, 323, asked to whom he left his kingdom.
    Source::arrian(7, 26).said("To the strongest"),
];

#[uniffi::export]
pub fn arc_defender_of_men() -> ArcDaemon {
    Arc::unwrap_or_clone(ΑΛΕΞΑΝΔΡΟΣ.new_arc().unwrap())
}

#[uniffi::export]
pub fn box_defender_of_men() -> BoxDaemon {
    *ΑΛΕΞΑΝΔΡΟΣ.new_box().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every deed and word is cited, and reads as a citation.
    #[test]
    fn words_and_deeds() {
        assert!(ΑΛΕΞΑΝΔΡΟΣ.deeds.iter().all(|d| !d.srcs.is_empty() && !d.desc.is_empty()));
        assert_eq!(ΑΛΕΞΑΝΔΡΟΣ.words.last().unwrap().to_string(), "“To the strongest” (Arrian, Anabasis 7.26)");
        assert_eq!(THE_KNOT.srcs[0].to_string(), "Arrian, Anabasis 2.3");
        assert_eq!(Source::plutarch(14).to_string(), "Plutarch, Alexander 14");
        assert_eq!(ΑΛΕΞΑΝΔΡΟΣ.teacher.unwrap().names, &[name::Name::Ἀριστοτέλης]);
    }
}
