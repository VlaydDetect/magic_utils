# Magic Utils

Magic Utils provides Rust traits and derive macros for working with enums. Use it to parse and display enum values, inspect variants and their metadata, convert numeric discriminants, or store a value or membership bit for each variant. The workspace is derived from [strum](https://github.com/Peternator7/strum), with Magic Utils attributes and additional derives.

## Getting started

If your application and this checkout are sibling directories, add the library crate as a path dependency.

```toml
[dependencies]
magic_utils = { path = "../magic_utils/magic_utils" }
```

The default `derive` feature re-exports macros from `magic_utils_macros`. The library also exposes the traits implemented by those macros. Import the corresponding trait when accessing its methods or associated constants.

```rust
use magic_utils::{Display, EnumString, ParseError, VariantNames};

#[derive(Debug, PartialEq, Display, EnumString, VariantNames)]
#[magic(serialize_all = "kebab-case", strict_aliases)]
enum Access {
    ReadOnly,
    #[magic(serialize = "read-write", serialize = "rw")]
    ReadWrite,
}

assert_eq!("read-only".parse::<Access>(), Ok(Access::ReadOnly));
assert_eq!(Access::try_from("rw"), Ok(Access::ReadWrite));
assert_eq!(Access::ReadWrite.to_string(), "read-write");
assert_eq!(Access::VARIANTS, &["read-only", "read-write"]);
assert_eq!("unknown".parse::<Access>(), Err(ParseError::VariantNotFound));
```

| Cargo feature | Purpose |
| --- | --- |
| `derive` (default) | Re-exports the derive macros from the library crate. Use `default-features = false` to depend on the library's traits and types alone. |
| `phf` | Enables the perfect-hash backend when an enum opts in with `#[magic(use_phf)]`. |

## Derive reference

| Derive | Generated behavior |
| --- | --- |
| `EnumString` | Converts strings into enum values with `FromStr` and `TryFrom<&str>`. The infallible mode also provides `From<&str>`. |
| `Display`, `AsRefStr`, `IntoStaticStr` | Format a value, borrow its string representation as `&str`, or convert it to `&'static str`. |
| `VariantNames`, `VariantArray`, `EnumCount` | Expose a slice of display names, a static slice of unit variants, or a count of enabled variants. |
| `VariantMetadata`, `EnumLookup` | Expose structural and typed variant metadata, with reverse lookup by a selected field. |
| `EnumMessage`, `EnumProperty` | Attach messages, documentation and string aliases, or query string, integer and Boolean properties by name. |
| `EnumIter` | Implements `IntoEnumIterator`. Iteration visits enabled variants in declaration order and uses defaults for payload fields. |
| `EnumDiscriminants` | Generates a fieldless companion enum and conversions from the source enum. A source `#[default]` can supply the companion's default. |
| `FromRepr` | Generates `from_repr` for integer discriminants. Unknown values return `None`. |
| `EnumIs`, `EnumTryAs` | Generate variant predicates and owning or borrowed accessors for tuple payloads, respectively. |
| `IntoVariants`, `EnumPartialEq` | Generate conversions and comparisons for supported single-field tuple variants. Use `#[magic(into)]` to select variants for `IntoVariants`. `EnumPartialEq` also compares values of the same enum. |
| `EnumTable`, `EnumSet` | Generate a table indexed by enabled unit variants or a compact set of unit variants. |

## String conversions

Use `serialize_all` to apply a naming convention such as `snake_case`, `camelCase`, `kebab-case`, or `SCREAMING_SNAKE_CASE`. At variant level, `serialize` supplies input aliases and can be repeated. A `to_string` value also becomes an input alias and takes precedence for output. When a variant has an explicit spelling, add any other expected inputs explicitly.

- `#[magic(ascii_case_insensitive)]` enables ASCII-only case folding for the enum or a single variant.
- `#[magic(strict_aliases)]` reports overlaps between aliases of enabled variants during compilation. Repeating an alias for a single variant is allowed.
- `prefix` and `suffix` decorate generated output names. Add those spellings as aliases if they should also parse.
- `IntoStaticStr` provides conversions to `&'static str`. With `#[magic(const_into_str)]`, it generates `const fn into_str(&self) -> &'static str`. This option requires static names for the variants.
- `#[magic(disabled)]` excludes a variant from parsing. Individual derives define how they treat disabled variants.

See the [attribute reference](magic_utils/src/additional_attributes.rs) for case styles, formatting and transparent variants.

### Fallbacks and error types

Without a fallback, unknown input produces `ParseError::VariantNotFound`. Set `parse_err_ty` and `parse_err_fn` to provide an error type and a function that receives the rejected `&str`. An enabled `#[magic(default)]` variant with one field convertible from `&str` captures unknown input. With a fallback, the configured `parse_err_ty` is preserved, and an error factory is optional.

`#[magic(infallible)]` requires one enabled fallback and excludes custom error attributes. It adds `From<&str>` and uses `Infallible` for `FromStr` and the standard `TryFrom<&str>` implementation. Existing enums retain their fallible signatures unless they opt in.

```rust
use core::convert::Infallible;
use magic_utils::EnumString;

#[derive(Debug, PartialEq, EnumString)]
#[magic(serialize_all = "snake_case", infallible)]
enum Event {
    JobStarted,
    #[magic(default)]
    Other(String),
}

assert_eq!(Event::from("job_started"), Event::JobStarted);
assert_eq!(Event::from("new_event"), Event::Other("new_event".into()));

let parsed: Result<Event, Infallible> = "job_started".parse();
assert_eq!(parsed, Ok(Event::JobStarted));
```

### Optional PHF lookup

Enable `features = ["phf"]` on the Cargo dependency and add `#[magic(use_phf)]` to the enum. The generated lookup table holds static values and clones a match. Simple unit variants with `Clone` are a good fit. Use the ordinary backend for cases that require constructing a payload at runtime. Compare the two backends with your enum and inputs before choosing for performance.

```rust
use magic_utils::EnumString;

#[derive(Clone, Debug, PartialEq, EnumString)]
#[magic(serialize_all = "UPPERCASE", strict_aliases, use_phf)]
enum Method {
    Get,
    Post,
}

assert_eq!(Method::try_from("GET"), Ok(Method::Get));
```

### Serde naming

`#[magic(serde)]` reads enum-level `serde(rename_all)` and variant-level `serde(rename)` and `serde(alias)`. String output uses the serialization naming direction. Parsing and `EnumMessage::get_serializations()` use the deserialization direction and aliases. Explicit Magic Utils variant names take precedence. Serde aliases remain accepted.

To serialize enum values and their fields, add `serde = { version = "1", features = ["derive"] }` to the consumer's dependencies and use Serde's derives.

```rust
use magic_utils::{Display, EnumString};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Display, EnumString, Serialize, Deserialize)]
#[magic(serde)]
#[serde(rename_all = "snake_case")]
enum JobState {
    InProgress,
    #[serde(rename(serialize = "job-done", deserialize = "done"), alias = "ok")]
    Finished,
}

assert_eq!(JobState::InProgress.to_string(), "in_progress");
assert_eq!(JobState::Finished.to_string(), "job-done");
assert_eq!("done".parse::<JobState>(), Ok(JobState::Finished));
assert_eq!("ok".parse::<JobState>(), Ok(JobState::Finished));
```

## Variant metadata and reverse lookup

`VariantMetadata` exposes the enum's Rust variant names and count. Its `EnumMetadata` extension provides the enum name, the current variant's zero-based ordinal and a static `VariantInfo` descriptor. It includes all variants compiled for the active configuration, including variants marked `#[magic(disabled)]`. Use `VariantNames` when you want configured output spellings.

You can attach a typed record to each variant. Declare a record type with `#[magic(metadata = Type)]` and initialize its fields with `#[magic(meta(...))]` on each variant. `EnumLookup` indexes these same records by one integer or static string field. Key values must be unique literals. String keys match exactly.

```rust
use magic_utils::{EnumLookup, EnumMetadata, TypedVariantMetadata, VariantMetadata};

struct StatusInfo {
    code: u16,
    message: &'static str,
}

#[derive(Debug, PartialEq, EnumLookup, VariantMetadata)]
#[magic(metadata = StatusInfo, lookup(field = code, type = u16))]
enum HttpStatus {
    #[magic(meta(code = 200, message = "OK"))]
    Ok,
    /// The requested resource could not be found.
    #[magic(meta(code = 404, message = "Not Found"))]
    NotFound,
}

assert_eq!(HttpStatus::enum_name(), "HttpStatus");
assert_eq!(HttpStatus::VARIANT_NAMES, &["Ok", "NotFound"]);
assert_eq!(HttpStatus::NotFound.variant_info().index(), 1);
assert_eq!(HttpStatus::NotFound.metadata().code, 404);
assert_eq!(HttpStatus::lookup_by_code(404).map(|info| info.message), Some("Not Found"));
assert_eq!(HttpStatus::from_code(404), Some(HttpStatus::NotFound));
assert_eq!(HttpStatus::from_code(999), None);
```

`lookup_by_code` returns a shared static record and also works when variants carry payloads. `from_code` is available when all variants are unit variants. Use explicit keys for protocols or stored data because declaration order and `cfg` conditions can change ordinals.

## Tables and sets

`EnumTable` generates `<Enum>Table<T>` with a field for each enabled unit variant. Build it with `new` or `from_closure`, index it by enum value, and use `iter`, `iter_mut`, or `IntoIterator` for entries in declaration order. Owned iteration moves the entries. Indexing with a disabled variant panics.

`EnumSet` generates `<Enum>Set` for a unit enum. It supports insertion, removal, membership, union, intersection, and iteration in declaration order. Membership covers every compiled variant, including variants marked `#[magic(disabled)]`.

```rust
use magic_utils::{EnumSet, EnumTable};

#[derive(Debug, PartialEq, EnumSet, EnumTable)]
enum Job {
    Read,
    #[magic(disabled)]
    Internal,
    Write,
}

let mut retries = JobTable::new(1, 3);
for (_, count) in &mut retries {
    *count += 1;
}
assert_eq!(retries.into_iter().collect::<Vec<_>>(), [(Job::Read, 2), (Job::Write, 4)]);

let mut scheduled = JobSet::new();
assert!(scheduled.insert(Job::Internal));
assert!(scheduled.insert(Job::Write));
assert_eq!(scheduled.iter().collect::<Vec<_>>(), [Job::Internal, Job::Write]);
```

## Numeric representations and discriminants

`FromRepr` looks up numeric discriminants using the enum's declared integer representation. Payload variants, when supported, construct their fields with `Default::default()`. For enums with data, `EnumDiscriminants` can generate a fieldless companion type for code that only needs variant identity.

```rust
use magic_utils::FromRepr;

#[derive(Debug, PartialEq, FromRepr)]
#[repr(u8)]
enum Opcode {
    Read = 1,
    Write = 3,
}

assert_eq!(Opcode::from_repr(3), Some(Opcode::Write));
assert_eq!(Opcode::from_repr(2), None);
```

## Development

- [`magic_utils`](magic_utils/src/lib.rs) defines the public traits, types and macro re-exports.
- [`magic_utils_macros`](magic_utils_macros/src/lib.rs) contains the proc-macro entry points and examples. Implementations live under [`src/macros`](magic_utils_macros/src/macros).
- [Consumer tests](magic_utils/tests) exercise the derives from a downstream crate. [AGENTS.md](AGENTS.md) describes the workspace conventions.
- The [OpenSpec project](openspec) contains change proposals, specifications, and verification records.

Run these commands from the workspace root.

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo test --locked --workspace --all-features
cargo check --locked -p magic_utils --lib --no-default-features
cargo doc --locked -p magic_utils --all-features --no-deps
```

## Upstream attribution

This workspace started from [Peternator7/strum](https://github.com/Peternator7/strum). The original MIT notices are included in [`magic_utils/LICENSE-STRUM`](magic_utils/LICENSE-STRUM) and [`magic_utils_macros/LICENSE-STRUM`](magic_utils_macros/LICENSE-STRUM).
