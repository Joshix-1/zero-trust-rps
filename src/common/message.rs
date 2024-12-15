use fixed_len_str::fixed_len_str;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    blake3::{B3Hash, B3Key, Blake3Hash},
    constants::CommitHash,
};

type Version = u32;
// INCREASE on BREAKING CHANGE
pub const PROTOCOL_VERSION: Version = 2;

pub type RoomId = u64;

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum Hash {
    B3sum(B3Hash),
}

impl AsRef<str> for Hash {
    fn as_ref(&self) -> &str {
        match self {
            Hash::B3sum(owned_hex_str) => owned_hex_str.as_ref(),
        }
    }
}

fixed_len_str!(20);

impl Blake3Hash for FixedStr20 {
    fn hash_keyed(&self, key: &B3Key) -> B3Hash {
        blake3::keyed_hash(key, self.trim_end_matches(|b| b == '\0').as_bytes()).into()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum HashWithData {
    B3sum {
        data: FixedStr20,
        hash: B3Hash,
        key: B3Key,
    },
}

impl HashWithData {
    pub fn verify(&self) -> Result<(), String> {
        match self {
            HashWithData::B3sum { hash, key, data } => {
                let real_hash = data.hash_keyed(key);

                if &real_hash != hash {
                    Err(format!("Verifying {hash} failed. Got {real_hash}"))
                } else {
                    Ok(())
                }
            }
        }
    }

    pub fn get_data(&self) -> &str {
        match self {
            HashWithData::B3sum {
                hash: _,
                key: _,
                data,
            } => data.as_ref().trim_end_matches(|p| p == '\0'),
        }
    }

    pub fn get_hash(&self) -> String {
        match self {
            HashWithData::B3sum {
                hash,
                key: _,
                data: _,
            } => format!("{hash}"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ClientMessage {
    Ping { c: u8 },
    Pong { s: u8 },
    Join { room_id: RoomId, user: Uuid },
    Play { value: Hash },
    ConfirmPlay(HashWithData),
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct UserMove {
    pub user: Uuid,
    pub data: HashWithData,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum UserState {
    InRoom,
    Played(Hash),
    Confirmed(HashWithData),
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct User {
    pub id: Uuid,
    pub state: UserState,
}

pub type RoundId = B3Hash;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Round {
    pub round_id: RoundId,
    pub users: Box<[Uuid]>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RoomState {
    pub id: RoomId,
    pub users: Box<[User]>,
    // pub round: Option<Round>,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ServerMessage {
    Hello(Version, String, CommitHash),
    Ping { s: u8 },
    Pong { c: u8 },
    RoomUpdate { new_state: RoomState },
    Error(String),
}
