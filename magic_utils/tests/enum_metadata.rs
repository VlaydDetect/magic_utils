#![cfg(feature = "derive")]

use magic_utils::{EnumLookup, EnumMetadata, TypedVariantMetadata, VariantMetadata, VariantNames};

#[test]
fn metadata_uses_compiled_rust_variants_in_declaration_order() {
    #[derive(VariantMetadata, VariantNames)]
    #[magic(serialize_all = "snake_case")]
    #[allow(dead_code)]
    enum Status<'a, T, const N: usize> {
        FirstReady,
        #[cfg(any())]
        CfgElided,
        /// Stored reference.
        Borrowed(&'a T),
        Record {
            bytes: [u8; N],
        },
        #[magic(disabled)]
        Disabled,
    }

    type Example<'a> = Status<'a, bool, 2>;
    let value = true;
    assert_eq!(Example::enum_name(), "Status");
    assert_eq!(Example::VARIANT_COUNT, 4);
    assert_eq!(
        Example::VARIANT_NAMES,
        &["FirstReady", "Borrowed", "Record", "Disabled"]
    );
    assert_eq!(Example::VARIANTS[0], "first_ready");
    for (index, instance) in [
        Example::FirstReady,
        Example::Borrowed(&value),
        Example::Record { bytes: [0, 1] },
        Example::Disabled,
    ]
    .into_iter()
    .enumerate()
    {
        let info = instance.variant_info();
        assert_eq!(instance.variant_name(), Example::VARIANT_NAMES[index]);
        assert_eq!(instance.variant_index(), index);
        assert_eq!(info.index(), index);
        assert_eq!(info.name(), instance.variant_name());
    }
    assert_eq!(
        Example::VARIANT_INFOS[1].description(),
        Some("Stored reference.")
    );
}

#[test]
fn empty_enum_has_no_variants() {
    #[derive(VariantMetadata)]
    enum Empty {}

    assert_eq!(Empty::enum_name(), "Empty");
    assert_eq!(Empty::VARIANT_COUNT, 0);
    assert!(Empty::VARIANT_NAMES.is_empty());
    assert!(Empty::VARIANT_INFOS.is_empty());
}

#[test]
fn typed_metadata_is_shared_by_values_with_borrowed_payloads() {
    const RECORDS: u16 = 200;
    struct Info<T> {
        code: T,
        message: &'static str,
    }

    #[derive(VariantMetadata)]
    #[magic(metadata = Info<u16>)]
    enum Case<'a> {
        #[magic(meta(code = RECORDS, message = "OK"))]
        Ok,
        #[magic(meta(code = 404, message = "Not Found"), disabled)]
        NotFound(&'a str),
    }

    let path = String::from("/item");
    let Case::NotFound(payload) = Case::NotFound(path.as_str()) else {
        unreachable!()
    };
    assert_eq!(payload, "/item");
    assert_eq!(Case::Ok.metadata().code, 200);
    assert_eq!(Case::NotFound(payload).metadata().message, "Not Found");
    assert!(core::ptr::eq(
        Case::NotFound(payload).metadata(),
        Case::NotFound("/other").metadata()
    ));
}

#[test]
fn numeric_lookup_preserves_explicit_codes_and_shares_static_records() {
    #[repr(C, packed)]
    struct Info {
        padding: u8,
        code: u16,
        message: &'static str,
    }

    #[derive(EnumLookup, VariantMetadata)]
    #[magic(metadata = Info, lookup(field = code, type = u16))]
    enum Status {
        #[magic(meta(padding = 0, code = 404, message = "Not Found"))]
        NotFound = 7,
        #[magic(meta(padding = 0, code = 200, message = "OK"))]
        Ok = 42,
    }

    assert!(matches!(Status::from_code(200), Some(Status::Ok)));
    assert!(matches!(Status::from_code(404), Some(Status::NotFound)));
    let record = Status::lookup_by_code(404).unwrap();
    let code = record.code;
    let message = record.message;
    assert_eq!(code, 404);
    assert_eq!(message, "Not Found");
    assert_eq!(Status::NotFound.variant_index(), 0);
    assert_eq!(Status::Ok.variant_index(), 1);
    assert!(core::ptr::eq(
        Status::NotFound.metadata(),
        Status::lookup_by_code(404).unwrap()
    ));
    assert!(Status::from_code(0).is_none());
    assert!(Status::lookup_by_code(0).is_none());
}

#[test]
fn string_lookup_works_for_variants_with_payloads_and_borrowed_keys() {
    struct Info {
        id: &'static str,
    }

    #[derive(EnumLookup, VariantMetadata)]
    #[magic(metadata = Info, lookup(field = id, type = &'static str))]
    enum Message<'a> {
        #[magic(meta(id = "hello"))]
        Hello(&'a str),
    }

    let key = String::from("hello");
    let message = Message::Hello(key.as_str());
    let Message::Hello(payload) = message;
    assert_eq!(payload, "hello");
    let found = Message::lookup_by_id(&key).unwrap();
    assert_eq!(found.id, "hello");
    assert!(core::ptr::eq(found, message.metadata()));
    assert!(Message::lookup_by_id("HELLO").is_none());
}

#[test]
fn empty_metadata_lookup_returns_none() {
    struct Info {
        code: u8,
    }

    #[derive(EnumLookup, VariantMetadata)]
    #[magic(metadata = Info, lookup(field = code, type = u8))]
    enum Empty {}

    assert!(Empty::lookup_by_code(0).is_none());
    assert!(Empty::from_code(0).is_none());
}
