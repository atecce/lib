//! Which companies a device keeps (LRU.md): LRU-2 over issuers, within a
//! budget on disk, with the user's marks overruling it. Pure: the local
//! store records the visits and marks and deletes what this says; the app
//! draws the pins from it. The same rule, so the same answer, everywhere.

use std::cmp::Ordering;

/// An issuer kept on the device, as the rule sees it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Cached {
    pub issuer_id: i32,
    /// The last visit and the one before it (seconds since 1970), if any.
    pub last_visit: Option<i64>,
    pub visit_before: Option<i64>,
    /// What it takes on disk.
    pub bytes: u64,
    /// The user's mark: true, kept whatever its rank; false, dropped first.
    pub mark: Option<bool>,
}

/// What the rule says: whom to drop (first to go first), and whom the
/// cache keeps (their pins highlighted).
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Decision {
    pub drop: Vec<i32>,
    pub kept: Vec<i32>,
}

/// Lowest rank first: marked for deletion; then visited once, the least
/// recently first; then by the visit before last, the oldest first. Ties
/// go the larger issuer's way, so the fewest are dropped. Issuers marked
/// to keep aren't ranked (they're never dropped).
fn first_to_go(a: &Cached, b: &Cached) -> Ordering {
    let class = |c: &Cached| match (c.mark, c.visit_before) {
        (Some(false), _) => 0,
        (_, None) => 1,
        _ => 2,
    };
    let when = |c: &Cached| if class(c) == 2 { c.visit_before } else { c.last_visit };
    class(a).cmp(&class(b))
        .then(when(a).unwrap_or(i64::MIN).cmp(&when(b).unwrap_or(i64::MIN)))
        .then(b.bytes.cmp(&a.bytes))
        .then(a.issuer_id.cmp(&b.issuer_id))
}

/// Under the budget (bytes), nothing goes; over it, issuers are dropped
/// lowest rank first until it's under again. Kept: what's left with two
/// visits or more, or marked to keep, and not marked for deletion.
#[uniffi::export]
pub fn decide(issuers: &[Cached], budget: u64) -> Decision {
    let mut ranked: Vec<&Cached> = issuers.iter().filter(|c| c.mark != Some(true)).collect();
    ranked.sort_by(|a, b| first_to_go(a, b));
    let mut total: u64 = issuers.iter().map(|c| c.bytes).sum();
    let mut drop = Vec::new();
    for c in ranked {
        if total <= budget { break }
        total -= c.bytes;
        drop.push(c.issuer_id);
    }
    let kept = issuers.iter()
        .filter(|c| !drop.contains(&c.issuer_id) && c.mark != Some(false) && (c.mark == Some(true) || c.visit_before.is_some()))
        .map(|c| c.issuer_id).collect();
    Decision { drop, kept }
}

/// A company's habits as the devices share them, by ticker (issuer ids are
/// each device's own): the visits (seconds since 1970, the latest
/// HABIT_VISITS, oldest first) and the user's mark, with when it was set
/// (or cleared: then None, at that time; 0 if never).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Habit {
    pub ticker: String,
    pub visits: Vec<i64>,
    pub mark: Option<bool>,
    pub marked_at: i64,
}

/// The visits a habit carries: enough for the rule's last two, and a few
/// more for the devices to agree on.
pub const HABIT_VISITS: usize = 8;

/// Two devices' habits for a company as one, the same whichever way round
/// and however often: every visit (each once, the latest HABIT_VISITS), and
/// the mark set last; at the same moment, keeping wins over leaving it to
/// the rank, and that over dropping.
#[uniffi::export]
pub fn merge_habits(a: Habit, b: Habit) -> Habit {
    let mut visits: Vec<i64> = a.visits.iter().chain(&b.visits).copied().collect();
    visits.sort_unstable();
    visits.dedup();
    let visits = visits.split_off(visits.len().saturating_sub(HABIT_VISITS));
    let weight = |m: Option<bool>| match m { Some(true) => 2, None => 1, Some(false) => 0 };
    let (mark, marked_at) = if (a.marked_at, weight(a.mark)) >= (b.marked_at, weight(b.mark)) {
        (a.mark, a.marked_at)
    } else {
        (b.mark, b.marked_at)
    };
    Habit { ticker: a.ticker, visits, mark, marked_at }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn habit(visits: &[i64], mark: Option<bool>, marked_at: i64) -> Habit {
        Habit { ticker: "GIS".into(), visits: visits.to_vec(), mark, marked_at }
    }

    #[test]
    fn habits_merge_the_same_whichever_way_round() {
        let phone = habit(&[1, 5, 9], Some(true), 10);
        let mac = habit(&[2, 5, 12], Some(false), 20);
        let both = merge_habits(phone.clone(), mac.clone());
        assert_eq!(both, merge_habits(mac.clone(), phone.clone()));
        assert_eq!(both, merge_habits(both.clone(), mac.clone()));   // again: nothing new
        assert_eq!(both.visits, vec![1, 2, 5, 9, 12]);
        assert_eq!((both.mark, both.marked_at), (Some(false), 20));   // the later mark
    }

    #[test]
    fn habits_keep_the_latest_visits_and_a_cleared_mark() {
        let many: Vec<i64> = (1..=20).collect();
        assert_eq!(merge_habits(habit(&many, None, 0), habit(&[], None, 0)).visits, (13..=20).collect::<Vec<_>>());
        let cleared = merge_habits(habit(&[], Some(true), 5), habit(&[], None, 7));
        assert_eq!((cleared.mark, cleared.marked_at), (None, 7));
        let tie = merge_habits(habit(&[], Some(false), 5), habit(&[], Some(true), 5));
        assert_eq!(tie.mark, Some(true));
    }

    fn c(id: i32, last: Option<i64>, before: Option<i64>, mark: Option<bool>) -> Cached {
        Cached { issuer_id: id, last_visit: last, visit_before: before, bytes: 10, mark }
    }

    #[test]
    fn lru_2() {
        // A weekly favorite (visits at 1 and 8), an afternoon's browsing
        // (once each, at 20 and 21), one marked for deletion, one marked
        // to keep.
        let issuers = [c(1, Some(8), Some(1), None), c(2, Some(20), None, None), c(3, Some(21), None, None),
                       c(4, Some(30), Some(29), Some(false)), c(5, None, None, Some(true))];
        // Room for all: nothing goes; the favorite and the marked are kept.
        assert_eq!(decide(&issuers, 50), Decision { drop: vec![], kept: vec![1, 5] });
        // Room for two: the deletion first, then the one-offs, oldest first.
        assert_eq!(decide(&issuers, 20).drop, vec![4, 2, 3]);
        // Room for none: still never the one marked to keep.
        assert_eq!(decide(&issuers, 0).drop, vec![4, 2, 3, 1]);
    }
}
