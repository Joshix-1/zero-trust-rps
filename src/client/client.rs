use std::any::type_name;

use async_std::io::stdin;
use async_std::net::TcpStream;
use async_std::task::spawn;
use futures::future::try_join;
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;
use read_stdin::prompt_until_ok;
use reader::GetNextMessageError;
use uuid::Uuid;

use super::app::App;
use super::event::{Event, EventHandler};
use super::handlers::handle_key_events;
use super::tui::Tui;
use crate::common::message::{
    B3Key, ClientMessage, Hash, HashWithData, RoomId, ServerMessage, UserMove,
};
use crate::common::tcp::*;
use crate::common::utils::get_random_bytes;

use super::ClientOptions;

pub async fn main(options: &ClientOptions) -> Result<(), Box<dyn std::error::Error>> {
    let stream = super::init::initialize_connection(options).await?;

    let writer = stream.get_stream();

    // Create an application.
    let mut app = App::new();

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(std::io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(stream, 250);
    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    // Start the main loop.
    while app.running {
        // Render the user interface.
        tui.draw(&mut app)?;
        // Handle events.
        match tui.events.next().await? {
            Event::Tick => app.tick(),
            Event::Key(key_event) => handle_key_events(key_event, &mut app)?,
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            Event::ServerEvent(_) => {}
        }
    }

    // Exit the user interface.
    tui.exit()?;
    Ok(())
}

#[derive(thiserror::Error, Debug)]
enum Error {
    #[error("{}", .0)]
    Err(String),
    #[error("{:?}", .0)]
    GNME(#[from] GetNextMessageError),
    #[error("{:?}", .0)]
    IO(#[from] std::io::Error),
}

impl From<Box<dyn std::error::Error>> for Error {
    fn from(value: Box<dyn std::error::Error>) -> Self {
        Error::Err(format!("{value:?}"))
    }
}
