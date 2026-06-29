#[macro_export]
macro_rules! free {
    ($m:tt, $( $funcs:tt), *) => {
        pure::<$m<_>>
    };
}

free![M, U, bind1, bind2, bind3, map];

fn free_function<M, Out, Out2, Out3, Out4>() -> Free<impl FreeEffect<In = M, Out = Out4>>
where
    M: Monad<u32, MonadT = &'static str, MonadOut = Out> + 'static,
    M::MonadT: 'static,
    Out: 'static + Monad<u32, MonadT = u32, MonadOut = Out2>,
    Out2: 'static + Monad<u32, MonadT = u32, MonadOut = Out3>,
    Out3: 'static + Monad<u32, MonadT = u32, MonadOut = Out4>,
    Out4: 'static + Monad<MonadT = u32> + Monoid,
{
    let free = new_free::<M, _>();
    let free = free_map(free, |a| a.len() as u32);
    let free = free_map(free, |a| a + 4);
    let free = free_map(free, |a| a + 4);
    let free = free_bind(free, only_evens);
    free
}
