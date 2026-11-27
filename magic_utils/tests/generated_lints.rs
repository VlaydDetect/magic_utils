//! A downstream crate using strict documentation and constructor lints.
#![cfg(feature = "derive")]
#![forbid(missing_docs)]
#![deny(clippy::too_many_arguments)]

use magic_utils::{EnumTable, EnumTryAs};

/// A value with a tuple variant and a unit variant.
#[derive(EnumTryAs)]
pub enum Value {
    /// Contains an integer.
    Integer(i32),
    /// Contains no value.
    Empty,
}

#[test]
fn generated_tuple_accessors_work_under_missing_docs() {
    let mut value = Value::Integer(10);
    assert_eq!(value.try_as_integer_ref(), Some(&10));
    *value.try_as_integer_mut().unwrap() += 1;
    assert_eq!(value.try_as_integer(), Some(11));
    assert_eq!(Value::Empty.try_as_integer(), None);
}

#[test]
fn wide_table_has_one_constructor_argument_per_variant() {
    #[derive(EnumTable)]
    enum Slot {
        A,
        B,
        C,
        D,
        E,
        F,
        G,
        H,
    }

    let table = SlotTable::new(1, 2, 3, 4, 5, 6, 7, 8);
    let slots = [
        Slot::A,
        Slot::B,
        Slot::C,
        Slot::D,
        Slot::E,
        Slot::F,
        Slot::G,
        Slot::H,
    ];
    assert_eq!(slots.map(|slot| table[slot]), [1, 2, 3, 4, 5, 6, 7, 8]);
}
