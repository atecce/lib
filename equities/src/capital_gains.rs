//! A year's capital gains and losses netted as Schedule D nets them, with
//! the losses carried over from earlier years: short-term against
//! short-term and long-term against long-term, then the two against each
//! other; a net loss deducted from ordinary income up to a limit ($3,000;
//! $1,500 married filing separately), the rest carried to next year by
//! character, the deduction taken from the short-term loss first (the
//! Capital Loss Carryover Worksheet). Rates and brackets are the caller's:
//! this is the arithmetic of the netting, which the law fixes.

/// A year's net gains (negative: losses) before carryovers, and the
/// carryovers in (positive amounts of loss).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub short_term: f64,
    pub long_term: f64,
    pub short_carryover: f64,
    pub long_carryover: f64,
    /// The deduction's limit: 3,000, or 1,500 married filing separately.
    pub limit: f64,
}

/// What the netting comes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Netted {
    /// Gains taxed this year (zero when the total is a loss).
    pub short_term_taxed: f64,
    pub long_term_taxed: f64,
    /// Loss deducted from ordinary income.
    pub deduction: f64,
    /// Losses carried to next year, by character.
    pub short_carryover: f64,
    pub long_carryover: f64,
}

pub fn net(y: Year) -> Netted {
    let st = y.short_term - y.short_carryover;
    let lt = y.long_term - y.long_carryover;
    if st + lt >= 0.0 {
        // A net gain: a loss on one side absorbed by the other's gain.
        let (st_taxed, lt_taxed) = if st < 0.0 { (0.0, lt + st) } else if lt < 0.0 { (st + lt, 0.0) } else { (st, lt) };
        return Netted { short_term_taxed: st_taxed, long_term_taxed: lt_taxed, deduction: 0.0, short_carryover: 0.0, long_carryover: 0.0 };
    }
    // A net loss: deducted up to the limit, from the short-term loss first;
    // a side with a gain uses it up against the other's loss before.
    let deduction = (-(st + lt)).min(y.limit);
    let (st_loss, lt_loss) = match (st < 0.0, lt < 0.0) {
        (true, true) => (-st, -lt),
        (true, false) => (-st - lt, 0.0),
        (false, true) => (0.0, -lt - st),
        (false, false) => unreachable!("a net loss has a losing side"),
    };
    let from_short = deduction.min(st_loss);
    let from_long = deduction - from_short;
    Netted { short_term_taxed: 0.0, long_term_taxed: 0.0, deduction,
             short_carryover: st_loss - from_short, long_carryover: lt_loss - from_long }
}

/// More gain that could be realized this year at no tax: what the losses
/// (this year's and carried) can still absorb beyond the deduction they'd
/// get anyway. Realizing it costs the deduction too: past this point each
/// dollar realized is taxed; up to it, the year's deduction shrinks by
/// what realizing takes from it (`deduction_given_up`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Gain absorbed with the deduction kept whole.
    pub keeping_the_deduction: f64,
    /// Gain absorbed if the year's deduction is given up as well.
    pub giving_up_the_deduction: f64,
}

pub fn room(y: Year) -> Room {
    let n = net(y);
    let carried = n.short_carryover + n.long_carryover;
    Room { keeping_the_deduction: carried, giving_up_the_deduction: carried + n.deduction }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year(st: f64, lt: f64, sc: f64, lc: f64) -> Year {
        Year { short_term: st, long_term: lt, short_carryover: sc, long_carryover: lc, limit: 3000.0 }
    }

    #[test]
    fn gains_beyond_the_losses_are_taxed_by_character() {
        // 10k long-term gain, 4k short-term carried: 6k long-term taxed.
        let n = net(year(0.0, 10_000.0, 4_000.0, 0.0));
        assert_eq!((n.short_term_taxed, n.long_term_taxed, n.deduction), (0.0, 6_000.0, 0.0));
        // Short-term gain 5k against a 2k long-term loss: 3k short-term taxed.
        let n = net(year(5_000.0, -2_000.0, 0.0, 0.0));
        assert_eq!((n.short_term_taxed, n.long_term_taxed), (3_000.0, 0.0));
    }

    #[test]
    fn a_net_loss_deducts_three_thousand_short_term_first() {
        // 1k long-term gain, 20k short-term and 10k long-term carried in.
        let n = net(year(0.0, 1_000.0, 20_000.0, 10_000.0));
        assert_eq!(n.deduction, 3_000.0);
        // Long: 10k loss less the 1k gain = 9k. Short: 20k less the 3k = 17k.
        assert_eq!((n.short_carryover, n.long_carryover), (17_000.0, 9_000.0));
    }

    #[test]
    fn a_long_term_loss_carries_when_the_short_one_is_used_up() {
        let n = net(year(-1_000.0, -5_000.0, 0.0, 0.0));
        assert_eq!((n.deduction, n.short_carryover, n.long_carryover), (3_000.0, 0.0, 3_000.0));
    }

    #[test]
    fn room_to_realize_gains_free() {
        // 30k carried, nothing this year: 27k can be realized keeping the
        // 3k deduction, 30k giving it up.
        let r = room(year(0.0, 0.0, 30_000.0, 0.0));
        assert_eq!((r.keeping_the_deduction, r.giving_up_the_deduction), (27_000.0, 30_000.0));
        // Realizing the 27k: nothing taxed, the deduction kept.
        let n = net(year(0.0, 27_000.0, 30_000.0, 0.0));
        assert_eq!((n.long_term_taxed, n.deduction, n.short_carryover + n.long_carryover), (0.0, 3_000.0, 0.0));
    }
}
