//! Trace time is monotonic and source order breaks ties.
use keepset_contract::Event;

pub fn validate(events: &[Event]) -> Result<(), String> {
    for (index, pair) in events.windows(2).enumerate() {
        if pair[1].at() < pair[0].at() {
            return Err(format!(
                "Event {} moves the logical clock backwards.",
                index + 2
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allows_equal_ticks_but_rejects_regression() {
        let event = |at| Event::Restart {
            at,
            stale_puts: vec![],
        };
        assert!(validate(&[event(2), event(2)]).is_ok());
        assert!(validate(&[event(2), event(1)]).is_err());
    }
}
