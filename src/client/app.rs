use async_std::channel::{SendError, Sender};
use tui_input::Input;
use uuid::Uuid;

use crate::common::{
    blake3::B3Key,
    message::{ClientMessage, FixedStr20, RoomId},
    utils::get_random_bytes,
};

use super::ClientOptions;

#[derive(Debug)]
pub enum InputMode {
    Normal,
    Editing,
}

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
    /// counter
    pub user: Uuid,
    pub messages: Vec<String>,

    pub input: Input,
    pub input_mode: InputMode,
    pub hide_inputs: bool,

    pub state: RpsState,

    pub secret: B3Key,
    pub curr_play: FixedStr20,
    pub room: Option<RoomId>,

    cmesg_send: Sender<ClientMessage>,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(cmesg_send: Sender<ClientMessage>, opts: &ClientOptions) -> Self {
        Self {
            running: true,
            user: Uuid::from_bytes(get_random_bytes()),
            messages: vec![],
            input: Input::default(),
            input_mode: InputMode::Editing,
            state: RpsState::BeforeRoom,
            secret: get_random_bytes(),
            curr_play: FixedStr20::new([0; 20]).unwrap(),
            room: None,
            cmesg_send,
            hide_inputs: opts.hide_inputs,
        }
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub async fn request(&self, msg: ClientMessage) -> Result<(), SendError<ClientMessage>> {
        self.cmesg_send.send(msg).await
    }
}
