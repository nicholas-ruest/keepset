//! Propose the smallest evaluated capacity meeting every declared check.
use keepset_contract::Point;

pub fn suggest(points: &[Point], total: usize) -> Option<u16> {
    if total == 0 {
        return None;
    }
    points
        .iter()
        .filter(|p| p.diverse == total)
        .map(|p| p.slots)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_monotonicity_assumption_and_no_vacuous_suggestion() {
        let points = [
            Point {
                slots: 6,
                relevance: 0,
                diverse: 2,
            },
            Point {
                slots: 7,
                relevance: 0,
                diverse: 1,
            },
            Point {
                slots: 5,
                relevance: 0,
                diverse: 2,
            },
        ];
        assert_eq!(suggest(&points, 2), Some(5));
        assert_eq!(suggest(&points, 3), None);
        assert_eq!(suggest(&[], 0), None);
    }
}
