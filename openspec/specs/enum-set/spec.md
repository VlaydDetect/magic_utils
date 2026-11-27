# enum-set Specification

## Purpose

Provides a compact enum-specific set for storing and combining membership in the known variants of a unit enum.

## Requirements

### Requirement: Derive a set for a closed enum

`#[derive(EnumSet)]` SHALL generate an enum-specific `<Enum>Set` type for a unit enum, including empty enums. Membership SHALL use variant identity and include all compiled variants. Deriving for a payload enum SHALL produce a compile-time diagnostic.

#### Scenario: Declared values and numeric representations differ

- **WHEN** a unit enum uses sparse discriminants or includes a variant marked `#[magic(disabled)]`
- **THEN** each compiled variant has independent membership in its generated set.

#### Scenario: More variants than one storage word

- **WHEN** a unit enum declares at least 65 active variants
- **THEN** membership for variants at ordinals 63 and 64 remains independent.

#### Scenario: Empty key domain

- **WHEN** the consumer derives a set for an empty enum
- **THEN** a new set is empty and iteration yields no entries.

### Requirement: Manage and combine set membership

An enum set SHALL provide empty construction, membership checks, insertion, removal, union, intersection, and iteration without heap allocation. Insert and remove SHALL report whether membership changed, and iteration SHALL yield members in declaration order.

#### Scenario: Insert or remove a key twice

- **WHEN** the same key is inserted twice and removed twice
- **THEN** only the first insertion and first removal report a change.

#### Scenario: Combine sets and iterate

- **WHEN** two sets have overlapping but different members
- **THEN** union contains members from either set, intersection contains only shared members, and both iterate in declaration order.
