//! Shakespeare's people as daemons: judged, like Alexander, by their words
//! and their deeds, each cited to act, scene and line ([`Line`], in this
//! crate's lineation of pg100: see [`crate::plays`]).
//!
//! Three groups, not every character:
//! - the history plays' kings, Richard II to Henry VII, each the next one's
//!   `predecessor`, with the fathers the plays give;
//! - Hamlet's household;
//! - a few of the great personalities: Lear and his daughters, Macbeth and
//!   his lady, Othello, Iago and Desdemona, Prospero and Miranda;
//!
//! and Time of the Sonnets.
//!
//! The kings were real men, but a daemon here is the play's character,
//! cited to the play, not the historical king. `teacher` is left empty:
//! Falstaff's tutoring of Hal is a reading, not a line, and nobody here is
//! a teacher by the play's own words.
//!
//! Time's link to Κρόνος. Χρόνος (time) and Κρόνος (the Titan who ate his
//! children) are different words, but the Greeks ran them together:
//! Plutarch (On Isis and Osiris 32) gives the allegory, Kronos as Chronos.
//! Renaissance Father Time, with his scythe and his devouring, came down
//! from it through Saturn. So Time doesn't name Κρόνος as its
//! `predecessor` (that link claims a succession). Instead Time's
//! devouring, Sonnet 19's "make the earth devour her own sweet brood",
//! names Κρόνος among that deed's daemons. That's a borrowed image, which
//! is what the Sonnet shows.

use daemon::{Daemon, Deed, NONE};
use greece::{ΑΠΟΛΛΩΝ, ΕΚΑΤΗ, ΚΡΌΝΟΣ};
use name::Name;

use crate::plays::{Play, PLAYS};
use crate::Line;

const HAM: &Play = &PLAYS[6];
const H4A: &Play = &PLAYS[7];
const H4B: &Play = &PLAYS[8];
const H5: &Play = &PLAYS[9];
const H6C: &Play = &PLAYS[12];
const LR: &Play = &PLAYS[16];
const MAC: &Play = &PLAYS[18];
const OTH: &Play = &PLAYS[24];
const R2: &Play = &PLAYS[26];
const R3: &Play = &PLAYS[27];
const TMP: &Play = &PLAYS[30];

/// A line of a play.
const fn at(play: &'static Play, act: u8, scene: u8, line: u16) -> Line {
    Line::Play { play, act, scene, line, end: None }
}

/// Lines `line` through `end` of a play.
const fn run(play: &'static Play, act: u8, scene: u8, line: u16, end: u16) -> Line {
    Line::Play { play, act, scene, line, end: Some(end) }
}

const fn sonnet(number: u8, line: u8) -> Line {
    Line::Sonnet { number, line, end: None }
}

#[allow(clippy::too_many_arguments)]
const fn daemon(
    names: &'static [Name],
    words: &'static dyn daemon::Citations,
    deeds: &'static [Deed<'static>],
    father: Option<&'static Daemon<'static>>,
    mother: Option<&'static Daemon<'static>>,
    predecessor: Option<&'static Daemon<'static>>,
) -> Daemon<'static> {
    Daemon { names, words, deeds, father, mother, teacher: None, predecessor }
}

// The kings, Richard II to Henry VII.

pub const RICHARD_II: &Daemon = &daemon(
    &[Name::RichardTheSecond],
    &[at(R2, 3, 2, 156), at(R2, 5, 5, 49)],
    &[],
    None,
    None,
    None,
);

pub const JOHN_OF_GAUNT: &Daemon = &daemon(&[Name::JohnOfGaunt], &[at(R2, 2, 1, 41)], &[], None, None, None);

/// Bolingbroke, Henry IV: he takes Richard's crown (Richard II 4.1).
pub const HENRY_IV: &Daemon = &daemon(
    &[Name::Bolingbroke],
    &[at(H4B, 3, 1, 31)],
    &[Deed { desc: "Takes the crown from Richard, who gives it up in Westminster Hall", srcs: &[at(R2, 4, 1, 1)], daemons: &[RICHARD_II] }],
    Some(JOHN_OF_GAUNT),
    None,
    Some(RICHARD_II),
);

pub const FALSTAFF: &Daemon = &daemon(&[Name::Falstaff], &[at(H4A, 2, 4, 370)], &[], None, None, None);

/// Hal, Henry V.
pub const HENRY_V: &Daemon = &daemon(
    &[Name::Hal],
    &[at(H4A, 1, 2, 147), at(H4A, 2, 4, 371), at(H4B, 5, 5, 43), at(H5, 3, 1, 2), at(H5, 4, 3, 63)],
    &[Deed { desc: "Crowned, he casts off Falstaff: \u{201C}I know thee not, old man\u{201D}", srcs: &[at(H4B, 5, 5, 43)], daemons: &[FALSTAFF] }],
    Some(HENRY_IV),
    None,
    Some(HENRY_IV),
);

pub const HENRY_VI: &Daemon = &daemon(&[Name::HenryTheSixth], &[run(H6C, 2, 5, 21, 22)], &[], Some(HENRY_V), None, Some(HENRY_V));

pub const EDWARD_IV: &Daemon = &daemon(&[Name::EdwardTheFourth], &[at(H6C, 2, 6, 33), at(H6C, 5, 7, 2)], &[], None, None, Some(HENRY_VI));

/// Edward V, the elder of the princes in the Tower; he has no lines that
/// stand out, and reigns only in name.
pub const EDWARD_V: &Daemon = &daemon(&[Name::EdwardTheFifth], NONE, &[], Some(EDWARD_IV), None, Some(EDWARD_IV));

pub const RICHARD_III: &Daemon = &daemon(
    &[Name::RichardTheThird],
    &[at(H6C, 3, 2, 157), at(H6C, 3, 2, 168), at(R3, 1, 1, 1), at(R3, 1, 2, 240), at(R3, 5, 4, 7)],
    &[],
    None,
    None,
    Some(EDWARD_V),
);

/// Richmond, Henry VII, who kills Richard at Bosworth.
pub const HENRY_VII: &Daemon = &daemon(
    &[Name::Richmond],
    &[at(R3, 5, 5, 5)],
    &[Deed { desc: "Kills Richard at Bosworth Field and takes the crown", srcs: &[at(R3, 5, 5, 5)], daemons: &[RICHARD_III] }],
    None,
    None,
    Some(RICHARD_III),
);

/// Every king of the history plays here, in the order they reigned.
pub const KINGS: [&Daemon; 8] = [RICHARD_II, HENRY_IV, HENRY_V, HENRY_VI, EDWARD_IV, EDWARD_V, RICHARD_III, HENRY_VII];

// Hamlet's household.

/// Old Hamlet, the Ghost.
pub const OLD_HAMLET: &Daemon = &daemon(&[Name::OldHamlet], &[at(HAM, 1, 5, 31), at(HAM, 1, 5, 44), at(HAM, 1, 5, 96)], &[], None, None, None);

pub const GERTRUDE: &Daemon = &daemon(&[Name::Gertrude], &[at(HAM, 1, 2, 71), at(HAM, 3, 2, 223), at(HAM, 4, 7, 179)], &[], None, None, None);

pub const CLAUDIUS: &Daemon = &daemon(
    &[Name::Claudius],
    &[at(HAM, 3, 3, 40), at(HAM, 4, 5, 73)],
    &[Deed { desc: "Poisons his brother the king, sleeping in his orchard, and takes his crown and queen", srcs: &[run(HAM, 1, 5, 44, 46)], daemons: &[OLD_HAMLET, GERTRUDE] }],
    None,
    None,
    Some(OLD_HAMLET),
);

pub const HAMLET: &Daemon = &daemon(
    &[Name::Hamlet],
    &[at(HAM, 1, 2, 140), at(HAM, 1, 2, 150), at(HAM, 1, 5, 46), at(HAM, 3, 1, 61), at(HAM, 3, 1, 125), at(HAM, 5, 1, 148)],
    &[],
    Some(OLD_HAMLET),
    Some(GERTRUDE),
    None,
);

pub const POLONIUS: &Daemon = &daemon(&[Name::Polonius], &[at(HAM, 1, 3, 79), at(HAM, 1, 3, 82), at(HAM, 2, 2, 96)], &[], None, None, None);

pub const OPHELIA: &Daemon = &daemon(&[Name::Ophelia], &[at(HAM, 3, 1, 149), at(HAM, 4, 5, 181)], &[], Some(POLONIUS), None, None);

pub const LAERTES: &Daemon = &daemon(&[Name::Laertes], &[at(HAM, 4, 7, 201), at(HAM, 5, 1, 201)], &[], Some(POLONIUS), None, None);

// The great personalities.

// Statics, not consts: Lear's deed names his daughters and they name him
// their father, a cycle only statics may close.
pub static LEAR: Daemon = daemon(
    &[Name::Lear],
    &[at(LR, 1, 1, 41), at(LR, 1, 1, 82), at(LR, 1, 4, 263), at(LR, 3, 2, 3), at(LR, 5, 3, 322), at(LR, 5, 3, 361)],
    &[
        Deed { desc: "Divides his kingdom among the daughters who say they love him most", srcs: &[at(LR, 1, 1, 41)], daemons: &[&GONERIL, &REGAN, &CORDELIA] },
        // A pagan king's oaths: by the sun, Hecate and the night he
        // disowns Cordelia; by Apollo he would strike Kent, who answers,
        // "thou swear'st thy gods in vain".
        Deed {
            desc: "Disowns Cordelia, swearing by the sun, the mysteries of Hecate and the night; swears by Apollo at Kent",
            srcs: &[run(LR, 1, 1, 103, 104), run(LR, 1, 1, 158, 159)],
            daemons: &[&CORDELIA, ΕΚΑΤΗ, ΑΠΟΛΛΩΝ],
        },
    ],
    None,
    None,
    None,
);

pub static GONERIL: Daemon = daemon(&[Name::Goneril], &[at(LR, 1, 1, 48)], &[], Some(&LEAR), None, None);
pub static REGAN: Daemon = daemon(&[Name::Regan], &[at(LR, 1, 1, 61)], &[], Some(&LEAR), None, None);
pub static CORDELIA: Daemon = daemon(&[Name::Cordelia], &[at(LR, 1, 1, 79)], &[], Some(&LEAR), None, None);

pub const LADY_MACBETH: &Daemon = &daemon(&[Name::LadyMacbeth], &[at(MAC, 1, 5, 13), at(MAC, 1, 5, 41), at(MAC, 1, 5, 69), at(MAC, 5, 1, 27)], &[], None, None, None);

pub const MACBETH: &Daemon = &daemon(
    &[Name::Macbeth],
    &[at(MAC, 1, 7, 93), at(MAC, 2, 1, 40), at(MAC, 5, 5, 21), at(MAC, 5, 5, 25)],
    &[Deed { desc: "Murders King Duncan, his guest, urged on by his wife", srcs: &[at(MAC, 2, 1, 40)], daemons: &[LADY_MACBETH] }],
    None,
    None,
    None,
);

pub const DESDEMONA: &Daemon = &daemon(&[Name::Desdemona], &[run(OTH, 1, 3, 196, 197)], &[], None, None, None);

pub const IAGO: &Daemon = &daemon(&[Name::Iago], &[at(OTH, 1, 1, 66), at(OTH, 3, 3, 178), at(OTH, 3, 3, 188)], &[], None, None, None);

pub const OTHELLO: &Daemon = &daemon(
    &[Name::Othello],
    &[at(OTH, 5, 2, 8), at(OTH, 5, 2, 389)],
    &[Deed { desc: "Smothers Desdemona, believing Iago", srcs: &[at(OTH, 5, 2, 8)], daemons: &[DESDEMONA, IAGO] }],
    None,
    None,
    None,
);

pub const PROSPERO: &Daemon = &daemon(
    &[Name::Prospero],
    &[at(TMP, 4, 1, 166), at(TMP, 4, 1, 174), at(TMP, 5, 1, 56), at(TMP, 5, 1, 63)],
    &[Deed { desc: "Abjures his rough magic and drowns his book", srcs: &[run(TMP, 5, 1, 56, 63)], daemons: &[] }],
    None,
    None,
    None,
);

pub const MIRANDA: &Daemon = &daemon(&[Name::Miranda], &[at(TMP, 5, 1, 209), at(TMP, 5, 1, 211)], &[], Some(PROSPERO), None, None);

// Time.

/// Time of the Sonnets: devouring, scythe in hand, the enemy of beauty and
/// the fool of love.
pub const TIME: &Daemon = &daemon(
    &[Name::Χρόνος],
    &[sonnet(12, 13), sonnet(19, 1), sonnet(60, 8), sonnet(64, 1), sonnet(65, 11), sonnet(116, 9), sonnet(123, 1)],
    &[Deed {
        desc: "Devours what he made, the lion's paws blunted, the earth's own brood eaten",
        srcs: &[Line::Sonnet { number: 19, line: 1, end: Some(2) }],
        daemons: &[ΚΡΌΝΟΣ],
    }],
    None,
    None,
    None,
);

/// Every daemon here.
pub const ALL: [&Daemon; 29] = [
    RICHARD_II, JOHN_OF_GAUNT, HENRY_IV, FALSTAFF, HENRY_V, HENRY_VI, EDWARD_IV, EDWARD_V, RICHARD_III, HENRY_VII,
    OLD_HAMLET, GERTRUDE, CLAUDIUS, HAMLET, POLONIUS, OPHELIA, LAERTES,
    &LEAR, &GONERIL, &REGAN, &CORDELIA, LADY_MACBETH, MACBETH, DESDEMONA, IAGO, OTHELLO, PROSPERO, MIRANDA,
    TIME,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The plays named by index are the ones meant.
    #[test]
    fn plays_by_index() {
        let abbrs: Vec<&str> = [HAM, H4A, H4B, H5, H6C, LR, MAC, OTH, R2, R3, TMP].iter().map(|p| p.abbr).collect();
        assert_eq!(abbrs, ["Ham.", "1H4", "2H4", "H5", "3H6", "Lr.", "Mac.", "Oth.", "R2", "R3", "Tmp."]);
    }

    /// Every word and every deed's source resolves to text.
    #[test]
    fn every_citation_resolves() {
        for d in ALL {
            let cites = d.words.each().into_iter().chain(d.deeds.iter().flat_map(|x| x.srcs.each()));
            for c in cites {
                // Line is the only citation here; check it has text.
                let line: Line = c.to_string().parse().unwrap_or_else(|e| panic!("{c}: {e:?}"));
                let text = line.text().unwrap_or_else(|| panic!("{:?}: {c} not in the text", d.names));
                assert!(!text.is_empty() && text.iter().all(|t| !t.is_empty()), "{c}");
            }
        }
    }

    /// The lines are the ones meant: a phrase from each.
    #[test]
    fn the_lines_say_what_they_should() {
        let says = |l: Line, phrase: &str| {
            let text = l.text().unwrap().join(" ");
            assert!(text.contains(phrase), "{l}: {text:?} lacks {phrase:?}");
        };
        says(at(HAM, 3, 1, 61), "To be, or not to be");
        says(at(HAM, 1, 5, 31), "Murder most foul");
        says(at(HAM, 1, 3, 82), "to thine own self be true");
        says(at(R2, 2, 1, 41), "This royal throne of kings");
        says(at(R2, 5, 5, 49), "I wasted time");
        says(at(H4A, 2, 4, 370), "Banish plump Jack");
        says(at(H4B, 3, 1, 31), "Uneasy lies the head");
        says(at(H5, 4, 3, 63), "We few, we happy few");
        says(run(H6C, 2, 5, 21, 22), "homely swain");
        says(at(R3, 1, 1, 1), "winter of our discontent");
        says(at(R3, 5, 4, 7), "My kingdom for a horse");
        says(at(R3, 5, 5, 5), "the bloody dog is dead");
        says(at(LR, 1, 1, 79), "Nothing, my lord");
        says(at(LR, 1, 4, 263), "sharper than a serpent");
        says(at(MAC, 5, 1, 27), "Out, damned spot");
        says(at(MAC, 5, 5, 21), "Tomorrow, and tomorrow");
        says(at(OTH, 3, 3, 188), "green-ey");
        says(at(OTH, 1, 1, 66), "I am not what I am");
        says(at(TMP, 4, 1, 174), "We are such stuff");
        says(at(TMP, 5, 1, 211), "brave new world");
        says(sonnet(19, 1), "Devouring Time");
        says(sonnet(116, 9), "Time’s fool");
        says(sonnet(123, 1), "Time, thou shalt not boast");
        says(sonnet(12, 13), "Time’s scythe");
        says(sonnet(64, 1), "Time’s fell hand");
        says(sonnet(60, 8), "Time that gave");
        says(sonnet(65, 11), "swift foot");
    }

    /// The kings follow one another without a gap, Richard II to Henry VII.
    #[test]
    fn the_kings_in_order() {
        assert!(KINGS[0].predecessor.is_none());
        for w in KINGS.windows(2) {
            assert!(std::ptr::eq(w[1].predecessor.unwrap(), w[0]), "{:?} after {:?}", w[1].names, w[0].names);
        }
        assert_eq!(HENRY_V.father.unwrap().names, [Name::Bolingbroke]);
        assert_eq!(HENRY_IV.father.unwrap().names, [Name::JohnOfGaunt]);
    }

    /// Hamlet's father is the Ghost, and Claudius succeeded him.
    #[test]
    fn hamlets_household() {
        assert_eq!(HAMLET.father.unwrap().names, [Name::OldHamlet]);
        assert_eq!(HAMLET.mother.unwrap().names, [Name::Gertrude]);
        assert_eq!(CLAUDIUS.predecessor.unwrap().names, [Name::OldHamlet]);
        assert_eq!(CLAUDIUS.deeds[0].daemons[0].names, [Name::OldHamlet]);
    }

    /// Time's devouring names Kronos, the Titan the Greeks ran it into.
    #[test]
    fn time_and_kronos() {
        assert_eq!(TIME.deeds[0].daemons[0].names, [Name::Κρόνος]);
        assert!(TIME.predecessor.is_none());
    }
}
