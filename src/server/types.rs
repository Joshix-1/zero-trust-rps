use std::{collections::HashMap, sync::Arc};

use async_std::{net::TcpStream, sync::Mutex};
use uuid::Uuid;

use crate::common::message::RoomId;

type ArcMut<T> = Arc<Mutex<T>>;
pub(crate) type TcpStreams<K> = ArcMut<HashMap<K, TcpStream>>;
pub(crate) type Rooms<K> = ArcMut<HashMap<RoomId, HashMap<K, Uuid>>>;
