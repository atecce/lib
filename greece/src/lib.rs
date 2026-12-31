uniffi::setup_scaffolding!();

pub mod macedon;

use daemon::Daemon;

/// A passage of an ancient author: who, which work, where in it, and,
/// for a word, what was said there (in our own rendering, not a modern
/// translator's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub author: name::Name,
    /// The work: "Anabasis", "Alexander" (Plutarch's Life).
    pub work: &'static str,
    /// Its book, where it has books; 0 where it's counted by chapter
    /// alone (a Life).
    pub book: u8,
    pub chapter: u8,
    /// What was said, if this is a word.
    pub said: Option<&'static str>,
}

impl Source {
    /// Arrian's Anabasis, book and chapter.
    pub const fn arrian(book: u8, chapter: u8) -> Source {
        Source { author: name::Name::Ἀρριανός, work: "Anabasis", book, chapter, said: None }
    }
    /// Plutarch's Life of Alexander, chapter.
    pub const fn plutarch(chapter: u8) -> Source {
        Source { author: name::Name::Πλούταρχος, work: "Alexander", book: 0, chapter, said: None }
    }
    /// Diodorus' Library, book and chapter.
    pub const fn diodorus(book: u8, chapter: u8) -> Source {
        Source { author: name::Name::Διόδωρος, work: "Library", book, chapter, said: None }
    }
    /// Curtius' History of Alexander, book and chapter.
    pub const fn curtius(book: u8, chapter: u8) -> Source {
        Source { author: name::Name::Curtius, work: "History of Alexander", book, chapter, said: None }
    }
    /// The same passage, as what was said there.
    pub const fn said(self, words: &'static str) -> Source {
        Source { said: Some(words), ..self }
    }
    /// The author's name in English.
    pub fn author_name(&self) -> &'static str {
        use name::Name::*;
        match self.author {
            Ἀρριανός => "Arrian",
            Πλούταρχος => "Plutarch",
            Διόδωρος => "Diodorus",
            Curtius => "Curtius",
            _ => "",
        }
    }
}

impl std::fmt::Display for Source {
    /// "Arrian, Anabasis 2.25", or with what was said, "“So would I, were
    /// I Parmenion” (Arrian, Anabasis 2.25)".
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let at = if self.book == 0 { format!("{}", self.chapter) } else { format!("{}.{}", self.book, self.chapter) };
        let cite = format!("{}, {} {at}", self.author_name(), self.work);
        match self.said {
            Some(words) => write!(f, "“{words}” ({cite})"),
            None => write!(f, "{cite}"),
        }
    }
}

/// A passage of an ancient author is cited by book and chapter: Arrian,
/// Anabasis 1.11 is [1, 11]; a Life, by chapter alone.
impl daemon::Citation for Source {
    fn work(&self) -> String {
        self.work.to_string()
    }
    fn place(&self) -> Vec<u32> {
        if self.book == 0 { vec![self.chapter as u32] } else { vec![self.book as u32, self.chapter as u32] }
    }
    fn said(&self) -> Option<&str> {
        self.said
    }
}

pub const ΚΡΌΝΟΣ: &Daemon = &Daemon {
    names: &[name::Name::Κρόνος],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const ΖΕΥΣ: &Daemon = &Daemon {
    names: &[name::Name::Ζεύς],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ΚΡΌΝΟΣ),
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const ΗΡΑ: &Daemon = &Daemon {
    names: &[name::Name::Ἥρα],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

const ΛΑΤΩ: &Daemon = &Daemon {
    names: &[name::Name::Λατώ],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const ΕΡΜΗΣ: &Daemon = &Daemon {
    names: &[name::Name::Ἑρμῆς],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const ΑΠΟΛΛΩΝ: &Daemon = &Daemon {
    names: &[name::Name::Ἀπόλλων],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ΖΕΥΣ),
    mother: Some(ΛΑΤΩ),
    teacher: None,

    predecessor: None,
};

pub const ΑΡΤΕΜΙΣS: &Daemon = &Daemon {
    names: &[name::Name::Ἄρτεμις],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ΖΕΥΣ),
    mother: Some(ΛΑΤΩ),
    teacher: None,

    predecessor: None,
};

/// A god with only a name and a father, as the gods Alexander sacrificed
/// to stand in his deeds (greece::macedon).
const fn god(names: &'static [name::Name], father: Option<&'static Daemon<'static>>) -> Daemon<'static> {
    Daemon { names, words: daemon::NONE, deeds: &[], father, mother: None, teacher: None, predecessor: None }
}

pub const ΠΟΣΕΙΔΩΝ: &Daemon = &god(&[name::Name::Ποσειδῶν], Some(ΚΡΌΝΟΣ));
/// The sea-nymphs, daughters of Nereus, sacrificed to with Poseidon.
pub const ΝΗΡΗΙΔΕΣ: &Daemon = &god(&[name::Name::Νηρηΐδες], None);
pub const ΑΘΗΝΑ: &Daemon = &god(&[name::Name::Ἀθηνᾶ], Some(ΖΕΥΣ));
/// From whom the Argead kings, Alexander among them, claimed descent
/// (Arrian 3.3).
pub const ΗΡΑΚΛΗΣ: &Daemon = &god(&[name::Name::Ἡρακλῆς], Some(ΖΕΥΣ));
/// Goddess of crossroads, night and witchcraft; Lear swears by her
/// mysteries (King Lear 1.1), and she rules the witches in Macbeth.
pub const ΕΚΑΤΗ: &Daemon = &god(&[name::Name::Ἑκάτη], None);
/// The god of the oracle at Siwa, whom the Greeks took for Zeus.
pub const ΑΜΜΩΝ: &Daemon = &god(&[name::Name::Ἄμμων], None);

pub const ΑΧΙΛΛΕΥΣ: &Daemon = &Daemon {
    names: &[name::Name::Ἀχιλλεύς],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

/// The first Greek ashore at Troy, and the first to fall (Iliad 2.701).
pub const ΠΡΩΤΕΣΙΛΑΟΣ: &Daemon = &god(&[name::Name::Πρωτεσίλαος], None);

pub const ΣΩΚΡΑΤΗΣ: &Daemon = &Daemon {
    names: &[name::Name::Σωκράτης],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const ΠΛΑΤΩΝ: &Daemon = &Daemon {
    names: &[name::Name::Πλάτων],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: Some(ΣΩΚΡΑΤΗΣ),

    predecessor: None,
};

pub const ΑΡΙΣΤΟΤΕΛΗΣ: &Daemon = &Daemon {
    names: &[name::Name::Ἀριστοτέλης],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: Some(ΠΛΑΤΩΝ),

    predecessor: None,
};
