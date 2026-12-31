//! Homer, cited as the tradition cites him: poem, book and line of the
//! Greek, "Iliad 2.701", "Od. 4.354-355". The books also go by letters,
//! as the Alexandrian editors named them: the Iliad's by capitals (Β is
//! its second book, the Catalogue of Ships), the Odyssey's by small
//! letters (δ, Menelaus in Sparta), so "Il. Β 701" is Iliad 2.701.
//!
//! The lines are the Greek's. A translation renders them in its own
//! way: Butler's in prose, without lines; Pope's in couplets, counted
//! his own way. So a citation names the Greek, and a translation is
//! asked for the place.

use std::fmt;
use std::str::FromStr;

use citation::Citation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Poem {
    Iliad,
    Odyssey,
}

/// A line of Homer, or a run of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub poem: Poem,
    /// Its book, 1 to 24.
    pub book: u8,
    pub line: u16,
    /// The last line of a run.
    pub end: Option<u16>,
}

pub const fn iliad(book: u8, line: u16) -> Line {
    Line { poem: Poem::Iliad, book, line, end: None }
}

pub const fn odyssey(book: u8, line: u16) -> Line {
    Line { poem: Poem::Odyssey, book, line, end: None }
}

impl Line {
    /// The same, through `end`.
    pub const fn to(self, end: u16) -> Line {
        Line { end: Some(end), ..self }
    }
    /// The book's letter: capital for the Iliad, small for the Odyssey.
    pub fn letter(&self) -> char {
        let i = (self.book - 1) as usize;
        match self.poem {
            Poem::Iliad => CAPITALS[i],
            Poem::Odyssey => SMALL[i],
        }
    }
}

const CAPITALS: [char; 24] = ['Α', 'Β', 'Γ', 'Δ', 'Ε', 'Ζ', 'Η', 'Θ', 'Ι', 'Κ', 'Λ', 'Μ', 'Ν', 'Ξ', 'Ο', 'Π', 'Ρ', 'Σ', 'Τ', 'Υ', 'Φ', 'Χ', 'Ψ', 'Ω'];
const SMALL: [char; 24] = ['α', 'β', 'γ', 'δ', 'ε', 'ζ', 'η', 'θ', 'ι', 'κ', 'λ', 'μ', 'ν', 'ξ', 'ο', 'π', 'ρ', 'σ', 'τ', 'υ', 'φ', 'χ', 'ψ', 'ω'];

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let poem = match self.poem {
            Poem::Iliad => "Iliad",
            Poem::Odyssey => "Odyssey",
        };
        write!(f, "{poem} {}.{}", self.book, self.line)?;
        match self.end {
            Some(end) => write!(f, "-{end}"),
            None => Ok(()),
        }
    }
}

impl Citation for Line {
    fn work(&self) -> String {
        match self.poem {
            Poem::Iliad => "Iliad".into(),
            Poem::Odyssey => "Odyssey".into(),
        }
    }
    fn place(&self) -> Vec<u32> {
        vec![self.book as u32, self.line as u32]
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Poem,
    Book,
    Line,
}

/// "Iliad 2.701", "Il. 2.701", "Od. 4.354-355", "Il. Β 701", "Od. δ 354".
impl FromStr for Line {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let s = s.trim();
        let (poem, rest) = s.split_once(' ').ok_or(Error::Poem)?;
        let poem = match poem.trim_end_matches('.') {
            "Iliad" | "Il" => Poem::Iliad,
            "Odyssey" | "Od" => Poem::Odyssey,
            _ => return Err(Error::Poem),
        };
        let rest = rest.trim();
        let (book, lines) = match rest.split_once('.') {
            Some((b, l)) => (b.parse::<u8>().map_err(|_| Error::Book)?, l),
            None => {
                // A letter and a line: "Β 701".
                let (letter, l) = rest.split_once(' ').ok_or(Error::Book)?;
                let mut cs = letter.chars();
                let (c, None) = (cs.next().ok_or(Error::Book)?, cs.next()) else { return Err(Error::Book) };
                let letters = match poem {
                    Poem::Iliad => &CAPITALS,
                    Poem::Odyssey => &SMALL,
                };
                let i = letters.iter().position(|&x| x == c).ok_or(Error::Book)?;
                (i as u8 + 1, l.trim())
            }
        };
        if !(1..=24).contains(&book) {
            return Err(Error::Book);
        }
        let (line, end) = match lines.split_once('-') {
            Some((a, b)) => (a.parse().map_err(|_| Error::Line)?, Some(b.parse().map_err(|_| Error::Line)?)),
            None => (lines.parse().map_err(|_| Error::Line)?, None),
        };
        Ok(Line { poem, book, line, end })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notation() {
        assert_eq!(iliad(2, 701).to_string(), "Iliad 2.701");
        assert_eq!(odyssey(4, 354).to(355).to_string(), "Odyssey 4.354-355");
        assert_eq!("Il. 2.701".parse(), Ok(iliad(2, 701)));
        assert_eq!("Iliad Β 701".parse(), Ok(iliad(2, 701)));
        assert_eq!("Od. δ 354-355".parse(), Ok(odyssey(4, 354).to(355)));
        assert_eq!(odyssey(4, 354).letter(), 'δ');
        assert_eq!("Il. 25.1".parse::<Line>(), Err(Error::Book));
        assert_eq!("Od. Δ 354".parse::<Line>(), Err(Error::Book));
        let round: Line = iliad(18, 117).to_string().parse().unwrap();
        assert_eq!(round, iliad(18, 117));
        assert_eq!(iliad(2, 701).place(), [2, 701]);
    }
}
