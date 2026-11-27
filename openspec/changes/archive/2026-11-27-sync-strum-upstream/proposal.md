# Proposal

## Why

Magic Utils contains locally extended enum utilities derived from `strum 0.27.2`. Bringing in relevant upstream fixes and adding a shared metadata contract will make these utilities safer for existing consumers and useful for enum-backed catalogs, tables, and sets.

## What Changes

- Update to `syn` 3 and port the relevant upstream enum conversion, discriminant, macro hygiene, and generated lint fixes from `c8d6241..a078a782`. Preserve Magic Utils naming, local derives, and default feature behavior.
- Fix `EnumPartialEq` so values of different variants compare unequal while preserving comparison with payload values.
- Add opt-in `#[magic(infallible)]`, strict alias collision diagnostics, and import of Serde variant naming and aliases through `#[magic(serde)]`.
- Derive the existing `VariantMetadata` trait and expose `VariantInfo`, typed user-defined metadata such as `StatusInfo`, and optional reverse lookup of a unique field from that metadata.
- Add iteration to generated `EnumTable` types and a compact `EnumSet` for unit enum keys.
- Evaluate trait delegation with an isolated compile-and-run prototype and record a go/no-go decision before considering a public API.

Out of scope are `no_std`, standalone numeric and static-string conveniences, a separate map, Specta, extensible enums, an exhaustive-match wrapper, typed keys, dispatch generation, finite enumeration of payload values, and state machines.

## Capabilities

### New Capabilities

- `enum-string-conversion` — String conversion contracts, alias diagnostics, and opt-in Serde naming interoperability.
- `enum-representation` — Deriving discriminant enums and constructing variants from numeric discriminants.
- `enum-equality` — Enum and payload comparisons through `EnumPartialEq`.
- `macro-consumer-compatibility` — Generated paths and diagnostics that work in downstream crates.
- `enum-metadata` — Structural variant information, typed annotations, and reverse lookup using those annotations.
- `enum-table` — Ordered traversal of generated tables and compatibility of their constructors.
- `enum-set` — Membership and set operations for closed sets of unit enum variants.

### Modified Capabilities

## Impact

The public library and derive crate gain APIs. The derive crate updates `syn` and the lockfile. Consumer regression tests cover default features, PHF, generated API signatures, and invalid attributes. Serde is a consumer-side integration with no runtime dependency added to Magic Utils.
