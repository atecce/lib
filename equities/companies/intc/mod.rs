//! Intel as its two businesses, design and factories, as Ford is split
//! into its car business and Ford Credit (`equities::captive`).
//!
//! Since 2024 Intel reports its factories as a segment of their own, Intel
//! Foundry, selling wafers to Intel Products (the chip designs: client
//! computing, CCG, and data center and AI, DCAI) at internal prices, and
//! the rest (Altera, Mobileye until their sales) as All Other; corporate
//! costs (share-based pay, restructuring, acquisitions) are unallocated.
//! The intersegment eliminations take out the wafers Foundry sells
//! Products. From the 10-K for 2025 (0000050863-26-000011), its segment note
//! ("Operating Segments, Financial Information by Segment"), millions of
//! dollars; 2023 is as Intel recast it.

/// Who this company is with each regulator it files with.
pub const ISSUERS: &[crate::Issuer] = &[crate::Issuer::Sec(50863)];

/// A segment's year: revenue and costs and expenses.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub revenue: f64,
    pub costs: f64,
}

impl Segment {
    pub fn operating_income(&self) -> f64 {
        self.revenue - self.costs
    }
    pub fn operating_margin(&self) -> f64 {
        self.operating_income() / self.revenue
    }
}

/// Intel's year by segment.
#[derive(Clone, Copy, Debug)]
pub struct Year {
    pub year: i32,
    pub products: Segment,
    pub foundry: Segment,
    pub other: Segment,
    pub corporate_unallocated: f64,
    /// Revenue and costs taken out between segments (negative).
    pub eliminations: Segment,
}

impl Year {
    pub fn revenue(&self) -> f64 {
        self.products.revenue + self.foundry.revenue + self.other.revenue + self.eliminations.revenue
    }
    pub fn operating_income(&self) -> f64 {
        self.products.operating_income() + self.foundry.operating_income() + self.other.operating_income()
            - self.corporate_unallocated + self.eliminations.operating_income()
    }
    /// What Foundry sells outside Intel: its revenue less the eliminations,
    /// nearly all of which are its wafers sold to Intel Products.
    pub fn foundry_external_revenue(&self) -> f64 {
        self.foundry.revenue + self.eliminations.revenue
    }
}

const fn seg(revenue: f64, costs: f64) -> Segment {
    Segment { revenue, costs }
}

pub const SEGMENTS: [Year; 5] = [
    Year { year: 2021, products: seg(69_532.0, 69_532.0 - 30_479.0), foundry: seg(22_849.0, 22_849.0 + 5_067.0), other: seg(9_137.0, 9_137.0 - 1_825.0),
           corporate_unallocated: 7_116.0, eliminations: seg(-22_494.0, -22_494.0 + 665.0) },
    Year { year: 2022, products: seg(57_038.0, 57_038.0 - 13_937.0), foundry: seg(27_491.0, 27_491.0 + 5_169.0), other: seg(5_530.0, 5_530.0 - 1_174.0),
           corporate_unallocated: 5_633.0, eliminations: seg(-27_005.0, -27_005.0 + 1_975.0) },
    Year { year: 2023, products: seg(48_285.0, 37_212.0), foundry: seg(18_504.0, 25_587.0), other: seg(5_463.0, 3_956.0),
           corporate_unallocated: 5_199.0, eliminations: seg(-18_024.0, -17_819.0) },
    Year { year: 2024, products: seg(49_471.0, 36_463.0), foundry: seg(17_317.0, 30_608.0), other: seg(3_601.0, 3_658.0),
           corporate_unallocated: 11_177.0, eliminations: seg(-17_288.0, -17_127.0) },
    Year { year: 2025, products: seg(49_147.0, 36_408.0), foundry: seg(17_826.0, 28_144.0), other: seg(3_563.0, 3_299.0),
           corporate_unallocated: 5_518.0, eliminations: seg(-17_683.0, -18_302.0) },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The segments, unallocated costs and eliminations are the 10-K's
    /// consolidated revenue and operating income, and each segment's
    /// operating income is the note's.
    #[test]
    fn the_parts_sum_to_intel() {
        let consolidated = [(79_024.0, 19_456.0), (63_054.0, 2_334.0), (54_228.0, 93.0), (53_101.0, -11_678.0), (52_853.0, -2_214.0)];
        let segments = [(30_479.0, -5_067.0, 1_825.0), (13_937.0, -5_169.0, 1_174.0), (11_073.0, -7_083.0, 1_507.0), (13_008.0, -13_291.0, -57.0), (12_739.0, -10_318.0, 264.0)];
        for ((y, (revenue, income)), (p, f, o)) in SEGMENTS.iter().zip(consolidated).zip(segments) {
            assert_eq!(y.revenue(), revenue, "{}", y.year);
            assert_eq!(y.operating_income(), income, "{}", y.year);
            assert_eq!((y.products.operating_income(), y.foundry.operating_income(), y.other.operating_income()), (p, f, o));
        }
    }
}
