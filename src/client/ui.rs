use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Padding, Paragraph, Row, Table},
    Frame,
};

use super::app::{App, RpsState};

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
        .margin(1)
        .constraints(
            [
                Constraint::Length(2),
                Constraint::Length(3),
                Constraint::Min(1),
            ]
            .as_ref(),
        )
        .split(frame.area());

    let bold = Style::default().add_modifier(Modifier::BOLD);
    let msg = vec![
        Span::raw("Press "),
        Span::styled("Esc", bold),
        Span::raw(" to exit, "),
        Span::styled("Enter", bold),
        Span::raw(" to "),
        Span::raw(match app.state {
            RpsState::BeforeRoom => "join a room with that id (u64).",
            RpsState::InRoom => "play that thing.",
            RpsState::Played => "send confirm.",
            RpsState::Confirmed => "continue.",
        }),
        Span::raw(if app.user_tried_to_change_state_already {
            "  loading"
        } else {
            ""
        }),
    ];
    let mut text = Text::from(Line::from(msg));
    text.push_line(Line::from(vec![
        Span::raw("Room: "),
        Span::styled(
            app.room
                .as_ref()
                .map(|room| format!("{:05}", room.id))
                .unwrap_or_else(|| "?????".to_string()),
            bold,
        ),
        Span::raw(" User: "),
        Span::styled(app.user.to_string(), bold),
    ]));
    let help_message = Paragraph::new(text);
    frame.render_widget(help_message, chunks[0]);

    const ACTIVE_COLOUR: Color = Color::Yellow;
    if app.text_input_allowed() {
        let width = chunks[0].width.max(3) - 3; // keep 2 for borders and 1 for cursor

        let scroll = app.input.visual_scroll(width as usize);

        let input = if app.hide_inputs {
            Paragraph::new(app.input.value().chars().map(|_| '*').collect::<String>())
        } else {
            Paragraph::new(app.input.value())
        }
        .style(if app.user_tried_to_change_state_already {
            Style::default()
        } else {
            Style::default().fg(ACTIVE_COLOUR)
        })
        .scroll((0, scroll as u16))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Input")
                .padding(Padding::left(1)),
        );

        frame.render_widget(input, chunks[1]);

        // Make the cursor visible and ask tui-rs to put it at the specified coordinates after rendering
        frame.set_cursor_position((
            // Put cursor past the end of the input text
            chunks[1].x + ((app.input.visual_cursor()).max(scroll) - scroll) as u16 + 1 + 1,
            // Move one line down, from the border to the input line
            chunks[1].y + 1,
        ));
        app.confirm_button = None; // TODO: maybe button to right of text input??
    } else {
        app.confirm_button = Some(chunks[1]);
        let style = Style::default().fg(ACTIVE_COLOUR);
        frame.render_widget(
            Paragraph::new("Confirm")
                .centered()
                .style(style)
                .block(Block::default().borders(Borders::ALL).style(style)),
            chunks[1],
        );
    }

    let users: Vec<Row> = app
        .room
        .as_ref()
        .iter()
        .flat_map(|room| room.users.iter().map(|u| (u, room.round.as_ref())))
        .map(|(u, round)| {
            let is_you = u.id == app.user;
            let is_active = round.is_some_and(|round| round.users.contains(&u.id));
            let flags = if is_you { "◂" } else { " " };
            use crate::common::message::UserState::*;
            let state = match u.state {
                InRoom => Text::raw(format!("{InRoom:?}")),
                Played(hash) => {
                    let mut text = Text::raw("⁇ ");
                    hash.get_span_iter().for_each(|s| text.push_span(s));
                    text.push_span(" (");
                    text.push_span(hash.get_algorithm());
                    text.push_span(")");
                    text
                }
                Confirmed(confirmed) => {
                    let mut text = Text::raw("");
                    text.push_span(format!("{:?} ", confirmed.get_data()));
                    confirmed
                        .as_hash()
                        .get_span_iter()
                        .for_each(|s| text.push_span(s));
                    text.push_span(" (");
                    text.push_span(confirmed.as_hash().get_algorithm());
                    text.push_span(")");
                    text
                }
            };
            Row::new([
                Text::styled(
                    format!(" {}", u.id),
                    Style::default().add_modifier(if is_active {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
                ),
                state,
                Text::raw(flags),
            ])
        })
        .collect();
    let table_constraints = [
        Constraint::Fill(1),
        Constraint::Fill(3),
        Constraint::Length(1),
    ];
    let messages = Table::new(users, table_constraints)
        .block(Block::default().borders(Borders::ALL).title("Users"));
    frame.render_widget(messages, chunks[2]);
}
