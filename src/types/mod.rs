pub mod cfuture;
pub mod option;
pub mod result;
pub mod vec;

use crate::typeclasses::{SyncSafe, applicative::Applicative, functor::Functor, monad::Monad};

impl Functor for () {
    type T = ();
    type Out<U: SyncSafe> = ();
    fn fmap<U: SyncSafe>(m: Self, _func: impl Fn(()) -> U + SyncSafe) -> Self::Out<U> {
        m
    }
}
impl Applicative for () {
    fn pure(_a: ()) -> Self {
        ()
    }
}

impl Monad for () {
    type MonadOut<U: crate::typeclasses::SyncSafe> = Self::Out<U>;
    fn bind<U: SyncSafe>(
        m: Self,
        _func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe,
    ) -> Self::Out<U> {
        m
    }
}
