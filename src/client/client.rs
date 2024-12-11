use std::time::Duration;

use async_std::task::spawn;
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;
use reader::GetNextMessageError;

use super::app::App;
use super::event::{Event, EventHandler};
use super::handlers::handle_key_events;
use super::tcp::read_server_messages;
use super::tui::Tui;
use crate::client::app::RpsState;
use crate::common::tcp::*;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    let stream = super::init::initialize_connection(options).await?;

    // Create an application.
    let mut app = App::new(stream.get_stream());

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(std::io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(Duration::from_millis(250));

    let server_msg = spawn(read_server_messages(stream, events.get_sender()));

    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    // Start the main loop.
    while app.running {
        // Render the user interface.
        tui.draw(&mut app)?;
        // Handle events.
        match tui.events.next().await? {
            Event::Tick => app.tick(),
            Event::Key(key_event) => handle_key_events(key_event, &mut app).await?,
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            Event::ServerEvent(evt) => {
                use super::event::ServerEvent::*;
                match evt {
                    UserJoined { room_id, user } if user == app.user => {
                        app.room = Some(room_id);
                        if app.state == RpsState::BeforeRoom {
                            app.state = RpsState::InRoom;
                        }
                        app.messages.push(format!("You joined room {room_id}"));
                    }
                    UserPlayed { value, user } if user == app.user => {
                        if app.state == RpsState::InRoom {
                            app.state = RpsState::Played;
                        }
                        app.messages.push(format!("You played: {:?}", value));
                    }
                    Result(moves) => {
                        for m in moves {
                            if m.user == app.user {
                                if app.state == RpsState::Played {
                                    app.state = RpsState::Confirmed;
                                }
                                app.messages
                                    .push(format!("You played {}", m.data.get_data()));
                            } else if let Err(err) = m.data.verify() {
                                app.messages.push(format!(
                                    "{} cheated (tried to play {}): {err:?}",
                                    m.data.get_data(),
                                    m.user
                                ));
                            } else {
                                app.messages.push(format!(
                                    "{}: {} ({})",
                                    m.user,
                                    m.data.get_data(),
                                    m.data.get_hash()
                                ))
                            }
                        }
                    }
                    _ => app.messages.push(format!("{evt:?}")),
                }
            }
        }
    }
    // Exit the user interface.
    tui.exit()?;

    server_msg.await?;

    Ok(())
}
