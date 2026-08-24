use crate::{
    prelude::*,
    typeclasses::{fsync::FSync, monad_error::MonadError},
};

use futures::{TryFutureExt, future::lazy};
use futures_util::FutureExt;

#[derive(Clone)]
pub struct IO<T, E> {
    inner: CFuture<Result<T, E>>,
}

impl<T: SyncSafe, E: SyncSafe> IO<T, E> {
    pub fn run<F: Fn() -> Result<T, E> + Send + 'static>(func: F) -> IO<T, E> {
        IO::new(async move { func() })
    }

    pub fn lazy(val: Result<T, E>) -> IO<T, E> {
        IO::new(lazy(|_| val))
    }

    pub fn lazy_ok(val: T) -> IO<T, E> {
        IO::new(lazy(|_| Ok(val)))
    }

    pub fn lazy_err(val: E) -> IO<T, E> {
        IO::new(lazy(|_| Err(val)))
    }

    pub fn new(fut: impl Future<Output = Result<T, E>> + Send + 'static) -> IO<T, E> {
        IO {
            inner: CFuture::new(fut),
        }
    }
}

impl<T: SyncSafe, E: SyncSafe> Future for IO<T, E> {
    type Output = Result<T, E>;
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        self.inner.poll_unpin(cx)
    }
}

unsafe impl<T: SyncSafe, E: SyncSafe> Send for IO<T, E> {}
unsafe impl<T: SyncSafe, E: SyncSafe> Sync for IO<T, E> {}

impl<T: SyncSafe + Monoid, E: SyncSafe + Monoid> Semigroup for IO<T, E> {
    fn combine(self, b: Self) -> Self {
        let f = self
            .inner
            .then(move |a_res| b.inner.map(move |b_res| combine(a_res, b_res)));
        IO::new(f)
    }
    fn combine_m(self, b: Self) -> Self {
        let f = self
            .inner
            .then(move |a_res| b.inner.map(move |b_res| combine_m(a_res, b_res)));
        IO::new(f)
    }
}

impl<T: SyncSafe + Monoid, E: SyncSafe + Monoid> Monoid for IO<T, E> {
    fn empty() -> Self {
        IO::lazy_err(E::empty())
    }
    fn empty_m() -> Self {
        IO::lazy_err(E::empty_m())
    }
}

impl<T: SyncSafe, E: SyncSafe> Functor for IO<T, E> {
    type T = T;
    type Out<U: SyncSafe> = IO<U, E>;
    fn fmap<U: SyncSafe>(self, func: impl FnOnce(T) -> U + Send + 'static) -> Self::Out<U> {
        IO::new(self.map_ok(func))
    }
}

impl<T: SyncSafe, E: SyncSafe> Applicative for IO<T, E> {
    fn pure(a: T) -> Self {
        IO::lazy_ok(a)
    }
}

impl<T: SyncSafe, E: SyncSafe> ApplicativeFunctor for IO<T, E> {
    type AppFuncFn<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe> = IO<Func, E>;
    fn seq<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe>(
        self,
        func: Self::AppFuncFn<Func, U>,
    ) -> Self::Out<U> {
        let in_f = func;
        IO::new(async { in_f.and_then(|f| self.map_ok(f)).await })
    }
}

impl<T: SyncSafe, E: SyncSafe> Monad for IO<T, E>
where
    T: SyncSafe,
{
    fn bind<U: SyncSafe>(
        self,
        func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe,
    ) -> Self::Out<U> {
        IO::new(self.and_then(func))
    }
}

impl<T: SyncSafe, E: SyncSafe> MonadError for IO<T, E> {
    type Error = E;
    fn on_error(
        m: Self,
        func: impl Fn(Self::Error) -> Self::Out<Self::T> + Send + 'static,
    ) -> Self::Out<Self::T> {
        IO::new(m.or_else(func))
    }

    fn error(error: Self::Error) -> Self {
        IO::lazy_err(error)
    }
}

impl<T: SyncSafe, E: SyncSafe> FSync for IO<T, E> {
    type Output = Result<T, E>;
    fn run_async(source: Self) -> impl Future<Output = Self::Output> {
        source
    }
}

#[cfg(test)]
mod test {
    use crate::typeclasses::{applicative_functor::seq, fsync::run_async};

    use super::*;

    #[tokio::test]
    async fn test_empty_future() {
        assert_eq!(IO::<u32, u32>::empty().await, Err(0));
        assert_eq!(IO::<u32, u32>::empty_m().await, Err(1));
    }

    #[tokio::test]
    async fn test_identity_future() {
        assert_eq!(
            combine(IO::lazy_ok(3u32), IO::<u32, u32>::empty()).await,
            Ok(3u32)
        );
        assert_eq!(
            combine(IO::<u32, u32>::empty(), IO::lazy_ok(3u32)).await,
            Ok(3u32)
        );
        assert_eq!(
            combine(IO::<u32, u32>::empty(), IO::<u32, u32>::empty()).await,
            Err(0)
        );
        assert_eq!(
            combine_m(IO::lazy_ok(3u32), IO::<u32, u32>::empty_m()).await,
            Ok(3)
        );
        assert_eq!(
            combine_m(IO::<u32, u32>::empty_m(), IO::lazy_ok(3u32)).await,
            Ok(3)
        );
        assert_eq!(
            combine_m(IO::<u32, u32>::empty_m(), IO::<u32, u32>::empty_m()).await,
            Err(1)
        );
    }

    #[tokio::test]
    async fn test_combine_future() {
        assert_eq!(
            IO::<_, u32>::lazy_ok(3).combine(IO::lazy_ok(4)).await,
            Ok(7)
        );
        assert_eq!(
            combine(IO::<_, u32>::lazy_ok(3), IO::lazy_ok(4)).await,
            Ok(7)
        );
    }
    #[tokio::test]
    async fn test_fmap_future() {
        assert_eq!(pure::<IO<_, u32>>(3).fmap(|i| i + 4).await, Ok(7));
    }
    #[tokio::test]
    async fn test_pure_future() {
        assert_eq!(pure::<IO<_, u32>>(2).await, Ok(2));
    }
    #[tokio::test]
    async fn test_seq_future() {
        let func = IO::<_, u32>::lazy_ok(|x| x + 4);
        assert_eq!(IO::lazy_ok(3).seq(func.clone()).await, Ok(7));
        assert_eq!(seq(IO::lazy_ok(3), func).await, Ok(7));
    }

    fn empty_if_even<'a, M: Monad<T = u32> + Monoid>(input: &str) -> M {
        if input.len() % 2 == 0 {
            M::empty()
        } else {
            M::pure(input.len() as u32)
        }
    }

    #[tokio::test]
    async fn test_bind_future() {
        assert_eq!(pure::<IO<_, u32>>("dog").bind(empty_if_even).await, Ok(3));
        assert_eq!(bind(pure::<IO<_, u32>>("dog"), empty_if_even).await, Ok(3));
        assert_eq!(
            bind(pure::<IO<_, u32>>("crow"), empty_if_even).await,
            Err(0)
        );
    }

    fn add4(x: u32) -> u32 {
        x + 4
    }

    #[tokio::test]
    async fn test_lift1_future() {
        let new_func = lift_m1::<IO<_, _>, _, _>(add4);
        assert_eq!(new_func(IO::<_, u32>::lazy_ok(3)).await, Ok(7));
    }

    fn add2(a: u32, b: u32) -> u32 {
        a + b
    }
    #[tokio::test]
    async fn test_lift2_future() {
        let new_func = lift_m2::<IO<_, _>, _, _, _>(add2);
        assert_eq!(
            new_func(IO::<_, u32>::lazy_ok(3), IO::<_, u32>::lazy_ok(4)).await,
            Ok(7)
        );
    }

    #[tokio::test]
    async fn test_run_async() {
        let x = pure::<IO<u32, u32>>(4);
        let x = fmap(x, |i| format!("{}", i));
        let out = run_async(x);
        assert_eq!(out.await.unwrap(), "4");
    }
}
