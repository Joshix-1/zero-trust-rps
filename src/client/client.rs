use std::io::Stdout;
use std::pin::pin;
use std::time::{Duration, Instant};

use async_std::channel::unbounded;
use async_std::task::{spawn, spawn_local};
use futures::pin_mut;
use quinn::VarInt;
use ratatui::prelude::{Backend, CrosstermBackend};
use ratatui::Terminal;

use super::app::App;
use super::connection::{read_server_messages, send_messages};
use super::event::{Event, EventHandler};
use super::handlers::handle_key_events;
use super::tui::Tui;
use crate::client::app::RpsState;
use crate::common::result::DynResult;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> DynResult<()> {
    let (connection, writer, reader) = super::init::initialize_connection(
        options.domain.as_str(),
        options.fetch_socket_addr().await?,
    )
    .await?;

    let (cmsg_send, cmesg_recv) = unbounded();

    // Create an application.
    let mut app = pin!(App::new(cmsg_send, options));

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(std::io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(Duration::from_millis(250));

    let conn_fut = {
        let events_sender = events.get_sender();

        futures::future::select(
            spawn(async move { spawn_local(send_messages(writer, cmesg_recv)).await }),
            spawn(async move { spawn_local(read_server_messages(reader, events_sender)).await }),
        )
    };

    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    let main_loop_fut = async {
        let res = run_main_loop(&mut app, &mut tui).await;
        tui.exit()?;
        res
    };

    pin_mut!(main_loop_fut);

    let result = futures::future::select(main_loop_fut, conn_fut).await;

    // Exit the user interface.
    // tui.exit()?;
    // TODO: SHOW CURSOR AGAIN LIKE tui.exit()
    Tui::<CrosstermBackend<Stdout>>::reset()?;

    connection.close(VarInt::from_u32(1), b"Exiting");

    use futures::future::Either::*;

    let _: () = match result {
        Left((res, _)) => res?,
        Right((Left((res, _)), _)) => {
            eprintln!("Disconnected");
            res?
        }
        Right((Right((res, _)), _)) => {
            eprintln!("Disconnected");
            res?
        }
    };
    Ok(())
}

#[inline]
async fn run_main_loop<B: Backend>(app: &mut App, tui: &mut Tui<B>) -> DynResult<()> {
    // eprintln!("MAIN: {:?}", std::thread::current());

    // Start the main loop.
    while app.running {
        // Render the user interface.
        tui.draw(app)?;
        // Handle events.
        match tui.events.next().await? {
            Event::Tick => app.tick().await?,
            Event::Key(key_event) => handle_key_events(key_event, app).await?,
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            Event::ServerEvent(evt) => {
                app.last_server_message = Instant::now();
                use super::event::ServerEvent::*;
                match evt {
                    RoomUpdate { new_state } => {
                        if let Some(old_state) = &app.room {
                            // TODO: calculate diff and stuff
                            // TODO: Store states of users in HashMap to verify!
                            assert_eq!(new_state.id, old_state.id);
                        }
                        if let Some(ref round) = new_state.round {
                            round.validate()?;
                        }
                        let us = new_state
                            .users
                            .iter()
                            .find(|user| user.id == app.user)
                            .ok_or("we should be in the room we get updates from")?;

                        use crate::common::message::UserState::*;
                        match us.state {
                            InRoom => app.state = RpsState::InRoom,
                            Played(_) => app.state = RpsState::Played,
                            Confirmed(_) => app.state = RpsState::Confirmed,
                        };

                        app.room = Some(new_state);
                    }
                    Pong { c } => assert_eq!(app.expected_pong.take(), Some(c)),
                }
            }
        }
    }

    Ok(())
}
