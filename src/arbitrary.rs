use arbitrary::{Arbitrary, Error, Result, Unstructured, size_hint};

use super::{PackageFamilyName, PackageName, PublisherId, crockford};

/// Every character a package name may contain. There are 64, so choosing one takes one byte.
///
/// The first is a letter, so a name generated from exhausted input is valid. The last is `.`, so
/// leaving it out gives the characters a name may end with.
const PACKAGE_NAME_CHARACTERS: &[u8; 64] =
    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-.";

impl<'a> Arbitrary<'a> for PackageFamilyName {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
        Ok(Self {
            package_name: u.arbitrary()?,
            publisher_id: u.arbitrary()?,
        })
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        size_hint::and(PackageName::size_hint(depth), PublisherId::size_hint(depth))
    }
}

impl<'a> Arbitrary<'a> for PackageName {
    /// Generates a name from the allowed characters, not ending in `.`, so it fails with
    /// [`Error::IncorrectFormat`] only for a reserved device name or a name containing Punycode.
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
        let len = u.int_in_range(Self::MIN_LENGTH..=Self::MAX_LENGTH)?;

        let mut bytes = [0; Self::MAX_LENGTH];
        let (last, rest) = bytes[..len].split_last_mut().unwrap();
        for byte in rest {
            *byte = *u.choose(PACKAGE_NAME_CHARACTERS)?;
        }
        *last = *u.choose(&PACKAGE_NAME_CHARACTERS[..63])?;

        let package_name = str::from_utf8(&bytes[..len]).expect("the characters are ASCII");

        Self::new(package_name).map_err(|_| Error::IncorrectFormat)
    }

    fn size_hint(_depth: usize) -> (usize, Option<usize>) {
        // One byte for the length, then one for each character
        (1 + Self::MIN_LENGTH, Some(1 + Self::MAX_LENGTH))
    }
}

impl<'a> Arbitrary<'a> for PublisherId {
    /// Generates a Publisher Id the way Windows does, by encoding 8 arbitrary bytes as if they
    /// were the start of a publisher's hash. Every Publisher Id can be generated, and generation
    /// never fails.
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
        let hash_prefix = u.arbitrary::<[u8; 8]>()?;

        Self::try_from(crockford::encode_lower(hash_prefix)).map_err(|_| Error::IncorrectFormat)
    }

    fn size_hint(_depth: usize) -> (usize, Option<usize>) {
        (8, Some(8))
    }
}

#[cfg(test)]
mod tests {
    use alloc::{string::ToString, vec::Vec};
    use core::{fmt, str::FromStr};

    use arbitrary::{Arbitrary, Unstructured};

    use super::{PackageFamilyName, PackageName, PublisherId};

    /// Deterministic pseudo-random inputs, so the tests don't need a random number generator.
    fn inputs(count: usize, len: usize) -> impl Iterator<Item = Vec<u8>> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;

        (0..count).map(move |_| {
            (0..len)
                .map(|_| {
                    // xorshift64
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state.to_le_bytes()[0]
                })
                .collect()
        })
    }

    /// Generates a value from each input, checking that it consumed as many bytes as its size
    /// hint allows and that it round-trips through its string form.
    fn generate<'a, T>(inputs: &'a [Vec<u8>]) -> Vec<T>
    where
        T: Arbitrary<'a> + Copy + fmt::Debug + PartialEq + FromStr + ToString,
    {
        let (min_size, max_size) = T::size_hint(0);

        inputs
            .iter()
            .filter_map(|input| {
                let mut u = Unstructured::new(input);
                let value = T::arbitrary(&mut u).ok()?;
                let consumed = input.len() - u.len();

                assert!(consumed >= min_size, "{value:?} consumed {consumed} bytes");
                assert!(
                    consumed <= max_size.unwrap(),
                    "{value:?} consumed {consumed} bytes"
                );
                assert_eq!(value.to_string().parse::<T>().ok(), Some(value));

                Some(value)
            })
            .collect()
    }

    #[test]
    fn package_names_are_valid_and_varied() {
        let inputs = inputs(2000, 64).collect::<Vec<_>>();
        let package_names = generate::<PackageName>(&inputs);

        // Only reserved names and names containing Punycode are rejected
        assert!(package_names.len() > inputs.len() * 99 / 100);
        assert!(
            package_names
                .iter()
                .any(|name| name.as_str().ends_with('-'))
        );

        let lengths = package_names.iter().map(|name| name.as_str().len());
        assert_eq!(lengths.clone().min(), Some(PackageName::MIN_LENGTH));
        assert_eq!(lengths.max(), Some(PackageName::MAX_LENGTH));

        for character in ['a', 'Z', '0', '.', '-'] {
            assert!(
                package_names
                    .iter()
                    .any(|name| name.as_str().contains(character)),
                "{character:?}"
            );
        }
    }

    #[test]
    fn publisher_ids_are_valid_and_varied() {
        let inputs = inputs(500, 8).collect::<Vec<_>>();
        let publisher_ids = generate::<PublisherId>(&inputs);

        assert_eq!(publisher_ids.len(), inputs.len());

        let mut unique = publisher_ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), publisher_ids.len());
    }

    #[test]
    fn package_family_names_are_valid() {
        let inputs = inputs(500, 64).collect::<Vec<_>>();

        assert!(generate::<PackageFamilyName>(&inputs).len() > inputs.len() * 99 / 100);
    }

    #[test]
    fn exhausted_input_is_valid() {
        let mut u = Unstructured::new(&[]);

        assert_eq!(
            PackageFamilyName::arbitrary(&mut u).unwrap().to_string(),
            "aaa_0000000000000"
        );
    }
}
