pub mod applicative;
pub mod applicative_functor;
pub mod free_effect;
pub mod fsync;
pub mod functor;
pub mod monad;
pub mod monad_error;
pub mod monoid;
pub mod semigroup;

pub trait SyncSafe: Send + Sync + Clone + 'static {}
impl<T> SyncSafe for T where T: Sync + Send + Clone + 'static {}

#[macro_export]
macro_rules! fx {
    ($t:ty) => {
        unsafe impl Send for $t {}
        unsafe impl Sync for $t {}
    };
}
