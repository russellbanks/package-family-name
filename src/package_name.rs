use core::fmt;

use thiserror::Error;

use super::PackageFamilyName;

/// A package name stored inline, so a [`PackageFamilyName`] never allocates.
#[derive(Clone, Copy)]
pub struct PackageName {
    len: u8,
    bytes: [u8; PackageFamilyName::MAX_PACKAGE_NAME_LENGTH],
}

// `new` stores the length in a `u8`, so the maximum length must fit in one
const _: () = assert!(PackageFamilyName::MAX_PACKAGE_NAME_LENGTH <= u8::MAX as usize);

impl PackageName {
    /// Copies a package name of at most [`PackageFamilyName::MAX_PACKAGE_NAME_LENGTH`] bytes.
    pub fn new(package_name: &str) -> Result<Self, PackageNameError> {
        let len = package_name.len();

        if len > PackageFamilyName::MAX_PACKAGE_NAME_LENGTH {
            return Err(PackageNameError::TooLong);
        }

        let mut bytes = [0; PackageFamilyName::MAX_PACKAGE_NAME_LENGTH];
        bytes[..len].copy_from_slice(package_name.as_bytes());

        Ok(Self {
            // The length was checked above, and the assertion on the maximum keeps it within a u8
            len: len as u8,
            bytes,
        })
    }

    /// Extracts a string slice containing the entire package name.
    #[inline]
    pub const fn as_str(&self) -> &str {
        let (bytes, _) = self.bytes.split_at(self.len as usize);

        // SAFETY: The fields are private to this module and never mutated after construction. `new`
        // copies a whole `&str` into the start of `bytes` and stores its length, and `Default`
        // stores an empty name, so `bytes[..len]` is always valid UTF-8.
        unsafe { str::from_utf8_unchecked(bytes) }
    }
}

impl Default for PackageName {
    // Written by hand because arrays longer than 32 elements don't implement `Default`
    fn default() -> Self {
        Self {
            len: 0,
            bytes: [0; PackageFamilyName::MAX_PACKAGE_NAME_LENGTH],
        }
    }
}

impl fmt::Debug for PackageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

/// The error returned when a package name can't be used in a [`PackageFamilyName`].
#[derive(Error, Debug, Eq, PartialEq)]
pub enum PackageNameError {
    /// The package name is longer than [`PackageFamilyName::MAX_PACKAGE_NAME_LENGTH`] bytes.
    #[error(
        "Package name must be at most {} bytes long",
        PackageFamilyName::MAX_PACKAGE_NAME_LENGTH
    )]
    TooLong,
}

#[cfg(test)]
mod tests {
    use super::{PackageName, PackageNameError};

    #[test]
    fn max_length() {
        let name = "a".repeat(50);
        assert_eq!(PackageName::new(&name).unwrap().as_str(), name);
    }

    #[test]
    fn too_long() {
        assert_eq!(
            PackageName::new(&"a".repeat(51)).err(),
            Some(PackageNameError::TooLong)
        );
    }

    #[test]
    fn length_is_in_bytes() {
        // "ü" is 2 bytes in UTF-8, so 25 of them fit in 50 bytes and 26 don't
        let name = "ü".repeat(25);
        assert_eq!(PackageName::new(&name).unwrap().as_str(), name);
        assert_eq!(
            PackageName::new(&"ü".repeat(26)).err(),
            Some(PackageNameError::TooLong)
        );
    }

    #[test]
    fn empty() {
        assert_eq!(PackageName::default().as_str(), "");
        assert_eq!(PackageName::new("").unwrap().as_str(), "");
    }

    #[test]
    fn debug() {
        let name = PackageName::new("Microsoft.PowerShell").unwrap();
        assert_eq!(alloc::format!("{name:?}"), r#""Microsoft.PowerShell""#);
    }
}
