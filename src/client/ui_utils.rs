use ratatui::{
    style::{Color, Style},
    text::Span,
};

use crate::common::{hex::parse_ascii_hex_digit, message::Hash};

const COLOUR_COUNT: usize = 15;
const FG_COLOURS: [Color; COLOUR_COUNT] = [
    Color::Blue,
    Color::Cyan,
    Color::Magenta,
    Color::Green,
    Color::Red,
    Color::Yellow,
    Color::LightBlue,
    Color::LightCyan,
    Color::LightMagenta,
    Color::LightGreen,
    Color::LightRed,
    Color::LightYellow,
    Color::DarkGray,
    Color::Gray,
    Color::Reset,
];

impl Hash {
    #[expect(clippy::needless_lifetimes)]
    pub fn get_span_iter<'a>(&'a self) -> impl Iterator<Item = Span<'static>> + 'a {
        match self {
            Hash::B3sum(owned_hex_str) => {
                let last: u8 = *owned_hex_str.into_original_bytes().last().expect("last");
                owned_hex_str
                    .chars()
                    .inspect(|ch| assert!(ch.is_ascii_hexdigit()))
                    .zip(owned_hex_str.chars().rev())
                    .map(move |(ch, other)| {
                        let value =
                            parse_ascii_hex_digit(other).expect("needs to be ascii_hex_digit");
                        let index = (value + last) as usize % COLOUR_COUNT;

                        Span::styled(String::from(ch), Style::default().fg(FG_COLOURS[index]))
                    })
            }
        }
    }
}
