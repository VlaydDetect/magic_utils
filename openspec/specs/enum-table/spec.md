# enum-table Specification

## Purpose

Lets consumers traverse values in generated enum-indexed tables in a predictable order, with borrowing or ownership appropriate to the operation.

## Requirements

### Requirement: Traverse table entries in declaration order

Generated `EnumTable` types SHALL provide `iter()`, `iter_mut()`, and `IntoIterator` for owned tables and shared and mutable references. Each item SHALL pair an enum variant with its shared, mutable, or owned value. Disabled variants SHALL be skipped.

#### Scenario: Read an enum table in order

- **WHEN** a consumer iterates a table containing active variants on either side of a disabled one
- **THEN** iteration yields the active entries in declaration order.

#### Scenario: Mutate and consume entries

- **WHEN** a consumer mutates entries through the mutable iterator and later consumes the table containing non-`Clone` values
- **THEN** the owning iterator yields the updated values by move, once per entry.

### Requirement: Support a wide generated constructor under Clippy

A generated table constructor SHALL remain usable under denied `clippy::too_many_arguments` when its enum has more variants than the lint threshold.

#### Scenario: Table with eight active variants

- **WHEN** a consumer derives a table with eight active variants and enables the deny-level lint
- **THEN** the constructor compiles and accepts one argument per active variant.
