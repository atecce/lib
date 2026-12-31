//! The plays, as Project Gutenberg's Complete Works (pg100) gives them:
//! each play's spoken lines, by act and scene, read once from the text
//! (kept as one blob, not as Rust constants, so nothing that depends on
//! this crate recompiles megabytes of source).
//!
//! Lines are counted within each scene, as the tradition counts them,
//! but over Gutenberg's lineation: every printed line of speech is a line;
//! speakers' names and stage directions are not. The standard editions
//! (Folger, Riverside, Arden) number differently: a verse line shared
//! between speakers is one line there and two here, and prose is
//! numbered by each edition's own typesetting. So a citation from the
//! Riverside or Folger lands near, not on, its line here: "To be, or not
//! to be" is Hamlet 3.1.56 in the Riverside, 3.1.64 in Folger, 3.1.61
//! here; "As dreams are made on" (Folger, The Tempest 4.1.157) falls some
//! lines away. Prologues and choruses outside a scene are not counted.

use std::sync::OnceLock;

const TEXT: &str = include_str!("../../gutenberg/cache/epub/100/pg100.txt");

/// A play: its heading in pg100, the name it's cited by, and its
/// standard abbreviation (the Folger and MLA list).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Play {
    pub title: &'static str,
    pub name: &'static str,
    pub abbr: &'static str,
}

const fn play(title: &'static str, name: &'static str, abbr: &'static str) -> Play {
    Play { title, name, abbr }
}

/// The plays in pg100's order.
pub const PLAYS: [Play; 38] = [
    play("ALL’S WELL THAT ENDS WELL", "All's Well That Ends Well", "AWW"),
    play("THE TRAGEDY OF ANTONY AND CLEOPATRA", "Antony and Cleopatra", "Ant."),
    play("AS YOU LIKE IT", "As You Like It", "AYL"),
    play("THE COMEDY OF ERRORS", "The Comedy of Errors", "Err."),
    play("THE TRAGEDY OF CORIOLANUS", "Coriolanus", "Cor."),
    play("CYMBELINE", "Cymbeline", "Cym."),
    play("THE TRAGEDY OF HAMLET, PRINCE OF DENMARK", "Hamlet", "Ham."),
    play("THE FIRST PART OF KING HENRY THE FOURTH", "1 Henry IV", "1H4"),
    play("THE SECOND PART OF KING HENRY THE FOURTH", "2 Henry IV", "2H4"),
    play("THE LIFE OF KING HENRY THE FIFTH", "Henry V", "H5"),
    play("THE FIRST PART OF HENRY THE SIXTH", "1 Henry VI", "1H6"),
    play("THE SECOND PART OF KING HENRY THE SIXTH", "2 Henry VI", "2H6"),
    play("THE THIRD PART OF KING HENRY THE SIXTH", "3 Henry VI", "3H6"),
    play("KING HENRY THE EIGHTH", "Henry VIII", "H8"),
    play("THE LIFE AND DEATH OF KING JOHN", "King John", "Jn."),
    play("THE TRAGEDY OF JULIUS CAESAR", "Julius Caesar", "JC"),
    play("THE TRAGEDY OF KING LEAR", "King Lear", "Lr."),
    play("LOVE’S LABOUR’S LOST", "Love's Labour's Lost", "LLL"),
    play("THE TRAGEDY OF MACBETH", "Macbeth", "Mac."),
    play("MEASURE FOR MEASURE", "Measure for Measure", "MM"),
    play("THE MERCHANT OF VENICE", "The Merchant of Venice", "MV"),
    play("THE MERRY WIVES OF WINDSOR", "The Merry Wives of Windsor", "Wiv."),
    play("A MIDSUMMER NIGHT’S DREAM", "A Midsummer Night's Dream", "MND"),
    play("MUCH ADO ABOUT NOTHING", "Much Ado About Nothing", "Ado"),
    play("THE TRAGEDY OF OTHELLO, THE MOOR OF VENICE", "Othello", "Oth."),
    play("PERICLES, PRINCE OF TYRE", "Pericles", "Per."),
    // Its heading is the long title; "KING RICHARD THE SECOND" alone is
    // the first line of its cast list.
    play("THE LIFE AND DEATH OF KING RICHARD THE SECOND", "Richard II", "R2"),
    play("KING RICHARD THE THIRD", "Richard III", "R3"),
    play("THE TRAGEDY OF ROMEO AND JULIET", "Romeo and Juliet", "Rom."),
    play("THE TAMING OF THE SHREW", "The Taming of the Shrew", "Shr."),
    play("THE TEMPEST", "The Tempest", "Tmp."),
    play("THE LIFE OF TIMON OF ATHENS", "Timon of Athens", "Tim."),
    play("THE TRAGEDY OF TITUS ANDRONICUS", "Titus Andronicus", "Tit."),
    play("TROILUS AND CRESSIDA", "Troilus and Cressida", "Tro."),
    play("TWELFTH NIGHT; OR, WHAT YOU WILL", "Twelfth Night", "TN"),
    play("THE TWO GENTLEMEN OF VERONA", "The Two Gentlemen of Verona", "TGV"),
    play("THE TWO NOBLE KINSMEN", "The Two Noble Kinsmen", "TNK"),
    play("THE WINTER’S TALE", "The Winter's Tale", "WT"),
];

/// Headings that end a play: the next play, the poems after the plays,
/// or the end of the book.
const ENDS: [&str; 5] = ["A LOVER’S COMPLAINT", "THE PASSIONATE PILGRIM", "THE PHOENIX AND THE TURTLE", "THE RAPE OF LUCRECE", "VENUS AND ADONIS"];

/// A play's spoken lines: acts, each a list of scenes, each a list of lines.
pub type Text = Vec<Vec<Vec<&'static str>>>;

impl Play {
    /// Its spoken lines by act and scene, read from pg100 at first use.
    pub fn text(&self) -> &'static Text {
        static TEXTS: OnceLock<Vec<Text>> = OnceLock::new();
        let texts = TEXTS.get_or_init(|| PLAYS.iter().map(read).collect());
        let i = PLAYS.iter().position(|p| p == self).expect("a play of PLAYS");
        &texts[i]
    }
}

/// Roman numerals of acts and scenes as the headings print them.
pub(crate) fn roman(s: &str) -> Option<u32> {
    let value = |c| match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        _ => None,
    };
    let digits: Option<Vec<u32>> = s.to_ascii_uppercase().chars().map(value).collect();
    let digits = digits?;
    if digits.is_empty() {
        return None;
    }
    let mut n = 0;
    for (i, &d) in digits.iter().enumerate() {
        if digits.get(i + 1).is_some_and(|&next| next > d) { n -= d as i64 } else { n += d as i64 }
    }
    u32::try_from(n).ok()
}

/// "ACT III", "ACT III.", "SCENE II. A hall in the Castle.": the numeral.
fn heading(line: &str, word: &str) -> Option<u32> {
    let rest = line.strip_prefix(word)?.strip_prefix(' ')?;
    let numeral = rest.split(|c: char| c == '.' || c == ' ').next()?;
    roman(numeral)
}

/// A speaker's name on its own line: capitals ending in a full stop
/// ("HAMLET.", "FIRST CLOWN.").
fn speaker(line: &str) -> bool {
    line.ends_with('.') && line.chars().any(|c| c.is_alphabetic()) && !line.chars().any(|c| c.is_lowercase())
}

/// Stage directions printed without brackets.
fn direction(line: &str) -> bool {
    const WORDS: [&str; 14] = ["Enter ", "Re-enter ", "Exit", "Exeunt", "Manet", "Flourish", "Alarum", "Sennet", "Trumpets", "Hautboys", "Thunder", "Music", "Dies.", "Dumb show"];
    WORDS.iter().any(|w| line.starts_with(w))
}

fn read(play: &Play) -> Text {
    let mut lines = TEXT.lines();
    // The play's heading on a line of its own (the book's contents indent
    // it), then past the play's own contents to its cast list, which
    // every play in pg100 has ("Dramatis Personæ").
    lines.by_ref().find(|l| *l == play.title);
    lines.by_ref().find(|l| l.trim_start().starts_with("Dramatis Person"));
    let mut acts: Text = Vec::new();
    let mut in_direction = false;
    for line in lines {
        let next = PLAYS.iter().any(|p| p.title == line && p != play);
        if next || ENDS.contains(&line) || line.starts_with("*** END OF") {
            break;
        }
        let t = line.trim();
        if t.is_empty() {
            // A bracketed direction ends at a blank line at the latest
            // (a few in pg100 never close their bracket).
            in_direction = false;
            continue;
        }
        if in_direction {
            in_direction = !t.contains("_]");
            continue;
        }
        if let Some(n) = heading(t, "ACT") {
            while acts.len() < n as usize {
                acts.push(Vec::new());
            }
            continue;
        }
        if let Some(n) = heading(t, "SCENE") {
            if let Some(act) = acts.last_mut() {
                while act.len() < n as usize {
                    act.push(Vec::new());
                }
            }
            continue;
        }
        if t.starts_with("[_") {
            in_direction = !t.contains("_]");
            continue;
        }
        if speaker(t) || direction(t) {
            continue;
        }
        if let Some(scene) = acts.last_mut().and_then(|a| a.last_mut()) {
            scene.push(t);
        }
    }
    acts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hamlet() -> &'static Play {
        PLAYS.iter().find(|p| p.abbr == "Ham.").unwrap()
    }

    #[test]
    fn numerals() {
        assert_eq!(roman("III"), Some(3));
        assert_eq!(roman("iv"), Some(4));
        assert_eq!(roman("IX"), Some(9));
        assert_eq!(roman("Q"), None);
    }

    /// Hamlet has five acts, with the scenes its contents list (5, 2, 4,
    /// 7, 2), and the play opens on the platform with "Who's there?".
    #[test]
    fn hamlet_by_act_and_scene() {
        let text = hamlet().text();
        let scenes: Vec<usize> = text.iter().map(|a| a.len()).collect();
        assert_eq!(scenes, [5, 2, 4, 7, 2]);
        assert_eq!(text[0][0][0], "Who’s there?");
        // "To be, or not to be": Riverside 56, Folger 64; here, by
        // Gutenberg's lines, within a few of Folger's.
        let at = text[2][0].iter().position(|l| l.starts_with("To be, or not to be")).unwrap() + 1;
        assert!((56..=72).contains(&at), "To be, or not to be at 3.1.{at}");
    }

    /// Every play reads into acts and scenes with lines in each.
    #[test]
    fn every_play_reads() {
        for p in &PLAYS {
            let text = p.text();
            assert!(!text.is_empty(), "{} has no acts", p.name);
            let lines: usize = text.iter().flatten().map(|s| s.len()).sum();
            assert!(lines > 1500, "{}: only {lines} lines", p.name);
        }
    }
}
