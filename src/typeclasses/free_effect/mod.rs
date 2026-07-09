pub mod effect_list;
pub mod free;
pub mod free_bind;
pub mod free_map;
pub mod identity;

use crate::typeclasses::functor::Functor;

pub trait FreeEffect {
    /// Input monad for the effect
    type In: Functor;
    /// Output monad for the effect
    type Out: Functor;
    /// Effect's Conversion function from input to output monad
    fn fold(&self, source: Self::In) -> Self::Out;
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{
        prelude::*,
        typeclasses::{
            SyncSafe,
            free_effect::free::{free_bind, free_map, new_free},
        },
        types::cfuture::CFuture,
    };
    use free::Free;

    #[test]
    fn test_vec_free_monad() {
        let only_evens = |a: usize| {
            if a % 2 == 0 {
                pure![Vec](a)
            } else {
                empty::<Vec<_>>()
            }
        };

        let startv = vec!["fox", "horse", "ox", "crow", "mouse", "donkey"];
        let std_step1 = fmap(startv, str::to_string);
        let std_step2 = fmap(std_step1, |a| a.len());
        let standard_out = bind(std_step2, only_evens);

        let free = new_free::<Vec<_>>();
        let free = free_map(free, str::to_string);
        let free = free_map(free, |a: String| a.len());
        let free = free_bind(free, only_evens);
        let out = free.fold_map(vec!["fox", "horse", "ox", "crow", "mouse", "donkey"]);

        println!("Standard out = {:?}", standard_out);
        println!("Free out = {:?}", out);
        assert_eq!(standard_out, out);
        // Nothing has been done until the wrap-up call:
        // let standard_out: Vec<usize> = freec.fold_map();
    }

    fn only_evens<M: Monad<T = u32> + Monoid>(a: M::T) -> M {
        if a % 2 == 0 { M::pure(a) } else { M::empty() }
    }

    fn free_function<M, Out4>() -> Free<impl FreeEffect<In = M, Out = Out4>>
    where
        M: Monad<T = &'static str> + SyncSafe,
        M::T: Send + 'static,
        Out4: Send + 'static + Monad + Monoid,
    {
        let free = new_free::<M>();
        let free = free_map(free, |a: &'static str| a.len() as u32);
        let free = free_map(free, |a: u32| a + 4);
        let free = free_map(free, |a: u32| a + 4);
        let free = free_bind(free, only_evens);
        free
    }

    #[tokio::test]
    async fn test_free_function() {
        let free = free_function();
        let input = vec!["fox", "horse", "ox", "crow", "mouse", "donkey"];
        let out: Vec<u32> = free.fold_map(input);

        println!("Free out = {:?}", out);
        assert_eq!(out, vec![10, 12, 14]);

        let free = free_function();
        let out: Option<u32> = free.fold_map(Some("rabbit"));
        assert_eq!(out, Some(14u32));
        let out = free.fold_map(Some("fox"));
        assert_eq!(out, None);
        let out = free.fold_map(None);
        assert_eq!(out, None);

        let free = free_function();
        let out: CFuture<u32> = free.fold_map(CFuture::lazy("rabbit"));
        assert_eq!(out.await, 14);
        let out = free.fold_map(CFuture::lazy("fox"));
        assert_eq!(out.await, 0);
    }
}
