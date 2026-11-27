# enum-string-conversion Specification

## Purpose

Defines how Magic Utils converts strings and enum variants, including naming rules, fallback behavior, and compile-time diagnostics for ambiguous inputs.

## Requirements

### Requirement: Preserve fallible conversion by default

Without `#[magic(infallible)]`, `EnumString` SHALL expose `FromStr` and `TryFrom<&str>` with `ParseError` or the configured error type.

#### Scenario: Unknown input without fallback

- **WHEN** the input matches no active alias and the enum has no fallback
- **THEN** both conversions return `ParseError::VariantNotFound` or the result of the configured error factory.

#### Scenario: Fallback with a configured error type

- **WHEN** a valid fallback is present and the enum specifies `parse_err_ty`
- **THEN** the generated error type remains the specified type, and unknown input returns the fallback without calling the error factory.

#### Scenario: Incomplete custom error configuration

- **WHEN** an error factory has no error type, or the enum specifies an error type and has neither a factory nor a fallback
- **THEN** the derive reports a compile-time attribute error.

### Requirement: Opt in to infallible conversion

`#[magic(infallible)]` SHALL generate `From<&str>` and `FromStr<Err = Infallible>` when exactly one valid fallback exists and neither custom error attribute is present.

#### Scenario: Known and unknown strings

- **WHEN** an opted-in enum converts a known alias or an unknown string
- **THEN** `From<&str>` returns the matched or fallback variant, respectively, and `FromStr` and the standard `TryFrom<&str>` return the same value in `Ok`.

#### Scenario: Conflicting options

- **WHEN** the opt-in is combined with a custom error attribute, or the fallback is absent, invalid, or duplicated
- **THEN** the derive reports a compile-time error at the relevant declaration.

### Requirement: Keep generated input bindings independent of consumer constants

Generated conversions SHALL work in modules containing a constant named `s`.

#### Scenario: Consumer constant and mixed-case input

- **WHEN** a module defines a lowercase `s` constant and a derived enum accepts ASCII-insensitive aliases
- **THEN** normal and PHF-enabled conversion resolve the input as expected, including a mixed-case alias.

### Requirement: Diagnose overlapping aliases on request

`#[magic(strict_aliases)]` SHALL diagnose any accepted spelling that can map to different active variants and identify both source locations. Exact aliases intersect by equality. An ASCII-insensitive alias intersects by ASCII case-folded equality.

#### Scenario: Exact and insensitive aliases overlap

- **WHEN** one active variant accepts `GET` case-sensitively and another accepts `get` case-insensitively in strict mode
- **THEN** expansion reports both competing aliases before either backend is generated.

#### Scenario: Duplicate aliases of a single variant

- **WHEN** identical spellings refer to the same variant in strict mode
- **THEN** both backends accept the spelling and produce the same variant without a duplicate-key diagnostic.

#### Scenario: Different exact spellings

- **WHEN** two active variants accept distinct case-sensitive strings, or a competing variant is disabled
- **THEN** strict alias checking allows the remaining accepted spellings.

### Requirement: Import Serde naming only by explicit opt-in

`#[magic(serde)]` SHALL import enum-level Serde `rename_all` and variant-level `rename` and `alias` into Magic Utils naming. The supported output derives SHALL use serialization names and `EnumString` and `EnumMessage` serialization metadata SHALL use deserialization names and aliases. Without the opt-in, Serde attributes SHALL leave Magic Utils names unchanged.

#### Scenario: Directional naming with legacy aliases

- **WHEN** an opted-in variant specifies Serde names `wire-out` for serialization and `wire-in` for deserialization and aliases `legacy-in`
- **THEN** its static output name is `wire-out`, while `EnumString` accepts `wire-in` and `legacy-in` and serialization metadata lists accepted names.

#### Scenario: Magic Utils naming overrides

- **WHEN** both naming conventions are present
- **THEN** variant-level Magic Utils naming takes precedence, then the directional Serde variant name, then Magic Utils enum casing, then directional Serde enum casing, then the Rust name.
- **AND** Serde aliases remain accepted even when Magic Utils supplies the primary spelling.

#### Scenario: Explicit opt-in boundary

- **WHEN** an enum declares Serde naming attributes without `#[magic(serde)]`
- **THEN** its existing Magic Utils conversions and metadata use the same names as they would in the absence of Serde attributes.
