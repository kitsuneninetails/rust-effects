use crate::{
    prelude::*,
    typeclasses::{fsync::FSync, monad_error::MonadError},
};

impl<A: Monoid, E: Monoid> Monoid for Result<A, E> {
    fn empty() -> Self {
        Err(E::empty())
    }
    fn empty_m() -> Self {
        Err(E::empty_m())
    }
}

impl<A: Monoid, E: Monoid> Semigroup for Result<A, E> {
    fn combine(self, b: Self) -> Self {
        match (self, b) {
            (Ok(t), Ok(u)) => Ok(combine(t, u)),
            (Ok(t), Err(_)) => Ok(A::combine(t, A::empty())),
            (Err(_), Ok(u)) => Ok(A::combine(u, A::empty())),
            (Err(e), Err(e2)) => Err(combine(e, e2)),
        }
    }
    fn combine_m(self, b: Self) -> Self {
        match (self, b) {
            (Ok(t), Ok(u)) => Ok(combine_m(t, u)),
            (Ok(t), Err(_)) => Ok(A::combine_m(t, A::empty_m())),
            (Err(_), Ok(u)) => Ok(A::combine_m(u, A::empty_m())),
            (Err(e), Err(e2)) => Err(combine_m(e, e2)),
        }
    }
}

impl<T: SyncSafe, E: SyncSafe> Functor for Result<T, E> {
    type T = T;
    type Out<U: SyncSafe> = Result<U, E>;
    fn fmap<U: SyncSafe>(self, func: impl FnOnce(T) -> U + Send) -> Self::Out<U> {
        self.map(func)
    }
}

impl<T: SyncSafe, E: SyncSafe> Applicative for Result<T, E> {
    fn pure(a: T) -> Self {
        Ok(a)
    }
}

impl<T, E: SyncSafe> ApplicativeFunctor for Result<T, E>
where
    T: SyncSafe,
{
    type AppFuncFn<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe> = Result<Func, E>;
    fn seq<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe>(
        self,
        func: Self::AppFuncFn<Func, U>,
    ) -> Self::Out<U> {
        func.and_then(|f| self.map(f))
    }
}

impl<T: SyncSafe, E: SyncSafe> Monad for Result<T, E> {
    fn bind<U: SyncSafe>(self, func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe) -> Self::Out<U> {
        self.and_then(func)
    }
}

impl<T: SyncSafe, E: SyncSafe> MonadError for Result<T, E> {
    type Error = E;

    fn on_error(m: Self, func: impl Fn(Self::Error) -> Self::Out<Self::T>) -> Self::Out<Self::T> {
        m.or_else(func)
    }

    fn error(error: Self::Error) -> Self {
        Err(error)
    }
}

impl<T: SyncSafe, E: SyncSafe> FSync for Result<T, E> {
    type Output = Result<T, E>;

    fn run_async(self) -> impl Future<Output = Self::Output> {
        async { self }
    }
}

#[cfg(test)]
mod test {
    use crate::typeclasses::{applicative_functor::seq, fsync::run_async, monad_error::on_error};

    use super::*;

    #[test]
    fn test_empty_result() {
        assert_eq!(Result::<u32, u32>::empty(), Err(0));
        assert_eq!(Result::<u32, u32>::empty_m(), Err(1));
    }

    #[test]
    fn test_identity_result() {
        assert_eq!(combine(Ok(3u32), Result::<u32, ()>::empty()), Ok(3u32));
        assert_eq!(combine(Result::<u32, ()>::empty(), Ok(3u32)), Ok(3u32));
        assert_eq!(
            combine(Result::<u32, u32>::empty(), Result::<u32, u32>::empty()),
            Err(0u32)
        );
        assert_eq!(combine_m(Ok(3u32), Result::<u32, u32>::empty_m()), Ok(3u32));
        assert_eq!(combine_m(Result::<u32, u32>::empty_m(), Ok(3u32)), Ok(3u32));
        assert_eq!(
            combine_m(Result::<u32, u32>::empty_m(), Result::<u32, u32>::empty_m()),
            Err(1u32)
        );
    }

    #[test]
    fn test_combine_result() {
        assert_eq!(Ok::<_, u32>(3).combine(Ok(4)), Ok(7));
        assert_eq!(combine(Ok::<_, u32>(3), Ok(4)), Ok(7));
        assert_eq!(combine(Ok(3), Err(4)), Ok(3));
        assert_eq!(combine(Err(3), Ok(4)), Ok(4));
        assert_eq!(combine(Err::<u32, _>(3), Err(4)), Err(7));
        assert_eq!(combine_m(Ok::<_, u32>(3), Ok(4)), Ok(12));
        assert_eq!(combine_m(Ok(3), Err(4)), Ok(3));
        assert_eq!(combine_m(Err(3), Ok(4)), Ok(4));
        assert_eq!(combine_m(Err::<u32, _>(3), Err(4)), Err(12));
    }
    #[test]
    fn test_fmap_result() {
        assert_eq!(Ok::<_, u32>(3).fmap(|i| i + 4), Ok(7));
        assert_eq!(fmap(Ok::<_, u32>(3), |i| i + 4), Ok(7));
        assert_eq!(fmap(Err(3), |i: u32| i + 4), Err(3));
    }
    #[test]
    fn test_pure_result() {
        assert_eq!(pure::<Result<_, ()>>(2), Ok(2));
    }

    #[test]
    fn test_seq_result() {
        let func = Some(|x| x + 2);
        let func_none = func.filter(|_| false);
        assert_eq!(Ok(3).seq(func.ok_or(())), Ok(5));
        assert_eq!(seq(Ok(3), func.ok_or(())), Ok(5));
        assert!(seq(Ok(3), func_none.ok_or(())).is_err());
        assert!(seq(Err(()), func.ok_or(())).is_err());
        assert!(seq(Err(()), func_none.ok_or(())).is_err());
    }

    fn empty_if_even<M: Monad<T = u32> + Monoid>(input: String) -> M {
        if input.len() % 2 == 0 {
            M::empty()
        } else {
            M::pure(input.len() as u32)
        }
    }

    #[test]
    fn test_bind_result() {
        assert_eq!(Ok::<_, u32>("dog".to_string()).bind(empty_if_even), Ok(3));
        assert_eq!(bind(Ok::<_, u32>("dog".to_string()), empty_if_even), Ok(3));
        assert_eq!(
            bind(Ok::<_, u32>("crow".to_string()), empty_if_even),
            Err(0)
        );
        assert_eq!(bind(Err::<String, _>(2), empty_if_even), Err(2));
    }

    fn add4(x: u32) -> u32 {
        x + 4
    }
    #[test]
    fn test_lift1_result() {
        let new_func = lift_m1::<Result<_, ()>, _, _>(add4);
        assert_eq!(new_func(Ok(3)), Ok(7));
        assert!(new_func(Err(())).is_err());
    }

    fn add2(a: u32, b: u32) -> u32 {
        a + b
    }
    #[test]
    fn test_lift2_result() {
        let new_func = lift_m2::<Result<_, ()>, _, _, _>(add2);
        assert_eq!(new_func(Ok(3), Ok(4)), Ok(7));
        assert!(new_func(Ok(3), Err(())).is_err());
        assert!(new_func(Err(()), Ok(4)).is_err());
        assert!(new_func(Err(()), Err(())).is_err());
    }

    fn ret_error(_i: u32) -> Result<u32, u32> {
        Err(22)
    }

    #[test]
    fn test_on_error() {
        let start = pure::<Result<u32, u32>>(44);
        let next = bind(start, ret_error);
        let out = on_error(next, |err| Ok(err + 22));
        assert_eq!(out, Ok(44));
    }

    #[tokio::test]
    async fn test_run_async() {
        let x = pure::<Result<u32, u32>>(4);
        let x = fmap(x, |i| format!("{}", i));
        let out = run_async(x);
        assert_eq!(out.await.unwrap(), "4");

        let x = 
            pure::<Result<u32, u32>>(4)
                .fmap(|i| format!("{}", i))
                .run_async();
        assert_eq!(x.await.unwrap(), "4");
    }
}
