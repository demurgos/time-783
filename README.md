# Time#783

Small reproduction for [time-rs/time#783](https://github.com/time-rs/time/issues/783).

Run `cargo check` inside `./aws-smithy-types`.

## Verified with Rust 1.96.0

```
$ cargo +stable --version
cargo 1.96.0 (30a34c682 2026-05-25)
$ rustc +stable --version
rustc 1.96.0 (ac68faa20 2026-05-25)
$ cargo +stable check
    Checking aws-smithy-types v1.4.9 (/data/projects/various/time-783/aws-smithy-types)
error[E0119]: conflicting implementations of trait `From<format_item::HourBase>` for type `<format_item::HourBase as format_item::ModifierValue>::Type`
 --> src/lib.rs:8:5
  |
8 |     impl<T> From<T> for CanDisable<T> {
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: conflicting implementation in crate `time`:
          - impl From<format_item::HourBase> for <format_item::HourBase as format_item::ModifierValue>::Type;

For more information about this error, try `rustc --explain E0119`.
error: could not compile `aws-smithy-types` (lib) due to 1 previous error
```
