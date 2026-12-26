//! Meta Platforms' statements as it presents them, each line as filed, in
//! dollars, from its 10-Q for the quarter to June 30, 2015: their structs
//! and each filing's generated together, by element (filed.rs,
//! filed_revenue.rs, filed_property.rs, perl/elemental.pl); here, what
//! they are.

use crate::Period;

pub use super::filed::{BalanceSheet, CashFlowStatement, IncomeStatement};
pub use super::filed_property::PropertyAndEquipment;
pub use super::filed_revenue::{RevenueDisaggregation, SegmentResults};

impl crate::Statement for IncomeStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for BalanceSheet {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::Statement for CashFlowStatement {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for RevenueDisaggregation {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for SegmentResults {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { self.p }
}

impl crate::Statement for PropertyAndEquipment {
    fn ticker(&self) -> crate::Ticker { crate::Ticker::new("META") }
    fn period(&self) -> Period { Period::PointInTime }
}

impl crate::breakdown::Breakdown for RevenueDisaggregation {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its revenue by where its customers (the advertisers) are, by their
    /// addresses: the United States and Canada, with the United States a
    /// part of it where the page prints it; Europe; Asia-Pacific, with
    /// China a part of it in the 2023 and 2024 10-Ks; the rest of the
    /// world. And by what it sells:
    /// advertising; payments and other fees, renamed other revenue from the
    /// 2019 10-K; and from the 2021 10-K Reality Labs' revenue apart, the
    /// other revenue then the Family of Apps' alone (before it, Oculus's
    /// hardware sales were other revenue). Its segments are SegmentResults'.
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        let region = |name, v| Line::new(Measure::Revenue, Axis::Geography, name, v);
        let product = |name, v| Line::new(Measure::Revenue, Axis::Product, name, v);
        let mut out = vec![
            region("United States and Canada", self.revenue_us_canada),
            region("Europe", self.revenue_europe),
            region("Asia-Pacific", self.revenue_asia_pacific),
            region("Rest of world", self.revenue_rest_of_world),
        ];
        if let Some(v) = self.revenue_us { out.push(region("United States", v).within("United States and Canada")) }
        if let Some(v) = self.revenue_cn { out.push(region("China", v).within("Asia-Pacific")) }
        out.push(product("Advertising", self.revenue_advertising));
        for (name, v) in [
            ("Payments and other fees", self.revenue_paymentsand_other_fees),
            ("Other revenue", self.revenue_service_other),
            ("Reality Labs", self.revenue_reality_labs),
        ] {
            if let Some(v) = v { out.push(product(name, v)) }
        }
        out
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        (measure == crate::breakdown::Measure::Revenue).then_some(self.revenue)
    }
}

impl crate::breakdown::Breakdown for SegmentResults {
    fn date(&self) -> chrono::NaiveDate { self.date }
    fn period(&self) -> Period { self.p }
    /// Its segments' revenue and income (loss) from operations, from the
    /// 2021 10-K: the Family of Apps (Facebook, Instagram, Messenger,
    /// WhatsApp) and Reality Labs (its headsets, glasses and their
    /// software).
    fn lines(&self) -> Vec<crate::breakdown::Line> {
        use crate::breakdown::{Axis, Line, Measure};
        vec![
            Line::new(Measure::Revenue, Axis::Segment, "Family of Apps", self.revenue_family_of_apps),
            Line::new(Measure::Revenue, Axis::Segment, "Reality Labs", self.revenue_reality_labs),
            Line::new(Measure::OperatingIncome, Axis::Segment, "Family of Apps", self.operating_income_family_of_apps),
            Line::new(Measure::OperatingIncome, Axis::Segment, "Reality Labs", self.operating_income_reality_labs),
        ]
    }
    fn total(&self, measure: crate::breakdown::Measure, _axis: crate::breakdown::Axis) -> Option<f64> {
        use crate::breakdown::Measure;
        match measure {
            Measure::Revenue => Some(self.revenue),
            Measure::OperatingIncome => Some(self.operating_income),
            _ => None,
        }
    }
}

impl PropertyAndEquipment {
    /// Its servers and network assets, gross, by the member each filing
    /// names: network equipment in the 2020 10-K and 2021's 10-Qs, servers
    /// and network assets from the 2021 10-K (in the 10-Ks and the 10-Qs
    /// from the 2022 10-K to 2024's first, under a member of the same
    /// wording, "components stored by suppliers" in its name).
    pub fn servers_and_network_assets(&self) -> f64 {
        self.property_plant_and_equipment_gross_servers_and_network_assets
            .or(self.property_plant_and_equipment_gross_servers_and_network_assets_components_stored_by_suppliers)
            .or(self.property_plant_and_equipment_gross_network_equipment)
            .expect("servers and network assets")
    }

    /// Its equipment and other, gross: computer software, office equipment
    /// and other in the 2020 10-K and 2021's 10-Qs.
    pub fn equipment_and_other(&self) -> f64 {
        self.property_plant_and_equipment_gross_equipment_and_other
            .or(self.property_plant_and_equipment_gross_computer_software_office_equipment_and_other)
            .expect("equipment and other")
    }

    /// Its property and equipment by kind, gross, as (kind, dollars): land,
    /// servers and network assets, buildings, leasehold improvements,
    /// equipment and other, construction in progress (the data centers
    /// being built), and the finance leases' right-of-use assets; they add
    /// to the gross, before depreciation.
    pub fn kinds(&self) -> [(&'static str, f64); 7] {
        [
            ("Land", self.property_plant_and_equipment_gross_land),
            ("Servers and network assets", self.servers_and_network_assets()),
            ("Buildings", self.property_plant_and_equipment_gross_building),
            ("Leasehold improvements", self.property_plant_and_equipment_gross_leasehold_improvements),
            ("Equipment and other", self.equipment_and_other()),
            ("Construction in progress", self.property_plant_and_equipment_gross_construction_in_progress),
            ("Finance lease right-of-use assets", self.finance_lease_right_of_use_asset_before_accumulated_amortization),
        ]
    }
}

/// Its breakdowns, for its page: revenue by region and by what it sells,
/// each quarter from 2018; its segments' revenue and income from
/// operations, each quarter from 2021's last.
pub fn series() -> Vec<crate::breakdown::Series> {
    let mut out = crate::breakdown::series(super::filed_revenue::revenue_disaggregation());
    out.extend(crate::breakdown::series(super::filed_revenue::segment_results()));
    out
}

#[cfg(test)]
mod tests {
    use crate::breakdown::{Axis, Breakdown, Measure};

    fn close(a: f64, b: f64) -> bool { (a - b).abs() <= 2_000_000.0 }

    /// Every quarter from 2018 its regions and what it sells each add to
    /// its revenue (to the million it's filed in), which is its income
    /// statement's.
    #[test]
    fn regions_and_kinds_add_up() {
        let all = super::super::filed_revenue::revenue_disaggregation();
        assert!(all.len() >= 35, "{}", all.len());
        let incomes = super::super::filed::income_statements();
        for r in all {
            for axis in [Axis::Geography, Axis::Product] {
                let lines: Vec<_> = r.lines().into_iter().filter(|l| l.axis == axis && l.part_of.is_none()).collect();
                assert!(lines.len() >= 2, "{} {:?}", r.date, axis);
                let sum: f64 = lines.iter().map(|l| l.value).sum();
                assert!(close(sum, r.revenue), "{} {:?}: {sum} against {}", r.date, axis, r.revenue);
            }
            let i = incomes.iter().find(|i| i.date == r.date && i.p == r.p).expect("its income statement");
            assert_eq!(i.revenue, r.revenue, "{}", r.date);
        }
    }

    /// Every quarter from the 2021 10-K its two segments add to its revenue
    /// and its income from operations, each the income statement's; each
    /// segment's revenue less its costs (employee compensation, the rest,
    /// printed as negatives) is its income, where the page splits them
    /// (from the 2024 10-K); and the segments' revenue is the revenue
    /// page's.
    #[test]
    fn segments_add_up() {
        let all = super::super::filed_revenue::segment_results();
        assert!(all.len() >= 20, "{}", all.len());
        let incomes = super::super::filed::income_statements();
        let revenue = super::super::filed_revenue::revenue_disaggregation();
        for s in all {
            let d = s.date;
            for measure in [Measure::Revenue, Measure::OperatingIncome] {
                let sum: f64 = s.lines().iter().filter(|l| l.measure == measure).map(|l| l.value).sum();
                assert!(close(sum, s.total(measure, Axis::Segment).unwrap()), "{d} {measure:?}: {sum}");
            }
            let i = incomes.iter().find(|i| i.date == d && i.p == s.p).expect("its income statement");
            assert_eq!(i.revenue, s.revenue, "{d}");
            assert_eq!(i.operating_income, s.operating_income, "{d}");
            for (rev, comp, other, income) in [
                (s.revenue_family_of_apps, s.labor_and_related_expense_family_of_apps, s.other_cost_and_expense_operating_family_of_apps, s.operating_income_family_of_apps),
                (s.revenue_reality_labs, s.labor_and_related_expense_reality_labs, s.other_cost_and_expense_operating_reality_labs, s.operating_income_reality_labs),
            ] {
                if let (Some(comp), Some(other)) = (comp, other) {
                    assert!(close(rev - comp.abs() - other.abs(), income), "{d}: a segment's costs");
                }
            }
            let r = revenue.iter().find(|r| r.date == d && r.p == s.p).expect("its revenue page");
            assert_eq!(r.revenue_family_of_apps, Some(s.revenue_family_of_apps), "{d}");
            assert_eq!(r.revenue_reality_labs, Some(s.revenue_reality_labs), "{d}");
        }
    }

    /// Every quarter's end from the 2020 10-K its property and equipment by
    /// kind adds to the gross, the gross less depreciation is the net, and
    /// the net is the balance sheet's.
    #[test]
    fn property_adds_up() {
        let all = super::super::filed_property::property_and_equipment();
        assert!(all.len() >= 24, "{}", all.len());
        let sheets = super::super::filed::balance_sheets();
        for p in all {
            let d = p.date;
            let gross = p.property_plant_and_equipment_and_finance_lease_right_of_use_asset_before_accumulated_depreciation_and_amortization;
            let sum: f64 = p.kinds().iter().map(|k| k.1).sum();
            assert!(close(sum, gross), "{d}: kinds {sum} against {gross}");
            let depreciation = p.property_plant_and_equipment_and_finance_lease_right_of_use_asset_accumulated_depreciation_and_amortization;
            assert!(close(gross - depreciation.abs(), p.property_and_equipment_net), "{d}: net");
            let b = sheets.iter().find(|b| b.date == d).expect("its balance sheet");
            assert_eq!(b.property_and_equipment_net, Some(p.property_and_equipment_net), "{d}");
        }
    }
}
