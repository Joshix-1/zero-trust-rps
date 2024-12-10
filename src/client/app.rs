use async_std::net::TcpStream;
use tui_input::Input;
use uuid::Uuid;

use crate::common::{
    message::{B3Key, FixedStr20, RoomId},
    utils::get_random_bytes,
};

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
    pub tcp_stream: TcpStream,

    pub state: RpsState,

    pub secret: B3Key,
    pub curr_play: FixedStr20,
    pub room: Option<RoomId>,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(tcp_stream: TcpStream) -> Self {
        Self {
            running: true,
            user: Uuid::from_bytes(get_random_bytes()),
            messages: vec![],
            input: Input::default(),
            input_mode: InputMode::Editing,
            tcp_stream,
            state: RpsState::BeforeRoom,
            secret: get_random_bytes(),
            curr_play: FixedStr20::new([0; 20]).unwrap(),
            room: None,
        }
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}
