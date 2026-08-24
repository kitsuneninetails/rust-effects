use crate::{prelude::*, typeclasses::monad_error::MonadError};

impl<A: Monoid> Monoid for Option<A> {
    fn empty() -> Self {
        None
    }
    fn empty_m() -> Self {
        None
    }
}

impl<A: Monoid> Semigroup for Option<A> {
    fn combine(self, b: Self) -> Self {
        match (self, b) {
            (Some(t), Some(u)) => Some(combine(t, u)),
            (Some(t), None) => Some(A::combine(t, A::empty())),
            (None, Some(u)) => Some(A::combine(u, A::empty())),
            (None, None) => None,
        }
    }
    fn combine_m(self, b: Self) -> Self {
        match (self, b) {
            (Some(t), Some(u)) => Some(combine_m(t, u)),
            (Some(t), None) => Some(A::combine_m(t, A::empty_m())),
            (None, Some(u)) => Some(A::combine_m(u, A::empty_m())),
            (None, None) => None,
        }
    }
}

impl<T: SyncSafe> Functor for Option<T> {
    type T = T;
    type Out<U: SyncSafe> = Option<U>;
    fn fmap<U: SyncSafe>(self, func: impl FnOnce(T) -> U + SyncSafe) -> Self::Out<U> {
        self.map(func)
    }
}

impl<T: SyncSafe> Applicative for Option<T> {
    fn pure(a: T) -> Self {
        Some(a)
    }
}

impl<T> ApplicativeFunctor for Option<T>
where
    T: SyncSafe,
{
    type AppFuncFn<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe> = Option<Func>;
    fn seq<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe>(
        self,
        func: Self::AppFuncFn<Func, U>,
    ) -> Self::Out<U> {
        func.and_then(|f| self.map(f))
    }
}

// impl<T: Send, U: Send> Monad for HktOption<T, U> {
//     type MonadU = U;
//     type MonadT = T;
//     type Out = Option<U>;
//     fn bind(m: Self, func: impl FnOnce(Self::MonadT) -> Self::Out + Send) -> Self::Out {
//         m.and_then(func)
//     }
// }
impl<T: SyncSafe> Monad for Option<T> {
    fn bind<U: SyncSafe>(
        self,
        func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe,
    ) -> Self::Out<U> {
        self.and_then(func)
    }
}

impl<T: SyncSafe> MonadError for Option<T> {
    type Error = ();
    
    fn on_error(
        m: Self,
        func: impl Fn(Self::Error) -> Self::Out<Self::T> + Send + 'static,
    ) -> Self::Out<Self::T> {
        m.or_else(|| func(()))
    }
    
    fn error(_error: Self::Error) -> Self {
        None
    }
    
}

#[cfg(test)]
mod test {
    use crate::typeclasses::applicative_functor::seq;

    use super::*;

    #[test]
    fn test_empty_option() {
        assert_eq!(Option::<u32>::empty(), None);
        assert_eq!(empty::<Option<u32>>(), None);
        assert_eq!(empty_m::<Option<u32>>(), None);
    }

    #[test]
    fn test_identity_option() {
        assert_eq!(combine(Some(3u32), empty()), Some(3u32));
        assert_eq!(combine(empty(), Some(3u32),), Some(3u32));
        assert_eq!(combine(empty::<Option<u32>>(), empty::<Option<_>>()), None);
        assert_eq!(combine_m(Some(3u32), empty_m()), Some(3u32));
        assert_eq!(combine_m(empty_m(), Some(3u32),), Some(3u32));
        assert_eq!(combine_m(empty_m::<Option<u32>>(), empty_m()), None);
    }
    #[test]
    fn test_combine_option() {
        assert_eq!(Some(3).combine(Some(4)), Some(7));
        assert_eq!(combine(Some(3), Some(4)), Some(7));
        assert_eq!(combine(Some(3), None), Some(3));
        assert_eq!(combine(None, Some(4)), Some(4));
        assert_eq!(combine(Option::<u32>::None, None), None);
        assert_eq!(combine_m(Some(3), Some(4)), Some(12));
        assert_eq!(combine_m(Some(3), None), Some(3));
        assert_eq!(combine_m(None, Some(4)), Some(4));
        assert_eq!(combine_m(Option::<u32>::None, None), None);
    }

    #[test]
    fn test_fmap_option() {
        assert_eq!(Some(3).fmap(|i| i + 4), Some(7));
        assert_eq!(fmap(Some(3), |i| i + 4), Some(7));
        assert_eq!(fmap(None, |i: u32| i + 4), None);
    }

    #[test]
    fn test_pure_option() {
        assert_eq!(pure::<Option<_>>(2), Some(2));
    }

    #[test]
    fn test_seq_option() {
        let func = Some(|x| x + 2);
        let func_none = func.filter(|_| false);
        assert_eq!(Some(3).seq(func), Some(5));
        assert_eq!(seq(Some(3), func), Some(5));
        assert!(seq(Some(3), func_none).is_none());
        assert!(seq(None, func).is_none());
        assert!(seq(None, func_none).is_none());
    }

    fn empty_if_even<M: Monad<T = u32> + Monoid>(input: String) -> M {
        if input.len() % 2 == 0 {
            M::empty()
        } else {
            M::pure(input.len() as u32)
        }
    }

    #[test]
    fn test_bind_option() {
        assert_eq!(Some("dog".to_string()).bind(empty_if_even), Some(3));
        assert_eq!(bind(Some("dog".to_string()), empty_if_even), Some(3));
        assert_eq!(bind(Some("crow".to_string()), empty_if_even), None);
        assert_eq!(bind(None::<String>, empty_if_even), None);
    }

    fn add4(x: u32) -> u32 {
        x + 4
    }
    #[test]
    fn test_lift1_option() {
        let new_func = lift_m1::<Option<_>, _, _>(add4);
        assert_eq!(new_func(Some(3)), Some(7));
        assert!(new_func(None).is_none());
    }
    #[test]
    fn test_lift1_option_closure() {
        let add4_closure = |x: u32| x + 4;
        let new_func = lift_m1::<Option<_>, _, _>(add4_closure);
        assert_eq!(new_func(Some(3)), Some(7));
        assert!(new_func(None).is_none());
    }
    #[test]
    fn test_lift1_option_closure_as_param() {
        let new_func = lift_m1::<Option<_>, _, _>(|x: u32| x + 4);
        assert_eq!(new_func(Some(3)), Some(7));
        assert!(new_func(None).is_none());
    }

    fn add2(a: u32, b: u32) -> u32 {
        a + b
    }

    #[test]
    fn test_lift2_option() {
        let new_func = lift_m2::<Option<_>, _, _, _>(add2);
        assert_eq!(new_func(Some(3), Some(4)), Some(7));
        assert!(new_func(Some(3), None).is_none());
        assert!(new_func(None, Some(4)).is_none());
        assert!(new_func(None, None).is_none());
    }
}
