use std::marker::PhantomData;

use crate::typeclasses::{SyncSafe, free_effect::FreeEffect, monad::Monad};

trait CloneableFn<T, Out>: Fn(T) -> Out + Send + Sync
where
    Out: Monad + Send,
    T: Send,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, Out>>
    where
        Self: 'a;
}

impl<F, T, Out> CloneableFn<T, Out> for F
where
    Out: Monad + Send,
    T: Send,
    F: Fn(T) -> Out + Clone + Send + Sync,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, Out>>
    where
        Self: 'a,
    {
        Box::new(self.clone())
    }
}
impl<'a, T, Out> Clone for Box<dyn 'a + CloneableFn<T, Out>>
where
    Out: 'a + Monad + Send,
    T: 'a + Send,
{
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}

#[derive(Clone)]
pub struct FreeBind<T, In, Out>
where
    In: Monad<T = T> + SyncSafe,
    Out: 'static + Monad + Send,
    T: 'static + Send,
{
    func: Box<dyn CloneableFn<T, Out>>,
    _ph: PhantomData<In>,
}

impl<T, In, Out> FreeBind<T, In, Out>
where
    In: Monad<T = T> + SyncSafe,
    Out: Monad + Send,
    T: Send,
{
    pub fn new(func: impl Fn(T) -> Out + SyncSafe) -> FreeBind<T, In, Out> {
        FreeBind {
            func: Box::new(func),
            _ph: PhantomData,
        }
    }
}

impl<T, In, Out> FreeEffect for FreeBind<T, In, Out>
where
    In: Monad<T = T, Out<Out::T> = Out> + SyncSafe,
    Out: Monad + SyncSafe,
    T: SyncSafe,
{
    type In = In;
    type Out = Out;
    fn fold(&self, source: Self::In) -> Self::Out {
        Self::In::bind::<Out::T>(source, self.func.clone())
    }
}
