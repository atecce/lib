//! Who files: an issuer, by the id its regulator gives it. A ticker is a
//! listing (BRK-A and BRK-B are two listings of one issuer; TM and 7203.T
//! two of Toyota); filings belong to the issuer, and so do the company
//! modules' claims about them (company.rs). One company can have an id with
//! each regulator it files with: Toyota a CIK and an EDINET code, TSMC a CIK
//! and a MOPS company code.

/// An issuer, by its regulator's id. `Copy`, like `Ticker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Issuer {
    /// SEC EDGAR's Central Index Key.
    Sec(u64),
    /// EDINET's six-character code (E02144, Toyota).
    Edinet([u8; 6]),
    /// MOPS's company code (2330, TSMC).
    Mops(u32),
}

impl Issuer {
    /// An EDINET code, for the company modules' constants (six ASCII
    /// characters; a shorter one panics at compile time).
    pub const fn edinet(code: &str) -> Issuer {
        let b = code.as_bytes();
        Issuer::Edinet([b[0], b[1], b[2], b[3], b[4], b[5]])
    }

    /// An EDINET code read at run time; None unless six ASCII characters.
    pub fn edinet_code(code: &str) -> Option<Issuer> {
        let b = code.trim().as_bytes();
        (b.len() == 6 && b.is_ascii()).then(|| Issuer::Edinet([b[0], b[1], b[2], b[3], b[4], b[5]]))
    }
}

impl std::fmt::Display for Issuer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Issuer::Sec(cik) => write!(f, "CIK {}", cik),
            Issuer::Edinet(code) => write!(f, "EDINET {}", String::from_utf8_lossy(code)),
            Issuer::Mops(code) => write!(f, "MOPS {}", code),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_their_names() {
        assert_eq!(Issuer::edinet("E02144"), Issuer::edinet_code(" E02144 ").unwrap());
        assert_eq!(Issuer::edinet_code("E0214"), None);
        assert_eq!(Issuer::Sec(1067983).to_string(), "CIK 1067983");
        assert_eq!(Issuer::edinet("E02144").to_string(), "EDINET E02144");
        assert_eq!(Issuer::Mops(2330).to_string(), "MOPS 2330");
    }
}
