use crate::typeclasses::{SyncSafe, free_effect::FreeEffect, monad::Monad};

trait CloneableFn<T, U, In>: Fn(T) -> In::MonadOut<U> + Send + Sync
where
    In: Monad + Send,
    T: Send,
    U: SyncSafe,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, U, In>>
    where
        Self: 'a;
}

impl<F, T, U, In> CloneableFn<T, U, In> for F
where
    In: Monad + Send,
    T: Send,
    U: SyncSafe,
    F: Fn(T) -> In::MonadOut<U> + Clone + Send + Sync,
{
    fn clone_box<'a>(&self) -> Box<dyn 'a + CloneableFn<T, U, In>>
    where
        Self: 'a,
    {
        Box::new(self.clone())
    }
}
impl<'a, T, U, In> Clone for Box<dyn 'a + CloneableFn<T, U, In>>
where
    In: 'a + Monad + Send,
    T: 'a + Send,
    U: 'a + SyncSafe,
{
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}

#[derive(Clone)]
pub struct FreeBind<T, U, In>
where
    In: 'static + Monad + Send,
    T: 'static + Send,
    U: SyncSafe,
{
    func: Box<dyn CloneableFn<T, U, In>>,
}

impl<T, U, In> FreeBind<T, U, In>
where
    In: Monad + Send,
    T: Send,
    U: SyncSafe,
{
    pub fn new(func: impl Fn(T) -> In::MonadOut<U> + SyncSafe) -> FreeBind<T, U, In> {
        FreeBind {
            func: Box::new(func),
        }
    }
}

impl<T, U, In> FreeEffect for FreeBind<T, U, In>
where
    In: Monad<T = T> + SyncSafe,
    T: Send + 'static,
    U: SyncSafe,
{
    type In = In;
    type Out = In::MonadOut<U>;
    fn fold(&self, source: Self::In) -> Self::Out {
        Self::In::bind(source, self.func.clone())
    }
}
