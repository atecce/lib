//! Talen Energy's statements as it presents them, each line as filed, in
//! dollars, from the reorganized company's first 10-Q (2024): their
//! structs and each filing's generated together, by element (filed.rs,
//! perl/elemental.pl); here, what they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement, RevenueByKind, SegmentRevenue};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("TLN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("TLN") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("TLN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for RevenueByKind {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("TLN") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SegmentRevenue {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("TLN") }
    fn period(&self) -> Period { self.p }
}

impl crate::breakdown::Breakdown for RevenueByKind {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by kind: from its customers' contracts, capacity sold
    /// to the grid, electricity and ancillary services, bilateral sales
    /// and other; then its derivatives' gains and losses, the nuclear
    /// production tax credit, and other revenue. The tax credit and other
    /// revenue are one line in 2024's 10-Qs and two from its 10-K.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let kind = |name, v| Line::new(Measure::Revenue, Axis::Kind, name, v);
        let mut out = vec![
            kind("Capacity", self.revenue_operating_revenue_capacity),
            kind("Electricity and ancillary services", self.revenue_electricity_sales_and_ancillary_services),
            kind("Bilateral contracts and other", self.revenue_physical_electricity_sales_bilateral_contracts_other),
        ];
        if let Some(v) = self.revenue_product_and_service_other { out.push(kind("Other from contracts", v)) }
        out.push(kind("Derivatives", self.derivative_instruments_not_designated_as_hedging_instruments_gain_loss_net));
        for (name, v) in [
            ("Nuclear PTC and other revenue", self.nuclear_production_tax_credit_and_other_revenue),
            ("Nuclear PTC", self.nuclear_production_tax_credit),
            ("Other revenue", self.other_income),
        ] {
            if let Some(v) = v { out.push(kind(name, v)) }
        }
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

impl crate::breakdown::Breakdown for SegmentRevenue {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by segment: PJM (its plants in that grid, Susquehanna
    /// the largest), the rest (ERCOT's and others, sold or small), and
    /// corporate revenue less the sales between them. The members were
    /// renamed in 2025's second 10-Q ("PJM Segment" to "PJM", "All Other
    /// Segments" to "Other"): a field each, one line here.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let seg = |name, v| Line::new(Measure::Revenue, Axis::Segment, name, v);
        let mut out = Vec::new();
        if let Some(v) = self.revenue_pjm.or(self.revenue_pjm_segment) { out.push(seg("PJM", v)) }
        if let Some(v) = self.revenue_other.or(self.revenue_all_other_segments) { out.push(seg("Other", v)) }
        out.push(seg("Corporate and eliminations", self.revenue_corporate_and_eliminations));
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

/// Its breakdowns, for its page: revenue by kind and by segment, each
/// quarter.
pub fn series() -> Vec<crate::breakdown::Series> {
    let mut out = crate::breakdown::series(super::filed::revenue_by_kind());
    out.extend(crate::breakdown::series(super::filed::segment_revenue()));
    out
}

#[cfg(test)]
mod tests {
    use crate::breakdown::{Axis, Breakdown};

    /// Every quarter its revenue from contracts adds up by kind, and its
    /// kinds add to its revenue (to the million it's filed in, a million
    /// per line rounded).
    #[test]
    fn its_kinds_add_up() {
        let all = super::super::filed::revenue_by_kind();
        assert!(all.len() >= 10, "{}", all.len());
        for r in all {
            let contracts = r.revenue_operating_revenue_capacity + r.revenue_electricity_sales_and_ancillary_services
                + r.revenue_physical_electricity_sales_bilateral_contracts_other + r.revenue_product_and_service_other.unwrap_or(0.0);
            assert!((contracts - r.revenue_from_contract_with_customer_excluding_assessed_tax).abs() <= 4_000_000.0, "{}: contracts", r.date);
            // Capacity, from contracts and as operating revenue: the same.
            assert_eq!(r.revenue_operating_revenue_capacity, r.revenue_operating_revenue_capacity_operating_revenues, "{}", r.date);
            let lines = r.lines();
            let sum: f64 = lines.iter().map(|l| l.value).sum();
            let slack = 1_000_000.0 * lines.len() as f64;
            assert!((sum - r.revenue).abs() <= slack, "{}: {sum} against {}", r.date, r.revenue);
        }
    }

    /// Every quarter its segments add to its revenue.
    #[test]
    fn segments_add_up() {
        let all = super::super::filed::segment_revenue();
        assert!(all.len() >= 10, "{}", all.len());
        for r in all {
            let lines: Vec<_> = r.lines().into_iter().filter(|l| l.axis == Axis::Segment).collect();
            assert_eq!(lines.len(), 3, "{}", r.date);
            let sum: f64 = lines.iter().map(|l| l.value).sum();
            assert!((sum - r.revenue).abs() <= 3_000_000.0, "{}: {sum} against {}", r.date, r.revenue);
        }
    }
}
