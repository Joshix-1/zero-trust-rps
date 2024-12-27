use std::{
    collections::HashMap,
    num::NonZeroU64,
    time::{Duration, Instant},
};

use ratatui::layout::Rect;
use tokio::sync::mpsc::{error::SendError, UnboundedSender};
use tui_input::Input;
use uuid::Uuid;

use crate::common::{
    blake3::B3Key,
    message::{ClientMessage, HashWithData, RoomState, RpsData, UserState},
    result::DynResult,
    utils::get_random_bytes,
};

use super::ClientOptions;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum RpsState {
    BeforeRoom,
    InRoom,
    Played,
    Confirmed,
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,

    pub user: Uuid,

    pub input: Input,
    pub hide_inputs: bool,
    pub user_tried_to_change_state_already: bool,

    pub submit_error: Option<String>,
    pub pop_up: Option<Rect>,

    pub state: RpsState,

    pub secret: B3Key,
    pub curr_play: RpsData,
    pub room: Option<RoomState>,
    pub cache: HashMap<Uuid, UserState>,

    pub last_server_message: Instant,
    pub expected_pong: Option<u8>,
    pub timeout: Option<NonZeroU64>,

    pub confirm_button: Option<Rect>,

    cmesg_send: UnboundedSender<ClientMessage>,

    pub old_plays: Vec<Box<[(Uuid, HashWithData)]>>,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(cmesg_send: UnboundedSender<ClientMessage>, opts: &ClientOptions) -> Self {
        Self {
            running: true,
            user: Uuid::from_bytes(get_random_bytes()),
            input: Input::default(),
            state: RpsState::BeforeRoom,
            secret: get_random_bytes(),
            curr_play: RpsData::new([0; 20]).unwrap(),
            room: None,
            cmesg_send,
            hide_inputs: opts.hide_inputs,
            last_server_message: Instant::now(),
            expected_pong: None,
            timeout: opts.get_timeout(),
            cache: HashMap::new(),
            user_tried_to_change_state_already: false,
            confirm_button: None,
            submit_error: None,
            pop_up: None,
            old_plays: vec![],
        }
    }

    /// Handles the tick event of the terminal.
    pub async fn tick(&mut self) -> DynResult<()> {
        if let Some(timeout) = self.timeout {
            let since_last_server_msg = Instant::now().duration_since(self.last_server_message);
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

    pub const fn text_input_allowed(&self) -> bool {
        match self.state {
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

        match self.state {
            RpsState::BeforeRoom => MAX_U64_LEN,
            RpsState::InRoom => MAX_DATA_LEN,
            RpsState::Played => 0,
            RpsState::Confirmed => 0,
        }
    }

    pub fn is_waiting_for_others(&self) -> bool {
        if let Some(room) = self.room.as_ref() {
            if let Some(round) = room.round.as_ref() {
                if !round.users.contains(&self.user) {
                    // user not in round
                    true
                } else {
                    let own_state = self.state;

                    for user in &round.users {
                        if *user == self.user {
                            continue;
                        }
                        if let Some(state) = self.cache.get(user) {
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
