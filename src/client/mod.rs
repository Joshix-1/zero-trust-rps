mod app;
#[expect(clippy::module_inception)]
mod client;
mod event;
mod handlers;
mod init;
mod options;
mod tui;
mod ui;
mod ui_utils;

pub use client::main as client_main;
pub use options::ClientOptions;
