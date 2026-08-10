#![allow(refining_impl_trait)]
use crate::typeclasses::{SyncSafe, monad_error::MonadError};

/// The `MonadError` type class
///
///
pub trait FSync: Sized + MonadError {
    type Output: MonadError<T = Self::T, Error = Self::Error>;
    fn run_async(func: impl Fn() -> Self::Output + Send + 'static) -> Self::Output;
}

pub fn run_async<M: FSync>(func: impl Fn() -> M::Output + SyncSafe) -> M::Output {
    M::run_async(func)
}

#[cfg(test)]
mod test {}
