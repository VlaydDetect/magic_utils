# Design

## Context

See [proposal.md](proposal.md) for the change scope. The two workspace crates share enum attribute parsing and generate public trait implementations through `magic_utils_macros`. `VariantNames` returns presentation names, `EnumCount` omits disabled variants, and the current `VariantMetadata` trait has no derive. `EnumTable` stores one field per active unit variant. `EnumString` builds separate linear and PHF match paths.

## Goals / Non-Goals

**Goals**

- Land the dependency and compatibility work before extending the generated APIs.
- Give consumers predictable naming, stable user-assigned keys, and structural metadata that works for enums with payloads.
- Keep new behavior opt-in and exercise macros from consuming crates.

**Non-Goals**

- Changing existing consumers' error type by enabling infallible parsing by default.
- Treating variant ordinal positions or in-memory representations as serialized IDs.
- Adding dependencies to the runtime library for Serde or committing to a released trait delegation API.

## Decisions

### Upstream adoption

Treat `c8d6241` as the source baseline and `a078a782` as the reviewed target. Apply the `syn` 3 and lockfile change as its own stage. Retain `extra-traits` while local derives need AST equality and hashing. Review upstream patches as behaviors: discriminant attribute forwarding and default propagation (#461, #474), generated impl annotations and qualification (#462, #469, #491), wide table and public accessor lints (#484, #497), `FromRepr` lifetimes (#493), and `EnumString` custom errors and input hygiene (#431, #494). The existing PHF 0.13 dependency already covers #465. Preserve local names, feature defaults, helpers, and derives. Avoid upstream packaging and CI churn. Preserve the upstream MIT notice when importing substantial upstream code. [Upstream comparison](https://github.com/Peternator7/strum/compare/c8d6241123d68b2e56a8d546300508294338f69a...a078a782bb30d1b13e57494bb08ac0a249acfced)

### Conversion and naming

Use one parser body for known aliases and fallback, plus small trait entry points. Without opt-in, keep explicit `TryFrom<&str>` and `FromStr`, including the existing default error type. Respect the configured `parse_err_ty` with a fallback. Require its companion function when a custom error can be returned. With `#[magic(infallible)]`, require one valid fallback and reject custom error attributes. Generate `From<&str>` and `FromStr<Err = ::core::convert::Infallible>`, letting the blanket implementation supply `TryFrom`. This keeps the design independent of selecting a new minimum Rust version. Allocate a hygienic identifier for the generated input and use it on both backends.

Resolve names before generating either lookup backend. Under `#[magic(strict_aliases)]`, compare actual accepted spellings across variants. Two candidates overlap if both are exact and equal, or if at least one is ASCII-case-insensitive and they match after ASCII case folding. Deduplicate aliases targeting the same variant and report both spans for cross-variant overlaps. Disabled variants contribute no candidates. Default mode retains current lookup ordering and diagnostics.

`#[magic(serde)]` reads enum-level `rename_all` and variant-level `rename` and `alias` from source attributes. It uses Serde's variant casing semantics and separate serialize/deserialize directions. Variant-level Magic Utils naming takes precedence, followed by the directional Serde variant rename, Magic Utils case rule, Serde case rule, and Rust identifier. Input additionally accepts Serde aliases, including when Magic Utils supplies the primary spelling. Apply Magic Utils prefix and suffix to outputs where already supported. Preserve value-dependent transparent and formatting behavior. Share output naming with `Display`, `AsRefStr`, `IntoStaticStr`, and `VariantNames`; share accepted names with `EnumString` and `EnumMessage::get_serializations`. Without the opt-in, existing names are unchanged. Serde attributes for layout, skips and field names stay owned by Serde. Magic Utils generates its own conversions and no Serde trait impls. [Serde enum naming](https://serde.rs/container-attrs.html) · [Serde variant naming](https://serde.rs/variant-attrs.html)

### Metadata and typed lookup

`#[derive(VariantMetadata)]` implements the existing trait using Rust identifiers and the variants compiled for the active configuration. The derive also implements a structural extension trait, `EnumMetadata`, with `enum_name()`, `variant_index()`, `variant_info()` and a static `VARIANT_INFOS` slice of `VariantInfo` entries. Each entry has the variant's Rust name, zero-based ordinal and optional Rustdoc. Structural metadata includes `#[magic(disabled)]` variants. A distinct trait adds the available fields without imposing new requirements on manual implementations of `VariantMetadata`.

For typed metadata, opt in with `#[magic(metadata = StatusInfo)]` and supply a record with `#[magic(meta(code = 200, message = "OK"))]` on each compiled variant. The consumer defines `StatusInfo`. A `TypedVariantMetadata` extension trait returns a shared static record from `metadata()`. The derive generates struct initializers, so Rust verifies names and types. The static type must be `Sync + 'static` and independent of enum generics. Use one ordered record table for metadata and lookup.

`#[derive(EnumLookup)]` opts in to one unique typed field, for example `#[magic(lookup(field = code, type = u16))]`. It validates literal keys by value and generates `lookup_by_code(code) -> Option<&'static StatusInfo>`; for enums consisting entirely of unit variants it also generates `from_code(code) -> Option<Self>`. The first version supports integer and static string keys and exact string matching. Missing keys and duplicate values are compile errors, and unknown values return `None`. Lookup includes compiled variants with metadata, including those marked disabled for other derives. Metadata lookup works for variants with payload, where a key identifies metadata without constructing a payload. A static match keeps runtime allocation and initialization out of the path. A general-purpose map and arbitrary key expressions can wait for a use case.

### Tables, sets, and delegation

Generate shared, mutable, and owning table iterators from the same active field order as the constructor. An array of pairs can hold disjoint field borrows or moved values with no allocation. Preserve the existing table layout and constructors.

Follow the `EnumTable` naming pattern for `#[derive(EnumSet)]`, generating an enum-specific `<Enum>Set` type for unit enums. A fixed-size bitset is indexed by the declaration order in the current build, including variants with `#[magic(disabled)]`. Size it from the number of variants and cover word boundaries in tests. Keep ordinal and bit storage private to the generated representation.

The delegation spike uses explicit method signatures and one field per variant. Compile and run shared and mutable forwarding through two inner implementations. Include a failing fixture for an unsupported signature or missing implementation. Record boilerplate saved, diagnostic quality, and known signature limits. Place no public macro or dependency in the released API as a result of the spike.

## Risks / Trade-offs

- Adding infallible conversion can conflict with another generated `From<&str>` implementation. Require explicit opt-in and cover coherence with local derives.
- Serde and Magic Utils naming can differ for acronym spelling or directional renames. Test shared names against Serde and document the supported subset.
- Propagated `#[default]` can overlap with explicit configuration on the generated discriminant. Reuse an explicitly requested `Default` derive and give explicit variant defaults precedence.
- Integer keys and variant ordinals represent different contracts. Test stable typed lookup after reordering and derive ordinals independently of explicit discriminants.
- Generated API names can collide with existing inherent methods. Keep new derives and features opt-in and test collisions with downstream lint settings.

## Migration Plan

Land dependency and upstream fixes first, then conversions, metadata and lookup, table iteration, and sets. Run the existing consumers after each stage. The existing imports, default features and fallible signatures carry forward. New consumers opt into the attributes or derives individually.
