use quinn::rustls::crypto::aws_lc_rs::default_provider;

pub mod bot;
pub mod channel;
pub mod connection;
pub mod do_moves;
pub mod simple_move;
pub mod state;
pub mod update;

pub fn init_crypto_provider() {
    default_provider()
        .install_default()
        .expect("Installing default provider should work!");
}
