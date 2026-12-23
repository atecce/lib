//! A filed statement's figures as data: each line's XBRL element, the
//! member of an axis it's for (a segment, a customer, a facility) and its
//! wording, beside its value. The element reader (perl/elemental.pl) names
//! each struct's fields after these, and generates a `Lines` impl for each
//! struct with them; code that wants "AMD's Data Center revenue" asks for
//! the element and the member, and gets it from whichever field a filer's
//! wording put it in, rather than naming the field.
//!
//! The element is as the reader has it: a us-gaap element bare
//! ("Revenues"), another taxonomy's with its prefix ("srt:..."); a
//! company's own extension with its own ("amd:...").

use chrono::NaiveDate;

use crate::Period;

/// A line of a filed statement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub element: &'static str,
    /// The member of an axis it's for (a segment's, "DataCenter"), as the
    /// reader names it; none for the whole.
    pub member: Option<&'static str>,
    /// Its wording, the first filing's.
    pub label: &'static str,
    pub value: f64,
}

/// A statement whose lines are data: its date, its period and its lines.
pub trait Lines {
    fn date(&self) -> NaiveDate;
    fn period(&self) -> Period;
    fn lines(&self) -> Vec<Line>;
}

/// A line, where the statement has a value for it (generated code's).
pub fn push(v: &mut Vec<Line>, element: &'static str, member: Option<&'static str>, label: &'static str, value: Option<f64>) {
    if let Some(value) = value { v.push(Line { element, member, label, value }) }
}

/// How a line is asked for: its element (any of several, a filer's
/// wording changing over the years), and its member, compared without
/// case or punctuation ("DataCenter", "Datacenter", "Data Center").
#[derive(Clone, Copy, Debug)]
pub struct Ask<'a> {
    pub elements: &'a [&'a str],
    pub member: Option<&'a str>,
}

fn squash(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect() }

impl Ask<'_> {
    fn matches(&self, l: &Line) -> bool {
        self.elements.iter().any(|e| *e == l.element)
            && match (self.member, l.member) {
                (None, None) => true,
                (Some(a), Some(b)) => squash(a) == squash(b),
                _ => false,
            }
    }
}

/// Each statement's value for what's asked, where it has one: (date,
/// period, value), oldest first as the statements are. Where several of
/// its lines match (an element's line and its total), the first.
pub fn values<S: Lines>(statements: &[S], ask: Ask) -> Vec<(NaiveDate, Period, f64)> {
    statements.iter().filter_map(|s| {
        s.lines().iter().find(|l| ask.matches(l)).map(|l| (s.date(), s.period(), l.value))
    }).collect()
}

/// The members a statement's lines name for any of `elements`, each once,
/// in the order first seen: a company's segments, its customers.
pub fn members<S: Lines>(statements: &[S], elements: &[&str]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for s in statements {
        for l in s.lines() {
            if let Some(m) = l.member {
                if elements.contains(&l.element) && !out.iter().any(|x| squash(x) == squash(m)) { out.push(m) }
            }
        }
    }
    out
}

/// Revenue's elements, as filers use them.
pub const REVENUE: &[&str] = &["RevenueFromContractWithCustomerExcludingAssessedTax", "Revenues", "RevenueFromContractWithCustomerIncludingAssessedTax", "SalesRevenueNet"];
/// Operating income's.
pub const OPERATING_INCOME: &[&str] = &["OperatingIncomeLoss"];

#[cfg(test)]
mod tests {
    use super::*;

    /// AMD's Data Center revenue by element and member, the same as its
    /// field's; and its segments named.
    #[test]
    fn asked_by_element_and_member() {
        let s = crate::companies::amd::filed::segments();
        let asked = values(s, Ask { elements: REVENUE, member: Some("Data Center") });
        let fields: Vec<_> = s.iter().filter_map(|x| x.revenue_data_center.map(|v| (x.date, x.p, v))).collect();
        assert!(!fields.is_empty());
        for f in &fields { assert!(asked.contains(f), "{f:?}") }
        let m = members(s, REVENUE);
        assert!(m.iter().any(|m| squash(m) == "datacenter") && m.iter().any(|m| squash(m) == "embedded"), "{m:?}");
    }
}
