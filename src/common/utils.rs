use rand::RngCore;

pub fn get_random_bytes<const L: usize>() -> [u8; L] {
    let mut data = [0; L];
    rand::thread_rng().fill_bytes(&mut data);
    data
}

pub const fn strings_equal(a: &str, b: &str) -> bool {
    bytes_equal(a.as_bytes(), b.as_bytes())
}

pub const fn bytes_equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    loop {
        if a[i] != b[i] {
            break false;
        }
        i += 1;
        if i == a.len() {
            break true;
        }
    }
}
