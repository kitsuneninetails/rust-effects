use std::marker::PhantomData;

use crate::typeclasses::{SyncSafe, monad::Monad};

use super::FreeEffect;

pub struct Identity<M>
where
    M: Monad,
{
    _ph2: PhantomData<M>,
}

impl<M> Identity<M>
where
    M: Monad,
{
    pub fn new() -> Self {
        Identity { _ph2: PhantomData }
    }
}

impl<M: Monad + SyncSafe> FreeEffect for Identity<M> {
    type In = M;
    type Out = M;
    fn fold(&self, source: Self::In) -> Self::Out {
        source
    }
}

#[cfg(test)]
mod test {
    use crate::typeclasses::free_effect::{FreeEffect, identity::Identity};

    #[test]
    fn test_identity() {
        let id = Identity::<Option<u32>>::new();
        let input = Some(33u32);
        let out = id.fold(input);
        assert_eq!(input, out);
    }
}
