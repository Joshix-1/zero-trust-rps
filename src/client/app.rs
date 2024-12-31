use std::{
    num::NonZeroU64,
    time::{Duration, Instant},
};

use ratatui::layout::Rect;
use tokio::sync::mpsc::{error::SendError, UnboundedSender};
use tui_input::Input;

use crate::common::{
    client::state::{ClientStateView, RpsState},
    message::{ClientMessage, RpsData, UserState},
    result::DynResult,
};

use super::ClientOptions;

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,

    pub hide_inputs: bool,
    pub input: Input,
    pub user_tried_to_change_state_already: bool,
    pub submit_error: Option<String>,
    pub pop_up: Option<Rect>,

    pub curr_play: RpsData,
    pub client_state: ClientStateView,

    pub timeout: Option<NonZeroU64>,
    pub expected_pong: Option<u8>,

    pub confirm_button: Option<Rect>,

    cmesg_send: UnboundedSender<ClientMessage>,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(cmesg_send: UnboundedSender<ClientMessage>, opts: &ClientOptions) -> Self {
        Self {
            running: true,
            cmesg_send,
            user_tried_to_change_state_already: false,
            hide_inputs: opts.hide_inputs,
            timeout: opts.get_timeout(),
            confirm_button: None,
            submit_error: None,
            pop_up: None,
            input: Default::default(),
            client_state: Default::default(),
            expected_pong: None,
            curr_play: RpsData::new([0; 20]).unwrap(),
        }
    }

    /// Handles the tick event of the terminal.
    pub async fn tick(&mut self) -> DynResult<()> {
        if let Some(timeout) = self.timeout {
            let since_last_server_msg =
                Instant::now().duration_since(self.client_state.last_server_message);
            if since_last_server_msg > Duration::from_secs(timeout.into()) {
                // TODO: maybe show that you are offline
                Err(format!("No server message for the last {timeout} secs."))?;
            } else if self.expected_pong.is_none()
                && since_last_server_msg > Duration::from_secs(timeout.get() / 2)
            {
                self.expected_pong = Some(rand::random());
                self.request(ClientMessage::Ping {
                    c: self.expected_pong.unwrap(),
                })?;
            }
        }

        Ok(())
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn request(&self, msg: ClientMessage) -> Result<(), Box<SendError<ClientMessage>>> {
        Ok(self.cmesg_send.send(msg)?)
    }

    pub fn text_input_allowed(&self) -> bool {
        match self.client_state.state {
            RpsState::BeforeRoom => true,
            RpsState::InRoom => true,
            RpsState::Played => false,
            RpsState::Confirmed => false,
        }
    }

    pub fn close_err_pop_up(&mut self) {
        self.pop_up = None;
        self.submit_error = None;
    }

    pub fn input_max_length(&self) -> u16 {
        const MAX_U64_LEN: u16 = u64::MAX.ilog10() as u16 + 1;
        const MAX_DATA_LEN: u16 = RpsData::LEN as u16;

        match self.client_state.state {
            RpsState::BeforeRoom => MAX_U64_LEN,
            RpsState::InRoom => MAX_DATA_LEN,
            RpsState::Played => 0,
            RpsState::Confirmed => 0,
        }
    }

    pub fn is_waiting_for_others(&self) -> bool {
        if let Some(room) = self.client_state.room.as_ref() {
            if let Some(round) = room.round.as_ref() {
                if !round.users.contains(&self.client_state.user) {
                    // user not in round
                    true
                } else {
                    let own_state = self.client_state.state;

                    for user in &round.users {
                        if *user == self.client_state.user {
                            continue;
                        }
                        if let Some(state) = self.client_state.cache.get(user) {
                            let rps_state = match state {
                                UserState::InRoom => RpsState::InRoom,
                                UserState::Played(_) => RpsState::Played,
                                UserState::Confirmed(_) => RpsState::Confirmed,
                            };
                            let is_waiting = match own_state {
                                RpsState::BeforeRoom => false,
                                RpsState::InRoom => rps_state == RpsState::Confirmed,
                                RpsState::Played => rps_state == RpsState::InRoom,
                                RpsState::Confirmed => rps_state == RpsState::Played,
                            };
                            if is_waiting {
                                return true;
                            }
                        }
                    }

                    false
                }
            } else {
                false
            }
        } else {
            false
        }
    }
}
