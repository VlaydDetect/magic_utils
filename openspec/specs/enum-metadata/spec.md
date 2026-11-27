# enum-metadata Specification

## Purpose

Lets consumers inspect the structure of an enum, attach typed static records to variants, and use selected record fields as lookup keys.

## Requirements

### Requirement: Derive structural variant metadata

`#[derive(VariantMetadata)]` SHALL expose Rust variant names and their count in declaration order and return the current variant's Rust name regardless of its payload. The derive SHALL implement the `EnumMetadata` extension trait with the enum name, zero-based ordinal, and a static descriptor for each variant.

#### Scenario: Enum with different variant shapes

- **WHEN** a derived enum has unit, tuple, and struct variants
- **THEN** `VARIANT_COUNT`, `VARIANT_NAMES`, and `VARIANT_INFOS` describe all compiled variants in declaration order and `variant_info()` describes the current variant.

#### Scenario: Structural and presentation names differ

- **WHEN** an enum has Magic Utils renames and a variant marked `#[magic(disabled)]`
- **THEN** structural metadata includes the disabled variant and preserves Rust identifiers independently of presentation names.

#### Scenario: Configuration removes a variant

- **WHEN** a `cfg` condition removes a variant
- **THEN** the compiled names, descriptors, counts and ordinal positions reflect the remaining declaration order.

#### Scenario: Enum with no variants

- **WHEN** an empty enum derives metadata
- **THEN** the count is zero and the names and descriptor slices are empty.

### Requirement: Expose typed static metadata

With `#[magic(metadata = Type)]`, the derive SHALL expose an immutable static record of the declared type for each compiled variant. Each variant SHALL supply one `#[magic(meta(...))]` record that satisfies the consumer's record definition.

#### Scenario: HTTP status metadata

- **WHEN** the enum declares `StatusInfo` and a variant supplies `code = 404, message = "Not Found"`
- **THEN** the variant's `metadata()` returns a shared static `StatusInfo` with those values.

#### Scenario: Incomplete or invalid record

- **WHEN** a compiled variant lacks a record, repeats an annotation, or supplies a missing, unknown, or mistyped field
- **THEN** compilation fails and identifies the relevant record or variant.

### Requirement: Look up typed metadata by a declared key

`EnumLookup` SHALL use a declared integer or static string field from the same typed records used by `metadata()`. It SHALL generate `lookup_by_<field>` and, for unit enums, `from_<field>`. Unknown keys SHALL return `None`.

#### Scenario: Reverse lookup of an external numeric code

- **WHEN** a unit enum gives `NotFound` the unique code `404`
- **THEN** `lookup_by_code(404)` returns its typed record and `from_code(404)` returns `Some(NotFound)`, including after variant reordering.

#### Scenario: Look up a variant that needs a payload

- **WHEN** a metadata key identifies a variant that carries data
- **THEN** the metadata lookup returns its record without needing a payload value.

#### Scenario: Exact string lookup

- **WHEN** a static string key differs from the input in case or spelling
- **THEN** lookup returns `None` unless another key exactly equals that input.

#### Scenario: Duplicate or missing field key

- **WHEN** two variants declare equivalent keys or a variant omits the selected field
- **THEN** compilation fails with locations for the conflicting keys or the missing field's record.
