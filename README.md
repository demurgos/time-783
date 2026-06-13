# Time#783

Small reproduction for [time-rs/time#783](https://github.com/time-rs/time/issues/783).

## Verified with Rust 1.96.0

Start with `cd time-783`.

```
$ cargo +stable --version
cargo 1.96.0 (30a34c682 2026-05-25)
$ rustc +stable --version
rustc 1.96.0 (ac68faa20 2026-05-25)
$ cargo +stable run
   Compiling aws-smithy-types v1.5.0
error[E0119]: conflicting implementations of trait `From<format_description::parse::format_item::HourBase>` for type `<format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type`
  --> /home/demurgos/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/aws-smithy-types-1.5.0/src/timeout.rs:49:1
   |
49 | impl<T> From<T> for CanDisable<T> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: conflicting implementation in crate `time`:
           - impl From<format_description::parse::format_item::HourBase> for <format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type;

For more information about this error, try `rustc --explain E0119`.
error: could not compile `aws-smithy-types` (lib) due to 1 previous error
```
