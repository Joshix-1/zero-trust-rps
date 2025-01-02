mod bot;
mod options;
pub mod process;
#[expect(clippy::module_inception)]
mod server;
mod sockets;
mod types;
mod utils;

pub use options::ServerOptions;
pub use server::main as server_main;
