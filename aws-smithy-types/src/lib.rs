pub mod timeout {
    pub use time::OffsetDateTime;

    enum CanDisable<T> {
        Set(T),
    }

    impl<T> From<T> for CanDisable<T> {
        fn from(value: T) -> Self {
            Self::Set(value)
        }
    }
}
