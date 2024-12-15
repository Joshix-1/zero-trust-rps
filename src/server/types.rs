use std::{collections::HashMap, hash::Hash, sync::Arc};

use async_std::{net::TcpStream, sync::Mutex};

use crate::common::message::{RoomId, Round, User};

type ArcMut<T> = Arc<Mutex<T>>;
pub(crate) type TcpStreams<K> = ArcMut<HashMap<K, TcpStream>>;
pub(crate) type Rooms<K> = ArcMut<HashMap<RoomId, RoomData<K>>>;

#[derive(Debug, Clone)]
pub struct RoomData<K: Hash> {
    pub users: HashMap<K, User>,
    // pub round: Option<Round>,
}

impl<K: Hash> Default for RoomData<K> {
    fn default() -> Self {
        RoomData {
            users: HashMap::new(),
            // round: None,
        }
    }
}
