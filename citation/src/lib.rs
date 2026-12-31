//! A place in a text, in its own tradition's notation: "Matthew 5:13-16"
//! (chapter and verse), "Iliad 2.701" (book and line), "Hamlet 3.1.56"
//! (act, scene and line), "Arrian, Anabasis 1.11" (book and chapter),
//! "Plato, Republic 514a" (Stephanus page). Each tradition is its own
//! type; parsing is each one's `FromStr`, and a [`Citation`] is the
//! object they all are, so a daemon's words and deeds can cite scripture,
//! Homer and Arrian side by side.
//!
//! A citation names a place in the work itself (the Greek of Homer, of
//! the Gospels), not in a translation; translations (the KJV, Butler's or
//! Pope's Homer, Chinnock's Arrian) render a place, and stand apart.

use std::fmt;

/// A place in a work. Its `Display` is the tradition's notation.
pub trait Citation: fmt::Display + fmt::Debug + Sync {
    /// The work: "Matthew", "Iliad", "Hamlet", "Anabasis".
    fn work(&self) -> String;
    /// Where in it, from the largest division to the smallest: Matthew
    /// 5:13 is [5, 13]; Hamlet 3.1.56 is [3, 1, 56]; a range cites its
    /// start.
    fn place(&self) -> Vec<u32>;
    /// What was said there, where the citation is of a saying.
    fn said(&self) -> Option<&str> {
        None
    }
}

impl<T: Citation + ?Sized> Citation for &T {
    fn work(&self) -> String {
        (**self).work()
    }
    fn place(&self) -> Vec<u32> {
        (**self).place()
    }
    fn said(&self) -> Option<&str> {
        (**self).said()
    }
}

/// Citations held together, of one tradition or many: an array of one
/// type (`&[Source::arrian(1, 11), Source::arrian(1, 12)]`) or of
/// citations of any (`&[&ARRIAN as &dyn Citation, &ILIAD]`).
pub trait Citations: fmt::Debug + Sync {
    fn each(&self) -> Vec<&dyn Citation>;
}

impl<T: Citation, const N: usize> Citations for [T; N] {
    fn each(&self) -> Vec<&dyn Citation> {
        self.iter().map(|c| c as &dyn Citation).collect()
    }
}

/// No citations.
pub const NONE: &dyn Citations = &[] as &[&dyn Citation; 0];

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Line(u32, u32);
    impl fmt::Display for Line {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "Iliad {}.{}", self.0, self.1)
        }
    }
    impl Citation for Line {
        fn work(&self) -> String {
            "Iliad".into()
        }
        fn place(&self) -> Vec<u32> {
            vec![self.0, self.1]
        }
    }

    #[derive(Debug)]
    struct Verse(u32, u32);
    impl fmt::Display for Verse {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "Matthew {}:{}", self.0, self.1)
        }
    }
    impl Citation for Verse {
        fn work(&self) -> String {
            "Matthew".into()
        }
        fn place(&self) -> Vec<u32> {
            vec![self.0, self.1]
        }
    }

    const ONE: &dyn Citations = &[Line(2, 701), Line(18, 117)];
    const MIXED: &dyn Citations = &[&Line(2, 701) as &dyn Citation, &Verse(5, 13)];

    #[test]
    fn one_tradition_and_many() {
        let one: Vec<String> = ONE.each().iter().map(|c| c.to_string()).collect();
        assert_eq!(one, ["Iliad 2.701", "Iliad 18.117"]);
        let mixed: Vec<String> = MIXED.each().iter().map(|c| c.to_string()).collect();
        assert_eq!(mixed, ["Iliad 2.701", "Matthew 5:13"]);
        assert_eq!(MIXED.each()[1].place(), [5, 13]);
        assert!(NONE.each().is_empty());
    }
}
