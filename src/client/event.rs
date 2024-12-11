use std::{future::Future, time::Duration};

use async_std::{
    channel::{unbounded, Receiver, RecvError, Sender},
    stream::StreamExt,
};
use crossterm::event::{Event as CrosstermEvent, KeyEvent, MouseEvent};
use futures::FutureExt;
use uuid::Uuid;

use crate::common::message::{self, RoomId, UserMove};

/// Terminal events.
#[derive(Clone, Debug)]
pub enum Event {
    /// Terminal tick.
    Tick,
    /// Key press.
    Key(KeyEvent),
    /// Mouse click/scroll.
    #[expect(unused)]
    Mouse(MouseEvent),
    /// Terminal resize.
    #[expect(unused)]
    Resize(u16, u16),
    /// Message from the server
    ServerEvent(ServerEvent),
}

#[derive(Clone, Debug)]
pub enum ServerEvent {
    UserJoined { room_id: RoomId, user: Uuid },
    UserPlayed { value: message::Hash, user: Uuid },
    Result(Box<[UserMove]>),
}

/// Terminal event handler.
pub struct EventHandler {
    /// Event sender channel.
    sender: Sender<Event>,
    /// Event receiver channel.
    receiver: Receiver<Event>,
    /// Event handler thread.
    #[expect(unused)]
    handler: async_std::task::JoinHandle<()>,
}

impl EventHandler {
    /// Constructs a new instance of [`EventHandler`].
    pub fn new(tick_rate: Duration) -> Self {
        let (sender, receiver) = unbounded();
        let _sender = sender.clone();
        let handler = async_std::task::spawn(async move {
            let mut reader = crossterm::event::EventStream::new();
            let mut interval = async_std::stream::interval(tick_rate);

            loop {
                let mut crossterm_event = reader.next().fuse();
                let mut timer = interval.next().fuse();

                // _ = _sender.closed() => {
                //   break;
                // }
                futures::select! {
                  _ = timer => {
                    _sender.send(Event::Tick).await.unwrap();
                  },
                  evt = crossterm_event => {
                        if let Some(Ok(evt)) = evt {
                            match evt {
                                CrosstermEvent::Key(key) => {
                                    if key.kind == crossterm::event::KeyEventKind::Press {
                                    _sender.send(Event::Key(key)).await.unwrap();
                                    }
                                },
                                CrosstermEvent::Mouse(mouse) => {
                                    _sender.send(Event::Mouse(mouse)).await.unwrap();
                                },
                                CrosstermEvent::Resize(x, y) => {
                                    _sender.send(Event::Resize(x, y)).await.unwrap();
                                },
                                CrosstermEvent::FocusLost => {
                                },
                                CrosstermEvent::FocusGained => {
                                },
                                CrosstermEvent::Paste(_) => {
                                },
                            }
                        }
                  }
                };
            }
        });
        Self {
            sender,
            receiver,
            handler,
        }
    }

    pub fn next<'a>(&'a mut self) -> impl Future<Output = Result<Event, RecvError>> + 'a {
        self.receiver.recv()
    }

    pub fn get_sender(&self) -> Sender<Event> {
        self.sender.clone()
    }
}
