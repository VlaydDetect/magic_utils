#![cfg(feature = "derive")]

use magic_utils::EnumDiscriminants;

#[test]
fn forwards_attributes_and_inherits_default() {
    #[derive(Default, EnumDiscriminants)]
    #[magic_discriminants(non_exhaustive, doc = "Visible state tags", repr(u8))]
    #[allow(dead_code)]
    enum State {
        #[default]
        Pending,
        Finished(i32),
    }

    assert_eq!(StateDiscriminants::default(), StateDiscriminants::Pending);
    assert_eq!(std::mem::size_of::<StateDiscriminants>(), 1);
    assert_eq!(
        StateDiscriminants::from(State::Finished(2)),
        StateDiscriminants::Finished,
    );
}

#[test]
fn explicit_generated_default_takes_precedence() {
    #[derive(Default, EnumDiscriminants)]
    #[magic_discriminants(derive(::core::default::Default))]
    #[allow(dead_code)]
    enum State {
        #[default]
        Pending,
        #[magic_discriminants(default)]
        Finished,
    }

    assert_eq!(StateDiscriminants::default(), StateDiscriminants::Finished);
}
