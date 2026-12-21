use std::fmt;

/// A validated CSS hexadecimal color.
///
/// Chromista accepts the same hexadecimal lengths used by the Omarchy Media
/// Writer integration: #RGB, #RRGGBB and #RRGGBBAA.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Color(String);

impl Color {
    /// Parse a CSS hexadecimal color.
    pub fn parse(value: &str) -> Option<Self> {
        let valid_length = matches!(value.len(), 4 | 7 | 9);
        let valid_digits = value
            .strip_prefix('#')
            .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()));

        (value.starts_with('#') && valid_length && valid_digits)
            .then(|| Self(value.to_owned()))
    }

    /// Return the original CSS value.
    pub fn as_css(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Color {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn accepts_the_hex_lengths_used_by_omarchy() {
        for value in ["#abc", "#aabbcc", "#aabbccdd"] {
            assert_eq!(Color::parse(value).unwrap().as_css(), value);
        }
    }

    #[test]
    fn rejects_non_hex_and_unsupported_lengths() {
        for value in ["red", "abc", "#ab", "#abcd00", "#ggg", "#aabbccdde"] {
            assert!(Color::parse(value).is_none(), "accepted {value}");
        }
    }
}
