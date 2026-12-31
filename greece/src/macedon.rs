//! Macedon: Philip and his son Alexander, by his words and his deeds, by
//! which (as Cicero held) men are judged. Each deed and each word is cited
//! to its passage: Arrian's Anabasis first, the main source, written from
//! Ptolemy's and Aristobulus' memoirs; Plutarch's Life, Diodorus' book 17
//! and Curtius where Arrian is silent. What was said is in our own
//! rendering, not a modern translator's.

use crate::Source;
use crate::{ΑΘΗΝΑ, ΑΜΜΩΝ, ΑΡΙΣΤΟΤΕΛΗΣ, ΑΧΙΛΛΕΥΣ, ΖΕΥΣ, ΗΡΑΚΛΗΣ, ΝΗΡΗΙΔΕΣ, ΠΟΣΕΙΔΩΝ, ΠΡΩΤΕΣΙΛΑΟΣ};

use std::sync::Arc;

use daemon::Citation;
use daemon::Citations;
use daemon::Daemon;
use daemon::DaemonRef;
use daemon::Deed;

const ΦΙΛΙΠΠΟΣ: &Daemon = &Daemon {
    names: &[name::Name::Φίλιππος],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

/// Alexandros, "defender of men".
pub const ΑΛΕΞΑΝΔΡΟΣ: &Daemon = &Daemon {
    names: &[name::Name::Ἀλέξανδρος],
    words: WORDS,
    deeds: DEEDS,

    father: Some(ΦΙΛΙΠΠΟΣ),
    mother: None,
    teacher: Some(ΑΡΙΣΤΟΤΕΛΗΣ),

    predecessor: Some(ΦΙΛΙΠΠΟΣ),
};

const fn deed(desc: &'static str, srcs: &'static dyn Citations) -> Deed<'static> {
    Deed { desc, srcs, daemons: &[] }
}

/// A deed that touched the gods or heroes: those he sacrificed to or
/// honoured in the passages cited.
const fn rite(desc: &'static str, srcs: &'static dyn Citations, daemons: &'static [&'static Daemon<'static>]) -> Deed<'static> {
    Deed { desc, srcs, daemons }
}

// Macedonia and Greece, 336–335 BC.
pub const ACCESSION: Deed = deed("Philip II is murdered in the theatre at Aegae; Alexander, twenty, is king", &[Source::diodorus(16, 94), Source::arrian(1, 1)]);
pub const THE_THRONE: Deed = deed("At Pella he secures the throne", &[Source::arrian(1, 1), Source::plutarch(11)]);
pub const HEGEMON: Deed = deed("The League of Corinth names him hegemon for the war on Persia", &[Source::arrian(1, 1), Source::diodorus(17, 4)]);
pub const NORTH: Deed = deed("From Amphipolis he marches north against the Thracians", &[Source::arrian(1, 1)]);
pub const THE_WAGONS: Deed = deed("The Thracians roll wagons down the pass; the phalanx opens ranks or lies under its shields", &[Source::arrian(1, 1)]);
pub const THE_DANUBE: Deed = deed("He crosses the Danube by night on hide floats and scatters the Getae", &[Source::arrian(1, 4)]);
pub const PELIUM: Deed = deed("He breaks the Illyrians at a mountain fortress", &[Source::arrian(1, 5), Source::arrian(1, 6)]);
pub const THEBES: Deed = deed("Thebes revolts on a rumour of his death; he razes it, sparing Pindar's house", &[Source::arrian(1, 9), Source::plutarch(11)]);

// Before setting out for Asia, the Macedonian Olympia, the festival
// Archelaus founded: sacrifice to Olympian Zeus and the contests (Arrian
// places them at Aegae; Diodorus at Dium, beneath Olympus, nine days of
// them, one for each Muse).
pub const THE_OLYMPIA: Deed = rite(
    "At Dium, beneath Olympus, he sacrifices to Olympian Zeus and holds the Macedonian Olympia",
    &[Source::arrian(1, 11), Source::diodorus(17, 16)],
    &[ΖΕΥΣ],
);

// Asia Minor, 334–333 BC.
// Before setting out, the sacrifice to Olympian Zeus; at Elaeus to
// Protesilaus; mid-strait a bull to Poseidon and the Nereids; ashore,
// altars to Zeus of safe landings, Athena and Heracles.
// Protesilaus was the first Greek to leap ashore at Troy, and the first
// to fall (Iliad 2.698-702); Alexander, the first ashore in Asia.
pub const THE_HELLESPONT: Deed = rite(
    "The army crosses the Hellespont to Asia",
    &[&Source::arrian(1, 11) as &dyn Citation, &homer::iliad(2, 698).to(702)],
    &[ΖΕΥΣ, ΠΡΩΤΕΣΙΛΑΟΣ, ΠΟΣΕΙΔΩΝ, ΝΗΡΗΙΔΕΣ, ΑΘΗΝΑ, ΗΡΑΚΛΗΣ],
);
pub const ACHILLES_TOMB: Deed = rite("At Ilion he honours Achilles' tomb and takes a shield from Athena's temple", &[Source::arrian(1, 11), Source::arrian(1, 12)], &[ΑΧΙΛΛΕΥΣ, ΑΘΗΝΑ]);
// Three hundred Persian panoplies sent to Athena on the Acropolis (1.16).
pub const THE_GRANICUS: Deed = rite("His first battle with the Persians: he leads the Companions across the river", &[Source::arrian(1, 14), Source::arrian(1, 15), Source::arrian(1, 16), Source::plutarch(16)], &[ΑΘΗΝΑ]);
pub const SARDIS: Deed = deed("The Lydian capital surrenders", &[Source::arrian(1, 17)]);
pub const EPHESUS: Deed = deed("He restores Ephesus' democracy", &[Source::arrian(1, 17)]);
pub const MILETUS: Deed = deed("Miletus is taken by storm while his fleet holds the harbour", &[Source::arrian(1, 19)]);
pub const HALICARNASSUS: Deed = deed("A long siege of Halicarnassus; Memnon escapes by sea. He disbands his fleet", &[Source::arrian(1, 20), Source::arrian(1, 23)]);
pub const LYCIA: Deed = deed("Lycia's cities come over", &[Source::arrian(1, 24)]);
pub const MOUNT_CLIMAX: Deed = deed("Wintering at Phaselis; on the march out, the sea draws back at Mount Climax", &[Source::arrian(1, 24), Source::arrian(1, 26)]);
pub const PERGE: Deed = deed("Pamphylia submits", &[Source::arrian(1, 26)]);
pub const ASPENDOS: Deed = deed("Aspendos reneges on its terms and pays double", &[Source::arrian(1, 27)]);
pub const SIDE: Deed = deed("A garrison left at Side", &[Source::arrian(1, 26)]);
pub const SAGALASSOS: Deed = deed("He storms the Pisidians' hill", &[Source::arrian(1, 28)]);
pub const CELAENAE: Deed = deed("The citadel of Celaenae surrenders; Antigonus is made satrap of Phrygia", &[Source::arrian(1, 29)]);
// Thunder and lightning that night; he sacrificed to Zeus the King (2.3).
pub const THE_KNOT: Deed = rite("At Gordium he cuts, or unties, the Gordian knot", &[Source::arrian(2, 3), Source::plutarch(18), Source::curtius(3, 1)], &[ΖΕΥΣ]);
pub const ANCYRA: Deed = deed("Paphlagonia submits at Ancyra", &[Source::arrian(2, 4)]);
pub const THE_CILICIAN_GATES: Deed = deed("The Cilician Gates are abandoned to him", &[Source::arrian(2, 4)]);
pub const THE_CYDNUS: Deed = deed("At Tarsus a swim in the Cydnus nearly kills him with fever", &[Source::arrian(2, 4), Source::plutarch(19)]);
pub const SOLI: Deed = deed("Soli is fined for its Persian sympathies", &[Source::arrian(2, 5)]);
pub const ISSUS: Deed = deed("He routs Darius III himself, and takes his mother, wife and daughters", &[Source::arrian(2, 10), Source::arrian(2, 11), Source::arrian(2, 12)]);
// He slept with "the Iliad of the casket", which Aristotle had corrected,
// and a dagger under his pillow, calling the poem a provision for the
// art of war (Plutarch 8); after Issus, given Darius's most precious
// casket, he said nothing was worthier of it (Plutarch 26).
pub const THE_CASKET: Deed = rite(
    "Darius's most precious casket is brought to him; he keeps in it the Iliad Aristotle corrected for him",
    &[Source::plutarch(8), Source::plutarch(26)],
    &[ΑΡΙΣΤΟΤΕΛΗΣ, ΑΧΙΛΛΕΥΣ],
);

// The Levant and Egypt, 332–331 BC.
pub const TERMS_REFUSED: Deed = deed("At Marathus Darius writes offering terms; he refuses", &[Source::arrian(2, 14)]);
pub const BYBLOS: Deed = deed("The Phoenician cities open their gates", &[Source::arrian(2, 15)]);
pub const THE_GARDENER: Deed = deed("At Sidon he sets a gardener of the royal line on its throne", &[Source::curtius(4, 1), Source::diodorus(17, 47)]);
// The siege began when Tyre refused him the temple of Heracles (2.16);
// it ended with his sacrifice and procession to Heracles (2.24).
pub const TYRE: Deed = rite("Seven months' siege of Tyre; he builds a mole half a mile into the sea", &[Source::arrian(2, 16), Source::arrian(2, 18), Source::arrian(2, 24)], &[ΗΡΑΚΛΗΣ]);
pub const GAZA: Deed = deed("Two months' siege of Gaza; he is wounded in the shoulder", &[Source::arrian(2, 26), Source::arrian(2, 27)]);
pub const PELUSIUM: Deed = deed("Egypt welcomes him from Persian rule", &[Source::arrian(3, 1)]);
pub const PHARAOH: Deed = deed("At Memphis he sacrifices to Apis, and is held to be pharaoh", &[Source::arrian(3, 1)]);
// In a dream an old man recited to him Homer's lines on Pharos, "an
// island in the much-dashing sea, in front of Egypt" (Plutarch 26).
pub const ALEXANDRIA: Deed = deed(
    "He lays out Alexandria, marking its walls in barley meal",
    &[&Source::arrian(3, 1) as &dyn Citation, &Source::arrian(3, 2), &Source::plutarch(26), &homer::odyssey(4, 354).to(355)],
);
pub const INTO_THE_DESERT: Deed = deed("West along the coast to Paraetonium, then south into the desert", &[Source::arrian(3, 3)]);
// He went "partly to emulate Perseus and Heracles", who had consulted the
// oracle, being descended from both (3.3).
pub const AMMON: Deed = rite("At Siwa the oracle of Ammon greets him as the god's son", &[Source::arrian(3, 3), Source::arrian(3, 4), Source::plutarch(27)], &[ΑΜΜΩΝ, ΗΡΑΚΛΗΣ]);
pub const EGYPT_SETTLED: Deed = deed("Back at Memphis he settles Egypt's government", &[Source::arrian(3, 5)]);
pub const TYRE_GAMES: Deed = rite("Games and sacrifices at Tyre before the march east", &[Source::arrian(3, 6)], &[ΗΡΑΚΛΗΣ]);

// Mesopotamia and Persis, 331–330 BC.
pub const THE_EUPHRATES: Deed = deed("At Thapsacus he crosses the Euphrates on bridges", &[Source::arrian(3, 7)]);
pub const GAUGAMELA: Deed = deed("1 October: at Gaugamela Darius flees again; the Persian empire is his", &[Source::arrian(3, 11), Source::arrian(3, 15), Source::plutarch(33)]);
pub const ARBELA: Deed = deed("At Arbela he takes Darius's baggage and treasure", &[Source::arrian(3, 15)]);
pub const BABYLON: Deed = deed("Babylon opens its gates; a month's rest", &[Source::arrian(3, 16), Source::curtius(5, 1)]);
pub const SUSA: Deed = deed("At Susa, fifty thousand talents of silver", &[Source::arrian(3, 16)]);
pub const THE_UXIANS: Deed = deed("The Uxians ask the Great King's toll; he takes their defile first and they pay him in sheep", &[Source::arrian(3, 17)]);
pub const THE_PERSIAN_GATES: Deed = deed("Ariobarzanes holds the Persian Gates until a herdsman shows him a way round", &[Source::arrian(3, 18), Source::curtius(5, 4)]);
pub const PERSEPOLIS: Deed = deed("He takes the treasury of Persepolis; months later the palace burns", &[Source::arrian(3, 18), Source::plutarch(38)]);
pub const PASARGADAE: Deed = deed("Cyrus's tomb at Pasargadae, and more treasure", &[Source::arrian(3, 18)]);

// The pursuit of Darius and the upper satrapies, 330–329 BC.
pub const ECBATANA: Deed = deed("At Ecbatana he discharges the Greek allies and pursues Darius", &[Source::arrian(3, 19)]);
pub const RHAGAE: Deed = deed("Eleven days' forced march to Rhagae; five days' rest", &[Source::arrian(3, 20)]);
pub const BESSUS_SEIZES: Deed = deed("At the Caspian Gates, news that Bessus has seized Darius", &[Source::arrian(3, 20), Source::arrian(3, 21)]);
pub const DARIUS_DIES: Deed = deed("Darius is found dying in a cart, murdered by Bessus", &[Source::arrian(3, 21), Source::plutarch(43)]);
pub const HYRCANIA: Deed = deed("In Hyrcania Darius's Greek mercenaries surrender", &[Source::arrian(3, 23), Source::arrian(3, 24)]);
pub const SATIBARZANES: Deed = deed("Satibarzanes of Aria submits, then revolts", &[Source::arrian(3, 25)]);
pub const ARTACOANA: Deed = deed("He crushes Satibarzanes' revolt and founds Alexandria in Aria", &[Source::arrian(3, 25)]);
pub const PHILOTAS: Deed = deed("The Philotas affair: Philotas is executed, Parmenion killed", &[Source::arrian(3, 26), Source::curtius(6, 7)]);
pub const ARACHOSIA: Deed = deed("Alexandria in Arachosia, on the road to India", &[Source::arrian(3, 28)]);
pub const THROUGH_THE_SNOW: Deed = deed("North through the snow", &[Source::arrian(3, 28)]);
pub const CAUCASUS: Deed = deed("He founds Alexandria in the Caucasus at the foot of the Hindu Kush", &[Source::arrian(3, 28)]);
pub const THE_HINDU_KUSH: Deed = deed("Over the Hindu Kush in spring, the army eating its pack animals", &[Source::arrian(3, 28), Source::curtius(7, 3)]);

// Bactria and Sogdiana, 329–327 BC.
pub const DRAPSAKA: Deed = deed("The army comes down out of the mountains at Drapsaka", &[Source::arrian(3, 29)]);
pub const AORNOS_BACTRIA: Deed = deed("Aornos, a Bactrian fort, is taken", &[Source::arrian(3, 29)]);
pub const BACTRA: Deed = deed("Bactra falls; Bessus flees across the Oxus", &[Source::arrian(3, 29)]);
pub const THE_OXUS: Deed = deed("Five days crossing the Oxus on stuffed hides; Bessus is handed over", &[Source::arrian(3, 29), Source::arrian(3, 30)]);
pub const MARACANDA: Deed = deed("Maracanda, the Sogdian capital", &[Source::arrian(3, 30)]);
pub const CYROPOLIS: Deed = deed("He enters Cyropolis by a dry riverbed and is hit by a stone", &[Source::arrian(4, 3)]);
pub const THE_FARTHEST: Deed = deed("He founds Alexandria \"the Farthest\", crosses the Jaxartes and routs the Scythians", &[Source::arrian(4, 1), Source::arrian(4, 4)]);
pub const CLEITUS: Deed = deed("Drunk, he kills Cleitus, who saved his life at the Granicus", &[Source::arrian(4, 8), Source::arrian(4, 9), Source::plutarch(51)]);
pub const NAUTAKA: Deed = deed("Winter quarters at Nautaka", &[Source::arrian(4, 18)]);
pub const THE_SOGDIAN_ROCK: Deed = deed("Three hundred climbers scale the Sogdian Rock by night; there he meets Roxana", &[Source::arrian(4, 18), Source::arrian(4, 19)]);
pub const CHORIENES: Deed = deed("He fills a ravine to reach the Rock of Chorienes; Chorienes surrenders", &[Source::arrian(4, 21)]);
pub const ROXANA: Deed = deed("He marries Roxana; the pages' plot; Callisthenes arrested", &[Source::arrian(4, 13), Source::arrian(4, 14), Source::plutarch(47)]);

// India, 327–326 BC.
pub const TOWARD_INDIA: Deed = deed("Back over the Hindu Kush toward India", &[Source::arrian(4, 22)]);
pub const THE_ARMY_DIVIDED: Deed = deed("He splits the army; Hephaestion takes the road to the Indus", &[Source::arrian(4, 22)]);
pub const MASSAGA: Deed = deed("The Assacenians' stronghold at Massaga; he is wounded in the ankle", &[Source::arrian(4, 26), Source::arrian(4, 27)]);
pub const BAZIRA: Deed = deed("Bazira, in the Swat valley", &[Source::arrian(4, 27), Source::arrian(4, 28)]);
pub const ORA: Deed = deed("Ora, in the Swat valley", &[Source::arrian(4, 27)]);
// The rock "impregnable even by Heracles, the son of Zeus" (4.28), though
// Arrian doubts any Heracles came so far; he sacrificed on it (4.30).
pub const AORNOS: Deed = rite("He takes Aornos, the rock Heracles failed to take", &[Source::arrian(4, 28), Source::arrian(4, 30)], &[ΗΡΑΚΛΗΣ]);
pub const THE_INDUS: Deed = deed("He crosses the Indus on Hephaestion's bridge of boats", &[Source::arrian(5, 3)]);
pub const TAXILA: Deed = deed("At Taxila King Omphis welcomes him with elephants", &[Source::arrian(5, 3), Source::arrian(5, 8)]);
pub const THE_HYDASPES: Deed = deed("He crosses the Hydaspes in a storm and defeats Porus and his elephants; Bucephalus dies", &[Source::arrian(5, 12), Source::arrian(5, 18), Source::arrian(5, 19)]);
pub const THE_ACESINES: Deed = deed("A flooded crossing of the Acesines", &[Source::arrian(5, 20)]);
pub const SANGALA: Deed = deed("Sangala, the Cathaeans' city, stormed", &[Source::arrian(5, 22), Source::arrian(5, 24)]);
pub const THE_HYPHASIS: Deed = deed("At the Hyphasis the army will go no further. He sulks three days, raises twelve altars, and turns back", &[Source::arrian(5, 25), Source::arrian(5, 28), Source::arrian(5, 29)]);

// The return, 326–323 BC.
pub const THE_FLEET: Deed = deed("On the Hydaspes he builds a fleet and sails downriver", &[Source::arrian(6, 1), Source::arrian(6, 2)]);
// Peucestas held over him the shield from Athena's temple at Troy (6.10;
// taken at Ilion, 1.11).
pub const THE_MALLI: Deed = rite("First over the Mallian wall, he is shot through the lung", &[Source::arrian(6, 9), Source::arrian(6, 10), Source::plutarch(63)], &[ΑΘΗΝΑ]);
pub const THE_OCEAN: Deed = deed("From Patala in the Indus delta he sails out onto the Ocean", &[Source::arrian(6, 18), Source::arrian(6, 19)]);
pub const GEDROSIA: Deed = deed("Across the Gedrosian desert to Pura: much of the army dies of thirst. Offered a helmet of water, he pours it out", &[Source::arrian(6, 24), Source::arrian(6, 26)]);
pub const CARMANIA: Deed = deed("In Carmania Nearchus' fleet comes in safe; a week of revels", &[Source::arrian(6, 28), Source::plutarch(67)]);
pub const CYRUS_TOMB: Deed = deed("He finds Cyrus's tomb robbed and has it restored", &[Source::arrian(6, 29)]);
pub const PERSEPOLIS_AGAIN: Deed = deed("Back past the ruin of the palace at Persepolis", &[Source::arrian(6, 30)]);
pub const THE_WEDDINGS: Deed = deed("At Susa, mass weddings: his officers marry Persian noblewomen", &[Source::arrian(7, 4)]);
pub const OPIS: Deed = deed("The army mutinies at Opis; he reconciles with it at a banquet", &[Source::arrian(7, 8), Source::arrian(7, 11)]);
pub const HEPHAESTION: Deed = deed("At Ecbatana Hephaestion dies", &[Source::arrian(7, 14)]);
pub const DEATH: Deed = deed("He dies at Babylon in Nebuchadnezzar's palace in June, aged thirty-two", &[Source::arrian(7, 25), Source::arrian(7, 28), Source::plutarch(76)]);

/// Every deed, in the order he did them.
pub const DEEDS: &[Deed] = &[
    ACCESSION, THE_THRONE, HEGEMON, NORTH, THE_WAGONS, THE_DANUBE, PELIUM, THEBES, THE_OLYMPIA,
    THE_HELLESPONT, ACHILLES_TOMB, THE_GRANICUS, SARDIS, EPHESUS, MILETUS, HALICARNASSUS, LYCIA, MOUNT_CLIMAX,
    PERGE, ASPENDOS, SIDE, SAGALASSOS, CELAENAE, THE_KNOT, ANCYRA, THE_CILICIAN_GATES, THE_CYDNUS, SOLI, ISSUS, THE_CASKET,
    TERMS_REFUSED, BYBLOS, THE_GARDENER, TYRE, GAZA, PELUSIUM, PHARAOH, ALEXANDRIA, INTO_THE_DESERT, AMMON, EGYPT_SETTLED, TYRE_GAMES,
    THE_EUPHRATES, GAUGAMELA, ARBELA, BABYLON, SUSA, THE_UXIANS, THE_PERSIAN_GATES, PERSEPOLIS, PASARGADAE,
    ECBATANA, RHAGAE, BESSUS_SEIZES, DARIUS_DIES, HYRCANIA, SATIBARZANES, ARTACOANA, PHILOTAS, ARACHOSIA, THROUGH_THE_SNOW, CAUCASUS, THE_HINDU_KUSH,
    DRAPSAKA, AORNOS_BACTRIA, BACTRA, THE_OXUS, MARACANDA, CYROPOLIS, THE_FARTHEST, CLEITUS, NAUTAKA, THE_SOGDIAN_ROCK, CHORIENES, ROXANA,
    TOWARD_INDIA, THE_ARMY_DIVIDED, MASSAGA, BAZIRA, ORA, AORNOS, THE_INDUS, TAXILA, THE_HYDASPES, THE_ACESINES, SANGALA, THE_HYPHASIS,
    THE_FLEET, THE_MALLI, THE_OCEAN, GEDROSIA, CARMANIA, CYRUS_TOMB, PERSEPOLIS_AGAIN, THE_WEDDINGS, OPIS, HEPHAESTION, DEATH,
];

/// What he said, each where it's told, in order of when.
pub const WORDS: &dyn Citations = &[
    // As a boy, asked by his friends whether he would run in the stadium
    // race at Olympia, being swift of foot (Philip boasted of his own
    // Olympic chariot wins).
    Source::plutarch(4).said("Yes, if I had kings to run against"),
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
pub fn defender_of_men() -> Arc<DaemonRef> {
    ΑΛΕΞΑΝΔΡΟΣ.handle()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every deed and word is cited, and reads as a citation.
    #[test]
    fn words_and_deeds() {
        assert!(ΑΛΕΞΑΝΔΡΟΣ.deeds.iter().all(|d| !d.srcs.each().is_empty() && !d.desc.is_empty()));
        assert_eq!(ΑΛΕΞΑΝΔΡΟΣ.words.each().last().unwrap().to_string(), "“To the strongest” (Arrian, Anabasis 7.26)");
        assert_eq!(THE_KNOT.srcs.each()[0].to_string(), "Arrian, Anabasis 2.3");
        assert_eq!(THE_KNOT.srcs.each()[0].place(), [2, 3]);
        // The bridge: a handle, its deeds' daemons handles; Zeus reached
        // through the Hellespont is Athena's father.
        let alexander = defender_of_men();
        let hellespont = alexander.deeds().into_iter().find(|d| d.desc.contains("Hellespont")).unwrap();
        // Arrian and Homer, side by side in one deed.
        assert_eq!(hellespont.srcs, ["Arrian, Anabasis 1.11", "Iliad 2.698-702"]);
        let athena = hellespont.daemons.iter().find(|d| d.names() == [name::Name::Ἀθηνᾶ]).unwrap();
        assert!(std::ptr::eq(athena.father().unwrap().0, hellespont.daemons[0].0));
        assert_eq!(Source::plutarch(14).to_string(), "Plutarch, Alexander 14");
        assert_eq!(ΑΛΕΞΑΝΔΡΟΣ.teacher.unwrap().names, &[name::Name::Ἀριστοτέλης]);
    }
}
