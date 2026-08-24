pub mod cfuture;
pub mod io;
pub mod option;
pub mod result;
pub mod vec;

use crate::typeclasses::{SyncSafe, applicative::Applicative, functor::Functor, monad::Monad};

impl Functor for () {
    type T = ();
    type Out<U: SyncSafe> = ();
    fn fmap<U: SyncSafe>(self, _func: impl Fn(()) -> U + SyncSafe) -> Self::Out<U> {
        self
    }
}
impl Applicative for () {
    fn pure(_a: ()) -> Self {}
}

impl Monad for () {
    fn bind<U: SyncSafe>(
        self,
        _func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe,
    ) -> Self::Out<U> {
        self
    }
}
