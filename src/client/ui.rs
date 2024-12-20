use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Row, Table},
    Frame,
};

use super::app::{App, InputMode, RpsState};

/// Renders the user interface widgets.
pub fn render(app: &mut App, frame: &mut Frame) {
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    //
    // Text input example:
    // - https://github.com/sayanarijit/tui-input/blob/main/examples/ratatui-input/src/main.rs

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(1),
            ]
            .as_ref(),
        )
        .split(frame.area());

    let (msg, style) = match app.input_mode {
        InputMode::Normal => (
            vec![
                Span::raw("Press "),
                Span::styled("q", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to exit, "),
                Span::styled("e", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to start editing."),
            ],
            Style::default().add_modifier(Modifier::RAPID_BLINK),
        ),
        InputMode::Editing => (
            vec![
                Span::raw("Press "),
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to stop editing, "),
                Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to "),
                Span::raw(match app.state {
                    RpsState::BeforeRoom => "join a room with that id (u64).",
                    RpsState::InRoom => "play that thing.",
                    RpsState::Played => "send confirm.",
                    RpsState::Confirmed => "continue.",
                }),
                Span::raw(format!("  {}", app.user)),
                Span::raw(if app.user_tried_to_change_state_already {
                    "  loading"
                } else {
                    ""
                }),
            ],
            Style::default(),
        ),
    };
    let text = Text::from(Line::from(msg)).style(style);
    let help_message = Paragraph::new(text);
    frame.render_widget(help_message, chunks[0]);

    let width = chunks[0].width.max(3) - 3; // keep 2 for borders and 1 for cursor

    let scroll = app.input.visual_scroll(width as usize);
    // hide input value
    let input = if app.hide_inputs {
        Paragraph::new(app.input.value().chars().map(|_| '*').collect::<String>())
    } else {
        Paragraph::new(app.input.value())
    }
    .style(match app.input_mode {
        InputMode::Normal => Style::default(),
        InputMode::Editing => {
            if app.user_tried_to_change_state_already {
                Style::default().fg(Color::LightYellow)
            } else {
                Style::default().fg(Color::Yellow)
            }
        }
    })
    .scroll((0, scroll as u16))
    .block(Block::default().borders(Borders::ALL).title("Input"));

    frame.render_widget(input, chunks[1]);
    match app.input_mode {
        InputMode::Normal =>
            // Hide the cursor. `Frame` does this by default, so we don't need to do anything here
            {}

        InputMode::Editing => {
            // Make the cursor visible and ask tui-rs to put it at the specified coordinates after rendering
            frame.set_cursor_position((
                // Put cursor past the end of the input text
                chunks[1].x + ((app.input.visual_cursor()).max(scroll) - scroll) as u16 + 1,
                // Move one line down, from the border to the input line
                chunks[1].y + 1,
            ))
        }
    }

    let users: Vec<Row> = app
        .room
        .as_ref()
        .iter()
        .flat_map(|room| room.users.iter().map(|u| (u, room.round.as_ref())))
        .map(|(u, round)| {
            let is_you = u.id == app.user;
            let is_active = round.is_some_and(|round| round.users.contains(&u.id));
            let flags = match (is_you, is_active) {
                (true, true) => "ya",
                (true, false) => "y ",
                (false, true) => " a",
                (false, false) => "  ",
            };
            use crate::common::message::UserState::*;
            let state = match u.state {
                InRoom => format!("{InRoom:?}"),
                Played(hash) => format!("⁇ {} ({})", hash.as_ref(), hash.get_algorithm()),
                Confirmed(confirmed) => format!(
                    "{:?} {} ({})",
                    confirmed.get_data(),
                    confirmed.get_hash(),
                    confirmed.as_hash().get_algorithm(),
                ),
            };
            Row::new([format!("{}", u.id), state, flags.into()])
        })
        .collect();
    let table_constraints = [
        Constraint::Fill(1),
        Constraint::Fill(3),
        Constraint::Length(2),
    ];
    let messages = Table::new(users, table_constraints)
        .block(Block::default().borders(Borders::ALL).title("Users)"));
    frame.render_widget(messages, chunks[2]);
}
