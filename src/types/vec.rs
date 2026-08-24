use crate::prelude::*;

impl<A> Monoid for Vec<A> {
    fn empty() -> Self {
        vec![]
    }
}

impl<A> Semigroup for Vec<A> {
    fn combine(mut self, b: Self) -> Self {
        self.extend(b);
        self
    }
}

impl<T: SyncSafe> Functor for Vec<T> {
    type T = T;
    type Out<U: SyncSafe> = Vec<U>;
    fn fmap<U: SyncSafe>(self, func: impl Fn(T) -> U + Send) -> Self::Out<U> {
        self.into_iter().map(func).collect()
    }
}

impl<T: SyncSafe> Applicative for Vec<T> {
    fn pure(a: T) -> Self {
        vec![a]
    }
}

impl<T: SyncSafe> ApplicativeFunctor for Vec<T>
where
    T: Send + Clone,
{
    type AppFuncFn<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe> = Vec<Func>;
    fn seq<Func: Fn(Self::T) -> U + SyncSafe, U: SyncSafe>(
        self,
        func: Self::AppFuncFn<Func, U>,
    ) -> Self::Out<U> {
        func.iter()
            .flat_map(|f| self.iter().map(|i| f(i.clone())).collect::<Vec<U>>())
            .collect()
    }
}

impl<T: SyncSafe> Monad for Vec<T> {
    fn bind<U: SyncSafe>(
        self,
        func: impl Fn(Self::T) -> Self::Out<U> + SyncSafe,
    ) -> Self::Out<U> {
        self.into_iter().flat_map(func).collect()
    }
}

#[cfg(test)]
mod test {
    use crate::typeclasses::applicative_functor::seq;

    use super::*;

    #[test]
    fn test_empty_vec() {
        assert_eq!(Vec::<u32>::empty(), []);
    }
    #[test]
    fn test_identity_vec() {
        assert_eq!(combine(vec![0, 1, 2], Vec::<u32>::empty()), vec![0, 1, 2]);
        assert_eq!(combine(Vec::<u32>::empty(), vec![0, 1, 2]), vec![0, 1, 2]);
        assert!(combine(Vec::<u32>::empty(), Vec::<u32>::empty()).is_empty());
    }

    #[test]
    fn test_combine_vec() {
        assert_eq!(combine(vec![3], vec![4]), vec![3, 4]);
        assert_eq!(combine(vec![3], vec![]), vec![3]);
        assert_eq!(combine(vec![], vec![4]), vec![4]);
        assert_eq!(combine::<Vec<u32>>(vec![], vec![]), vec![]);
    }
    #[test]
    fn test_fmap_vec() {
        assert_eq!(vec![3, 4].fmap(|i| i + 4), vec![7, 8]);
        assert_eq!(fmap(vec![3, 4], |i| i + 4), vec![7, 8]);
        assert_eq!(fmap(vec![], |i: u32| i + 4), vec![]);
    }
    #[test]
    fn test_pure_vec() {
        assert_eq!(pure::<Vec<_>>(2), vec![2]);
    }

    #[test]
    fn test_seq_vec() {
        let func = vec![|x| x + 2, |x| x + 3];
        assert_eq!(vec![3u32, 4, 5].seq(func.clone()), vec![5, 6, 7, 6, 7, 8]);
        assert_eq!(seq(vec![3u32, 4, 5], func), vec![5, 6, 7, 6, 7, 8]);
    }

    fn empty_if_even<M: Monad<T = u32> + Monoid>(input: String) -> M {
        if input.len() % 2 == 0 {
            M::empty()
        } else {
            M::pure(input.len() as u32)
        }
    }

    #[test]
    fn test_bind_vec() {
        assert_eq!(
            vec!["dog".to_string(), "crow".to_string()].bind(empty_if_even),
            vec![3]
        );
        assert_eq!(
            bind(vec!["dog".to_string(), "crow".to_string()], empty_if_even),
            vec![3]
        );
        assert_eq!(bind(vec![], empty_if_even), vec![]);
    }

    fn add4(x: u32) -> u32 {
        x + 4
    }

    #[test]
    fn test_lift1_vec() {
        let new_func = lift_m1::<Vec<_>, _, _>(add4);
        assert_eq!(new_func(vec![2, 3, 4]), vec![6, 7, 8]);
        assert!(new_func(vec![]).is_empty());
    }

    fn add2(a: u32, b: u32) -> u32 {
        a + b
    }
    #[test]
    fn test_lift2_vec() {
        let new_func = lift_m2::<Vec<_>, _, _, _>(add2);
        assert_eq!(
            new_func(vec![1, 2, 3], vec![4, 5, 6]),
            vec![5, 6, 7, 6, 7, 8, 7, 8, 9]
        );
        assert!(new_func(vec![1, 2, 3], vec![]).is_empty());
        assert!(new_func(vec![], vec![4, 5, 6]).is_empty());
        assert!(new_func(vec![], vec![]).is_empty());
    }
}
