#![allow(clippy::new_without_default)]

pub mod example_helper;
pub mod typeclasses;
pub mod types;

pub mod prelude {
    use crate::types;
    pub use types::cfuture::CFuture;
    pub use {macros::*, typeclasses::*};
    pub mod typeclasses {
        pub use crate::typeclasses::{
            SyncSafe,
            applicative::{Applicative, pure},
            applicative_functor::{ApplicativeFunctor, seq},
            free_effect::{
                FreeEffect,
                free::{Free, new_free},
            },
            functor::{Functor, fmap},
            monad::{Monad, bind, lift_m1, lift_m2},
            monoid::{Monoid, empty, empty_m},
            semigroup::{Semigroup, combine, combine_m},
        };
    }
    pub mod macros {
        pub use crate::free;
        pub use crate::{lift_m1, lift_m2, pure};
    }
}
