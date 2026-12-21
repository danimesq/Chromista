use std::fmt;

/// A validated CSS hexadecimal color.
///
/// Supported forms are `#RGB`, `#RGBA`, `#RRGGBB`, and `#RRGGBBAA`.
/// Values are stored in lowercase to provide a stable canonical form.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Color(String);

impl Color {
    /// Parse a CSS hexadecimal color.
    pub fn parse(value: &str) -> Option<Self> {
        let digits = value.strip_prefix('#')?;
        if !matches!(digits.len(), 3 | 4 | 6 | 8)
            || !digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return None;
        }

        Some(Self(value.to_ascii_lowercase()))
    }

    /// Return the canonical CSS value.
    pub fn as_css(&self) -> &str {
        &self.0
    }

    /// Return red, green, blue, and alpha channels.
    pub fn rgba8(&self) -> [u8; 4] {
        let digits = self.0.trim_start_matches('#');
        let nibble = |index: usize| {
            u8::from_str_radix(&digits[index..index + 1], 16)
                .expect("Color only stores validated hexadecimal digits")
                * 17
        };
        let pair = |index: usize| {
            u8::from_str_radix(&digits[index..index + 2], 16)
                .expect("Color only stores validated hexadecimal digits")
        };

        match digits.len() {
            3 => [nibble(0), nibble(1), nibble(2), 255],
            4 => [nibble(0), nibble(1), nibble(2), nibble(3)],
            6 => [pair(0), pair(2), pair(4), 255],
            8 => [pair(0), pair(2), pair(4), pair(6)],
            _ => unreachable!("Color::parse validates the supported lengths"),
        }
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
    fn accepts_all_css_hex_lengths() {
        for value in ["#abc", "#abcd", "#aabbcc", "#aabbccdd"] {
            assert!(Color::parse(value).is_some(), "rejected {value}");
        }
    }

    #[test]
    fn canonicalizes_hexadecimal_case() {
        assert_eq!(Color::parse("#AABBCC").unwrap().as_css(), "#aabbcc");
    }

    #[test]
    fn expands_channels_to_rgba8() {
        assert_eq!(Color::parse("#abc").unwrap().rgba8(), [170, 187, 204, 255]);
        assert_eq!(Color::parse("#abcd").unwrap().rgba8(), [170, 187, 204, 221]);
        assert_eq!(Color::parse("#11223344").unwrap().rgba8(), [17, 34, 51, 68]);
    }

    #[test]
    fn rejects_non_hex_and_unsupported_lengths() {
        for value in ["red", "abc", "#ab", "#abcde", "#ggg", "#aabbccdde"] {
            assert!(Color::parse(value).is_none(), "accepted {value}");
        }
    }
}
