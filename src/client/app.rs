use std::{
    collections::HashMap,
    num::NonZeroU64,
    time::{Duration, Instant},
};

use async_std::channel::{SendError, Sender};
use ratatui::layout::Rect;
use tui_input::Input;
use uuid::Uuid;

use crate::common::{
    blake3::B3Key,
    message::{ClientMessage, FixedStr20, RoomState, UserState},
    result::DynResult,
    utils::get_random_bytes,
};

use super::ClientOptions;

#[derive(Debug, PartialEq, Eq)]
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

    pub state: RpsState,

    pub secret: B3Key,
    pub curr_play: FixedStr20,
    pub room: Option<RoomState>,
    pub cache: HashMap<Uuid, UserState>,

    pub last_server_message: Instant,
    pub expected_pong: Option<u8>,
    pub timeout: Option<NonZeroU64>,

    pub confirm_button: Option<Rect>,

    cmesg_send: Sender<ClientMessage>,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(cmesg_send: Sender<ClientMessage>, opts: &ClientOptions) -> Self {
        Self {
            running: true,
            user: Uuid::from_bytes(get_random_bytes()),
            input: Input::default(),
            state: RpsState::BeforeRoom,
            secret: get_random_bytes(),
            curr_play: FixedStr20::new([0; 20]).unwrap(),
            room: None,
            cmesg_send,
            hide_inputs: opts.hide_inputs,
            last_server_message: Instant::now(),
            expected_pong: None,
            timeout: opts.get_timeout(),
            cache: HashMap::new(),
            user_tried_to_change_state_already: false,
            confirm_button: None,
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
                })
                .await?;
            }
        }

        Ok(())
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub async fn request(&self, msg: ClientMessage) -> Result<(), SendError<ClientMessage>> {
        self.cmesg_send.send(msg).await
    }

    pub const fn text_input_allowed(&self) -> bool {
        match self.state {
            RpsState::BeforeRoom => true,
            RpsState::InRoom => true,
            RpsState::Played => false,
            RpsState::Confirmed => false,
        }
    }
}
