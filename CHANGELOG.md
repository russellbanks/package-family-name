# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `PackageFamilyName` and `PublisherId` implement `Copy`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- `PackageFamilyName::MAX_PACKAGE_NAME_LENGTH`, the longest package name in bytes (50), which
  matches Windows' `PACKAGE_NAME_MAX_LENGTH`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- `PackageFamilyName::package_name` is a `const fn`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))

### Changed

- `PackageFamilyName` stores its package name inline instead of in a `Box<str>`, so this crate no
  longer needs an allocator.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- `PackageFamilyName::new` returns `Result<PackageFamilyName, PackageNameError>` and rejects
  package names longer than 50 bytes with `PackageNameError::TooLong`. Parsing a Package Family
  Name with such a package name fails with `PackageFamilyNameError::PackageName`.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))
- Parsing a `PackageFamilyName` is about twice as fast, cloning one is about 30 times faster, and
  `PackageFamilyName::new` is about 10% faster, because none of them allocate anymore.
  ([#22](https://github.com/russellbanks/package-family-name/pull/22))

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

[Unreleased]: https://github.com/russellbanks/package-family-name/compare/v3.0.1...HEAD
[3.0.1]: https://github.com/russellbanks/package-family-name/compare/v3.0.0...v3.0.1
