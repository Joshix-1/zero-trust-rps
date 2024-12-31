use std::{collections::HashMap, time::Instant};

use uuid::Uuid;

use crate::common::{
    blake3::B3Key,
    message::{HashWithData, RoomState, RpsData, UserState},
    utils::get_random_bytes,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum RpsState {
    BeforeRoom,
    InRoom,
    Played,
    Confirmed,
}

#[derive(Debug, Clone)]
pub struct ClientState {
    pub user: Uuid,
    pub state: RpsState,

    pub secret: B3Key,
    pub curr_play: RpsData,
    pub room: Option<RoomState>,
    pub cache: HashMap<Uuid, UserState>,

    pub old_plays: Vec<Box<[(Uuid, HashWithData)]>>,
    pub last_server_message: Instant,
}

impl Default for ClientState {
    fn default() -> Self {
        ClientState {
            state: RpsState::BeforeRoom,
            secret: get_random_bytes(),
            curr_play: RpsData::new([0; 20]).unwrap(),
            room: None,
            cache: HashMap::new(),
            old_plays: vec![],
            user: Uuid::from_bytes(get_random_bytes()),
            last_server_message: Instant::now(),
        }
    }
}
