# enum-representation Specification

## Purpose

Defines how consumers derive discriminant enums and recover variants from explicit numeric representations while preserving Rust's type and attribute semantics.

## Requirements

### Requirement: Forward discriminant type attributes

`EnumDiscriminants` SHALL accept Rust path, name-value and list attributes inside enum-level `#[magic_discriminants(...)]` and apply them to the generated type. Existing controls for derive, name, and visibility SHALL retain their meaning.

#### Scenario: Path and name-value attributes

- **WHEN** an enum marks its generated discriminant with `non_exhaustive` and a `doc = "..."` attribute
- **THEN** both attributes appear on the generated discriminant type.

### Requirement: Propagate a source default variant

`EnumDiscriminants` SHALL provide `Default` on the generated type when the source selects a default variant. It SHALL reuse an explicit `Default` derive, and an explicitly selected default on the generated type SHALL take precedence.

#### Scenario: Derive a discriminant from a defaulted enum

- **WHEN** a source enum marks one variant with `#[default]` and leaves the generated type's default implicit
- **THEN** the generated discriminant's `default()` returns the corresponding variant.

#### Scenario: Preserve explicit generated default

- **WHEN** a consumer explicitly requests `Default` and selects a default on the generated discriminant
- **THEN** the generated type has one default implementation and uses that selection.

### Requirement: Support lifetimes in FromRepr

`FromRepr` SHALL accept lifetime parameters when the generated construction satisfies Rust's type constraints. It SHALL use the standard `Option<Self>` regardless of names imported by the consumer.

#### Scenario: Data enum with a lifetime

- **WHEN** a borrowed payload implements the requirements for default construction and the consumer defines its own `Option`
- **THEN** `from_repr` constructs the matching variant with its default payload and returns standard `None` for an unknown discriminant.
