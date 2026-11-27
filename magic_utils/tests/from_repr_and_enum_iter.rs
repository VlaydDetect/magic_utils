#![cfg(feature = "derive")]
#![allow(dead_code)]

use magic_utils::{EnumIter, FromRepr, IntoEnumIterator};

struct Option;
struct Iterator;
struct ExactSizeIterator;
struct DoubleEndedIterator;
struct Clone;
struct Some;
struct None;

#[test]
fn from_repr_accepts_defaultable_borrowed_payloads() {
    #[derive(Debug, PartialEq, FromRepr)]
    #[repr(u8)]
    enum Data<'a> {
        Empty = 2,
        Payload(&'a str) = 4,
    }

    assert_eq!(
        Data::from_repr(4),
        core::option::Option::Some(Data::Payload(""))
    );
    assert_eq!(Data::from_repr(3), core::option::Option::None);
}

#[test]
fn enum_iter_uses_standard_traits_and_option() {
    #[derive(Debug, PartialEq, EnumIter)]
    enum State {
        Started,
        Waiting,
        Finished,
    }

    let mut iter = State::iter();
    assert_eq!(core::iter::ExactSizeIterator::len(&iter), 3);
    assert_eq!(
        core::iter::Iterator::next(&mut iter),
        core::option::Option::Some(State::Started)
    );
    assert_eq!(
        core::iter::DoubleEndedIterator::next_back(&mut iter),
        core::option::Option::Some(State::Finished)
    );
    assert_eq!(
        core::iter::Iterator::size_hint(&iter),
        (1, core::option::Option::Some(1))
    );
    assert_eq!(
        core::clone::Clone::clone(&iter).collect::<Vec<_>>(),
        vec![State::Waiting]
    );
}
