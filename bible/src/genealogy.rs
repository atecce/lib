use std::sync::Arc;

use crate::Source;

use daemon::Daemon;
use daemon::DaemonRef;
use daemon::Deed;

// Luke 3:23-38
use name::Name::Aaron;
use name::Name::Abel;
use name::Name::Abraham;
use name::Name::Adam;
use name::Name::Addi;
use name::Name::Amminadab;
use name::Name::Amram;
use name::Name::Arphaxad;
use name::Name::Boaz;
use name::Name::Cain;
use name::Name::Cainan;
use name::Name::Cosam;
use name::Name::David;
use name::Name::Eber;
use name::Name::Eliakim;
use name::Name::Eliezer;
use name::Name::Elmadam;
use name::Name::Enoch;
use name::Name::Enosh;
use name::Name::Er;
use name::Name::Esli;
use name::Name::Eve;
use name::Name::God;
use name::Name::Heli;
use name::Name::Hezron;
use name::Name::Isaac;
use name::Name::Israel;
use name::Name::Jacob;
use name::Name::Jannai;
use name::Name::Jared;
use name::Name::Jesse;
use name::Name::Joanan;
use name::Name::Jochebed;
use name::Name::Joda;
use name::Name::Jonam;
use name::Name::Jorim;
use name::Name::Josek;
use name::Name::Joseph;
use name::Name::Judah;
use name::Name::Kenan;
use name::Name::Lamech;
use name::Name::Levi;
use name::Name::Maath;
use name::Name::Mahalalel;
use name::Name::Mary;
use name::Name::Mattatha;
use name::Name::Mattathias;
use name::Name::Matthat;
use name::Name::Melea;
use name::Name::Melki;
use name::Name::Menna;
use name::Name::Methuselah;
use name::Name::Naggai;
use name::Name::Nahor;
use name::Name::Nashon;
use name::Name::Nathan;
use name::Name::Neri;
use name::Name::Noah;
use name::Name::Obed;
use name::Name::Peleg;
use name::Name::Perez;
use name::Name::Ram;
use name::Name::Reu;
// use name::Name::Reuben;
use name::Name::Rhesa;
use name::Name::Salmon;
use name::Name::Semein;
use name::Name::Serug;
use name::Name::Seth;
use name::Name::Shealtiel;
use name::Name::Shelah;
use name::Name::Shem;
use name::Name::Simeon;
use name::Name::Terrah;
use name::Name::Zerubbabel;

const ALMIGHTY: &Daemon = &Daemon {
    names: &[God],
    words: &[Source {
        book: name::Name::Leviticus,
        chapter: 20,
        start: 26,
        end: None,
    }],
    deeds: &[Deed {
        desc: "created the heavens and the earth",
        srcs: &[Source {
            book: name::Name::Genesis,
            chapter: 1,
            start: 1,
            end: None,
        }],
        daemons: &[],
    }],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

const MARY: &Daemon = &Daemon {
    names: &[Mary],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

const ADAM: &Daemon = &Daemon {
    names: &[Adam],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ALMIGHTY),
    mother: None,
    teacher: None,

    predecessor: None,
};

const EVE: &Daemon = &Daemon {
    names: &[Eve],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ALMIGHTY),
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const CAIN: &Daemon = &Daemon {
    names: &[Cain],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ADAM),
    mother: Some(EVE),
    teacher: None,

    predecessor: None,
};

pub const ABEL: &Daemon = &Daemon {
    names: &[Abel],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ADAM),
    mother: Some(EVE),
    teacher: None,

    predecessor: None,
};

const SETH: &Daemon = &Daemon {
    names: &[Seth],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ADAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ENOSH: &Daemon = &Daemon {
    names: &[Enosh],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SETH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const KENAN: &Daemon = &Daemon {
    names: &[Kenan],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ENOSH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MAHALALEL: &Daemon = &Daemon {
    names: &[Mahalalel],
    words: daemon::NONE,
    deeds: &[],

    father: Some(KENAN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JARED: &Daemon = &Daemon {
    names: &[Jared],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MAHALALEL),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ENOCH: &Daemon = &Daemon {
    names: &[Enoch],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JARED),
    mother: None,
    teacher: None,

    predecessor: None,
};

const METHUSELAH: &Daemon = &Daemon {
    names: &[Methuselah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ENOCH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const LAMECH: &Daemon = &Daemon {
    names: &[Lamech],
    words: daemon::NONE,
    deeds: &[],

    father: Some(METHUSELAH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NOAH: &Daemon = &Daemon {
    names: &[Noah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(LAMECH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SHEM: &Daemon = &Daemon {
    names: &[Shem],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NOAH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ARPHAXAD: &Daemon = &Daemon {
    names: &[Arphaxad],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SHEM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const CAINAN: &Daemon = &Daemon {
    names: &[Cainan],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ARPHAXAD),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SHELAH: &Daemon = &Daemon {
    names: &[Shelah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(CAINAN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const EBER: &Daemon = &Daemon {
    names: &[Eber],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SHELAH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const PELEG: &Daemon = &Daemon {
    names: &[Peleg],
    words: daemon::NONE,
    deeds: &[],

    father: Some(EBER),
    mother: None,
    teacher: None,

    predecessor: None,
};

const REU: &Daemon = &Daemon {
    names: &[Reu],
    words: daemon::NONE,
    deeds: &[],

    father: Some(PELEG),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SERUG: &Daemon = &Daemon {
    names: &[Serug],
    words: daemon::NONE,
    deeds: &[],

    father: Some(REU),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NAHOR: &Daemon = &Daemon {
    names: &[Nahor],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SERUG),
    mother: None,
    teacher: None,

    predecessor: None,
};

const TERRAH: &Daemon = &Daemon {
    names: &[Terrah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NAHOR),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ABRAHAM: &Daemon = &Daemon {
    names: &[Abraham],
    words: daemon::NONE,
    deeds: &[],

    father: Some(TERRAH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ISAAC: &Daemon = &Daemon {
    names: &[Isaac],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ABRAHAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JACOB: &Daemon = &Daemon {
    names: &[Jacob, Israel],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ISAAC),
    mother: None,
    teacher: None,

    predecessor: None,
};

// const REUBEN: &Daemon = &Daemon {
//     names: &[Reuben],
//     words: daemon::NONE,
//     deeds: &[],
//
//     father: Some(JACOB),
//     mother: None,
//     teacher: None,
//
//     predecessor: None,
// };

const AMRAM: &Daemon = &Daemon {
    names: &[Amram],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOCHEBED: &Daemon = &Daemon {
    names: &[Jochebed],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

const מֹשֶׁה: &Daemon = &Daemon {
    names: &[name::Name::מֹשֶׁה],
    words: daemon::NONE,
    deeds: &[],

    father: Some(AMRAM),
    mother: Some(JOCHEBED),
    teacher: None,

    predecessor: None,
};

pub const AARON: &Daemon = &Daemon {
    names: &[Aaron],
    words: daemon::NONE,
    deeds: &[],

    father: Some(AMRAM),
    mother: Some(JOCHEBED),
    teacher: None,

    predecessor: None,
};

const JUDAH_SON_OF_JACOB: &Daemon = &Daemon {
    names: &[Judah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JACOB),
    mother: None,
    teacher: None,

    predecessor: None,
};

const PEREZ: &Daemon = &Daemon {
    names: &[Perez],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JUDAH_SON_OF_JACOB),
    mother: None,
    teacher: None,

    predecessor: None,
};

const HEZRON: &Daemon = &Daemon {
    names: &[Hezron],
    words: daemon::NONE,
    deeds: &[],

    father: Some(PEREZ),
    mother: None,
    teacher: None,

    predecessor: None,
};

const RAM: &Daemon = &Daemon {
    names: &[Ram],
    words: daemon::NONE,
    deeds: &[],

    father: Some(HEZRON),
    mother: None,
    teacher: None,

    predecessor: None,
};

const AMMINADAB: &Daemon = &Daemon {
    names: &[Amminadab],
    words: daemon::NONE,
    deeds: &[],

    father: Some(RAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NASHON: &Daemon = &Daemon {
    names: &[Nashon],
    words: daemon::NONE,
    deeds: &[],

    father: Some(AMMINADAB),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SALMON: &Daemon = &Daemon {
    names: &[Salmon],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NASHON),
    mother: None,
    teacher: None,

    predecessor: None,
};

const BOAZ: &Daemon = &Daemon {
    names: &[Boaz],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SALMON),
    mother: None,
    teacher: None,

    predecessor: None,
};

const OBED: &Daemon = &Daemon {
    names: &[Obed],
    words: daemon::NONE,
    deeds: &[],

    father: Some(BOAZ),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JESSE: &Daemon = &Daemon {
    names: &[Jesse],
    words: daemon::NONE,
    deeds: &[],

    father: Some(OBED),
    mother: None,
    teacher: None,

    predecessor: None,
};

const DAVID: &Daemon = &Daemon {
    names: &[David],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JESSE),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NATHAN: &Daemon = &Daemon {
    names: &[Nathan],
    words: daemon::NONE,
    deeds: &[],

    father: Some(DAVID),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MATTATHA: &Daemon = &Daemon {
    names: &[Mattatha],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NATHAN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MENNA: &Daemon = &Daemon {
    names: &[Menna],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MATTATHA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MELEA: &Daemon = &Daemon {
    names: &[Melea],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MENNA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ELIAKIM: &Daemon = &Daemon {
    names: &[Eliakim],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MELEA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JONAM: &Daemon = &Daemon {
    names: &[Jonam],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ELIAKIM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOSEPH_SON_OF_JONAM: &Daemon = &Daemon {
    names: &[Joseph],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JONAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JUDAH: &Daemon = &Daemon {
    names: &[Judah],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JOSEPH_SON_OF_JONAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SIMEON: &Daemon = &Daemon {
    names: &[Simeon],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JUDAH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const LEVI_SON_OF_SIMEON: &Daemon = &Daemon {
    names: &[Levi],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SIMEON),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MATTHAT_SON_OF_LEVI: &Daemon = &Daemon {
    names: &[Matthat],
    words: daemon::NONE,
    deeds: &[],

    father: Some(LEVI_SON_OF_SIMEON),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JORIM: &Daemon = &Daemon {
    names: &[Jorim],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MATTHAT_SON_OF_LEVI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ELIEZER: &Daemon = &Daemon {
    names: &[Eliezer],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JORIM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOSHUA: &Daemon = &Daemon {
    names: &[name::Name::Joshua],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ELIEZER),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ER: &Daemon = &Daemon {
    names: &[Er],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JOSHUA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ELMADAM: &Daemon = &Daemon {
    names: &[Elmadam],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ER),
    mother: None,
    teacher: None,

    predecessor: None,
};

const COSAM: &Daemon = &Daemon {
    names: &[Cosam],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ELMADAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ADDI: &Daemon = &Daemon {
    names: &[Addi],
    words: daemon::NONE,
    deeds: &[],

    father: Some(COSAM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MELKI_SON_OF_ADDI: &Daemon = &Daemon {
    names: &[Melki],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ADDI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NERI: &Daemon = &Daemon {
    names: &[Neri],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MELKI_SON_OF_ADDI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SHEALTIEL: &Daemon = &Daemon {
    names: &[Shealtiel],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NERI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ZERUBBABEL: &Daemon = &Daemon {
    names: &[Zerubbabel],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SHEALTIEL),
    mother: None,
    teacher: None,

    predecessor: None,
};

const RHESA: &Daemon = &Daemon {
    names: &[Rhesa],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ZERUBBABEL),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOANAN: &Daemon = &Daemon {
    names: &[Joanan],
    words: daemon::NONE,
    deeds: &[],

    father: Some(RHESA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JODA: &Daemon = &Daemon {
    names: &[Joda],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JOANAN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOSEK: &Daemon = &Daemon {
    names: &[Josek],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JODA),
    mother: None,
    teacher: None,

    predecessor: None,
};

const SEMEIN: &Daemon = &Daemon {
    names: &[Semein],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JOSEK),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MATTATHIAS_SON_OF_SEMEIN: &Daemon = &Daemon {
    names: &[Mattathias],
    words: daemon::NONE,
    deeds: &[],

    father: Some(SEMEIN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MAATH: &Daemon = &Daemon {
    names: &[Maath],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MATTATHIAS_SON_OF_SEMEIN),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NAGGAI: &Daemon = &Daemon {
    names: &[Naggai],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MAATH),
    mother: None,
    teacher: None,

    predecessor: None,
};

const ESLI: &Daemon = &Daemon {
    names: &[Esli],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NAGGAI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const NAHUM: &Daemon = &Daemon {
    names: &[name::Name::Nahum],
    words: daemon::NONE,
    deeds: &[],

    father: Some(ESLI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const AMOS: &Daemon = &Daemon {
    names: &[name::Name::Amos],
    words: daemon::NONE,
    deeds: &[],

    father: Some(NAHUM),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MATTATHIAS: &Daemon = &Daemon {
    names: &[Mattathias],
    words: daemon::NONE,
    deeds: &[],

    father: Some(AMOS),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOSEPH_SON_OF_MATTATHIAS: &Daemon = &Daemon {
    names: &[Joseph],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MATTATHIAS),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JANNAI: &Daemon = &Daemon {
    names: &[Jannai],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JOSEPH_SON_OF_MATTATHIAS),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MELKI: &Daemon = &Daemon {
    names: &[Melki],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JANNAI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const LEVI: &Daemon = &Daemon {
    names: &[Levi],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MELKI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const MATTHAT: &Daemon = &Daemon {
    names: &[Matthat],
    words: daemon::NONE,
    deeds: &[],

    father: Some(LEVI),
    mother: None,
    teacher: None,

    predecessor: None,
};

const HELI: &Daemon = &Daemon {
    names: &[Heli],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MATTHAT),
    mother: None,
    teacher: None,

    predecessor: None,
};

const JOSEPH: &Daemon = &Daemon {
    names: &[Joseph],
    words: daemon::NONE,
    deeds: &[Deed {
        desc: "decided to divorce Mary secretely to avoid her disgrace",
        srcs: &[Source {
            book: name::Name::Matthew,
            chapter: 1,
            start: 19,
            end: None,
        }],
        daemons: &[],
    }],

    father: Some(HELI),
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const יֵשׁוּ: &Daemon = &Daemon {
    names: &[
        name::Name::יֵשׁוּ,
    ],

    words: &[
        Source {
            book: name::Name::Matthew,
            chapter: 5,
            start: 13,
            end: Some(16),
        },
        Source {
            book: name::Name::Matthew,
            chapter: 7,
            start: 6,
            end: Some(7),
        },
        Source {
            book: name::Name::Matthew,
            chapter: 22,
            start: 21,
            end: None,
        },
        Source {
            book: name::Name::Revelation,
            chapter: 22,
            start: 15,
            end: Some(16),
        },
    ],
    deeds: &[Deed {
        desc: "walked on water",
        srcs: &[Source {
            book: name::Name::Matthew,
            chapter: 14,
            start: 25,
            end: None,
        }],
        daemons: &[],
    }],

    father: Some(JOSEPH),
    mother: Some(MARY),
    teacher: None,

    predecessor: Some(מֹשֶׁה),
};

// Ἐγὼ Ἰησοῦς ἔπεμψα τὸν ἄγγελόν μου μαρτυρῆσαι ὑμῖν ταῦτα ἐπὶ ταῖς ἐκκλησίαις.
// ἐγώ εἰμι ἡ ῥίζα καὶ τὸ γένος Δαυείδ, ὁ ἀστὴρ ὁ λαμπρός, ὁ πρωϊνός.
#[uniffi::export]
pub fn morning_star() -> Arc<DaemonRef> {
    יֵשׁוּ.handle()
}
