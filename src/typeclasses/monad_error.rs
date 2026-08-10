#![allow(refining_impl_trait)]
use crate::typeclasses::{SyncSafe, monad::Monad};

/// The `MonadError` type class
///
///
pub trait MonadError: Sized + Monad {
    type Error;
    fn on_error(
        m: Self,
        func: impl Fn(Self::Error) -> Self::Out<Self::T> + Send + 'static,
    ) -> Self::Out<Self::T>;
    fn error(error: Self::Error) -> Self;
}

pub fn on_error<M: MonadError>(
    m: M,
    func: impl Fn(M::Error) -> M::Out<M::T> + SyncSafe,
) -> M::Out<M::T> {
    M::on_error(m, func)
}

pub fn error<M: MonadError>(error: M::Error) -> M {
    M::error(error)
}

#[cfg(test)]
mod test {}
