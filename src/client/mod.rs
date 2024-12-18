mod app;
#[expect(clippy::module_inception)]
mod client;
mod connection;
mod event;
mod handlers;
mod init;
mod options;
mod tui;
mod ui;

pub use client::main as client_main;
pub use options::ClientOptions;
