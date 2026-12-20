# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [4.2.0] - 2026-12-20

### Changed

- `Option<PackageName>` and `Option<PackageFamilyName>` are now the same size as `PackageName`
  and `PackageFamilyName`, because a package name's length is stored as a `NonZeroU8`.
  ([#41](https://github.com/russellbanks/package-family-name/pull/41))

### Added

- `PackageFamilyNameError`, `ParsePackageFamilyNameError`, `PackageNameError`, `PublisherError`
  and `ParsePublisherIdError` implement `Clone`.
  ([#40](https://github.com/russellbanks/package-family-name/pull/40))

## [4.1.0] - 2026-12-09

### Added

- An `arbitrary` feature that implements `Arbitrary` for `PackageFamilyName`, `PackageName` and
  `PublisherId`, for fuzzing. Generated values are always valid. Generating a package name fails
  only for the few names that are reserved device names or contain Punycode.
  ([#37](https://github.com/russellbanks/package-family-name/pull/37))
- A `schemars` feature that implements `JsonSchema` for `PackageFamilyName`, `PackageName` and
  `PublisherId`. The schemas check length, characters and the Publisher Id's last character, but
  not reserved device names or Punycode, which JSON Schema patterns can't portably express.
  ([#36](https://github.com/russellbanks/package-family-name/pull/36))

## [4.0.0] - 2026-12-08

### Added

- `PackageFamilyName` and `PublisherId` implement `Copy`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- `PackageName`, a validated package name and the counterpart to `PublisherId`. It's `Copy`,
  compares case-insensitively, can be parsed and supports serde.
  ([#24](https://github.com/russellbanks/package-family-name/pull/24))
- `PackageName::MIN_LENGTH` (3) and `PackageName::MAX_LENGTH` (50), the shortest and longest
  package names in characters, which match Windows' `PACKAGE_NAME_MIN_LENGTH` and
  `PACKAGE_NAME_MAX_LENGTH`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22),
  [#24](https://github.com/russellbanks/package-family-name/pull/24))
- `PackageNameError`, the error `PackageName::new` returns for a package name that Windows doesn't
  allow.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22),
  [#24](https://github.com/russellbanks/package-family-name/pull/24))
- `PublisherId::MIN_PUBLISHER_LENGTH` (3) and `PublisherId::MAX_PUBLISHER_LENGTH` (8,192), the
  shortest and longest publishers in UTF-16 code units, which match Windows'
  `PACKAGE_PUBLISHER_MIN_LENGTH` and `PACKAGE_PUBLISHER_MAX_LENGTH`.
  ([#25](https://github.com/russellbanks/package-family-name/pull/25))
- `PublisherError`, the error `PublisherId::from_publisher` returns for a publisher that Windows doesn't
  allow.
  ([#25](https://github.com/russellbanks/package-family-name/pull/25))
- `ParsePackageFamilyNameError`, the error that parsing or deserializing a `PackageFamilyName`
  fails with.
  ([#32](https://github.com/russellbanks/package-family-name/pull/32))

### Changed

- `PackageFamilyName` stores its package name inline instead of in a `Box<str>`, so this crate no
  longer needs an allocator.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- `PackageFamilyName::new` returns `Result<PackageFamilyName, PackageFamilyNameError>` and rejects
  package names that Windows doesn't allow. A package name must be 3 to 50 characters long and may
  only contain ASCII letters, digits, `.` and `-`. It can't end with `.`, be a reserved device
  name such as `CON` or start with one followed by `.`, start with `xn--`, or contain `.xn--`.
  Creating a Package Family Name with such a package name fails with the new
  `PackageFamilyNameError::PackageName` variant, and parsing or deserializing one fails with
  `ParsePackageFamilyNameError::PackageName`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22),
  [#24](https://github.com/russellbanks/package-family-name/pull/24),
  [#25](https://github.com/russellbanks/package-family-name/pull/25),
  [#32](https://github.com/russellbanks/package-family-name/pull/32))
- `PublisherId::new` is renamed to `PublisherId::from_publisher`, which makes it clearer that it
  hashes a publisher rather than taking an existing Publisher Id. It returns
  `Result<PublisherId, PublisherError>` and rejects publishers shorter than 3 or longer than 8,192
  UTF-16 code units, as Windows' `PackageFamilyNameFromId` does. Like Windows, it doesn't check
  that the publisher is a well-formed distinguished name. `PackageFamilyName::new` fails with the
  new `PackageFamilyNameError::Publisher` variant for such a publisher.
  ([#25](https://github.com/russellbanks/package-family-name/pull/25),
  [#27](https://github.com/russellbanks/package-family-name/pull/27))
- `PackageFamilyName::package_name` returns `&PackageName` instead of `&str`, like
  `PackageFamilyName::publisher_id` returns `&PublisherId`, and is a `const fn`. Call `as_str` on
  it for a `&str`. `PackageFamilyName`'s `Debug` output shows the package name as
  `PackageName("Microsoft.PowerShell")`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22),
  [#24](https://github.com/russellbanks/package-family-name/pull/24))
- Package names containing an underscore, such as `Package_Name`, are rejected with
  `PackageNameError::InvalidCharacter`, because Windows doesn't allow them. Version 3.0.1 had
  started accepting them when parsing.
  ([#24](https://github.com/russellbanks/package-family-name/pull/24))
- `PackageFamilyNameError`, `PackageNameError` and `ParsePublisherIdError` are
  `#[non_exhaustive]`, so matches on them need a wildcard arm. New variants can then be added
  without a major release. `PublisherError` and `ParsePackageFamilyNameError` are
  `#[non_exhaustive]` too.
  ([#24](https://github.com/russellbanks/package-family-name/pull/24),
  [#25](https://github.com/russellbanks/package-family-name/pull/25),
  [#32](https://github.com/russellbanks/package-family-name/pull/32))
- Error messages describe what's wrong and start with a lowercase letter, as the Rust API
  Guidelines recommend. For example, `ParsePublisherIdError::InvalidLength` prints "invalid
  Publisher Id length, expected 13 bytes but found 12" instead of "Publisher Id length was not
  13".
  ([#28](https://github.com/russellbanks/package-family-name/pull/28))
- `PublisherIdError::InvalidCharacters` is renamed to `ParsePublisherIdError::InvalidCharacter`
  and has the invalid byte and its index. `ParsePublisherIdError::InvalidLength` has the length in
  bytes.
  Their messages include them, such as "invalid character 'z' at index 12 in Publisher Id, …".
  ([#28](https://github.com/russellbanks/package-family-name/pull/28))
- `PackageFamilyName` is ordered as its lowercase string would be. It used to compare the package
  names first, so `abc_8wekyb3d8bbwe` came before `abc.d_8wekyb3d8bbwe` even though `_` sorts
  after `.`.
  ([#30](https://github.com/russellbanks/package-family-name/pull/30))
- `PublisherId::as_bytes` returns `&[u8; 13]` instead of `&[u8]`, since a Publisher Id is always
  13 bytes long. It still coerces to `&[u8]`, and `*publisher_id.as_bytes()` copies the bytes out
  without `try_into`.
  ([#31](https://github.com/russellbanks/package-family-name/pull/31))
- Parsing or deserializing a `PackageFamilyName` fails with the new `ParsePackageFamilyNameError`
  instead of `PackageFamilyNameError`, which only `PackageFamilyName::new` returns now. Each error
  only has the variants that can happen. `PackageFamilyNameError` has `PackageName` and
  `Publisher`, and `ParsePackageFamilyNameError` has `NoUnderscore`, `PackageName` and
  `PublisherId`. Code that returns both errors through `?` needs its own error type or a
  `Box<dyn Error>`.
  ([#32](https://github.com/russellbanks/package-family-name/pull/32))
- `PublisherIdError` is renamed to `ParsePublisherIdError`, like std's `ParseIntError`, since
  it's only returned when parsing a string or bytes as a Publisher Id.
  ([#32](https://github.com/russellbanks/package-family-name/pull/32))
- Parsing or deserializing a Publisher Id lowercases it, since Windows always creates lowercase
  Publisher Ids. For example, `"8WEKYB3D8BBWE".parse::<PublisherId>()` displays and serializes as
  `8wekyb3d8bbwe`, and so does the Publisher Id of a parsed `PackageFamilyName`.
  `PublisherId::try_from` lowercases its bytes too. Publisher Ids still compare case-insensitively.
  ([#33](https://github.com/russellbanks/package-family-name/pull/33))
- Cloning a `PackageFamilyName` is about 30 times faster, because it no longer allocates.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))

### Removed

- `PackageFamilyName` no longer implements `Default`. Its default value had an empty package name,
  which Windows doesn't allow.
  ([#24](https://github.com/russellbanks/package-family-name/pull/24))
- `PublisherId` no longer implements `Default`. Its default value, `0000000000000`, wasn't derived
  from any publisher but couldn't be told apart from a real Publisher Id.
  ([#26](https://github.com/russellbanks/package-family-name/pull/26))

## [3.0.1] - 2026-12-04

### Changed

- `PackageFamilyName::new` and `PublisherId::new` are about 4 times faster.
  ([#20](https://github.com/russellbanks/package-family-name/pull/20))
- `PublisherId` prints as a string in `Debug` output, such as `PublisherId("8wekyb3d8bbwe")`,
  instead of as a byte array. This also applies to `PackageFamilyName`'s `Debug` output.
  ([#15](https://github.com/russellbanks/package-family-name/pull/15))
- Serializing a `PackageFamilyName` no longer allocates an intermediate `String`.
  ([#13](https://github.com/russellbanks/package-family-name/pull/13))

### Fixed

- Parsing a `PackageFamilyName` whose package name contains an underscore, such as
  `Package_Name_8wekyb3d8bbwe`, no longer fails with `InvalidLength`.
  ([#19](https://github.com/russellbanks/package-family-name/pull/19))
- `PackageFamilyName` and `PublisherId` can be deserialized from owned strings, such as with
  `serde_json::from_value`. These previously failed with "expected a borrowed string".
  ([#13](https://github.com/russellbanks/package-family-name/pull/13))
- Publisher Ids whose last character can't occur in a real Publisher Id, such as `8wekyb3d8bbwz`,
  are rejected with `PublisherIdError::InvalidCharacters`. Only `0 2 4 6 8 a c e g j m p r t w y`
  can appear last, because the final character holds 4 bits followed by a zero padding bit.
  ([#17](https://github.com/russellbanks/package-family-name/pull/17))
- `PublisherId::try_from` rejects uppercase `I`, `L`, `O` and `U`, matching `FromStr`.
  ([#12](https://github.com/russellbanks/package-family-name/pull/12))
- `PackageFamilyName::new` is documented as the equivalent of `PackageFamilyNameFromId` rather than
  its inverse, and the docs point to the `PackageFamilyName` field of `Get-AppxPackage` rather than
  `PackageFullName`.
  ([#14](https://github.com/russellbanks/package-family-name/pull/14))

[Unreleased]: https://github.com/russellbanks/package-family-name/compare/v4.2.0...HEAD
[4.2.0]: https://github.com/russellbanks/package-family-name/compare/v4.1.0...v4.2.0
[4.1.0]: https://github.com/russellbanks/package-family-name/compare/v4.0.0...v4.1.0
[4.0.0]: https://github.com/russellbanks/package-family-name/compare/v3.0.1...v4.0.0
[3.0.1]: https://github.com/russellbanks/package-family-name/compare/v3.0.0...v3.0.1
