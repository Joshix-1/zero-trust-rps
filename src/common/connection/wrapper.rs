use super::{Reader, Writer};

#[allow(unused)]
pub trait ConnectionWrapper: Reader + Writer + Send {
    /// TODO: use use<> https://github.com/rust-lang/rust/issues/130044
    fn get_writer(&self) -> impl Writer + Clone + 'static;
}
