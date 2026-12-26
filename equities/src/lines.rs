//! A filed statement's figures as data: accounts' (accounts::lines), here
//! at their old path.

pub use accounts::lines::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// AMD's Data Center revenue by element and member, the same as its
    /// field's; and its segments named.
    #[test]
    fn asked_by_element_and_member() {
        let squash = |s: &str| -> String { s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect() };
        let s = crate::companies::amd::filed::segments();
        let asked = values(s, Ask { elements: REVENUE, member: Some("Data Center") });
        let fields: Vec<_> = s.iter().filter_map(|x| x.revenue_data_center.map(|v| (x.date, x.p, v))).collect();
        assert!(!fields.is_empty());
        for f in &fields { assert!(asked.contains(f), "{f:?}") }
        let m = members(s, REVENUE);
        assert!(m.iter().any(|m| squash(m) == "datacenter") && m.iter().any(|m| squash(m) == "embedded"), "{m:?}");
    }
}
