//! Compare isolated replay arms evaluated on the same immutable trace.
use keepset_contract::{Arm, Comparison, Mode, Recipe, Trace};
use std::collections::BTreeSet;

pub fn compare(trace: &Trace, recipe: Recipe) -> Comparison {
    let relevance = keepset_replay::run(trace, recipe, Mode::Relevance);
    let diverse = keepset_replay::run(trace, recipe, Mode::Diverse);
    let a = passed(&relevance);
    let b = passed(&diverse);
    let rescued = b.difference(&a).map(|id| (*id).to_string()).collect();
    let regressed = a.difference(&b).map(|id| (*id).to_string()).collect();
    Comparison {
        relevance,
        diverse,
        rescued,
        regressed,
    }
}
fn passed(arm: &Arm) -> BTreeSet<&str> {
    arm.frames
        .iter()
        .filter_map(|frame| frame.check.as_ref())
        .filter(|check| check.misses.is_empty())
        .map(|check| check.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::Origin;
    #[test]
    fn empty_arm_has_no_counterfactual_claim() {
        let trace = Trace {
            version: 1,
            id: "empty".into(),
            title: "empty".into(),
            origin: Origin::Synthetic,
            events: vec![],
        };
        let result = compare(
            &trace,
            Recipe {
                slots: 2,
                diversity: 40,
            },
        );
        assert!(result.rescued.is_empty());
        assert!(result.regressed.is_empty());
    }
}
