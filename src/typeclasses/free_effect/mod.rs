pub mod effect_list;
pub mod free;
pub mod free_bind;
pub mod free_macro;
pub mod free_map;
pub mod identity;

use crate::typeclasses::{SyncSafe, monad::Monad};

pub trait FreeEffect {
    /// Input monad for the effect
    type In: Monad + SyncSafe;
    /// Output monad for the effect
    type Out: Monad + SyncSafe;
    /// Effect's Conversion function from input to output monad
    fn fold(&self, source: Self::In) -> Self::Out;
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{
        prelude::*,
        typeclasses::{SyncSafe, free_effect::free::new_free},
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

        let free = new_free::<Vec<_>>()
            .free_map(str::to_string)
            .free_map(|a: String| a.len())
            .free_bind(only_evens);
        let out = free.fold_map(vec!["fox", "horse", "ox", "crow", "mouse", "donkey"]);

        println!("Standard out = {:?}", standard_out);
        println!("Free out = {:?}", out);
        assert_eq!(standard_out, out);
        // Nothing has been done until the wrap-up call:
        // let standard_out: Vec<usize> = freec.fold_map();
    }

    fn add_4_if_div_by_3<M>(input: u32) -> M
    where
        M: Monad<T = u32> + SyncSafe + Monoid,
    {
        if input % 3 == 0 {
            pure(input + 4)
        } else {
            empty()
        }
    }

    fn free_function<M, M2, M3, M4, Out>() -> Free<impl FreeEffect<In = M, Out = Out>>
    where
        M: Monad<T = &'static str, Out<M2::T> = M2> + SyncSafe,
        M2: Monad<T = u32, Out<M3::T> = M3> + Monoid + SyncSafe,
        M3: Monad<T = u32, Out<M4::T> = M4> + Monoid + SyncSafe,
        M4: Monad<T = u32, Out<Out::T> = Out> + Monoid + SyncSafe,
        Out: Monad<T = String> + Monoid + SyncSafe,
    {
        new_free::<M>()
            .free_bind(|a| {
                if a.len() % 2 == 0 {
                    M2::pure(a.len() as u32)
                } else {
                    M2::empty()
                }
            })
            .free_bind(add_4_if_div_by_3::<M3>)
            .free_bind(pure::<M4>)
            .free_map(|a: u32| format!("{a}"))
    }

    #[tokio::test]
    async fn test_free_function() {
        let free = free_function();
        let input = vec!["x", "xx", "xxx", "xxxx", "xxxxx", "xxxxxx", "xxxxxxx"];
        let out: Vec<String> = free.fold_map(input);

        println!("Free out = {:?}", out);
        assert_eq!(out, vec!["10".to_string()]);

        let free = free_function();
        let out: Option<String> = free.fold_map(Some("rabbit"));
        assert_eq!(out, Some("10".to_string()));
        let out = free.fold_map(Some("fox"));
        assert_eq!(out, None);
        let out = free.fold_map(None);
        assert_eq!(out, None);

        let free = free_function();
        let out: CFuture<String> = free.fold_map(CFuture::lazy("rabbit"));
        assert_eq!(out.await, "10".to_string());
        let out = free.fold_map(CFuture::lazy("fox"));
        assert_eq!(out.await, "4".to_string());
    }
}
