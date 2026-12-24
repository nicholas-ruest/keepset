//! Validate scoped identities at ingress without delimiter-based re-encoding.
use keepset_contract::Key;

pub fn token(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c))
}

pub fn key(value: &Key) -> bool {
    token(&value.namespace) && token(&value.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_and_space_are_rejected_but_colon_is_safe_in_tuple() {
        assert!(token("tenant::beta"));
        assert!(!token("agent group"));
        assert!(!token("Ａ"));
        assert!(!token(""));
    }
}
