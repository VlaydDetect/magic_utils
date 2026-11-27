#![cfg(feature = "derive")]

use magic_utils::EnumSet;

#[test]
fn set_uses_variant_identity_and_iterates_in_declaration_order() {
    #[derive(EnumSet, Debug, PartialEq)]
    #[repr(u16)]
    enum Key {
        A = 400,
        #[magic(disabled)]
        B = 10,
        C = 200,
    }

    let mut left = KeySet::default();
    assert!(left.is_empty());
    assert!(left.insert(Key::C));
    assert!(!left.insert(Key::C));
    assert!(left.insert(Key::A));
    assert!(left.contains(Key::C));

    let mut right = KeySet::new();
    assert!(right.insert(Key::B));
    assert!(right.insert(Key::C));
    assert_eq!(
        left.union(&right).iter().collect::<Vec<_>>(),
        [Key::A, Key::B, Key::C]
    );
    assert_eq!(
        left.intersection(&right).iter().collect::<Vec<_>>(),
        [Key::C]
    );
    assert!(left.remove(Key::C));
    assert!(!left.remove(Key::C));
}

#[test]
fn set_handles_empty_and_generic_unit_enums() {
    #[derive(EnumSet)]
    enum Empty {}

    assert!(EmptySet::new().is_empty());
    assert_eq!(EmptySet::new().iter().count(), 0);

    #[derive(EnumSet, Debug, PartialEq)]
    enum Side<const N: usize = 2> {
        Left,
        Right,
    }

    let mut sides = SideSet::<3>::new();
    sides.insert(Side::Right);
    assert!(!sides.contains(Side::Left));
    assert_eq!(sides.iter().collect::<Vec<_>>(), [Side::<3>::Right]);
}

#[test]
fn set_bits_at_a_word_boundary_are_independent() {
    #[derive(EnumSet, Debug, PartialEq)]
    #[allow(dead_code)]
    enum Wide {
        V0,
        V1,
        V2,
        V3,
        V4,
        V5,
        V6,
        V7,
        V8,
        V9,
        V10,
        V11,
        V12,
        V13,
        V14,
        V15,
        V16,
        V17,
        V18,
        V19,
        V20,
        V21,
        V22,
        V23,
        V24,
        V25,
        V26,
        V27,
        V28,
        V29,
        V30,
        V31,
        V32,
        V33,
        V34,
        V35,
        V36,
        V37,
        V38,
        V39,
        V40,
        V41,
        V42,
        V43,
        V44,
        V45,
        V46,
        V47,
        V48,
        V49,
        V50,
        V51,
        V52,
        V53,
        V54,
        V55,
        V56,
        V57,
        V58,
        V59,
        V60,
        V61,
        V62,
        V63,
        V64,
    }

    let mut set = WideSet::new();
    assert!(set.insert(Wide::V64));
    assert!(!set.contains(Wide::V63));
    assert!(set.insert(Wide::V63));
    assert_eq!(set.iter().collect::<Vec<_>>(), [Wide::V63, Wide::V64]);
    assert!(set.remove(Wide::V64));
    assert!(set.contains(Wide::V63));
}
