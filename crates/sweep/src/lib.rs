//! Evaluate neighboring capacity points with full replay and discard intermediate snapshots.
use keepset_contract::{MAX_SLOTS, Point, Recipe, Trace};

pub fn capacities(center: u16) -> Vec<u16> {
    let min = center.saturating_sub(3).max(1);
    let max = center.saturating_add(3).min(MAX_SLOTS);
    (min..=max).collect()
}
pub fn sweep(trace: &Trace, recipe: Recipe, current: &keepset_contract::Comparison) -> Vec<Point> {
    capacities(recipe.slots)
        .into_iter()
        .map(|slots| {
            if slots == recipe.slots {
                return Point {
                    slots,
                    relevance: current.relevance.cleared,
                    diverse: current.diverse.cleared,
                };
            }
            let results = keepset_compare::compare(trace, Recipe { slots, ..recipe });
            Point {
                slots,
                relevance: results.relevance.cleared,
                diverse: results.diverse.cleared,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sweep_is_bounded_and_includes_center() {
        assert_eq!(capacities(1), [1, 2, 3, 4]);
        assert_eq!(capacities(64), [61, 62, 63, 64]);
        assert_eq!(capacities(20).len(), 7);
    }
}
