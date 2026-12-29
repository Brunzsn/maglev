/// RGBA color, 8 bits per channel (SPEC §8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#rgb`, `#rrggbb` and `#rrggbbaa`.
    ///
    /// TODO(impl): `rgb(...)`, `rgba(...)` and named colors.
    pub fn parse_hex(input: &str) -> Option<Self> {
        let hex = input.strip_prefix('#')?;
        if !hex.is_ascii() {
            return None;
        }
        let bytes = hex.as_bytes();
        match bytes.len() {
            3 => Some(Self::rgb(
                hex_nibble(bytes[0])? * 17,
                hex_nibble(bytes[1])? * 17,
                hex_nibble(bytes[2])? * 17,
            )),
            6 => Some(Self::rgb(
                hex_byte(bytes[0], bytes[1])?,
                hex_byte(bytes[2], bytes[3])?,
                hex_byte(bytes[4], bytes[5])?,
            )),
            8 => Some(Self::rgba(
                hex_byte(bytes[0], bytes[1])?,
                hex_byte(bytes[2], bytes[3])?,
                hex_byte(bytes[4], bytes[5])?,
                hex_byte(bytes[6], bytes[7])?,
            )),
            _ => None,
        }
    }
}

fn hex_nibble(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|digit| digit as u8)
}

fn hex_byte(high: u8, low: u8) -> Option<u8> {
    Some(hex_nibble(high)? * 16 + hex_nibble(low)?)
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn parses_hex_forms() {
        assert_eq!(Color::parse_hex("#fff"), Some(Color::rgb(255, 255, 255)));
        assert_eq!(
            Color::parse_hex("#6e56cf"),
            Some(Color::rgb(0x6e, 0x56, 0xcf))
        );
        assert_eq!(
            Color::parse_hex("#6e56cf80"),
            Some(Color::rgba(0x6e, 0x56, 0xcf, 0x80))
        );
        assert_eq!(Color::parse_hex("6e56cf"), None);
        assert_eq!(Color::parse_hex("#zzz"), None);
        assert_eq!(Color::parse_hex("#12345"), None);
    }
}
