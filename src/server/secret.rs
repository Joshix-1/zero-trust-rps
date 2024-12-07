use std::sync::LazyLock;

use rand::RngCore;

pub static RANDOM_SECRET: LazyLock<Box<[u8; 32]>> = LazyLock::new(|| {
    let mut value = Box::new([0; 32]);

    rand::thread_rng().fill_bytes(value.as_mut());

    value
});
