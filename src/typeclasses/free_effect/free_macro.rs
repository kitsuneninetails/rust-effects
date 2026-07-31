#[macro_export]
macro_rules! free {
    ($fn_name:tt,
        $ft1:ty => $f1:expr,
        yield ($ot:ty) $yt:ty => $yf:expr)
        => {
        fn $fn_name<M0, M1, M2>() -> Free<impl FreeEffect<In = M0, Out = M2>>
        where
            M0: Monad<T = $ft1, Out<M1::T> = M1> + Monoid + SyncSafe,
            M1: Monad<T = $yt, Out<M2::T> = M2> + Monoid + SyncSafe,
            M2: Monad<T = $ot> + Monoid + SyncSafe,
        {
            new_free::<M0>().free_bind($f1).free_map($yf)
        }
    };
    ($fn_name:tt, 
        $ft1:ty => $f1:expr,
        $ft2:ty => $f2:expr,
        yield ($ot:ty) $yt:ty => $yf:expr)
        => {
        fn $fn_name<M0, M1, M2, M3>() -> Free<impl FreeEffect<In = M0, Out = M3>>
        where
            M0: Monad<T = $ft1, Out<M1::T> = M1> + Monoid + SyncSafe,
            M1: Monad<T = $ft2, Out<M2::T> = M2> + Monoid + SyncSafe,
            M2: Monad<T = $yt, Out<M3::T> = M3> + Monoid + SyncSafe,
            M3: Monad<T = $ot> + Monoid + SyncSafe,
        {
            new_free::<M0>().free_bind($f1).free_bind($f2).free_map($yf)
        }
    };
    ($fn_name:tt, 
        $ft1:ty => $f1:expr,
        $ft2:ty => $f2:expr,
        $ft3:ty => $f3:expr, 
        yield ($ot:ty) $yt:ty => $yf:expr)
        => {
        fn $fn_name<M0, M1, M2, M3, M4>() -> Free<impl FreeEffect<In = M0, Out = M4>>
        where
            M0: Monad<T = $ft1, Out<M1::T> = M1> + Monoid + SyncSafe,
            M1: Monad<T = $ft2, Out<M2::T> = M2> + Monoid + SyncSafe,
            M2: Monad<T = $ft3, Out<M3::T> = M3> + Monoid + SyncSafe,
            M3: Monad<T = $yt, Out<M4::T> = M4> + Monoid + SyncSafe,
            M4: Monad<T = $ot> + Monoid + SyncSafe,
        {
            new_free::<M0>()
                .free_bind($f1)
                .free_bind($f2)
                .free_bind($f3)
                .free_map($yf)
        }
    };
    ($fn_name:tt, 
        $ft1:ty => $f1:expr,
        $ft2:ty => $f2:expr,
        $ft3:ty => $f3:expr, 
        $ft4:ty => $f4:expr, 
        yield ($ot:ty) $yt:ty => $yf:expr)
        => {
        fn $fn_name<M0, M1, M2, M3, M4, M5>() -> Free<impl FreeEffect<In = M0, Out = M5>>
        where
            M0: Monad<T = $ft1, Out<M1::T> = M1> + Monoid + SyncSafe,
            M1: Monad<T = $ft2, Out<M2::T> = M2> + Monoid + SyncSafe,
            M2: Monad<T = $ft3, Out<M3::T> = M3> + Monoid + SyncSafe,
            M3: Monad<T = $ft4, Out<M4::T> = M4> + Monoid + SyncSafe,
            M4: Monad<T = $yt, Out<M5::T> = M5> + Monoid + SyncSafe,
            M5: Monad<T = $ot> + Monoid + SyncSafe,
        {
            new_free::<M0>()
                .free_bind($f1)
                .free_bind($f2)
                .free_bind($f3)
                .free_bind($f4)
                .free_map($yf)
        }
    };    ($fn_name:tt, 
        $ft1:ty => $f1:expr,
        $ft2:ty => $f2:expr,
        $ft3:ty => $f3:expr, 
        $ft4:ty => $f4:expr, 
        $ft5:ty => $f5:expr, 
        yield ($ot:ty) $yt:ty => $yf:expr)
        => {
        fn $fn_name<M0, M1, M2, M3, M4, M5, M6>() -> Free<impl FreeEffect<In = M0, Out = M6>>
        where
            M0: Monad<T = $ft1, Out<M1::T> = M1> + Monoid + SyncSafe,
            M1: Monad<T = $ft2, Out<M2::T> = M2> + Monoid + SyncSafe,
            M2: Monad<T = $ft3, Out<M3::T> = M3> + Monoid + SyncSafe,
            M3: Monad<T = $ft4, Out<M4::T> = M4> + Monoid + SyncSafe,
            M4: Monad<T = $ft5, Out<M5::T> = M5> + Monoid + SyncSafe,
            M5: Monad<T = $yt, Out<M6::T> = M6> + Monoid + SyncSafe,
            M6: Monad<T = $ot> + Monoid + SyncSafe,
        {
            new_free::<M0>()
                .free_bind($f1)
                .free_bind($f2)
                .free_bind($f3)
                .free_bind($f4)
                .free_bind($f5)
                .free_map($yf)
        }
    };
}

#[cfg(test)]
mod test {
    use crate::{prelude::*, types::cfuture::CFuture};

    #[tokio::test]
    async fn test_free_macro2() {
        free![
            free_func,
            String => |a| if a.len() % 2 == 0 {
                pure::<M1>(a.len() as u32)
            } else {
                empty::<M1>()
            },
            yield (String) u32 => |a: u32| format!("{a}")
        ];

        let free = free_func();
        let out = free.fold_map(Some("fox".to_string()));
        assert!(out.is_none());

        let out = free.fold_map(Some("goat".to_string()));
        assert_eq!(out, Some("4".to_string()))
    }

    fn add_4_if_div_by_3<M>(input: u32) -> M
    where
        M: Monad<T = u32> + SyncSafe + Monoid,
    {
        if input % 3 == 0 {
            M::pure(input + 4)
        } else {
            M::pure(input)
        }
    }

    #[tokio::test]
    async fn test_free_macro6() {
        free! {
            free_func,
            String => 
                |a| if a.len() % 2 == 0 {
                    pure::<M1>(a.len() as u32)
                } else {
                    empty()
                },
            u32 => add_4_if_div_by_3::<M2>,
            u32 => pure::<M3>,
            u32 => pure::<M4>,
            u32 => pure::<M5>,
            yield (String) u32 => |a: u32| format!("{a}")
        }

        let free = free_func();
        let out = free.fold_map(Some("fox".to_string()));
        assert!(out.is_none());
        let out = free.fold_map(Some("goat".to_string()));
        assert_eq!(out, Some("4".to_string()));
        let out = free.fold_map(Some("donkey".to_string()));
        assert_eq!(out, Some("10".to_string()));

        let free = free_func();
        let out = free.fold_map(CFuture::lazy("fox".to_string()));
        assert_eq!(out.await, "4".to_string());
        let out = free.fold_map(CFuture::lazy("goat".to_string()));
        assert_eq!(out.await, "4".to_string());
        let out = free.fold_map(CFuture::lazy("donkey".to_string()));
        assert_eq!(out.await, "10".to_string());
        
        let free = free_func();
        let out = free.fold_map(fmap(vec!["fox", "goat", "donkey"], str::to_string));
        assert_eq!(out, vec!["4".to_string(), "10".to_string()]);
    }
}
