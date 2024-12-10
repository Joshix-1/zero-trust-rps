use std::{pin::pin, time::Duration};

use async_std::{
    channel::{unbounded, Receiver, Sender},
    stream::StreamExt,
};
use crossterm::event::{Event as CrosstermEvent, KeyEvent, MouseEvent};
use futures::FutureExt;
use uuid::Uuid;

use crate::common::{
    message::{self, ClientMessage, RoomId, ServerMessage, UserMove},
    result::DynResult,
    tcp::*,
};

/// Terminal events.
#[derive(Clone, Debug)]
pub enum Event {
    /// Terminal tick.
    Tick,
    /// Key press.
    Key(KeyEvent),
    /// Mouse click/scroll.
    Mouse(MouseEvent),
    /// Terminal resize.
    Resize(u16, u16),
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
    handler: async_std::task::JoinHandle<()>,
}

impl EventHandler {
    /// Constructs a new instance of [`EventHandler`].
    pub fn new(p_tcp_stream: TcpWrapper, tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (sender, receiver) = unbounded();
        let _sender = sender.clone();
        let handler = async_std::task::spawn(async move {
            let mut reader = crossterm::event::EventStream::new();
            let mut interval = async_std::stream::interval(tick_rate);
            let mut tcp_writer = p_tcp_stream.get_stream();
            let mut tcp_stream = pin!(p_tcp_stream);
            loop {
                let mut crossterm_event = reader.next().fuse();
                let mut tcp_event = pin!(tcp_stream.get_next_message::<ServerMessage>().fuse());
                let mut timer = interval.next().fuse();

                // _ = _sender.closed() => {
                //   break;
                // }
                futures::select! {
                  _ = timer => {
                    _sender.send(Event::Tick).await.unwrap();
                  },
                  msg = tcp_event => {
                      if let Ok(Some(msg)) = msg {
                          match msg {
                              ServerMessage::Hello(_, _) => panic!("unexpected hello"),
                              ServerMessage::Ping { s } => tcp_writer.write_message(ClientMessage::Pong { s }).await.unwrap(),
                              ServerMessage::Pong { c: _ }  => panic!("unexpected pong"),
                              ServerMessage::UserJoined { room_id, user } => _sender.send(Event::ServerEvent(ServerEvent::UserJoined {room_id, user })).await.unwrap(),
                              ServerMessage::UserPlayed { value, user } => _sender.send(Event::ServerEvent(ServerEvent::UserPlayed {value, user })).await.unwrap(),
                              ServerMessage::Result(moves) => _sender.send(Event::ServerEvent(ServerEvent::Result(moves))).await.unwrap(),
                          }
                      }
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

    /// Receive the next event from the handler thread.
    ///
    /// This function will always block the current thread if
    /// there is no data available and it's possible for more data to be sent.
    pub async fn next(&mut self) -> DynResult<Event> {
        Ok(self.receiver.recv().await?)
    }
}
