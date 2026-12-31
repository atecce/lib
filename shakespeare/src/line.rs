//! Shakespeare cited as the tradition cites him: a play by act, scene and
//! line ("Hamlet 3.1.56", "Ham. 3.1.56", "Ham. III.i.56"); a sonnet by
//! number and line ("Sonnet 18.1"). There is no translation to choose,
//! only editions, and their lineation (see [`crate::plays`]).

use std::fmt;
use std::str::FromStr;

use citation::Citation;

use crate::plays::{roman, Play, PLAYS};

/// A line of Shakespeare, or a run of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Play { play: &'static Play, act: u8, scene: u8, line: u16, end: Option<u16> },
    Sonnet { number: u8, line: u8, end: Option<u8> },
}

impl Line {
    /// The play named or abbreviated ("Hamlet", "Ham."), act, scene and line.
    pub fn play(name: &str, act: u8, scene: u8, line: u16) -> Option<Line> {
        Some(Line::Play { play: find(name)?, act, scene, line, end: None })
    }
    pub const fn sonnet(number: u8, line: u8) -> Line {
        Line::Sonnet { number, line, end: None }
    }
    /// The same, through `end`.
    pub fn to(self, last: u16) -> Line {
        match self {
            Line::Play { play, act, scene, line, .. } => Line::Play { play, act, scene, line, end: Some(last) },
            Line::Sonnet { number, line, .. } => Line::Sonnet { number, line, end: Some(last as u8) },
        }
    }
    /// The lines cited, from Gutenberg's text (the plays) or the Sonnets;
    /// None where the place isn't in it.
    pub fn text(&self) -> Option<Vec<&'static str>> {
        match *self {
            Line::Play { play, act, scene, line, end } => {
                let scene = play.text().get(act as usize - 1)?.get(scene as usize - 1)?;
                let (a, b) = (line as usize, end.unwrap_or(line) as usize);
                scene.get(a.checked_sub(1)?..b).map(|s| s.to_vec())
            }
            Line::Sonnet { number, line, end } => {
                let sonnet = crate::SONNETS.get((number as usize).checked_sub(1)?)?;
                let (a, b) = (line as usize, end.unwrap_or(line) as usize);
                sonnet.get(a.checked_sub(1)?..b).map(|s| s.to_vec())
            }
        }
    }
}

/// A play by name, abbreviation (with or without its stop) or pg100 title.
fn find(name: &str) -> Option<&'static Play> {
    let n = name.trim();
    let bare = |s: &str| s.trim_end_matches('.').to_ascii_lowercase();
    PLAYS.iter().find(|p| p.name.eq_ignore_ascii_case(n) || bare(p.abbr) == bare(n) || p.title.eq_ignore_ascii_case(n))
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Line::Play { play, act, scene, line, end } => {
                write!(f, "{} {act}.{scene}.{line}", play.name)?;
                end.map_or(Ok(()), |e| write!(f, "-{e}"))
            }
            Line::Sonnet { number, line, end } => {
                write!(f, "Sonnet {number}.{line}")?;
                end.map_or(Ok(()), |e| write!(f, "-{e}"))
            }
        }
    }
}

impl Citation for Line {
    fn work(&self) -> String {
        match self {
            Line::Play { play, .. } => play.name.to_string(),
            Line::Sonnet { .. } => "Sonnets".to_string(),
        }
    }
    fn place(&self) -> Vec<u32> {
        match *self {
            Line::Play { act, scene, line, .. } => vec![act as u32, scene as u32, line as u32],
            Line::Sonnet { number, line, .. } => vec![number as u32, line as u32],
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Work,
    Place,
}

/// A number, arabic or roman ("3", "III", "iii").
fn number(s: &str) -> Result<u32, Error> {
    s.parse().ok().or_else(|| roman(s)).ok_or(Error::Place)
}

/// "Hamlet 3.1.56", "Ham. 3.1.56-60", "Ham. III.i.56", "1H4 2.4.1",
/// "Sonnet 18.1", "Sonn. 18.1-2".
impl FromStr for Line {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let s = s.trim();
        let (work, place) = s.rsplit_once(' ').ok_or(Error::Work)?;
        let (place, end) = match place.split_once('-') {
            Some((p, e)) => (p, Some(e.parse::<u16>().map_err(|_| Error::Place)?)),
            None => (place, None),
        };
        let parts: Vec<&str> = place.split('.').collect();
        match work.trim_end_matches('.') {
            "Sonnet" | "Sonn" | "Son" => {
                let [n, l] = parts[..] else { return Err(Error::Place) };
                let number = u8::try_from(number(n)?).map_err(|_| Error::Place)?;
                let line = u8::try_from(number_line(l)?).map_err(|_| Error::Place)?;
                if !(1..=154).contains(&number) {
                    return Err(Error::Place);
                }
                Ok(Line::Sonnet { number, line, end: end.map(|e| e as u8) })
            }
            _ => {
                let play = find(work).ok_or(Error::Work)?;
                let [a, sc, l] = parts[..] else { return Err(Error::Place) };
                let act = u8::try_from(number(a)?).map_err(|_| Error::Place)?;
                let scene = u8::try_from(number(sc)?).map_err(|_| Error::Place)?;
                let line = number_line(l)?;
                Ok(Line::Play { play, act, scene, line, end })
            }
        }
    }
}

/// Lines are always arabic.
fn number_line(s: &str) -> Result<u16, Error> {
    s.parse().map_err(|_| Error::Place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notation() {
        let to_be = Line::play("Hamlet", 3, 1, 56).unwrap();
        assert_eq!(to_be.to_string(), "Hamlet 3.1.56");
        assert_eq!("Ham. 3.1.56".parse(), Ok(to_be));
        assert_eq!("Ham. III.i.56".parse(), Ok(to_be));
        assert_eq!("ham 3.1.56".parse(), Ok(to_be));
        assert_eq!("1H4 2.4.1".parse::<Line>().unwrap().to_string(), "1 Henry IV 2.4.1");
        assert_eq!("Hamlet 3.1.56-60".parse::<Line>().unwrap().to_string(), "Hamlet 3.1.56-60");
        assert_eq!("Sonnet 18.1".parse(), Ok(Line::sonnet(18, 1)));
        assert_eq!("Sonn. 18.1-2".parse::<Line>().unwrap().to_string(), "Sonnet 18.1-2");
        assert_eq!("Hamnet 3.1.56".parse::<Line>(), Err(Error::Work));
        assert_eq!("Sonnet 155.1".parse::<Line>(), Err(Error::Place));
        for s in ["Hamlet 3.1.56", "The Tempest 4.1.156", "Sonnet 18.1", "Twelfth Night 1.1.1-3"] {
            assert_eq!(s.parse::<Line>().unwrap().to_string(), s);
        }
        assert_eq!(to_be.place(), [3, 1, 56]);
        assert_eq!(to_be.work(), "Hamlet");
    }

    #[test]
    fn text() {
        assert_eq!(Line::sonnet(18, 1).text().unwrap(), ["Shall I compare thee to a summer’s day?"]);
        assert_eq!(Line::play("Hamlet", 1, 1, 1).unwrap().text().unwrap(), ["Who’s there?"]);
        assert_eq!(Line::play("Ham.", 9, 1, 1).unwrap().text(), None);
        // The Tempest 4.1, "We are such stuff / As dreams are made on",
        // near Folger's 156-157 by Gutenberg's lines.
        let scene = &PLAYS[30].text()[3][0];
        let at = scene.iter().position(|l| l.starts_with("As dreams are made on")).unwrap() + 1;
        let cite = Line::play("Tmp.", 4, 1, at as u16).unwrap();
        assert!(cite.text().unwrap()[0].starts_with("As dreams are made on"));
        assert!((140..=175).contains(&at), "As dreams are made on at 4.1.{at}");
    }
}
