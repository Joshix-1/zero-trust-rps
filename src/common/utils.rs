use rand::RngCore;

pub fn get_random_bytes<const L: usize>() -> [u8; L] {
    let mut data = [0; L];
    rand::thread_rng().fill_bytes(&mut data);
    data
}
