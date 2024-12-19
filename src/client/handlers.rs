use crate::common::{
    blake3::Blake3Hash,
    message::{ClientMessage, FixedStr20, Hash, HashWithData, Round},
    result::DynResult,
    utils::{get_random_bytes, hash_users},
};

use super::app::{App, InputMode};
use crossterm::event::{Event as CrosstermEvent, KeyCode, KeyEvent, KeyModifiers};
use tui_input::backend::crossterm::EventHandler;

/// Handles the key events and updates the state of [`App`].
pub async fn handle_key_events(key_event: KeyEvent, app: &mut App) -> DynResult<()> {
    match app.input_mode {
        InputMode::Normal => {
            match key_event.code {
                // Exit application on `ESC` or `q`
                KeyCode::Esc | KeyCode::Char('q') => {
                    app.quit();
                }
                // Exit application on `Ctrl-C`
                KeyCode::Char('c') | KeyCode::Char('C') => {
                    if key_event.modifiers == KeyModifiers::CONTROL {
                        app.quit();
                    }
                }
                KeyCode::Char('e') | KeyCode::Char('E') => {
                    app.input_mode = InputMode::Editing;
                }
                // Other handlers you could add here.
                _ => {}
            }
        }
        InputMode::Editing => match key_event.code {
            KeyCode::Enter => {
                if app.user_tried_to_change_state_already {
                    return Ok(());
                }
                app.user_tried_to_change_state_already = true;

                // TODO: ONLY ALLOW ACTION IF SERVER WILL ALLOW IT
                use super::app::RpsState::*;
                match app.state {
                    BeforeRoom => {
                        app.request(ClientMessage::Join {
                            room_id: app.input.value().parse().unwrap_or(0),
                            user: app.user,
                        })
                        .await?;
                        app.input.reset();
                    }
                    InRoom => {
                        app.secret = get_random_bytes();

                        let input_bytes = app.input.value().as_bytes();
                        let mut arr = [0u8; 20];
                        #[expect(clippy::needless_range_loop)]
                        for i in 0..20 {
                            if let Some(b) = input_bytes.get(i) {
                                arr[i] = *b;
                            }
                        }
                        app.curr_play = match FixedStr20::new(arr) {
                            Ok(string) => string,
                            Err(err) => {
                                #[expect(clippy::needless_range_loop)]
                                for i in err.valid_up_to()..20 {
                                    arr[i] = 0;
                                }
                                FixedStr20::new(arr)?
                            }
                        };

                        let room = app.room.as_ref().expect("state is InRoom");

                        let round = room.round.clone().unwrap_or_else(|| {
                            let users: Box<[_]> = room.users.iter().map(|u| u.id).collect();
                            Round {
                                round_id: hash_users(users.iter().copied()),
                                users,
                            }
                        });

                        let hash = app.curr_play.hash_keyed(&app.secret, &round);

                        app.request(ClientMessage::Play {
                            value: Hash::B3sum(hash),
                            round,
                        })
                        .await?;
                        app.input.reset();
                    }
                    Played => {
                        let hash = app.curr_play.hash_keyed(
                            &app.secret,
                            app.room
                                .as_ref()
                                .expect("room")
                                .round
                                .as_ref()
                                .expect("round"),
                        );

                        app.request(ClientMessage::ConfirmPlay(HashWithData::B3sum {
                            hash,
                            key: app.secret,
                            data: app.curr_play,
                        }))
                        .await?;
                    }
                    Confirmed => {
                        app.request(ClientMessage::RoundFinished {
                            round_id: app
                                .room
                                .as_ref()
                                .expect("room")
                                .round
                                .as_ref()
                                .expect("round")
                                .round_id,
                        })
                        .await?
                    }
                }
            }
            KeyCode::Esc => {
                app.input_mode = InputMode::Normal;
            }
            // Exit application on `Ctrl-C`
            KeyCode::Char('c') | KeyCode::Char('C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                app.quit();
            }
            _ => {
                app.input.handle_event(&CrosstermEvent::Key(key_event));
            }
        },
    };

    Ok(())
}
