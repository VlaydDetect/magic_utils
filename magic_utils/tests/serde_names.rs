#![cfg(feature = "derive")]

use magic_utils::{AsRefStr, Display, EnumMessage, EnumString, IntoStaticStr, VariantNames};
use serde::de::value::{Error, StrDeserializer};
use serde::{Deserialize, Serialize};

fn deserialize<T: Deserialize<'static>>(input: &'static str) -> Result<T, Error> {
    T::deserialize(StrDeserializer::new(input))
}

#[test]
fn imports_directional_names_and_serde_acronym_casing() {
    #[derive(
        Debug,
        PartialEq,
        Serialize,
        Deserialize,
        AsRefStr,
        Display,
        EnumMessage,
        EnumString,
        IntoStaticStr,
        VariantNames,
    )]
    #[serde(rename_all(serialize = "snake_case", deserialize = "kebab-case"))]
    #[magic(serde, const_into_str)]
    enum Status {
        HTTPReady,
        #[serde(rename(serialize = "wire-out", deserialize = "wire-in"), alias = "old")]
        Renamed,
    }

    assert_eq!(Status::VARIANTS, &["h_t_t_p_ready", "wire-out"]);
    assert_eq!(Status::HTTPReady.to_string(), "h_t_t_p_ready");
    assert_eq!(Status::Renamed.into_str(), "wire-out");
    assert_eq!(Status::Renamed.as_ref(), "wire-out");
    assert_eq!(Status::Renamed.get_serializations(), &["wire-in", "old"]);
    for spelling in ["h-t-t-p-ready", "wire-in", "old"] {
        assert_eq!(
            spelling.parse::<Status>().unwrap(),
            deserialize::<Status>(spelling).unwrap()
        );
    }
}

#[test]
fn explicit_magic_names_win_and_serde_aliases_remain() {
    #[derive(Debug, PartialEq, Deserialize, EnumString, VariantNames)]
    #[serde(rename_all = "camelCase")]
    #[magic(serde, serialize_all = "SCREAMING_SNAKE_CASE")]
    enum Status {
        NewItem,
        #[serde(rename = "serde-override")]
        Renamed,
        #[serde(rename = "serde-name", alias = "old")]
        #[magic(to_string = "magic-name")]
        Other,
    }

    assert_eq!(
        Status::VARIANTS,
        &["NEW_ITEM", "serde-override", "magic-name"]
    );
    assert_eq!("NEW_ITEM".parse::<Status>(), Ok(Status::NewItem));
    assert_eq!("serde-override".parse::<Status>(), Ok(Status::Renamed));
    assert_eq!("old".parse::<Status>(), Ok(Status::Other));
    assert!("serde-name".parse::<Status>().is_err());
}

#[test]
fn serde_attributes_alone_do_not_change_magic_names() {
    #[derive(Debug, PartialEq, Deserialize, EnumString, VariantNames)]
    enum Status {
        #[serde(rename = "ready", alias = "old")]
        Ready,
    }

    assert_eq!(Status::VARIANTS, &["Ready"]);
    assert_eq!("Ready".parse::<Status>(), Ok(Status::Ready));
    assert!("old".parse::<Status>().is_err());
    assert_eq!(deserialize::<Status>("old").unwrap(), Status::Ready);
}

#[cfg(feature = "phf")]
#[test]
fn serde_aliases_share_the_phf_and_linear_candidates() {
    #[derive(Clone, Debug, PartialEq, Deserialize, EnumString)]
    #[magic(serde, use_phf, strict_aliases, ascii_case_insensitive)]
    enum Status {
        #[serde(rename = "ready", alias = "old")]
        Ready,
    }

    for spelling in ["ready", "READY", "rEaDy", "old", "OLD", "oLd"] {
        assert_eq!(spelling.parse::<Status>(), Ok(Status::Ready));
    }
}
