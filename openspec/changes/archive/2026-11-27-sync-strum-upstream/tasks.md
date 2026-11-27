# Tasks

## 1. Dependency baseline

- [x] 1.1 Record default and PHF-enabled consumer test results before edits. Classify any failing baseline check before using it as evidence for the migration.
- [x] 1.2 Update the direct dependency to `syn` 3 and update `Cargo.lock`. Preserve the AST traits used by local derives or adapt their call sites. Verify the resolved dependency and run the locked default and all-features workspace tests.

## 2. Upstream compatibility and local equality

- [x] 2.1 Port discriminant attribute forwarding and default propagation. Update Rustdoc and test path, name-value and list attributes, an inherited default, and an explicit default configuration.
- [x] 2.2 Port `FromRepr` lifetime support and qualify its return type and `EnumIter`'s generated standard paths. Update the lifetime guidance and compile consumer cases with borrowed payloads and shadowed prelude names.
- [x] 2.3 Port generated impl annotations, accessor documentation, and the wide-table constructor lint fix. Verify public `EnumTryAs` under `forbid(missing_docs)` and a wide `EnumTable` under denied `clippy::too_many_arguments`.
- [x] 2.4 Repair `EnumPartialEq` and document its supported shapes. Test enum-to-enum equality, both payload comparison directions, and diagnostics for unsupported shapes.
- [x] 2.5 Preserve any required upstream MIT notice for imported code. Verify the upstream attribution is present in the distributed source.

## 3. String conversion and opt-in naming

- [x] 3.1 Port the custom-error/fallback and hygienic-input fixes. Add consumer tests for the default and custom error types, fallback construction, lowercase `s` in the consumer module, and ASCII-insensitive matches on both backends.
- [x] 3.2 Implement and document `#[magic(infallible)]`. Test compilation of `From<&str>`, `FromStr` and blanket `TryFrom` with their expected error types, plus compile errors for unsupported attribute combinations.
- [x] 3.3 Implement and document strict alias checks using the candidates shared by both parser backends. Test exact and ASCII-insensitive conflicts, same-variant repetitions, disabled variants, and behavior without the opt-in.
- [x] 3.4 Implement and document `#[magic(serde)]` naming interoperability. Verify directional renames, aliases, casing and precedence in a fixture using actual Serde derives, including absence of opt-in and collisions with imported aliases in strict mode.

## 4. Metadata and lookup

- [x] 4.1 Derive structural metadata, the extension trait and `VariantInfo`. Add a runnable Rustdoc example and test generic payload enums, ordinal order, disabled and cfg-elided variants, and the empty enum.
- [x] 4.2 Implement typed records supplied through `#[magic(meta(...))]`. Document the `StatusInfo` example and test access to a shared static record and diagnostics for missing, duplicate, or incorrect fields.
- [x] 4.3 Add `EnumLookup` over one declared record field using the same records. Document the HTTP-code lookup and test reordering, numeric and string keys, duplicates, unknown keys, and lookup for variants with payloads.

## 5. Table and set APIs

- [x] 5.1 Add and document table entry iteration for borrowed, mutably borrowed, and owned tables. Test declaration order, disabled variants, in-place mutation, and moving non-`Clone` values.
- [x] 5.2 Add and document `EnumSet` and its membership, union, intersection, and iteration APIs. Test empty sets, sparse discriminants, disabled variants, the 64-bit word boundary, and compile-time rejection of payload enums.

## 6. Trait delegation experiment

- [x] 6.1 Build an isolated prototype for explicit shared and mutable trait methods on single-field variants. Compile and run a positive two-implementation fixture and check a failing fixture. Record diagnostic quality, boilerplate saved, signature limits, and the go/no-go decision without shipping a public derive.

## 7. Integration

- [x] 7.1 Run the locked workspace tests with default and all features, and the library check with default features disabled. Record the exact configurations and any pre-existing failures.
- [x] 7.2 Check Rust formatting and review the consumer-facing change for unexpected API or feature regressions. Run scoped Clippy checks for the generated lint cases and confirm no runtime Serde dependency was introduced.

## Verification evidence

- Baseline on Rust 1.100.0 (unchanged Rust source and lockfile): `cargo test --offline --locked --workspace` passed (2 unit tests and 25 doctests).
- Baseline with PHF: after fetching the already locked packages, the parallel run hit MSVC `LNK1102` and compiler/linker resource failures. With process-local `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`, and `RUST_TEST_THREADS=1`, `cargo test --offline --locked --workspace --all-features -- --test-threads=1` passed (2 unit tests and 25 doctests).
- The existing `AsStaticStr` dead-code warning occurred in both configurations.

- Final matrix on Rust 1.100.0 with the same process-local serial settings: `cargo test --offline --locked -q --workspace -- --test-threads=1` passed (66 tests), and the same command with `--all-features` passed (69 tests).
- `cargo check --offline --locked -q -p magic_utils --lib --no-default-features`, `cargo fmt --all -- --check`, and `git diff --check HEAD` passed.
- `cargo clippy --offline --locked -q -p magic_utils --all-features --tests -- -D clippy::too_many_arguments` passed. Pre-existing warnings remain for unused `AsStaticStr`, `for_kv_map`, and Rustdoc list indentation.
- `cargo tree --offline --locked -p magic_utils --all-features --edges normal` showed no Serde dependency. Cargo's package file list includes `LICENSE-STRUM` for both crates.
