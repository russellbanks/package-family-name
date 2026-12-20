use core::{
    cmp::Ordering,
    fmt,
    fmt::{Debug, Formatter},
    hash::{Hash, Hasher},
    num::NonZeroU8,
    str::FromStr,
};

use thiserror::Error;

/// Windows device names that a package name can't be, or start with followed by `.`.
const RESERVED_NAMES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// The [name] of a package identity, such as `Microsoft.PowerShell`.
///
/// A package name is always one that Windows allows. It's 3 to 50 characters long and only
/// contains ASCII letters, digits, `.` and `-`. See [`PackageNameError`] for the other rules.
///
/// It's stored inline, so a `PackageName` never allocates.
///
/// [name]: https://learn.microsoft.com/windows/apps/desktop/modernize/package-identity-overview#what-is-package-identity
#[derive(Clone, Copy)]
pub struct PackageName {
    /// Never zero, since a package name is at least [`Self::MIN_LENGTH`] long. This gives
    /// `Option<PackageName>` a niche, so it's no larger than `PackageName`.
    len: NonZeroU8,
    bytes: [u8; Self::MAX_LENGTH],
}

// `new` stores the length in a `NonZeroU8`, so the minimum length must be nonzero and the maximum
// length must fit in a `u8`
const _: () = assert!(PackageName::MIN_LENGTH > 0);
const _: () = assert!(PackageName::MAX_LENGTH <= u8::MAX as usize);

impl PackageName {
    /// The minimum length of a package name, in characters.
    ///
    /// This matches Windows' [`PACKAGE_NAME_MIN_LENGTH`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::PackageName;
    /// assert_eq!(PackageName::MIN_LENGTH, 3);
    /// ```
    ///
    /// [`PACKAGE_NAME_MIN_LENGTH`]: https://learn.microsoft.com/windows/win32/appxpkg/identity-constants
    pub const MIN_LENGTH: usize = 3;

    /// The maximum length of a package name, in characters.
    ///
    /// This matches Windows' [`PACKAGE_NAME_MAX_LENGTH`]. Package names may only contain ASCII
    /// characters, so it's also the maximum length in bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::PackageName;
    /// assert_eq!(PackageName::MAX_LENGTH, 50);
    /// ```
    ///
    /// [`PACKAGE_NAME_MAX_LENGTH`]: https://learn.microsoft.com/windows/win32/appxpkg/identity-constants
    pub const MAX_LENGTH: usize = 50;

    /// Creates a package name, checking that Windows allows it.
    ///
    /// This is the same as parsing the package name with [`str::parse`].
    ///
    /// # Errors
    ///
    /// Returns a [`PackageNameError`] if Windows doesn't allow the package name.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageName, PackageNameError};
    /// # fn main() -> Result<(), PackageNameError> {
    /// let package_name = PackageName::new("Microsoft.PowerShell")?;
    ///
    /// assert_eq!(package_name.as_str(), "Microsoft.PowerShell");
    /// assert_eq!(PackageName::new("CON"), Err(PackageNameError::ReservedName));
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(package_name: &str) -> Result<Self, PackageNameError> {
        // Characters are checked first, so the name is ASCII and its length in bytes is also its
        // length in characters
        if let Some((index, character)) = package_name.char_indices().find(
            |&(_, character)| !matches!(character, 'A'..='Z' | 'a'..='z' | '0'..='9' | '.' | '-'),
        ) {
            return Err(PackageNameError::InvalidCharacter { character, index });
        }

        let len = package_name.len();

        if len < Self::MIN_LENGTH {
            return Err(PackageNameError::TooShort { length: len });
        }

        if len > Self::MAX_LENGTH {
            return Err(PackageNameError::TooLong { length: len });
        }

        // Windows also prohibits "." and "..", but they're already rejected as too short
        if package_name.ends_with('.') {
            return Err(PackageNameError::TrailingDot);
        }

        // A name equals a reserved name, or starts with one followed by a dot, exactly when the
        // part before its first dot is that reserved name
        let (first_segment, _) = package_name.split_once('.').unwrap_or((package_name, ""));
        if RESERVED_NAMES
            .iter()
            .any(|reserved| first_segment.eq_ignore_ascii_case(reserved))
        {
            return Err(PackageNameError::ReservedName);
        }

        // Starting with "xn--" or containing ".xn--" means some dot-separated segment starts with
        // "xn--"
        if package_name
            .as_bytes()
            .split(|&byte| byte == b'.')
            .any(|segment| {
                segment
                    .get(..4)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"xn--"))
            })
        {
            return Err(PackageNameError::Punycode);
        }

        let mut bytes = [0; Self::MAX_LENGTH];
        bytes[..len].copy_from_slice(package_name.as_bytes());

        // The length was checked above, and the assertions on the minimum and maximum keep it
        // within a nonzero u8
        let len = NonZeroU8::new(len as u8).expect("the length is at least the minimum length");

        Ok(Self { len, bytes })
    }

    /// Extracts a string slice containing the entire package name.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageName, PackageNameError};
    /// # fn main() -> Result<(), PackageNameError> {
    /// let package_name = PackageName::new("Microsoft.PowerShell")?;
    ///
    /// assert_eq!(package_name.as_str(), "Microsoft.PowerShell");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[inline]
    pub const fn as_str(&self) -> &str {
        // SAFETY: The fields are private to this module and never mutated after construction. `new`
        // is the only constructor, and it only accepts ASCII, copies it into the start of `bytes`
        // and stores its length, so `bytes[..len]` is always valid UTF-8.
        unsafe { str::from_utf8_unchecked(self.as_bytes()) }
    }

    /// Returns a byte slice of this `PackageName`'s contents.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageName, PackageNameError};
    /// # fn main() -> Result<(), PackageNameError> {
    /// let package_name = PackageName::new("Microsoft.PowerShell")?;
    ///
    /// assert_eq!(package_name.as_bytes(), b"Microsoft.PowerShell");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    #[inline]
    pub const fn as_bytes(&self) -> &[u8] {
        let (bytes, _) = self.bytes.split_at(self.len.get() as usize);
        bytes
    }
}

impl AsRef<str> for PackageName {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<[u8]> for PackageName {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl Debug for PackageName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PackageName").field(&self.as_str()).finish()
    }
}

impl fmt::Display for PackageName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl PartialEq for PackageName {
    /// Tests for `self` and `other` values to be equal, and is used by `==`.
    ///
    /// Package name is compared case-insensitively.
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageName, PackageNameError};
    /// # fn main() -> Result<(), PackageNameError> {
    /// let package_name_1 = PackageName::new("Microsoft.PowerShell")?;
    /// let package_name_2 = PackageName::new("microsoft.powershell")?;
    ///
    /// assert_eq!(package_name_1, package_name_2);
    /// # Ok(())
    /// # }
    /// ```
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes().eq_ignore_ascii_case(other.as_bytes())
    }
}

impl Eq for PackageName {}

impl PartialOrd for PackageName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PackageName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_bytes()
            .iter()
            .map(u8::to_ascii_lowercase)
            .cmp(other.as_bytes().iter().map(u8::to_ascii_lowercase))
    }
}

impl Hash for PackageName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.as_bytes() {
            state.write_u8(byte.to_ascii_lowercase());
        }

        // End with a byte that can't be in a package name, like `str` does, so that a package name
        // followed by other data never hashes the same as a longer package name
        state.write_u8(0xff);
    }
}

impl FromStr for PackageName {
    type Err = PackageNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

/// The error returned when Windows doesn't allow a [`PackageName`].
///
/// These are the rules Windows applies to a [package string].
///
/// [package string]: https://learn.microsoft.com/windows/apps/desktop/modernize/package-identity-overview#what-is-a-package-string
#[derive(Error, Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum PackageNameError {
    /// The package name contains a character other than an ASCII letter, an ASCII digit, `.` or
    /// `-`.
    #[error(
        "invalid character {character:?} at index {index} in package name, only ASCII letters, \
         digits, `.` and `-` are allowed"
    )]
    InvalidCharacter {
        /// The first invalid character.
        character: char,

        /// The byte index of the first invalid character. Every earlier character is ASCII, so
        /// it's also the character index.
        index: usize,
    },

    /// The package name is shorter than [`PackageName::MIN_LENGTH`] characters.
    #[error(
        "package name is too short, expected at least {} characters but found {length}",
        PackageName::MIN_LENGTH
    )]
    TooShort {
        /// The length of the package name, in characters.
        length: usize,
    },

    /// The package name is longer than [`PackageName::MAX_LENGTH`] characters.
    #[error(
        "package name is too long, expected at most {} characters but found {length}",
        PackageName::MAX_LENGTH
    )]
    TooLong {
        /// The length of the package name, in characters.
        length: usize,
    },

    /// The package name ends with `.`.
    #[error("package name ends with `.`")]
    TrailingDot,

    /// The package name is a reserved Windows device name, such as `CON`, `NUL`, `COM1` or
    /// `LPT1`, or starts with one followed by `.`. This is checked case-insensitively.
    #[error(
        "package name is a reserved device name such as `CON`, or starts with one followed by `.`"
    )]
    ReservedName,

    /// The package name starts with `xn--` or contains `.xn--`, which marks [Punycode]. This is
    /// checked case-insensitively.
    ///
    /// [Punycode]: https://en.wikipedia.org/wiki/Punycode
    #[error("package name starts with `xn--` or contains `.xn--`")]
    Punycode,
}

#[cfg(test)]
mod tests {
    use alloc::string::{String, ToString};
    use core::{cmp::Ordering, hash::BuildHasher};

    use rustc_hash::FxBuildHasher;

    use super::{PackageName, PackageNameError};

    /// Asserts that every name in `names` is rejected with `error`.
    fn assert_rejected<'a>(names: impl IntoIterator<Item = &'a str>, error: PackageNameError) {
        for name in names {
            assert_eq!(
                PackageName::new(name).err().as_ref(),
                Some(&error),
                "{name}"
            );
        }
    }

    #[test]
    fn valid() {
        for name in [
            "Microsoft.PowerShell",
            "Microsoft.Windows.Photos",
            "Conveyor",
            "App",
            "my-app.2",
            "-.-",
            "console",
            "com10",
            "Con-app",
            "App.con",
            "App.con.Name",
            "xn-app",
            "App.xnapp",
            "Appxn--",
        ] {
            assert_eq!(PackageName::new(name).unwrap().as_str(), name);
        }
    }

    #[test]
    fn option_has_no_size_overhead() {
        assert_eq!(size_of::<Option<PackageName>>(), size_of::<PackageName>());
    }

    #[test]
    fn max_length() {
        let name = "a".repeat(50);
        assert_eq!(PackageName::new(&name).unwrap().as_str(), name);
    }

    #[test]
    fn too_long() {
        assert_rejected([&*"a".repeat(51)], PackageNameError::TooLong { length: 51 });
        assert_rejected(
            [&*"a".repeat(255)],
            PackageNameError::TooLong { length: 255 },
        );
    }

    #[test]
    fn too_short() {
        for (name, length) in [("", 0), ("a", 1), ("ab", 2)] {
            assert_rejected([name], PackageNameError::TooShort { length });
        }
    }

    #[test]
    fn invalid_character() {
        // 25 "ü" are 50 bytes, and 26 are 52 bytes. Both are rejected for their characters, not
        // their length.
        let umlauts: [String; 2] = ["ü".repeat(25), "ü".repeat(26)];

        for (name, character, index) in [
            ("Package_Name", '_', 7),
            ("Package Name", ' ', 7),
            ("Zürich", 'ü', 1),
            ("App/Name", '/', 3),
            ("App+", '+', 3),
            ("App\0", '\0', 3),
            ("Ab_c d", '_', 2),
            ("Appü_", 'ü', 3),
            (&umlauts[0], 'ü', 0),
            (&umlauts[1], 'ü', 0),
        ] {
            assert_rejected(
                [name],
                PackageNameError::InvalidCharacter { character, index },
            );
        }
    }

    #[test]
    fn trailing_dot() {
        assert_rejected(["App.", "...", "App.Name."], PackageNameError::TrailingDot);
    }

    #[test]
    fn reserved_name() {
        assert_rejected(
            [
                "con",
                "prn",
                "aux",
                "nul",
                "com1",
                "com9",
                "lpt1",
                "lpt9",
                "CON",
                "Nul",
                "con.app",
                "COM1.App.Name",
                "lpt5.x",
            ],
            PackageNameError::ReservedName,
        );
    }

    #[test]
    fn punycode() {
        assert_rejected(
            ["xn--app", "XN--app", "App.xn--name", "App.XN--Name"],
            PackageNameError::Punycode,
        );
    }

    #[test]
    fn messages() {
        let cases = [
            (
                PackageName::new("Package_Name"),
                "invalid character '_' at index 7 in package name, only ASCII letters, digits, \
                 `.` and `-` are allowed",
            ),
            (
                PackageName::new("App\0"),
                "invalid character '\\0' at index 3 in package name, only ASCII letters, \
                 digits, `.` and `-` are allowed",
            ),
            (
                PackageName::new("ab"),
                "package name is too short, expected at least 3 characters but found 2",
            ),
            (
                PackageName::new(&"a".repeat(51)),
                "package name is too long, expected at most 50 characters but found 51",
            ),
            (PackageName::new("App."), "package name ends with `.`"),
            (
                PackageName::new("CON"),
                "package name is a reserved device name such as `CON`, or starts with one \
                 followed by `.`",
            ),
            (
                PackageName::new("xn--app"),
                "package name starts with `xn--` or contains `.xn--`",
            ),
        ];

        for (result, message) in cases {
            assert_eq!(result.unwrap_err().to_string(), message);
        }
    }

    #[test]
    fn parse() {
        assert_eq!(
            "Microsoft.PowerShell".parse::<PackageName>(),
            PackageName::new("Microsoft.PowerShell")
        );
        assert_eq!(
            "CON".parse::<PackageName>(),
            Err(PackageNameError::ReservedName)
        );
    }

    #[test]
    fn display() {
        let name = PackageName::new("Microsoft.PowerShell").unwrap();
        assert_eq!(name.to_string(), "Microsoft.PowerShell");
    }

    #[test]
    fn debug() {
        let name = PackageName::new("Microsoft.PowerShell").unwrap();
        assert_eq!(
            alloc::format!("{name:?}"),
            r#"PackageName("Microsoft.PowerShell")"#
        );
    }

    #[test]
    fn equality() {
        let name = PackageName::new("Microsoft.PowerShell").unwrap();

        assert_eq!(name, PackageName::new("microsoft.POWERSHELL").unwrap());
        assert_ne!(name, PackageName::new("Microsoft.PowerShel").unwrap());
    }

    #[test]
    fn comparison() {
        let upper = PackageName::new("APP").unwrap();
        let lower = PackageName::new("app").unwrap();
        let longer = PackageName::new("apps").unwrap();
        let later = PackageName::new("Bpp").unwrap();

        assert_eq!(upper.cmp(&lower), Ordering::Equal);
        assert_eq!(upper.cmp(&longer), Ordering::Less);
        assert_eq!(later.cmp(&lower), Ordering::Greater);
    }

    #[test]
    fn hash() {
        // If two keys are equal, their hashes must also be equal
        // https://doc.rust-lang.org/std/hash/trait.Hash.html#hash-and-eq
        assert_eq!(
            FxBuildHasher.hash_one(PackageName::new("Microsoft.PowerShell").unwrap()),
            FxBuildHasher.hash_one(PackageName::new("microsoft.POWERSHELL").unwrap())
        );
    }

    #[test]
    fn hash_is_prefix_free() {
        let pair = |a, b| (PackageName::new(a).unwrap(), PackageName::new(b).unwrap());

        assert_ne!(
            FxBuildHasher.hash_one(pair("abc", "defg")),
            FxBuildHasher.hash_one(pair("abcd", "efg"))
        );
    }
}
