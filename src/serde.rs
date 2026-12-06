use core::{fmt, marker::PhantomData, str::FromStr};

use serde_core::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Visitor},
};

use super::{PackageFamilyName, PackageName, PublisherId};

/// Deserializes any string, borrowed or owned, into `T` via its [`FromStr`] implementation.
struct FromStrVisitor<T> {
    expecting: &'static str,
    marker: PhantomData<T>,
}

impl<T> FromStrVisitor<T> {
    const fn new(expecting: &'static str) -> Self {
        Self {
            expecting,
            marker: PhantomData,
        }
    }
}

impl<T> Visitor<'_> for FromStrVisitor<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(self.expecting)
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
        value.parse().map_err(E::custom)
    }
}

impl Serialize for PackageFamilyName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for PackageFamilyName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(FromStrVisitor::new("a Package Family Name string"))
    }
}

impl Serialize for PackageName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PackageName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(FromStrVisitor::new("a package name string"))
    }
}

impl Serialize for PublisherId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PublisherId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(FromStrVisitor::new("a Publisher Id string"))
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::{PackageFamilyName, PackageName, PublisherId};
    use crate::PackageNameError;

    #[test]
    fn serialize_package_name() {
        let package_name = PackageName::new("Microsoft.PowerShell").unwrap();

        assert_eq!(
            serde_json::to_string(&package_name).unwrap(),
            r#""Microsoft.PowerShell""#
        );
    }

    #[test]
    fn deserialize_package_name() {
        assert_eq!(
            serde_json::from_str::<PackageName>(r#""Microsoft.PowerShell""#).unwrap(),
            PackageName::new("Microsoft.PowerShell").unwrap()
        );

        let value = serde_json::Value::String("Microsoft.PowerShell".into());
        assert_eq!(
            serde_json::from_value::<PackageName>(value).unwrap(),
            PackageName::new("Microsoft.PowerShell").unwrap()
        );
    }

    #[test]
    fn deserialize_invalid_package_name() {
        let error = serde_json::from_str::<PackageName>(r#""CON""#).unwrap_err();

        assert!(
            error
                .to_string()
                .starts_with(&PackageNameError::ReservedName.to_string()),
            "{error}"
        );
    }

    #[test]
    fn serialize() {
        let package_family_name = PackageFamilyName::new(
            "Microsoft.Windows.Photos",
            "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US",
        )
        .unwrap();

        assert_eq!(
            serde_json::to_string(&package_family_name).unwrap(),
            r#""Microsoft.Windows.Photos_8wekyb3d8bbwe""#
        )
    }

    #[test]
    fn deserialize() {
        let package_family_name = PackageFamilyName::new(
            "Microsoft.Windows.Photos",
            "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US",
        )
        .unwrap();
        let json = r#""Microsoft.Windows.Photos_8wekyb3d8bbwe""#;

        assert_eq!(
            serde_json::from_str::<PackageFamilyName>(json).unwrap(),
            package_family_name
        );
    }

    #[test]
    fn deserialize_owned() {
        let package_family_name = PackageFamilyName::new(
            "Microsoft.Windows.Photos",
            "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US",
        )
        .unwrap();
        let value = serde_json::Value::String("Microsoft.Windows.Photos_8wekyb3d8bbwe".into());

        assert_eq!(
            serde_json::from_value::<PackageFamilyName>(value).unwrap(),
            package_family_name
        );
    }

    #[test]
    fn deserialize_publisher_id_owned() {
        let value = serde_json::Value::String("8wekyb3d8bbwe".into());

        assert_eq!(
            serde_json::from_value::<PublisherId>(value).unwrap(),
            "8wekyb3d8bbwe".parse::<PublisherId>().unwrap()
        );
    }

    #[test]
    fn deserialize_too_long() {
        let json = alloc::format!(r#""{}_8wekyb3d8bbwe""#, "a".repeat(51));
        let error = serde_json::from_str::<PackageFamilyName>(&json).unwrap_err();

        assert!(
            error
                .to_string()
                .starts_with(&PackageNameError::TooLong { length: 51 }.to_string()),
            "{error}"
        );
    }

    #[test]
    fn deserialize_invalid() {
        assert!(serde_json::from_str::<PackageFamilyName>(r#""no-underscore""#).is_err());
        assert!(serde_json::from_str::<PublisherId>(r#""short""#).is_err());
        assert!(serde_json::from_str::<PublisherId>("42").is_err());
    }
}
