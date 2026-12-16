//! mietc version numbers: `major.minor.patch`, compared numerically.

/// `x.y.z` as numbers, or None.
pub fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.trim().split('.').map(|p| p.parse::<u64>().ok());
    let r = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(r)
}

/// A version as users type it (`0.2.0`, `v0.2.0`, `mietc-v0.2.0`), normalized to `0.2.0`.
pub fn from_tag(s: &str) -> Option<String> {
    let v = s.trim();
    let v = v.strip_prefix("mietc-").unwrap_or(v);
    let v = v.strip_prefix('v').unwrap_or(v);
    let (a, b, c) = parse(v)?;
    Some(format!("{a}.{b}.{c}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_tag_accepts_three_spellings() {
        for s in ["0.2.0", "v0.2.0", "mietc-v0.2.0"] {
            assert_eq!(from_tag(s).as_deref(), Some("0.2.0"), "{s}");
        }
        for s in ["latest-ish", "0.2", "v0.2.0.1", "", "mietc-0.2.0x"] {
            assert_eq!(from_tag(s), None, "{s}");
        }
    }

    #[test]
    fn parse_is_numeric() {
        assert!(parse("0.10.0").unwrap() > parse("0.2.0").unwrap());
        assert_eq!(parse("1.2"), None);
    }
}
