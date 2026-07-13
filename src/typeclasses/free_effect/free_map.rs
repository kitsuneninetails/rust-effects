use std::marker::PhantomData;

use crate::typeclasses::{SyncSafe, free_effect::FreeEffect, monad::Monad};

trait CloneableFn<T, U>: Fn(T) -> U + Send + Sync
where
    T: Send,
    U: Send,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, U>>
    where
        Self: 'a;
}

impl<F, T, U> CloneableFn<T, U> for F
where
    T: Send,
    U: Send,
    F: Fn(T) -> U + Clone + Sync + Send,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, U>>
    where
        Self: 'a,
    {
        Box::new(self.clone())
    }
}
impl<'a, T, U> Clone for Box<dyn 'a + CloneableFn<T, U>>
where
    T: 'a + Send,
    U: 'a + Send,
{
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}
pub struct FreeMap<T, In, Out>
where
    T: Send,
    In: Monad<T = T> + SyncSafe,
    Out: Monad + Send,
{
    func: Box<dyn CloneableFn<T, Out::T>>,
    _ph: PhantomData<In>,
}

impl<T, In, Out> FreeMap<T, In, Out>
where
    T: SyncSafe,
    In: Monad<T = T> + SyncSafe,
    Out: Monad + Send,
{
    pub fn new(func: impl Fn(T) -> Out::T + SyncSafe) -> Self {
        FreeMap {
            func: Box::new(func),
            _ph: PhantomData,
        }
    }
}

impl<T, In, Out> FreeEffect for FreeMap<T, In, Out>
where
    In: Monad<T = T, Out<Out::T> = Out> + SyncSafe,
    Out: Monad + SyncSafe,
    T: SyncSafe,
{
    type In = In;
    type Out = Out;
    fn fold(&self, source: Self::In) -> Self::Out {
        Self::In::fmap::<Out::T>(source, self.func.clone())
    }
}
