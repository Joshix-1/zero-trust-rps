use std::{collections::HashMap, sync::Arc};

use async_std::sync::Mutex;
use general_pub_sub::{Client, PubSub};
use uuid::Uuid;

use crate::common::message::{HashWithData, RoomId};

pub(super) type Rooms = Arc<Mutex<HashMap<RoomId, HashMap<Uuid, RoomUserState>>>>;

#[derive(Clone)]
pub(super) enum RoomUserState {
    Exists,
    Moved(crate::common::message::Hash),
    Confirmed(HashWithData),
}

#[derive(Clone, Copy)]
pub(super) struct Message {
    room: RoomId,
    user: Uuid,
    // state: RoomUserState,
}

#[derive(Clone)]
struct User {
    id: Uuid,
}

pub(crate) struct PSClient {
    id: Uuid,
}

impl Client<Uuid, Message> for PSClient {
    fn get_id(&self) -> Uuid {
        self.id
    }

    fn send(&mut self, message: &general_pub_sub::Message<Message>) {
        todo!()
    }
}

pub(super) fn create_pub_sub() -> PubSub<'static, PSClient, Uuid, Message> {
    PubSub::new()
}
