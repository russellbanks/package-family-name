use alloc::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

use super::{PackageFamilyName, PackageName, PublisherId};

/// 3 to 50 ASCII letters, digits, `.` and `-`, not ending in `.`.
///
/// JSON Schema patterns can't portably express the rules against reserved device names and
/// Punycode, so the schema accepts a few names that parsing rejects.
const PACKAGE_NAME_PATTERN: &str = "^[A-Za-z0-9.-]{2,49}[A-Za-z0-9-]$";

/// 13 Crockford Base32 characters, case-insensitive, with an even last character.
const PUBLISHER_ID_PATTERN: &str =
    "^[0-9A-HJKMNP-TV-Za-hjkmnp-tv-z]{12}[02468ACEGJMPRTWYacegjmprtwy]$";

/// [`PACKAGE_NAME_PATTERN`] and [`PUBLISHER_ID_PATTERN`] joined by an underscore.
const PACKAGE_FAMILY_NAME_PATTERN: &str = "^[A-Za-z0-9.-]{2,49}[A-Za-z0-9-]_[0-9A-HJKMNP-TV-Za-hjkmnp-tv-z]{12}[02468ACEGJMPRTWYacegjmprtwy]$";

impl JsonSchema for PackageFamilyName {
    fn schema_name() -> Cow<'static, str> {
        "PackageFamilyName".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "package_family_name::PackageFamilyName".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A Package Family Name, such as `Microsoft.PowerShell_8wekyb3d8bbwe`.",
            "type": "string",
            "minLength": PackageName::MIN_LENGTH + 1 + PublisherId::LENGTH,
            "maxLength": PackageName::MAX_LENGTH + 1 + PublisherId::LENGTH,
            "pattern": PACKAGE_FAMILY_NAME_PATTERN,
        })
    }
}

impl JsonSchema for PackageName {
    fn schema_name() -> Cow<'static, str> {
        "PackageName".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "package_family_name::PackageName".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "The name of a package identity, such as `Microsoft.PowerShell`.",
            "type": "string",
            "minLength": PackageName::MIN_LENGTH,
            "maxLength": PackageName::MAX_LENGTH,
            "pattern": PACKAGE_NAME_PATTERN,
        })
    }
}

impl JsonSchema for PublisherId {
    fn schema_name() -> Cow<'static, str> {
        "PublisherId".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "package_family_name::PublisherId".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A Publisher Id, such as `8wekyb3d8bbwe`.",
            "type": "string",
            "minLength": PublisherId::LENGTH,
            "maxLength": PublisherId::LENGTH,
            "pattern": PUBLISHER_ID_PATTERN,
        })
    }
}

#[cfg(test)]
mod tests {
    use alloc::{format, string::String, vec::Vec};
    use core::str::FromStr;

    use regex::Regex;
    use schemars::{JsonSchema, SchemaGenerator, json_schema};

    use super::{PUBLISHER_ID_PATTERN, PackageFamilyName, PackageName, PublisherId};

    /// Package names that fail to parse only because of a rule the schema can't express.
    const SCHEMA_ONLY_NAMES: [&str; 4] = ["CON", "nul.app", "xn--app", "App.XN--Name"];

    const PACKAGE_NAMES: [&str; 16] = [
        "Microsoft.PowerShell",
        "abc",
        "A-1.b-2",
        ".abc",
        "abcd.",
        "ab",
        "a_b",
        "café",
        "app name",
        "",
        "con1",
        "xn-app",
        "app.xn-",
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx",
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxy",
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
    ];

    const PUBLISHER_IDS: [&str; 12] = [
        "8wekyb3d8bbwe",
        "8WEKYB3D8BBWE",
        "26gmypax28ghe",
        "0000000000000",
        "zzzzzzzzzzzzy",
        "zzzzzzzzzzzzz",
        "8wekyb3d8bbw",
        "8wekyb3d8bbwee",
        "iwekyb3d8bbwe",
        "8wekyb3d8bbwu",
        "8wekyb3d8bb_e",
        "",
    ];

    /// Checks that a type's schema accepts every input that parses, and only rejects inputs that
    /// don't. Inputs starting with one of [`SCHEMA_ONLY_NAMES`] may be accepted without parsing.
    fn assert_schema_matches_parsing<T: JsonSchema + FromStr>(inputs: &[String]) {
        let schema = T::json_schema(&mut SchemaGenerator::default());
        let pattern = Regex::new(schema.get("pattern").unwrap().as_str().unwrap()).unwrap();
        let min_length = schema.get("minLength").unwrap().as_u64().unwrap();
        let max_length = schema.get("maxLength").unwrap().as_u64().unwrap();
        let lengths = min_length..=max_length;

        for input in inputs {
            let length = input.chars().count() as u64;

            // The pattern alone should enforce the length bounds
            if pattern.is_match(input) {
                assert!(lengths.contains(&length), "{input:?}");
            }

            let schema_accepts = pattern.is_match(input) && lengths.contains(&length);

            if input.parse::<T>().is_ok() {
                assert!(schema_accepts, "{input:?}");
            } else if schema_accepts {
                assert!(
                    SCHEMA_ONLY_NAMES.iter().any(|name| input.starts_with(name)),
                    "{input:?}"
                );
            }
        }
    }

    #[test]
    fn package_name_schema_matches_parsing() {
        let inputs = PACKAGE_NAMES
            .into_iter()
            .chain(SCHEMA_ONLY_NAMES)
            .map(String::from)
            .collect::<Vec<_>>();

        assert_schema_matches_parsing::<PackageName>(&inputs);
    }

    #[test]
    fn publisher_id_schema_matches_parsing() {
        assert_schema_matches_parsing::<PublisherId>(&PUBLISHER_IDS.map(String::from));
    }

    #[test]
    fn package_family_name_schema_matches_parsing() {
        let inputs = PACKAGE_NAMES
            .into_iter()
            .chain(SCHEMA_ONLY_NAMES)
            .flat_map(|name| PUBLISHER_IDS.map(|id| format!("{name}_{id}")))
            .chain(["Microsoft.PowerShell".into(), "_8wekyb3d8bbwe".into()])
            .collect::<Vec<_>>();

        assert_schema_matches_parsing::<PackageFamilyName>(&inputs);
    }

    #[test]
    fn subschema_is_a_reference() {
        let mut generator = SchemaGenerator::default();

        assert_eq!(
            generator.subschema_for::<PublisherId>(),
            json_schema!({ "$ref": "#/$defs/PublisherId" })
        );
        assert_eq!(
            generator.definitions()["PublisherId"],
            *json_schema!({
                "description": "A Publisher Id, such as `8wekyb3d8bbwe`.",
                "type": "string",
                "minLength": 13,
                "maxLength": 13,
                "pattern": PUBLISHER_ID_PATTERN,
            })
            .as_value()
        );
    }
}
