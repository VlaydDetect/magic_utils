#![cfg(feature = "derive")]

use magic_utils::EnumTable;

#[derive(Debug, EnumTable, PartialEq)]
enum Key {
    Alpha,
    #[magic(disabled)]
    #[allow(dead_code)]
    Skipped(String),
    Beta,
}

#[derive(Debug, PartialEq)]
struct Item(i32);

#[test]
fn table_iterators_preserve_order_and_move_non_clone_values() {
    let mut table = KeyTable::new(Item(1), Item(2));
    assert_eq!(
        table.iter().collect::<Vec<_>>(),
        [(Key::Alpha, &Item(1)), (Key::Beta, &Item(2))]
    );
    assert_eq!((&table).into_iter().count(), 2);

    for (_, value) in table.iter_mut() {
        value.0 += 1;
    }
    for (_, value) in &mut table {
        value.0 *= 10;
    }
    assert_eq!(
        table.into_iter().collect::<Vec<_>>(),
        [(Key::Alpha, Item(20)), (Key::Beta, Item(30))]
    );
}
