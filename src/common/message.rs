use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type RoomId = [u8; 4];

#[derive(Serialize, Deserialize, Debug)]
pub enum Hash {
    B3sum([u8; 32]),
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ClientMessage {
    Ping {
        c: u8,
    },
    Pong {
        s: u8,
    },
    Join {
        room_id: RoomId,
        user: Uuid,
        password: Uuid,
    },
    Play {
        value: Hash,
    },
    ConfirmPlay {
        value: Hash,
        raw_data: String,
    },
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UserMove {
    value: Hash,
    raw_data: String,
    user: Uuid,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ServerMessage {
    Ping { s: u8 },
    Pong { c: u8 },
    UserJoined { room_id: RoomId, user: Uuid },
    UserPlayed { value: Hash, user: Uuid },
    Result(Box<[UserMove]>),
}
