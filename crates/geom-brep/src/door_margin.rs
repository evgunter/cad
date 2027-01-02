//! **A margin a door left undecided, that only this crate builds.** A
//! refusal holds one instead of a bare [`Indeterminate`] where its door
//! reads several families: the refusal is then the fact a consumer asks
//! its own question of, and no consumer can put another door's reading in
//! it.
//!
//! [`Indeterminate`]: geom_core::Indeterminate

/// Declares a door's margin: private field, `pub(crate)` constructor, read
/// as the reading it holds.
macro_rules! door_margin {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name(geom_core::Indeterminate);

        impl $name {
            /// The undecided reading.
            #[must_use]
            pub const fn reading(&self) -> geom_core::Indeterminate {
                self.0
            }

            pub(crate) const fn of(reading: geom_core::Indeterminate) -> Self {
                Self(reading)
            }

            /// A margin a row states.
            #[cfg(any(test, feature = "test-support"))]
            #[must_use]
            pub const fn fixture(reading: geom_core::Indeterminate) -> Self {
                Self(reading)
            }
        }

        /// Reads as the reading it holds.
        impl core::ops::Deref for $name {
            type Target = geom_core::Indeterminate;

            fn deref(&self) -> &geom_core::Indeterminate {
                &self.0
            }
        }
    };
}

pub(crate) use door_margin;
