use ratatui::{
    style::{Color, Style},
    text::Span,
};

use crate::common::{hex::parse_ascii_hex_digit, message::Hash};

const FG_COLOURS: [Color; 16] = [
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
    Color::White,
    Color::Black,
];
const BG_COLOURS: [Color; 16] = [
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Reset,
    Color::Black,
    Color::White,
];

impl Hash {
    #[expect(clippy::needless_lifetimes)]
    pub fn get_span_iter<'a>(&'a self) -> impl Iterator<Item = Span<'static>> + 'a {
        match self {
            Hash::B3sum(owned_hex_str) => owned_hex_str
                .chars()
                .inspect(|ch| assert!(ch.is_ascii_hexdigit()))
                .zip(owned_hex_str.chars().rev())
                .map(|(ch, ch2)| {
                    let value = parse_ascii_hex_digit(ch2).expect("needs to be ascii_hex_digit");

                    Span::styled(
                        String::from(ch),
                        Style::default()
                            .fg(FG_COLOURS[value as usize])
                            .bg(BG_COLOURS[value as usize]),
                    )
                }),
        }
    }
}
