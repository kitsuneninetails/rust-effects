#![allow(refining_impl_trait)]
use crate::typeclasses::{monad_error::MonadError};

/// The `MonadError` type class
///
///
pub trait FSync: Sized + MonadError {
    type Output: MonadError<T = Self::T, Error = Self::Error>;
    fn run_async(source: Self) -> impl Future<Output = Self::Output>;
}

pub fn run_async<M: FSync>(source: M) -> impl Future<Output = M::Output> {
    M::run_async(source)
}

#[cfg(test)]
mod test {}
