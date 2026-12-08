use core::{
    cmp::Ordering,
    fmt,
    fmt::{Debug, Formatter},
    hash::{Hash, Hasher},
    str::FromStr,
};

use sha2::{Digest, Sha256};
use thiserror::Error;

use super::crockford;

/// A Crockford Base32 encoded 13-character long [Publisher Id] derived from a Publisher.
///
///
/// [Publisher Id]: https://learn.microsoft.com/windows/apps/desktop/modernize/package-identity-overview#publisher-id
#[derive(Clone, Copy, Eq)]
#[repr(transparent)]
pub struct PublisherId([u8; Self::LENGTH]);

impl PublisherId {
    /// The constant length of a [Publisher Id].
    ///
    /// [Publisher Id]: PublisherId
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::PublisherId;
    /// assert_eq!(PublisherId::LENGTH, 13);
    /// ```
    pub const LENGTH: usize = 13;

    /// The minimum length of a publisher, in UTF-16 code units.
    ///
    /// This matches Windows' [`PACKAGE_PUBLISHER_MIN_LENGTH`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::PublisherId;
    /// assert_eq!(PublisherId::MIN_PUBLISHER_LENGTH, 3);
    /// ```
    ///
    /// [`PACKAGE_PUBLISHER_MIN_LENGTH`]: https://learn.microsoft.com/windows/win32/appxpkg/identity-constants
    pub const MIN_PUBLISHER_LENGTH: usize = 3;

    /// The maximum length of a publisher, in UTF-16 code units.
    ///
    /// This matches Windows' [`PACKAGE_PUBLISHER_MAX_LENGTH`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::PublisherId;
    /// assert_eq!(PublisherId::MAX_PUBLISHER_LENGTH, 8192);
    /// ```
    ///
    /// [`PACKAGE_PUBLISHER_MAX_LENGTH`]: https://learn.microsoft.com/windows/win32/appxpkg/identity-constants
    pub const MAX_PUBLISHER_LENGTH: usize = 8192;

    /// Creates a new [Publisher Id] by hashing a publisher, such as
    /// `CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US`.
    ///
    /// To use an existing Publisher Id, such as `8wekyb3d8bbwe`, parse it with [`str::parse`]
    /// instead.
    ///
    /// Like Windows, this only checks the publisher's length. It doesn't check that the publisher
    /// is a well-formed distinguished name.
    ///
    /// # Errors
    ///
    /// Returns a [`PublisherError`] if the publisher is shorter than
    /// [`MIN_PUBLISHER_LENGTH`](Self::MIN_PUBLISHER_LENGTH) or longer than
    /// [`MAX_PUBLISHER_LENGTH`](Self::MAX_PUBLISHER_LENGTH) UTF-16 code units.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PublisherError, PublisherId};
    /// # fn main() -> Result<(), PublisherError> {
    /// let publisher_id = PublisherId::from_publisher(
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// assert_eq!(publisher_id.as_str(), "8wekyb3d8bbwe");
    /// assert_eq!(
    ///     PublisherId::from_publisher("CN"),
    ///     Err(PublisherError::TooShort { length: 2 })
    /// );
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// [Publisher Id]: PublisherId
    pub fn from_publisher(publisher: &str) -> Result<Self, PublisherError> {
        // SHA-256 hash the UTF-16LE-encoded publisher. Update the hasher in place. Passing it by
        // value for every code unit, as `fold` or `chain_update` do, is around 5 times slower.
        let mut hasher = Sha256::new();

        // Count the code units while hashing, as a separate pass or an early return in the loop
        // would slow down every call
        let mut len = 0;
        for code_unit in publisher.encode_utf16() {
            len += 1;
            hasher.update(code_unit.to_le_bytes());
        }

        if len < Self::MIN_PUBLISHER_LENGTH {
            return Err(PublisherError::TooShort { length: len });
        }

        if len > Self::MAX_PUBLISHER_LENGTH {
            return Err(PublisherError::TooLong { length: len });
        }

        let publisher_sha_256 = hasher.finalize();

        // Crockford Base32 encode the first 8 bytes of the SHA-256 hash
        let crockford_encoded = crockford::encode_lower(publisher_sha_256[..8].try_into().unwrap());

        Ok(Self(crockford_encoded))
    }

    /// Extracts a string slice containing the entire Publisher Id.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PublisherError, PublisherId};
    /// # fn main() -> Result<(), PublisherError> {
    /// let publisher_id = PublisherId::from_publisher(
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// assert_eq!(publisher_id.as_str(), "8wekyb3d8bbwe");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> &str {
        // SAFETY: Every constructor ensures the inner bytes are ASCII (Crockford Base32 characters),
        // and ASCII is always valid UTF-8. The field is private and never mutated after construction.
        unsafe { str::from_utf8_unchecked(&self.0) }
    }

    /// Returns this `PublisherId`'s contents as a byte array.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PublisherError, PublisherId};
    /// # fn main() -> Result<(), PublisherError> {
    /// let publisher_id = PublisherId::from_publisher(
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// let bytes: &[u8; PublisherId::LENGTH] = publisher_id.as_bytes();
    /// assert_eq!(bytes, b"8wekyb3d8bbwe");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; Self::LENGTH] {
        &self.0
    }
}

impl AsRef<str> for PublisherId {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<[u8]> for PublisherId {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Debug for PublisherId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PublisherId").field(&self.as_str()).finish()
    }
}

impl fmt::Display for PublisherId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl PartialEq for PublisherId {
    /// Tests for `self` and `other` values to be equal, and is used by `==`.
    ///
    /// Publisher Id is compared case-insensitively.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{ParsePublisherIdError, PublisherId};
    /// # fn main() -> Result<(), ParsePublisherIdError> {
    /// let publisher_id_1 = "8wekyb3d8bbwe".parse::<PublisherId>()?;
    /// let publisher_id_2 = "8WEKYB3D8BBWE".parse::<PublisherId>()?;
    ///
    /// assert_eq!(publisher_id_1, publisher_id_2);
    /// # Ok(())
    /// # }
    /// ```
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl PartialOrd for PublisherId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PublisherId {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .iter()
            .map(u8::to_ascii_lowercase)
            .cmp(other.0.iter().map(u8::to_ascii_lowercase))
    }
}

impl Hash for PublisherId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.as_bytes() {
            state.write_u8(byte.to_ascii_lowercase());
        }
    }
}

/// The error returned when Windows doesn't allow a publisher, so a [`PublisherId`] can't be
/// created from it.
#[derive(Error, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PublisherError {
    /// The publisher is shorter than [`PublisherId::MIN_PUBLISHER_LENGTH`] UTF-16 code units.
    #[error(
        "publisher is too short, expected at least {} UTF-16 code units but found {length}",
        PublisherId::MIN_PUBLISHER_LENGTH
    )]
    TooShort {
        /// The length of the publisher, in UTF-16 code units.
        length: usize,
    },

    /// The publisher is longer than [`PublisherId::MAX_PUBLISHER_LENGTH`] UTF-16 code units.
    #[error(
        "publisher is too long, expected at most {} UTF-16 code units but found {length}",
        PublisherId::MAX_PUBLISHER_LENGTH
    )]
    TooLong {
        /// The length of the publisher, in UTF-16 code units.
        length: usize,
    },
}

/// The error returned when a string or byte array isn't a valid [`PublisherId`].
#[derive(Error, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ParsePublisherIdError {
    /// The Publisher Id isn't [`PublisherId::LENGTH`] bytes long.
    #[error(
        "invalid Publisher Id length, expected {} bytes but found {length}",
        PublisherId::LENGTH
    )]
    InvalidLength {
        /// The length of the Publisher Id, in bytes.
        length: usize,
    },

    /// The Publisher Id contains a byte that isn't allowed at its position.
    ///
    /// Every character must be Crockford Base32 (`0-9` and `A-Z` except `I`, `L`, `O` and `U`,
    /// case-insensitive). The last character only encodes 4 bits followed by a zero padding bit,
    /// so it must also be one of `0 2 4 6 8 A C E G J M P R T W Y`.
    #[error(
        "invalid character '{}' at index {index} in Publisher Id, only Crockford Base32 \
         characters (0-9 and A-Z except I, L, O and U) are allowed and the last must be one of \
         0, 2, 4, 6, 8, A, C, E, G, J, M, P, R, T, W or Y",
        .byte.escape_ascii()
    )]
    InvalidCharacter {
        /// The first invalid byte. It's a byte rather than a `char`, because
        /// [`PublisherId::try_from`] accepts bytes that may not be valid UTF-8.
        byte: u8,

        /// The index of the first invalid byte.
        index: usize,
    },
}

impl FromStr for PublisherId {
    type Err = ParsePublisherIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = <[u8; Self::LENGTH]>::try_from(s.as_bytes())
            .map_err(|_| ParsePublisherIdError::InvalidLength { length: s.len() })?;

        Self::try_from(bytes)
    }
}

impl TryFrom<[u8; 13]> for PublisherId {
    type Error = ParsePublisherIdError;

    fn try_from(value: [u8; 13]) -> Result<Self, Self::Error> {
        const CROCKFORD_OMITTED_CHARACTERS: &[u8; 4] = b"ilou";

        // A Publisher Id encodes 64 bits in 13 characters of 5 bits each, so the last character
        // holds the final 4 bits followed by a zero padding bit. Only characters with an even
        // value can therefore appear last.
        const CROCKFORD_EVEN_CHARACTERS: &[u8; 16] = b"02468acegjmprtwy";

        let [rest @ .., last] = &value;

        let invalid_index = rest
            .iter()
            .position(|byte| {
                !byte.is_ascii_alphanumeric()
                    || CROCKFORD_OMITTED_CHARACTERS.contains(&byte.to_ascii_lowercase())
            })
            .or_else(|| {
                (!CROCKFORD_EVEN_CHARACTERS.contains(&last.to_ascii_lowercase()))
                    .then_some(Self::LENGTH - 1)
            });

        if let Some(index) = invalid_index {
            return Err(ParsePublisherIdError::InvalidCharacter {
                byte: value[index],
                index,
            });
        }

        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::{String, ToString};

    use super::{ParsePublisherIdError, PublisherError, PublisherId};

    /// `"CN="` followed by `count` copies of `repeated`.
    fn common_name(repeated: &str, count: usize) -> String {
        alloc::format!("CN={}", repeated.repeat(count))
    }

    #[test]
    fn from_identity_publisher() {
        let publisher_id = PublisherId::from_publisher("Publisher Software").unwrap();
        assert_eq!(publisher_id.as_str(), "zj75k085cmj1a");
    }

    #[test]
    fn matches_windows() {
        // Each Publisher Id was returned by Windows' `PackageFamilyNameFromId` for its publisher
        let cases = [
            ("CN=, O=, L=, S=, C=", "26gmypax28ghe"),
            ("garbage", "84zt2b2yy5mtc"),
            ("CN=Test", "hz258y3tkez3a"),
            ("CN=Test,O=NoSpace", "47cd4xaddwvnt"),
            (" CN=Test", "rva5mqrkkg0b2"),
            ("CN=Test ", "vnytdz8ynqyam"),
            ("xyz", "kt0bd4j850zd0"),
            ("   ", "2bkd433cae3jj"),
            ("üüü", "84fkk5vvhstfa"),
            ("😀a", "n9y25z0evhaep"),
        ];

        for (publisher, expected) in cases {
            assert_eq!(
                PublisherId::from_publisher(publisher).unwrap().as_str(),
                expected,
                "{publisher:?}"
            );
        }
    }

    #[test]
    fn max_length_matches_windows() {
        // Each publisher is 8,191 or 8,192 UTF-16 code units long. "ü" is 1 code unit and "😀" is 2.
        let cases = [
            (common_name("a", 8188), "aky2g0s9xh2t4"),
            (common_name("a", 8189), "47w4pmngkzyfc"),
            (common_name("ü", 8189), "0ea2bsd4zykey"),
            (common_name("😀", 4094), "ps6dacmrfvwtc"),
        ];

        for (publisher, expected) in cases {
            assert_eq!(
                PublisherId::from_publisher(&publisher).unwrap().as_str(),
                expected
            );
        }
    }

    #[test]
    fn too_short_publisher() {
        // Length is counted in UTF-16 code units, so "😀" is 2 and "üü" is 2
        for (publisher, length) in [
            ("", 0),
            ("x", 1),
            ("xy", 2),
            ("  ", 2),
            ("😀", 2),
            ("üü", 2),
        ] {
            assert_eq!(
                PublisherId::from_publisher(publisher),
                Err(PublisherError::TooShort { length }),
                "{publisher:?}"
            );
        }
    }

    #[test]
    fn too_long_publisher() {
        // Each publisher is 8,193 UTF-16 code units long
        for publisher in [
            common_name("a", 8190),
            common_name("ü", 8190),
            common_name("😀", 4095),
        ] {
            assert_eq!(
                PublisherId::from_publisher(&publisher),
                Err(PublisherError::TooLong { length: 8193 })
            );
        }
    }

    #[test]
    fn from_different_identity_publishers() {
        assert_ne!(
            PublisherId::from_publisher("Publisher Software").unwrap(),
            PublisherId::from_publisher("Another Publisher").unwrap()
        );
    }

    #[test]
    fn from_str() {
        assert!("zj75k085cmj1a".parse::<PublisherId>().is_ok());
    }

    #[test]
    fn copy() {
        let publisher_id = PublisherId::from_publisher("Publisher Software").unwrap();
        let copy = publisher_id;

        assert_eq!(copy, publisher_id);
    }

    #[test]
    fn too_short() {
        assert_eq!(
            "1".repeat(3).parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidLength { length: 3 })
        );
    }

    #[test]
    fn too_long() {
        assert_eq!(
            "1".repeat(20).parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidLength { length: 20 })
        );
    }

    #[test]
    fn length_is_in_bytes() {
        // 13 characters, but 26 bytes
        assert_eq!(
            "ü".repeat(13).parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidLength { length: 26 })
        );
    }

    #[test]
    fn invalid_character() {
        assert_eq!(
            "zI75KO85cmL1U".parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidCharacter {
                byte: b'I',
                index: 1
            })
        );

        assert_eq!(
            r#"z?75%O/5\mL"U"#.parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidCharacter {
                byte: b'?',
                index: 1
            })
        );

        // "ü" is 2 bytes, so this is 13 bytes long. The error points to the first byte of "ü".
        assert_eq!(
            "zj75k0ü5cmj1".parse::<PublisherId>().err(),
            Some(ParsePublisherIdError::InvalidCharacter {
                byte: 0xc3,
                index: 6
            })
        );
    }

    #[test]
    fn try_from_invalid_characters() {
        for byte in [b'i', b'l', b'o', b'u', b'I', b'L', b'O', b'U', b'-', 0xFF] {
            let mut bytes = *b"zj75k085cmj1a";
            bytes[0] = byte;
            assert_eq!(
                PublisherId::try_from(bytes).err(),
                Some(ParsePublisherIdError::InvalidCharacter { byte, index: 0 }),
                "byte {byte:#04x} should be rejected"
            );
        }

        assert!(PublisherId::try_from(*b"ZJ75K085CMJ1A").is_ok());
    }

    #[test]
    fn last_character() {
        // The last character encodes 4 bits + 1 zero padding bit, so only even values can occur
        const POSSIBLE: &[u8] = b"02468acegjmprtwy";
        const IMPOSSIBLE: &[u8] = b"13579bdfhknqsvxz";

        for &last in POSSIBLE.iter().chain(IMPOSSIBLE) {
            for last in [last, last.to_ascii_uppercase()] {
                let expected = if POSSIBLE.contains(&last.to_ascii_lowercase()) {
                    Ok(())
                } else {
                    Err(ParsePublisherIdError::InvalidCharacter {
                        byte: last,
                        index: 12,
                    })
                };

                let mut bytes = *b"8wekyb3d8bbw_";
                bytes[12] = last;

                assert_eq!(
                    PublisherId::try_from(bytes).map(drop),
                    expected,
                    "TryFrom, last character {:?}",
                    char::from(last)
                );
                assert_eq!(
                    str::from_utf8(&bytes)
                        .unwrap()
                        .parse::<PublisherId>()
                        .map(drop),
                    expected,
                    "FromStr, last character {:?}",
                    char::from(last)
                );
            }
        }
    }

    #[test]
    fn generated_ids_round_trip() {
        for index in 0..4096 {
            let publisher_id =
                PublisherId::from_publisher(&alloc::format!("CN=Publisher {index}")).unwrap();

            assert_eq!(
                publisher_id.as_str().parse::<PublisherId>().as_ref(),
                Ok(&publisher_id)
            );
            assert_eq!(
                PublisherId::try_from(*publisher_id.as_bytes()).as_ref(),
                Ok(&publisher_id)
            );
        }
    }

    #[test]
    fn equality() {
        let lower_id = "zj75k085cmj1a".parse::<PublisherId>().unwrap();
        let upper_id = "ZJ75K085CMJ1A".parse::<PublisherId>().unwrap();

        assert_eq!(lower_id, lower_id);

        // Case-insensitive equality
        assert_eq!(lower_id, upper_id);

        // Inequality
        assert_ne!(lower_id, "yjp7t9tn9g0z0".parse::<PublisherId>().unwrap());
    }

    #[test]
    fn ordering() {
        use core::cmp::Ordering;

        let lower_id = "zj75k085cmj1a".parse::<PublisherId>().unwrap();
        let upper_id = "ZJ75K085CMJ1A".parse::<PublisherId>().unwrap();

        assert_eq!(lower_id.cmp(&lower_id), Ordering::Equal);

        // Case-insensitive equality
        assert_eq!(lower_id.cmp(&upper_id), Ordering::Equal);

        let other_id = "yjp7t9tn9g0z0".parse::<PublisherId>().unwrap();
        assert_eq!(lower_id.cmp(&other_id), Ordering::Greater);
        assert_eq!(other_id.cmp(&lower_id), Ordering::Less);
    }

    #[test]
    fn hash() {
        use core::hash::BuildHasher;

        use rustc_hash::FxBuildHasher;

        // If two keys are equal, their hashes must also be equal
        // https://doc.rust-lang.org/std/hash/trait.Hash.html#hash-and-eq

        let lower_id = "zj75k085cmj1a".parse::<PublisherId>().unwrap();
        let upper_id = "ZJ75K085CMJ1A".parse::<PublisherId>().unwrap();
        assert_eq!(lower_id, upper_id);

        assert_eq!(
            FxBuildHasher.hash_one(lower_id),
            FxBuildHasher.hash_one(upper_id)
        );
    }

    #[test]
    fn messages() {
        let cases = [
            (
                PublisherId::from_publisher("CN").unwrap_err().to_string(),
                "publisher is too short, expected at least 3 UTF-16 code units but found 2",
            ),
            (
                PublisherId::from_publisher(&common_name("a", 8190))
                    .unwrap_err()
                    .to_string(),
                "publisher is too long, expected at most 8192 UTF-16 code units but found 8193",
            ),
            (
                "8wekyb3d8bbw"
                    .parse::<PublisherId>()
                    .unwrap_err()
                    .to_string(),
                "invalid Publisher Id length, expected 13 bytes but found 12",
            ),
            (
                "8wekyb3d8bbwz"
                    .parse::<PublisherId>()
                    .unwrap_err()
                    .to_string(),
                "invalid character 'z' at index 12 in Publisher Id, only Crockford Base32 \
                 characters (0-9 and A-Z except I, L, O and U) are allowed and the last must be \
                 one of 0, 2, 4, 6, 8, A, C, E, G, J, M, P, R, T, W or Y",
            ),
            (
                PublisherId::try_from(*b"8wekyb3d8\xffbwe")
                    .unwrap_err()
                    .to_string(),
                "invalid character '\\xff' at index 9 in Publisher Id, only Crockford Base32 \
                 characters (0-9 and A-Z except I, L, O and U) are allowed and the last must be \
                 one of 0, 2, 4, 6, 8, A, C, E, G, J, M, P, R, T, W or Y",
            ),
        ];

        for (message, expected) in cases {
            assert_eq!(message, expected);
        }
    }

    #[test]
    fn debug() {
        let publisher_id = "8wekyb3d8bbwe".parse::<PublisherId>().unwrap();

        assert_eq!(
            alloc::format!("{publisher_id:?}"),
            r#"PublisherId("8wekyb3d8bbwe")"#
        );
    }
}
