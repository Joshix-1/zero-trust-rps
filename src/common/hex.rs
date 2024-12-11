use std::{
    fmt::{Debug, Display},
    str,
};

use serde::{de::Visitor, Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OwnedHexStr<const LEN: usize, const HLEN: usize> {
    hex_str: [u8; HLEN],
}

impl<const LEN: usize, const HLEN: usize> OwnedHexStr<LEN, HLEN> {
    const __76560: () = assert!(2 * LEN == HLEN);

    pub const fn from_bytes(value: [u8; LEN]) -> Self {
        let mut hex_str = [0; HLEN];

        let mut i = 0;

        loop {
            hex_str[i * 2] = match value[i] / 16 {
                i if i < 10 => '0' as u8 + i,
                i => 'a' as u8 - 10 + i,
            };
            hex_str[i * 2 + 1] = match value[i] % 16 {
                i if i < 10 => '0' as u8 + i,
                i => 'a' as u8 - 10 + i,
            };
            i += 1;
            if i == LEN {
                break;
            }
        }

        OwnedHexStr { hex_str }
    }

    pub const fn as_str(&self) -> &str {
        unsafe { str::from_utf8_unchecked(&self.hex_str) }
    }

    #[expect(dead_code)]
    const fn equals_to(self, string: &str) -> bool {
        if string.len() != HLEN {
            return false;
        }

        if !string.is_ascii() {
            return false;
        }

        let bytes = string.as_bytes();

        let mut i = 0;
        loop {
            if bytes[i] != self.hex_str[i] {
                break false;
            }

            i += 1;
            if i == LEN {
                break true;
            }
        }
    }
}

impl<I: Into<[u8; LEN]>, const LEN: usize, const HLEN: usize> From<I> for OwnedHexStr<LEN, HLEN> {
    fn from(value: I) -> Self {
        Self::from_bytes(value.into())
    }
}

const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([42, 233]).equals_to("2ae9"));
const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([0, 255]).equals_to("00ff"));
const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([10, 9]).equals_to("0a09"));
const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([16, 15]).equals_to("100f"));
const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([175, 154]).equals_to("affe"));
const _: () = assert!(OwnedHexStr::<2, 4>::from_bytes([222, 173]).equals_to("dead"));

impl<const LEN: usize, const HLEN: usize> AsRef<str> for OwnedHexStr<LEN, HLEN> {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<const LEN: usize, const HLEN: usize> Display for OwnedHexStr<LEN, HLEN> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.as_str(), fmt)
    }
}

impl<const LEN: usize, const HLEN: usize> Debug for OwnedHexStr<LEN, HLEN> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(self.as_str(), fmt)
    }
}

impl<const LEN: usize, const HLEN: usize> Serialize for OwnedHexStr<LEN, HLEN> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de, const LEN: usize, const HLEN: usize> Deserialize<'de> for OwnedHexStr<LEN, HLEN> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct VisitorImpl<const LEN: usize, const HLEN: usize>;
        impl<'de, const LEN: usize, const HLEN: usize> Visitor<'de> for VisitorImpl<LEN, HLEN> {
            type Value = OwnedHexStr<LEN, HLEN>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(formatter, "a string containing {} hex digits", HLEN)
            }

            fn visit_str<E>(self, val: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if val.len() != HLEN {
                    Err(E::custom(format!(
                        "Expected length {HLEN} got length {}",
                        val.len()
                    )))
                } else if !val.is_ascii() {
                    Err(E::custom("Expected ASCII string"))
                } else if let Some(ch) = val.chars().filter(|ch| !ch.is_ascii_hexdigit()).next() {
                    Err(E::custom(format!("Expected hex digit, got {ch:?}")))
                } else {
                    let mut hex_str = [0; HLEN];

                    for (i, b) in val.bytes().enumerate() {
                        hex_str[i] = b;
                    }

                    Ok(OwnedHexStr { hex_str })
                }
            }
        }
        deserializer.deserialize_string(VisitorImpl::<LEN, HLEN> {})
    }
}
