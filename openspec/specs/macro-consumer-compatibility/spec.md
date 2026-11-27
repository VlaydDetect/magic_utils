# macro-consumer-compatibility Specification

## Purpose

Defines compatibility requirements for the generated implementations and methods that compile within downstream scopes and lint configurations.

## Requirements

### Requirement: Resolve standard iterator paths independently of the consumer scope

Generated `EnumIter` implementations SHALL use the standard iterator traits and option constructors even when the consumer shadows their unqualified names.

#### Scenario: Shadowed iterator names

- **WHEN** the consumer defines or imports names such as `Iterator`, `DoubleEndedIterator`, `Some`, or `None`
- **THEN** the derived iterator still compiles and supports forward, backward, and exact-size iteration through the standard interfaces.

### Requirement: Document generated EnumTryAs accessors

`EnumTryAs` SHALL attach documentation to the generated owning, shared, and mutable methods.

#### Scenario: Public enum under forbid missing docs

- **WHEN** a documented public enum derives `EnumTryAs` in a crate with `#![forbid(missing_docs)]`
- **THEN** the generated methods compile under that lint and describe their matching and non-matching behavior.

### Requirement: Identify generated implementations

Generated implementations for `EnumTable`, `EnumTryAs`, `VariantArray`, and `VariantNames` SHALL be marked as automatically derived.

#### Scenario: Inspect derived implementations

- **WHEN** the relevant macro output is inspected
- **THEN** the generated impl blocks have `#[automatically_derived]`.
