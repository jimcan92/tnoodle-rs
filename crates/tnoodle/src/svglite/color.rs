//! `svglite.Color`.
use std::fmt;

/// RGBA colour; components are Java ints and are not range-checked, like upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    r: i32,
    g: i32,
    b: i32,
    a: i32,
}

/// Thrown by `new Color(String)` for a malformed hex colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidHexColorException(pub String);
impl fmt::Display for InvalidHexColorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid hex color: {}", self.0)
    }
}
impl std::error::Error for InvalidHexColorException {}

impl Color {
    pub const RED: Self = Self::rgb(255, 0, 0);
    pub const GREEN: Self = Self::rgb(0, 255, 0);
    pub const BLUE: Self = Self::rgb(0, 0, 255);
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const GRAY: Self = Self::rgb(128, 128, 128);
    pub const YELLOW: Self = Self::rgb(255, 255, 0);
    pub const ORANGE: Self = Self::rgb(255, 128, 0);
    pub const PURPLE: Self = Self::rgb(124, 2, 158);
    // Megaminx MF8 scheme
    pub const YELLOW_GOLD: Self = Self::rgb(255, 204, 0);
    pub const BLUE_NAVY: Self = Self::rgb(0, 0, 179);
    pub const RED_VERMILION: Self = Self::rgb(221, 0, 0);
    pub const GREEN_DARK: Self = Self::rgb(0, 102, 0);
    pub const PURPLE_ORCHID: Self = Self::rgb(138, 26, 255);
    pub const GRAY_MEDIUM: Self = Self::rgb(153, 153, 153);
    pub const YELLOW_CREAM: Self = Self::rgb(255, 255, 179);
    pub const PINK: Self = Self::rgb(255, 153, 255);
    pub const GREEN_LIME: Self = Self::rgb(113, 230, 0);
    pub const ORANGE_TANGERINE: Self = Self::rgb(255, 132, 51);
    pub const BLUE_SKY: Self = Self::rgb(136, 221, 255);
    // Clock contrast colors
    pub const BLUE_DEEP: Self = Self::rgb(17, 51, 102);
    pub const BLUE_BRIGHT: Self = Self::rgb(204, 221, 238);
    pub const BLUE_ICE: Self = Self::rgb(136, 170, 204);
    pub const BLUE_ASPHALT: Self = Self::rgb(68, 102, 153);
    pub const YELLOW_SUNFLOWER: Self = Self::rgb(255, 204, 68);
    pub const ORANGE_BRONZE: Self = Self::rgb(204, 102, 0);

    pub const fn rgba(r: i32, g: i32, b: i32, a: i32) -> Self {
        Self { r, g, b, a }
    }
    pub const fn rgb(r: i32, g: i32, b: i32) -> Self {
        Self::rgba(r, g, b, 255)
    }
    /// `new Color(int rgba)` (alpha in the top byte).
    pub const fn from_argb(v: i32) -> Self {
        let v = v as u32;
        Self::rgba(
            ((v >> 16) & 0xff) as i32,
            ((v >> 8) & 0xff) as i32,
            (v & 0xff) as i32,
            ((v >> 24) & 0xff) as i32,
        )
    }

    /// `new Color(String htmlHex)`: optional '#', then 3 or 6 hex digits,
    /// parsed with `Integer.parseInt(s, 16)` (which also accepts a sign).
    /// Lengths count UTF-16 units; only ASCII hex digits are accepted
    /// (Java's Character.digit also takes non-ASCII digits; not emulated).
    pub fn from_hex(html_hex: &str) -> Result<Self, InvalidHexColorException> {
        let hex = html_hex.strip_prefix('#').unwrap_or(html_hex);
        let units = hex.encode_utf16().count();
        let expanded: String = match units {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            6 => hex.into(),
            _ => return Err(InvalidHexColorException(hex.into())),
        };
        // A NumberFormatException escapes Java's constructor; report it as invalid.
        let v =
            java_parse_int_hex(&expanded).ok_or_else(|| InvalidHexColorException(hex.into()))?;
        Ok(Self::from_argb(v))
    }

    pub fn invert_color(&self) -> Self {
        Self::rgb(255 - self.r, 255 - self.g, 255 - self.b)
    }
    pub fn red(&self) -> i32 {
        self.r
    }
    pub fn green(&self) -> i32 {
        self.g
    }
    pub fn blue(&self) -> i32 {
        self.b
    }
    pub fn get_rgb(&self) -> i32 {
        (self.a << 24) | (self.r << 16) | (self.g << 8) | self.b
    }
    /// Six lowercase hex digits.
    pub fn to_hex(&self) -> String {
        format!("{:06x}", self.get_rgb() & 0xffffff)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<color #{}>", self.to_hex())
    }
}

/// `Integer.parseInt(s, 16)` for ASCII input.
fn java_parse_int_hex(s: &str) -> Option<i32> {
    let (neg, digits) = match s.as_bytes().first()? {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = i64::from_str_radix(digits, 16).ok()?;
    i32::try_from(if neg { -v } else { v }).ok()
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn hex_round_trip() {
        assert_eq!(Color::ORANGE.to_hex(), "ff8000");
        // new Color(String) goes through new Color(int): alpha is the top byte (0).
        assert_eq!(
            Color::from_hex("#f80").unwrap(),
            Color::rgba(255, 136, 0, 0)
        );
        assert_eq!(
            Color::from_hex("00ff00").unwrap(),
            Color::rgba(0, 255, 0, 0)
        );
        assert_eq!(
            Color::from_hex("00ff00").unwrap().to_hex(),
            Color::GREEN.to_hex()
        );
        assert_eq!(
            Color::from_hex("-00001").unwrap(),
            Color::rgba(255, 255, 255, 255)
        );
        assert!(Color::from_hex("12345").is_err());
        assert!(Color::from_hex("xyz").is_err());
    }
}
