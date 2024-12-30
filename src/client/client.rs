use std::collections::HashSet;
use std::io::{stderr, IsTerminal as _, Stdout};
use std::pin::pin;
use std::time::{Duration, Instant};

use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use futures::pin_mut;
use quinn::VarInt;
use ratatui::layout::Position;
use ratatui::prelude::{Backend, CrosstermBackend};
use ratatui::Terminal;
use tokio::sync::mpsc::unbounded_channel;

use super::app::App;
use super::event::{Event, EventHandler};
use super::handlers::{handle_confirm_action, handle_key_events};
use super::tui::Tui;
use crate::common::client::connection::{read_server_messages, send_messages};
use crate::common::client::state::RpsState;
use crate::common::logging::configure_logging;
use crate::common::message::UserState;
use crate::common::result::DynResult;

use super::ClientOptions;

pub async fn main(module: &'static str, options: &ClientOptions) -> DynResult<()> {
    if !stderr().is_terminal() {
        configure_logging(module)?;
    } else {
        // TODO: log to file per default??
        eprintln!("Redirect stderr to a file to activate logging.");
    }

    let (connection, writer, reader) = super::init::initialize_connection(options).await?;

    let (cmsg_send, cmesg_recv) = unbounded_channel();

    // Create an application.
    let mut app = pin!(App::new(cmsg_send, options));

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(std::io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(Duration::from_millis(250));

    let conn_fut = {
        let events_sender = events.get_sender();

        futures::future::select(
            tokio::spawn(send_messages(writer, cmesg_recv)),
            tokio::spawn(read_server_messages(reader, events_sender)),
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
            println!("Disconnected");
            log::info!("Disconnected");
            res??
        }
        Right((Right((res, _)), _)) => {
            println!("Disconnected");
            log::info!("Disconnected");
            res??
        }
    };
    Ok(())
}

#[inline]
async fn run_main_loop<B: Backend>(app: &mut App, tui: &mut Tui<B>) -> DynResult<()> {
    log::debug!("run_main_loop on thread {:?}", std::thread::current().id());

    // Start the main loop.
    while app.running {
        // Render the user interface.
        tui.draw(app)?;
        // Handle events.
        match tui.events.next().await.ok_or("Events channel closed")? {
            Event::Tick => app.tick().await?,
            Event::Key(key_event) => handle_key_events(key_event, app).await?,
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Up(MouseButton::Left),
                column: c,
                row: r,
                modifiers: KeyModifiers::NONE,
            }) => {
                if let Some(button) = app.confirm_button {
                    if button.contains(Position::new(c, r)) {
                        handle_confirm_action(app).await?;
                    }
                }
                if let Some(pop_up) = app.pop_up {
                    if !pop_up.contains(Position::new(c, r)) {
                        app.close_err_pop_up();
                    }
                }
            }
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            Event::ServerEvent(evt) => {
                app.client_state.last_server_message = Instant::now();
                use super::event::ServerEvent::*;
                match evt {
                    RoomUpdate { new_state } => {
                        if let Some(old_state) = &app.client_state.room {
                            assert_eq!(new_state.id, old_state.id);
                        }
                        // TODO: validate the same state changes in the server
                        let mut old_cache_keys = app
                            .client_state
                            .cache
                            .keys()
                            .copied()
                            .collect::<HashSet<_>>();
                        for user in &new_state.users {
                            old_cache_keys.remove(&user.id);
                            // TODO: Do not exit client on error!
                            let id = user.id;
                            match app.client_state.cache.get(&user.id) {
                                None => match user.state {
                                    InRoom => {
                                        app.client_state.cache.insert(user.id, InRoom);
                                    }
                                    state => {
                                        if app.client_state.room.is_some() {  // isn't first room update
                                            Err(format!("user {id} joined game in state {state:?}"))?
                                        } else {
                                            app.client_state.cache.insert(user.id, state); // cache as it's the first room update
                                        }
                                    }
                                },
                                Some(InRoom) => match user.state {
                                    InRoom => (),
                                    Played(hash) => {
                                        app.client_state.cache.insert(user.id, Played(hash));
                                    }
                                    Confirmed(_) => {
                                        Err(format!("user {id} confirmed without playing before"))?
                                    }
                                },
                                Some(Played(hash)) => match user.state {
                                    InRoom => {
                                        if new_state.round.is_some() {
                                            Err(format!(
                                                "user {id} switched to state InRoom without confirming {hash:?}"
                                            ))?
                                        } else {
                                            // TODO: improve behaviour, is a bit weird
                                            // Can be ok, other user in round probably left
                                            app.client_state.cache.insert(user.id, InRoom);
                                        }
                                    },
                                    Played(new_hash) => {
                                        if *hash != new_hash {
                                            Err(format!(
                                                "user {id} changed hash from {hash:?} to {new_hash:?} without confirming"
                                            ))?
                                        }
                                    },
                                    Confirmed(hash_with_data) => {
                                        if hash_with_data.as_hash() != *hash {
                                            Err(format!(
                                                "user {id} did not confirm {hash:?}, instead played: {hash_with_data:?}"
                                            ))?
                                        }
                                        app.client_state.cache.insert(user.id, Confirmed(hash_with_data));
                                        hash_with_data.verify(
                                            new_state.round.as_ref().ok_or_else(
                                                || format!("No current round while {id} confirmed")
                                            )?
                                        )?
                                    },
                                },
                                Some(Confirmed(hash_with_data)) => {
                                    match user.state {
                                        InRoom => {
                                            app.client_state.cache.insert(user.id, InRoom);
                                        },
                                        Played(hash) => Err(format!(
                                            "user {id} played {hash:?} directly after confirming without being in room before"
                                        ))?,
                                        Confirmed(new_hash_with_data) => {
                                            if *hash_with_data != new_hash_with_data {
                                                Err(format!(
                                                    "user {id} changed confirmation from {hash_with_data:?} to {new_hash_with_data:?}"
                                                ))?
                                            }
                                        },
                                    }
                                },
                            }
                        }
                        for key in old_cache_keys {
                            app.client_state.cache.remove(&key);
                        }
                        if let Some(ref round) = new_state.round {
                            round.validate()?;
                        }

                        let moves = new_state
                            .users
                            .iter()
                            .filter_map(|user| {
                                Some((
                                    user.id,
                                    match user.state {
                                        UserState::Confirmed(data) => data,
                                        _ => None?,
                                    },
                                ))
                            })
                            .collect::<Box<[_]>>();

                        if let Some(room) = app.client_state.room.as_ref() {
                            if let Some(round) = room.round.as_ref() {
                                if round.users.len() == moves.len()
                                    && app
                                        .client_state
                                        .old_plays
                                        .last()
                                        .is_none_or(|last| *last != moves)
                                {
                                    app.client_state.old_plays.push(moves);
                                }
                            }
                        }

                        let us = new_state
                            .users
                            .iter()
                            .find(|user| user.id == app.client_state.user)
                            .ok_or("we should be in the room we get updates from")?;

                        use crate::common::message::UserState::*;
                        let new_rps_state = match us.state {
                            InRoom => RpsState::InRoom,
                            Played(_) => RpsState::Played,
                            Confirmed(data) => {
                                assert_eq!(
                                    data.get_data(),
                                    app.client_state.curr_play.trim_end_matches('\0')
                                );
                                RpsState::Confirmed
                            }
                        };
                        if app.client_state.state != new_rps_state {
                            app.user_tried_to_change_state_already = false;
                            app.client_state.state = new_rps_state;
                        }

                        app.client_state.room = Some(new_state);
                    }
                    Pong { c } => assert_eq!(app.client_state.expected_pong.take(), Some(c)),
                }
            }
        }
    }

    Ok(())
}
