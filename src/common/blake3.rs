use super::hex::OwnedHexStr;

pub type B3Key = [u8; blake3::KEY_LEN];
const _: () = assert!(blake3::KEY_LEN == 32);

pub type B3Hash = OwnedHexStr<{ blake3::OUT_LEN }, { blake3::OUT_LEN * 2 }>;

pub trait Blake3Hash {
    fn hash_keyed(&self, key: &B3Key) -> B3Hash;
}
