#![cfg(feature = "derive")]

use magic_utils::{EnumString, ParseError};

#[allow(non_upper_case_globals)]
const s: &str = "consumer constant";

#[derive(Debug, PartialEq)]
struct CustomError(String);

fn custom_error(value: &str) -> CustomError {
    CustomError(value.into())
}

#[test]
fn fallible_conversion_preserves_default_and_custom_errors() {
    #[derive(Debug, EnumString, PartialEq)]
    enum DefaultError {
        Known,
    }

    #[derive(Debug, EnumString, PartialEq)]
    #[magic(parse_err_ty = CustomError, parse_err_fn = custom_error)]
    enum Custom {
        Known,
    }

    assert_eq!(DefaultError::try_from(s), Err(ParseError::VariantNotFound));
    assert_eq!(s.parse::<Custom>(), Err(CustomError(s.into())));
}

#[test]
fn fallback_preserves_a_custom_error_type() {
    #[derive(Debug, EnumString, PartialEq)]
    #[magic(ascii_case_insensitive, parse_err_ty = CustomError)]
    enum Value {
        Known,
        #[magic(default)]
        Other {
            raw: String,
        },
    }

    let known: Result<Value, CustomError> = "kNoWn".parse();
    let other: Result<Value, CustomError> = Value::try_from(s);
    assert_eq!(known, Ok(Value::Known));
    assert_eq!(other, Ok(Value::Other { raw: s.into() }));
}

#[test]
#[allow(clippy::unnecessary_fallible_conversions)]
fn infallible_mode_implements_from_and_blanket_try_from() {
    use core::convert::Infallible;

    #[derive(Debug, EnumString, PartialEq)]
    #[magic(infallible)]
    enum Value {
        Known,
        #[magic(default)]
        Other(String),
    }

    let parsed: Result<Value, Infallible> = "Known".parse();
    let converted: Result<Value, Infallible> = Value::try_from(s);
    assert_eq!(parsed, Ok(Value::Known));
    assert_eq!(converted, Ok(Value::Other(s.into())));
    assert_eq!(Value::from("Known"), Value::Known);
}

#[test]
#[allow(clippy::duplicated_attributes)]
fn strict_aliases_keep_distinct_exact_spellings_and_skip_disabled_variants() {
    #[derive(Debug, EnumString, PartialEq)]
    #[magic(strict_aliases)]
    enum Value {
        #[magic(serialize = "GET", serialize = "GET")]
        Upper,
        #[magic(serialize = "get")]
        Lower,
        #[allow(dead_code)]
        #[magic(disabled, serialize = "GET", ascii_case_insensitive)]
        Disabled,
    }

    assert_eq!(Value::try_from("GET"), Ok(Value::Upper));
    assert_eq!(Value::try_from("get"), Ok(Value::Lower));
}

#[test]
fn without_strict_aliases_the_first_matching_variant_still_wins() {
    #[derive(Debug, EnumString, PartialEq)]
    enum Value {
        #[magic(serialize = "GET", ascii_case_insensitive)]
        First,
        #[magic(serialize = "get")]
        Second,
    }

    assert_eq!(Value::try_from("get"), Ok(Value::First));
}

#[cfg(feature = "phf")]
#[test]
#[allow(clippy::duplicated_attributes)]
fn strict_phf_aliases_deduplicate_folded_keys_of_one_variant() {
    #[derive(Clone, Debug, EnumString, PartialEq)]
    #[magic(use_phf, strict_aliases)]
    enum Value {
        #[magic(
            serialize = "get",
            serialize = "GET",
            serialize = "get",
            ascii_case_insensitive
        )]
        Get,
    }

    for input in ["get", "GET", "GeT"] {
        assert_eq!(Value::try_from(input), Ok(Value::Get));
    }
}

#[cfg(feature = "phf")]
#[test]
fn phf_supports_case_insensitivity_and_fallback_with_a_consumer_constant() {
    #[derive(Clone, Debug, EnumString, PartialEq)]
    #[magic(use_phf, ascii_case_insensitive, parse_err_ty = CustomError, parse_err_fn = custom_error)]
    enum Value {
        Known,
        #[magic(default)]
        Other(String),
    }

    for input in ["Known", "known", "KNOWN", "kNoWn"] {
        let known: Result<Value, CustomError> = input.parse();
        assert_eq!(known, Ok(Value::Known));
    }
    let other: Result<Value, CustomError> = Value::try_from(s);
    assert_eq!(other, Ok(Value::Other(s.into())));
}
