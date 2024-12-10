use blake3::Hash;

use super::message::B3Key;

pub trait Blake3Hash {
    fn hash_keyed(&self, key: &B3Key) -> Hash;
}
