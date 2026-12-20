/*!
Package Family Name is a Rust crate for calculating MSIX Package Family Name values.

Every MSIX application has a package family name value, which looks a bit like
`AppName_26gmypax28ghe`. This value can easily be found by running `Get-AppxPackage <name>` in
PowerShell for an installed MSIX package and scrolling to `PackageFamilyName`.

However, we can work out a package family name value without needing to install the package at all.
That's where this library comes into play.

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
package-family-name = "4"
```

```
# use package_family_name::{PackageFamilyName, PackageFamilyNameError};
# fn main() -> Result<(), PackageFamilyNameError> {
let package_family_name = PackageFamilyName::new(
    "Microsoft.PowerShell",
    "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
)?;

assert_eq!(package_family_name.to_string(), "Microsoft.PowerShell_8wekyb3d8bbwe");
# Ok(())
# }
```

## Features

- `serde`: implements `Serialize` and `Deserialize` for [`PackageFamilyName`], [`PackageName`] and
  [`PublisherId`].
- `schemars`: implements `JsonSchema` for the same types. This needs an allocator.
- `arbitrary`: implements `Arbitrary` for the same types, for fuzzing. This needs `std`.

## How a package family name is calculated

In short, a package family name is made up of two parts:

- Identity name (`Microsoft.PowerShell`)
- Identity publisher (`CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US`)

These steps are then taken:

1. UTF-16 encode the identity publisher
2. Calculate a SHA256 hash of the encoded publisher
3. Take the first 8 bytes of the hash
4. Encode the result with [Douglas Crockford Base32](http://www.crockford.com/base32.html)
5. Join the identity name and the encoded value with an underscore (`Microsoft.PowerShell_8wekyb3d8bbwe`)

### Why would I need to calculate a package family name?

Whilst this is a niche library, there are use cases. For example, when submitting an MSIX package to
[winget-pkgs](https://github.com/microsoft/winget-pkgs), a package family name value is required as
part of the manifest.

## Acknowledgements

[@marcinotorowski](https://github.com/marcinotorowski) has produced a step by step explanation of
how to calculate the hash part of the package family name.
This post can be found
[here](https://marcinotorowski.com/2021/12/19/calculating-hash-part-of-msix-package-family-name).
*/

#![doc(html_root_url = "https://docs.rs/package-family-name")]
#![no_std]

#[cfg(any(test, feature = "schemars"))]
extern crate alloc;

mod crockford;
mod package_name;
mod publisher_id;

use core::{cmp::Ordering, fmt, str::FromStr};

pub use package_name::{PackageName, PackageNameError};
pub use publisher_id::{ParsePublisherIdError, PublisherError, PublisherId};
use thiserror::Error;

#[cfg(feature = "arbitrary")]
mod arbitrary;
#[cfg(feature = "schemars")]
mod schemars;
#[cfg(feature = "serde")]
mod serde;

/// A [Package Family Name] is an opaque string derived from only two parts of a package identity -
/// name and publisher.
///
/// `<Name>_<PublisherId>`
///
/// For example, the Package Family Name of the Windows Photos app is
/// `Microsoft.Windows.Photos_8wekyb3d8bbwe`, where `Microsoft.Windows.Photos` is the name and
/// `8wekyb3d8bbwe` is the publisher ID for Microsoft.
///
/// Package Family Name is often referred to as a 'version-less Package Full Name'.
///
/// Package Family Names are compared case-insensitively, as Windows compares them. They're ordered
/// as their lowercase strings would be, so `abc_8wekyb3d8bbwe` comes after `abc.d_8wekyb3d8bbwe`.
///
/// ```
/// # use package_family_name::{PackageFamilyName, PackageFamilyNameError};
/// # fn main() -> Result<(), PackageFamilyNameError> {
/// let pfn_1 = PackageFamilyName::new("PowerShell", "CN=, O=, L=, S=, C=")?;
/// let pfn_2 = PackageFamilyName::new("powershell", "CN=, O=, L=, S=, C=")?;
///
/// assert_eq!(pfn_1, pfn_2);
/// # Ok(())
/// # }
/// ```
///
/// [Package Family Name]: https://learn.microsoft.com/windows/apps/desktop/modernize/package-identity-overview#package-family-name
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct PackageFamilyName {
    package_name: PackageName,
    publisher_id: PublisherId,
}

impl PackageFamilyName {
    /// Creates a new Package Family Name from a package name and an identity publisher.
    ///
    /// This is equivalent to the Windows function [`PackageFamilyNameFromId`].
    ///
    /// # Errors
    ///
    /// Returns [`PackageFamilyNameError::PackageName`] if Windows doesn't allow the package name,
    /// as described in [`PackageName::new`]. Otherwise, returns
    /// [`PackageFamilyNameError::Publisher`] if Windows doesn't allow the publisher, as described in
    /// [`PublisherId::from_publisher`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageFamilyName, PackageFamilyNameError};
    /// # fn main() -> Result<(), PackageFamilyNameError> {
    /// let package_family_name = PackageFamilyName::new(
    ///     "Microsoft.PowerShell",
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// assert_eq!(package_family_name.to_string(), "Microsoft.PowerShell_8wekyb3d8bbwe");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// [`PackageFamilyNameFromId`]: https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-packagefamilynamefromid
    pub fn new(package_name: &str, publisher: &str) -> Result<Self, PackageFamilyNameError> {
        Ok(Self {
            package_name: PackageName::new(package_name)?,
            publisher_id: PublisherId::from_publisher(publisher)?,
        })
    }

    /// Returns a reference to the [package name].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageFamilyName, PackageFamilyNameError};
    /// # fn main() -> Result<(), PackageFamilyNameError> {
    /// let package_family_name = PackageFamilyName::new(
    ///     "Microsoft.PowerShell",
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// assert_eq!(package_family_name.package_name().as_str(), "Microsoft.PowerShell");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// [package name]: PackageName
    #[must_use]
    #[inline]
    pub const fn package_name(&self) -> &PackageName {
        &self.package_name
    }

    /// Returns a reference to the [Publisher Id].
    ///
    /// # Examples
    ///
    /// ```
    /// # use package_family_name::{PackageFamilyName, PackageFamilyNameError};
    /// # fn main() -> Result<(), PackageFamilyNameError> {
    /// let package_family_name = PackageFamilyName::new(
    ///     "Microsoft.PowerShell",
    ///     "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    /// )?;
    ///
    /// assert_eq!(package_family_name.publisher_id().as_str(), "8wekyb3d8bbwe");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// [Publisher Id]: PublisherId
    #[must_use]
    #[inline]
    pub const fn publisher_id(&self) -> &PublisherId {
        &self.publisher_id
    }
}

impl fmt::Display for PackageFamilyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.package_name, self.publisher_id)
    }
}

impl PartialOrd for PackageFamilyName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PackageFamilyName {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare the whole string rather than each part, so `abc_…` comes after `abc.d_…` as it
        // does as a string. Comparing the package names alone would put `abc` first.
        fn lowercase_bytes(package_family_name: &PackageFamilyName) -> impl Iterator<Item = u8> {
            package_family_name
                .package_name
                .as_bytes()
                .iter()
                .chain(b"_")
                .chain(package_family_name.publisher_id.as_bytes())
                .map(u8::to_ascii_lowercase)
        }

        lowercase_bytes(self).cmp(lowercase_bytes(other))
    }
}

/// The error returned when [`PackageFamilyName::new`] is given a package name or publisher that
/// Windows doesn't allow.
#[derive(Error, Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum PackageFamilyNameError {
    /// Windows doesn't allow the package name.
    #[error(transparent)]
    PackageName(#[from] PackageNameError),

    /// Windows doesn't allow the publisher.
    #[error(transparent)]
    Publisher(#[from] PublisherError),
}

/// The error returned when a string isn't a valid [`PackageFamilyName`].
#[derive(Error, Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum ParsePackageFamilyNameError {
    /// The string has no `_` to separate the package name from the Publisher Id.
    #[error("missing underscore (`_`) between the package name and Publisher Id")]
    NoUnderscore,

    /// The part before the last `_` isn't a valid package name.
    #[error(transparent)]
    PackageName(#[from] PackageNameError),

    /// The part after the last `_` isn't a valid Publisher Id.
    #[error(transparent)]
    PublisherId(#[from] ParsePublisherIdError),
}

impl FromStr for PackageFamilyName {
    type Err = ParsePackageFamilyNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Split on the last underscore as a Publisher Id never contains one. A package name can't
        // contain one either, but this way it's reported as an invalid package name.
        let (package_name, publisher_id) = s.rsplit_once('_').ok_or(Self::Err::NoUnderscore)?;

        Ok(Self {
            package_name: package_name.parse()?,
            publisher_id: publisher_id.parse()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use core::{cmp::Ordering, fmt};

    use super::{
        PackageFamilyName, PackageFamilyNameError, PackageNameError, ParsePackageFamilyNameError,
        ParsePublisherIdError, PublisherError,
    };

    const MICROSOFT: &str =
        "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";

    #[test]
    fn option_has_no_size_overhead() {
        assert_eq!(
            size_of::<Option<PackageFamilyName>>(),
            size_of::<PackageFamilyName>()
        );
    }

    #[test]
    fn microsoft_windows_photos() {
        let package_family_name = PackageFamilyName::new(
            "Microsoft.Windows.Photos",
            "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US",
        )
        .unwrap();

        assert_eq!(
            package_family_name.to_string(),
            "Microsoft.Windows.Photos_8wekyb3d8bbwe"
        );
    }

    #[test]
    fn hydraulic_conveyor_15() {
        let package_family_name = PackageFamilyName::new(
            "Conveyor",
            "CN=Hydraulic Software AG, O=Hydraulic Software AG, L=Zürich, S=Zürich, C=CH, SERIALNUMBER=CHE-312.597.948, OID.1.3.6.1.4.1.311.60.2.1.2=Zürich, OID.1.3.6.1.4.1.311.60.2.1.3=CH, OID.2.5.4.15=Private Organization",
        )
        .unwrap();

        assert_eq!(package_family_name.to_string(), "Conveyor_fg3qp2cw01ypp");
    }

    #[test]
    fn hydraulic_conveyor_16() {
        let package_family_name = PackageFamilyName::new(
            "Conveyor",
            "CN=Hydraulic Software AG, O=Hydraulic Software AG, L=Zürich, S=Zürich, C=CH, SERIALNUMBER=CHE-312.597.948, OID.2.5.4.15=Private Organization, OID.1.3.6.1.4.1.311.60.2.1.2=Zürich, OID.1.3.6.1.4.1.311.60.2.1.3=CH",
        )
        .unwrap();

        assert_eq!(package_family_name.to_string(), "Conveyor_r94jb655n6kcp");
    }

    #[test]
    fn new_rejects_invalid_package_name() {
        assert_eq!(
            PackageFamilyName::new("Package_Name", MICROSOFT),
            Err(PackageFamilyNameError::PackageName(
                PackageNameError::InvalidCharacter {
                    character: '_',
                    index: 7
                }
            ))
        );
    }

    #[test]
    fn new_rejects_invalid_publisher() {
        assert_eq!(
            PackageFamilyName::new("Microsoft.PowerShell", "CN"),
            Err(PackageFamilyNameError::Publisher(
                PublisherError::TooShort { length: 2 }
            ))
        );
    }

    #[test]
    fn new_checks_package_name_first() {
        assert_eq!(
            PackageFamilyName::new("CON", ""),
            Err(PackageFamilyNameError::PackageName(
                PackageNameError::ReservedName
            ))
        );
    }

    #[test]
    fn parse_rejects_package_name_with_underscore() {
        assert_eq!(
            "Package_Name_8wekyb3d8bbwe".parse::<PackageFamilyName>(),
            Err(ParsePackageFamilyNameError::PackageName(
                PackageNameError::InvalidCharacter {
                    character: '_',
                    index: 7
                }
            ))
        );
    }

    #[test]
    fn parse_rejects_missing_underscore() {
        assert_eq!(
            "Microsoft.PowerShell8wekyb3d8bbwe".parse::<PackageFamilyName>(),
            Err(ParsePackageFamilyNameError::NoUnderscore)
        );
    }

    #[test]
    fn parse_rejects_invalid_publisher_id() {
        assert_eq!(
            "Microsoft.PowerShell_8wekyb3d8bbw".parse::<PackageFamilyName>(),
            Err(ParsePackageFamilyNameError::PublisherId(
                ParsePublisherIdError::InvalidLength { length: 12 }
            ))
        );
    }

    #[test]
    fn parse_rejects_reserved_package_name() {
        assert_eq!(
            "CON_8wekyb3d8bbwe".parse::<PackageFamilyName>(),
            Err(ParsePackageFamilyNameError::PackageName(
                PackageNameError::ReservedName
            ))
        );
    }

    #[test]
    fn new_rejects_long_package_name() {
        assert_eq!(
            PackageFamilyName::new(&"a".repeat(51), MICROSOFT),
            Err(PackageFamilyNameError::PackageName(
                PackageNameError::TooLong { length: 51 }
            ))
        );
    }

    #[test]
    fn max_length_package_name_round_trips() {
        let package_family_name = PackageFamilyName::new(&"a".repeat(50), MICROSOFT).unwrap();
        let string = package_family_name.to_string();

        assert_eq!(string.len(), 64);
        assert_eq!(string.parse::<PackageFamilyName>(), Ok(package_family_name));
    }

    #[test]
    fn parse_rejects_long_package_name() {
        let package_family_name = alloc::format!("{}_8wekyb3d8bbwe", "a".repeat(51));

        assert_eq!(
            package_family_name.parse::<PackageFamilyName>().err(),
            Some(ParsePackageFamilyNameError::PackageName(
                PackageNameError::TooLong { length: 51 }
            ))
        );
    }

    #[test]
    fn copy() {
        let package_family_name =
            PackageFamilyName::new("Microsoft.PowerShell", MICROSOFT).unwrap();
        let copy = package_family_name;

        assert_eq!(copy, package_family_name);
    }

    #[test]
    fn parse_keeps_package_name_case_and_lowercases_publisher_id() {
        let package_family_name = "Microsoft.PowerShell_8WEKYB3D8BBWE"
            .parse::<PackageFamilyName>()
            .unwrap();

        assert_eq!(
            package_family_name.to_string(),
            "Microsoft.PowerShell_8wekyb3d8bbwe"
        );
    }

    #[test]
    fn equality() {
        let powershell_pfn_1 = "Microsoft.PowerShell_8wekyb3d8bbwe"
            .parse::<PackageFamilyName>()
            .unwrap();
        let powershell_pfn_2 = "microsoft.powerShell_8WEKYB3D8BBWE"
            .parse::<PackageFamilyName>()
            .unwrap();

        assert_eq!(powershell_pfn_1, powershell_pfn_1);
        assert_eq!(powershell_pfn_1, powershell_pfn_2);
        assert_ne!(
            powershell_pfn_1,
            "Conveyor_fg3qp2cw01ypp"
                .parse::<PackageFamilyName>()
                .unwrap()
        );
    }

    #[test]
    fn comparison() {
        let powershell_pfn_1 = "Microsoft.PowerShell_8wekyb3d8bbwe"
            .parse::<PackageFamilyName>()
            .unwrap();
        let powershell_pfn_2 = "microsoft.powerShell_8WEKYB3D8BBWE"
            .parse::<PackageFamilyName>()
            .unwrap();

        assert_eq!(powershell_pfn_1.cmp(&powershell_pfn_1), Ordering::Equal);
        assert_eq!(powershell_pfn_1.cmp(&powershell_pfn_2), Ordering::Equal);

        let conveyor_pfn = "Conveyor_fg3qp2cw01ypp"
            .parse::<PackageFamilyName>()
            .unwrap();
        assert_eq!(powershell_pfn_1.cmp(&conveyor_pfn), Ordering::Greater);
        assert_eq!(conveyor_pfn.cmp(&powershell_pfn_1), Ordering::Less);
    }

    #[test]
    fn ordering_matches_strings() {
        // `_` sorts after `.`, `-` and digits, so comparing the package names alone would put
        // `abc` before `abc.d`, `abc-d` and `abc1` instead of after them
        let package_family_names = [
            "abc-d_8wekyb3d8bbwe",
            "abc.d_8wekyb3d8bbwe",
            "abc1_8wekyb3d8bbwe",
            "abc_8wekyb3d8bbwe",
            "ABC_8wekyb3d8bbwe",
            "abc_zj75k085cmj1a",
            "abcd_8wekyb3d8bbwe",
        ];

        for left in package_family_names {
            for right in package_family_names {
                assert_eq!(
                    left.parse::<PackageFamilyName>()
                        .unwrap()
                        .cmp(&right.parse().unwrap()),
                    left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase()),
                    "{left} cmp {right}"
                );
            }
        }
    }

    #[test]
    fn hash() {
        use core::hash::BuildHasher;

        use rustc_hash::FxBuildHasher;

        // If two keys are equal, their hashes must also be equal
        // https://doc.rust-lang.org/std/hash/trait.Hash.html#hash-and-eq

        let package_family_name_1 = "Microsoft.PowerShell_8wekyb3d8bbwe"
            .parse::<PackageFamilyName>()
            .unwrap();
        let package_family_name_2 = "microsoft.powerShell_8WEKYB3D8BBWE"
            .parse::<PackageFamilyName>()
            .unwrap();
        assert_eq!(package_family_name_1, package_family_name_2);

        assert_eq!(
            FxBuildHasher.hash_one(package_family_name_1),
            FxBuildHasher.hash_one(package_family_name_2)
        );
    }

    #[test]
    fn error_messages_follow_api_guidelines() {
        // https://rust-lang.github.io/api-guidelines/interoperability.html#error-types-are-meaningful-and-well-behaved-c-good-err
        let errors: [&dyn fmt::Display; 11] = [
            &ParsePackageFamilyNameError::NoUnderscore,
            &PackageFamilyNameError::PackageName(PackageNameError::InvalidCharacter {
                character: '_',
                index: 0,
            }),
            &PackageFamilyNameError::PackageName(PackageNameError::TooShort { length: 0 }),
            &PackageFamilyNameError::PackageName(PackageNameError::TooLong { length: 51 }),
            &PackageFamilyNameError::PackageName(PackageNameError::TrailingDot),
            &PackageFamilyNameError::PackageName(PackageNameError::ReservedName),
            &PackageFamilyNameError::PackageName(PackageNameError::Punycode),
            &PackageFamilyNameError::Publisher(PublisherError::TooShort { length: 0 }),
            &PackageFamilyNameError::Publisher(PublisherError::TooLong { length: 8193 }),
            &ParsePackageFamilyNameError::PublisherId(ParsePublisherIdError::InvalidLength {
                length: 0,
            }),
            &ParsePackageFamilyNameError::PublisherId(ParsePublisherIdError::InvalidCharacter {
                byte: 0xff,
                index: 0,
            }),
        ];

        for error in errors {
            let message = error.to_string();

            assert!(
                message.starts_with(|c: char| c.is_ascii_lowercase()),
                "{message:?} should start with a lowercase letter"
            );
            assert!(
                !message.ends_with(|c: char| c.is_ascii_punctuation() && c != '`'),
                "{message:?} shouldn't end with punctuation"
            );
        }
    }

    #[test]
    fn errors_are_clone() {
        // https://rust-lang.github.io/api-guidelines/interoperability.html#types-eagerly-implement-common-traits-c-common-traits
        fn assert_clone<T: Clone>() {}

        assert_clone::<PackageFamilyNameError>();
        assert_clone::<ParsePackageFamilyNameError>();
        assert_clone::<PackageNameError>();
        assert_clone::<PublisherError>();
        assert_clone::<ParsePublisherIdError>();
    }

    #[test]
    fn debug() {
        let package_family_name = "Microsoft.PowerShell_8wekyb3d8bbwe"
            .parse::<PackageFamilyName>()
            .unwrap();

        assert_eq!(
            alloc::format!("{package_family_name:?}"),
            r#"PackageFamilyName { package_name: PackageName("Microsoft.PowerShell"), publisher_id: PublisherId("8wekyb3d8bbwe") }"#
        );
    }
}
