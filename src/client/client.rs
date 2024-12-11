use std::io::Stdout;
use std::pin::pin;
use std::time::Duration;

use async_std::channel::unbounded;
use async_std::task::spawn;
use futures::pin_mut;
use ratatui::prelude::{Backend, CrosstermBackend};
use ratatui::Terminal;

use super::app::App;
use super::event::{Event, EventHandler};
use super::handlers::handle_key_events;
use super::tcp::{read_server_messages, send_messages};
use super::tui::Tui;
use crate::client::app::RpsState;
use crate::common::result::DynResult;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> DynResult<()> {
    let stream = super::init::initialize_connection(options).await?;

    let (cmsg_send, cmesg_recv) = unbounded();

    // Create an application.
    let mut app = pin!(App::new(cmsg_send.clone(), options));

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(std::io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(Duration::from_millis(250));

    let tcp_fut = futures::future::select(
        spawn(send_messages(stream.get_stream(), cmesg_recv)),
        spawn(read_server_messages(stream, events.get_sender(), cmsg_send)),
    );

    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    let main_loop_fut = async {
        let res = run_main_loop(&mut app, &mut tui).await;
        tui.exit()?;
        res
    };

    pin_mut!(main_loop_fut);

    let result = futures::future::select(main_loop_fut, tcp_fut).await;

    // Exit the user interface.
    // tui.exit()?;
    // TODO: SHOW CURSOR AGAIN LIKE tui.exit()
    Tui::<CrosstermBackend<Stdout>>::reset()?;

    use futures::future::Either::*;

    Ok(match result {
        Left((res, _)) => res?,
        Right((Left((res, _)), _)) => {
            eprintln!("Disconnected");
            res?
        }
        Right((Right((res, _)), _)) => {
            eprintln!("Disconnected");
            res?
        }
    })
}

#[inline]
async fn run_main_loop<B: Backend>(app: &mut App, tui: &mut Tui<B>) -> DynResult<()> {
    // Start the main loop.
    while app.running {
        // Render the user interface.
        tui.draw(app)?;
        // Handle events.
        match tui.events.next().await? {
            Event::Tick => app.tick(),
            Event::Key(key_event) => handle_key_events(key_event, app).await?,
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

    Ok(())
}
