use crate::{
    client::app::RpsState,
    common::{
        b3::Blake3Hash,
        message::{ClientMessage, FixedStr20, Hash, HashWithData},
        result::DynResult,
        tcp::TcpWriterExt,
        utils::get_random_bytes,
    },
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
                use super::app::RpsState::*;
                match app.state {
                    BeforeRoom => {
                        app.tcp_stream
                            .write_message(ClientMessage::Join {
                                room_id: app.input.value().parse().unwrap_or(0),
                                user: app.user,
                            })
                            .await?;
                    }
                    InRoom => {
                        app.secret = get_random_bytes();

                        let input_bytes = app.input.value().as_bytes();
                        let mut arr = [0u8; 20];
                        for i in 0..20 {
                            if let Some(b) = input_bytes.get(i) {
                                arr[i] = *b;
                            }
                        }
                        app.curr_play = FixedStr20::new(arr)?;

                        let hash = app.curr_play.hash_keyed(&app.secret);

                        app.tcp_stream
                            .write_message(ClientMessage::Play {
                                value: Hash::B3sum(hash),
                            })
                            .await?;
                    }
                    Played => {
                        let hash = app.curr_play.hash_keyed(&app.secret);

                        app.tcp_stream
                            .write_message(ClientMessage::ConfirmPlay(HashWithData::B3sum {
                                hash,
                                key: app.secret,
                                data: app.curr_play,
                            }))
                            .await?;
                    }
                    Confirmed => app.state = RpsState::InRoom,
                }
                app.input.reset();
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
