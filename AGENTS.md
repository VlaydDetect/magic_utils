# Magic Utils

`magic_utils` is a Rust workspace derived from [Peternator7/strum](https://github.com/Peternator7/strum). It provides traits and derive macros for working with enums, including string conversion, iteration, and metadata. The local `Cargo.toml` files and source define the supported API and features. Consult upstream when investigating inherited behavior.

## Workspace map

- `magic_utils/src/lib.rs` defines the public traits and `ParseError`, and re-exports the derive macros with the default `derive` feature. `magic_utils/src/additional_attributes.rs` documents the `#[magic(...)]` syntax.
- `magic_utils_macros/src/lib.rs` registers the derive entry points and converts `syn::Error` into compiler diagnostics. Implementations live in `magic_utils_macros/src/macros/`, with string conversions under `macros/strings/`.
- `magic_utils_macros/src/helpers/` handles enum, variant, and field attributes, case conversion, and shared diagnostics. `helpers/type_props.rs` resolves the crate path used in generated code.

## Working on the crates

- Trace derive changes from the entry point through helpers and token generation to code compiled by a consumer. Preserve public trait signatures, generated methods and impls, and accepted attribute syntax unless the task changes them.
- Use the local crate names and attributes in examples. Check `#[magic(...)]`, `#[magic_discriminants(...)]`, and the configurable crate path when the change affects them.
- `magic_utils` enables `derive` by default and exposes `phf` as an optional feature. When touching `EnumString`, check the `#[magic(use_phf)]` path if it is affected.
- Keep public Rustdoc and doctests aligned with changed behavior. Existing doctests exercise the derive macros from consumer code. Case conversion unit tests live in `magic_utils_macros/src/helpers/case_style.rs`.
- Keep edits scoped and preserve existing working-tree changes. Update `Cargo.lock` when the requested dependency change requires it.

## Checks

Run commands from the workspace root. Start with checks relevant to the changed crate and feature, and use `--locked` for Cargo builds and tests.

| Check | Command |
| --- | --- |
| Formatting for Rust changes | `cargo fmt --all -- --check` |
| Workspace unit tests and doctests | `cargo test --locked --workspace` |
| Workspace tests with optional features | `cargo test --locked --workspace --all-features` |
| Library without default features | `cargo check --locked -p magic_utils --lib --no-default-features` |

## Graphify

Use `graphify query "<question>"` from the workspace root when `graphify-out/graph.json` is available. Confirm conclusions against the Rust source and manifests. After changes to indexed files, use the Graphify skill with `/graphify --update` to refresh the index.
