use blake3::Hash as B3Hash;
use clap::crate_version;
use fixed_len_str::fixed_len_str;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::b3::Blake3Hash;

type Version = u32;
// INCREASE on BREAKING CHANGE
pub const PROTOCOL_VERSION: Version = 0;
#[allow(unused)]
pub const CRATE_VERSION: &'static str = concat!("v", crate_version!());

pub type RoomId = u64;

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum Hash {
    B3sum(B3Hash),
}

pub type B3Key = [u8; blake3::KEY_LEN];
const _: () = assert!(blake3::KEY_LEN == 32);

fixed_len_str!(20);

impl Blake3Hash for FixedStr20 {
    fn hash_keyed(&self, key: &B3Key) -> B3Hash {
        blake3::keyed_hash(key, self.trim_end_matches(|b| b == '\0').as_bytes())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum HashWithData {
    B3sum {
        hash: B3Hash,
        key: B3Key,
        data: FixedStr20,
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

    pub fn get_secret(&self) -> &[u8] {
        match self {
            HashWithData::B3sum {
                hash: _,
                key,
                data: _,
            } => key.as_slice(),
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

#[derive(Serialize, Deserialize, Debug)]
pub enum ServerMessage {
    Hello(Version, String),
    Ping { s: u8 },
    Pong { c: u8 },
    UserJoined { room_id: RoomId, user: Uuid },
    UserPlayed { value: Hash, user: Uuid },
    Result(Box<[UserMove]>),
}
