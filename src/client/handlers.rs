use crate::{
    client::ui::MIN_ROOM_CODE_LEN,
    common::{
        blake3::Blake3Hash as _,
        message::{ClientMessage, Hash, HashWithData, Round, RpsData},
        result::DynResult,
        utils::{get_random_bytes, hash_users},
    },
};

use super::app::App;
use crossterm::event::{Event as CrosstermEvent, KeyCode, KeyEvent, KeyModifiers};
use tui_input::backend::crossterm::EventHandler;

/// Handles the key events and updates the state of [`App`].
pub async fn handle_key_events(key_event: KeyEvent, app: &mut App) -> DynResult<()> {
    match key_event.code {
        KeyCode::Enter => handle_confirm_action(app).await?,
        // Exit application on Esc
        KeyCode::Esc => {
            if app.pop_up.is_some() {
                app.close_err_pop_up();
            } else {
                app.quit();
            }
        }
        // Exit application on `Ctrl-C`
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit();
        }
        _ => {
            if app.text_input_allowed() {
                if let Some(state) = app.input.handle_event(&CrosstermEvent::Key(key_event)) {
                    // dismiss err if value changed
                    if state.value {
                        app.close_err_pop_up();
                    }
                }
            }
        }
    };

    Ok(())
}

pub async fn handle_confirm_action(app: &mut App) -> DynResult<()> {
    if app.user_tried_to_change_state_already || app.is_waiting_for_others() {
        return Ok(());
    }
    if app.submit_error.is_some() {
        app.close_err_pop_up();
        return Ok(());
    }

    app.submit_error = None;

    // TODO: ONLY ALLOW ACTION IF SERVER WILL ALLOW IT
    use crate::common::client::state::RpsState::*;
    match app.client_state.state {
        BeforeRoom => {
            if app.input.value().len() < MIN_ROOM_CODE_LEN {
                app.submit_error = Some(format!(
                    "The provided room code is too short, has to be at least {MIN_ROOM_CODE_LEN} long."
                ))
            } else {
                match app.input.value().parse() {
                    Ok(room_id) => {
                        app.request(ClientMessage::Join {
                            user: app.client_state.user,
                            room_id,
                        })?;
                        app.input.reset();
                    }
                    Err(err) => app.submit_error = Some(err.to_string()),
                }
            }
        }
        InRoom => {
            app.client_state.secret = get_random_bytes();
            let max_len = app.input_max_length() as usize;

            let input_bytes = app.input.value().as_bytes();

            if app.input.value().is_empty() {
                app.submit_error = Some("Cannot submit an empty string.".into())
            } else if input_bytes.len() > max_len {
                app.submit_error = Some(format!(
                    "The provided input is too long, it can be at most {max_len} bytes long."
                ))
            } else {
                let mut arr = [0u8; 20];
                arr[..input_bytes.len()].copy_from_slice(input_bytes);

                app.client_state.curr_play = RpsData::new(arr).expect(
                    "should never fail as input_bytes has to be valid utf8 and can't be longer than allowed",
                );

                let room = app.client_state.room.as_ref().expect("state is InRoom");

                let round = room.round.clone().unwrap_or_else(|| {
                    let users: Box<[_]> = room.users.iter().map(|u| u.id).collect();
                    Round {
                        round_id: hash_users(users.iter().copied()),
                        users,
                    }
                });

                let hash = app
                    .client_state
                    .curr_play
                    .hash_keyed(&app.client_state.secret, &round);

                app.request(ClientMessage::Play {
                    value: Hash::B3sum(hash),
                    round,
                })?;
                app.input.reset();
            }
        }
        Played => {
            let hash = app.client_state.curr_play.hash_keyed(
                &app.client_state.secret,
                app.client_state
                    .room
                    .as_ref()
                    .expect("room")
                    .round
                    .as_ref()
                    .expect("round"),
            );

            app.request(ClientMessage::ConfirmPlay(HashWithData::B3sum {
                hash,
                key: app.client_state.secret,
                data: app.client_state.curr_play,
            }))?;
        }
        Confirmed => app.request(ClientMessage::RoundFinished {
            round_id: app
                .client_state
                .room
                .as_ref()
                .expect("room")
                .round
                .as_ref()
                .expect("round")
                .round_id,
        })?,
    };

    if app.submit_error.is_none() {
        app.user_tried_to_change_state_already = true;
    }

    Ok(())
}
