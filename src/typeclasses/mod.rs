pub mod applicative;
pub mod applicative_functor;
pub mod free_effect;
pub mod functor;
pub mod monad;
pub mod monoid;
pub mod semigroup;

pub trait SyncSafe: Send + Sync + Clone + 'static {}
impl<T> SyncSafe for T where T: Sync + Send + Clone + 'static {}
