# Trait delegation experiment

The standalone Rust fixture forwards `Counter::read` and `Counter::add` from two single-field variants to their inner implementations. It builds without either workspace crate or any extra dependency.

- The Rust 1.100.0 test binary passed. Both variants preserved the separate behavior of their inner types, including mutation and saturating addition.
- Rebuilding with `--cfg invalid_inner --crate-type lib --emit=metadata` failed with `E0277` for the `u32: Counter` bound. The error names the trait and invalid type. Its primary span is in the macro body, with the invocation shown in the expansion trace.
- Two methods and two variants would require four manual match arms. The invocation declares the variant list once and keeps both method signatures. The savings grow with repeated variant dispatch across methods.
- The prototype accepts explicitly listed single-field tuple variants and methods with shared or mutable receivers and named arguments. Owned receivers, generic and async methods, associated types and constants, and attribute forwarding are outside this prototype's grammar.

Decision. Keep the experiment as a fixture. A public macro would merit another proposal when a real consumer has enough repeated delegation to justify its duplicated signature declarations and diagnostic trade-offs.
