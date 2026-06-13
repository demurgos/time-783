# Time#783

Small reproduction for [time-rs/time#783](https://github.com/time-rs/time/issues/783).

## Verified with Rust 1.92.0

```
$ cargo --version
cargo 1.92.0 (344c4567c 2025-10-21)
$ rustc --version
rustc 1.92.0 (ded5c06cf 2025-12-08)
$ cargo run
   Compiling cookie v0.18.1
error[E0119]: conflicting implementations of trait `From<format_description::parse::format_item::HourBase>` for type `<format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type`
   --> /home/demurgos/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cookie-0.18.1/src/expiration.rs:129:1
    |
129 | impl<T: Into<Option<OffsetDateTime>>> From<T> for Expiration {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: conflicting implementation in crate `time`:
            - impl From<format_description::parse::format_item::HourBase> for <format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type;
    = note: upstream crates may add a new impl of trait `std::convert::Into<std::option::Option<time::OffsetDateTime>>` for type `time::format_description::parse::format_item::HourBase` in future versions

For more information about this error, try `rustc --explain E0119`.
error: could not compile `cookie` (lib) due to 1 previous error
```

## Verified with Rust 1.96.0

```
$ cargo --version
cargo 1.96.0 (30a34c682 2026-05-25)
$ rustc --version
rustc 1.96.0 (ac68faa20 2026-05-25)
$ cargo run
   Compiling cookie v0.18.1
error[E0119]: conflicting implementations of trait `From<format_description::parse::format_item::HourBase>` for type `<format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type`
   --> /home/demurgos/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cookie-0.18.1/src/expiration.rs:129:1
    |
129 | impl<T: Into<Option<OffsetDateTime>>> From<T> for Expiration {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: conflicting implementation in crate `time`:
            - impl From<format_description::parse::format_item::HourBase> for <format_description::parse::format_item::HourBase as format_description::parse::format_item::ModifierValue>::Type;
    = note: upstream crates may add a new impl of trait `std::convert::Into<std::option::Option<time::OffsetDateTime>>` for type `time::format_description::parse::format_item::HourBase` in future versions

For more information about this error, try `rustc --explain E0119`.
error: could not compile `cookie` (lib) due to 1 previous error
```
