use crate::typeclasses::{
    free_effect::{free_bind::FreeBind, free_map::FreeMap},
    monad::Monad,
};

use super::{FreeEffect, effect_list::EffectList, identity::Identity};

pub struct Free<Eff>
where
    Eff: FreeEffect,
{
    pub start_effect: Eff,
}

pub fn new_free<M, U>() -> Free<Identity<M, U>>
where
    U: Send,
    M: Monad<U>,
{
    Free {
        start_effect: Identity::new(),
    }
}

pub fn free_map<Eff, V, W, In>(
    free: Free<Eff>,
    func: impl Fn(V) -> W + Send + Clone + 'static,
) -> Free<EffectList<FreeMap<V, W, In>, Eff>>
where
    V: Send + 'static,
    W: Send + 'static,
    Eff: FreeEffect<Out = In>,
    In: Send + Monad<W, MonadT = V>,
{
    free.add(FreeMap::<V, W, In>::new(func))
}

pub fn free_bind<Eff, V, W, In>(
    free: Free<Eff>,
    func: impl Fn(V) -> In::MonadOut + Send + Clone + 'static,
) -> Free<EffectList<FreeBind<V, W, In>, Eff>>
where
    V: Send + 'static,
    W: Send + 'static,
    Eff: FreeEffect<Out = In>,
    In: Send + Monad<W, MonadT = V>,
{
    free.add(FreeBind::<V, W, In>::new(func))
}

impl<Eff> Free<Eff>
where
    Eff: FreeEffect,
{
    pub fn new_effect(start_effect: Eff) -> Free<Eff>
    where
        Eff: FreeEffect,
    {
        Free::<Eff> { start_effect }
    }

    pub fn fold_map(&self, start_monad: Eff::In) -> Eff::Out {
        self.start_effect.fold(start_monad)
    }

    pub fn add<NewEff>(self, effect: NewEff) -> Free<EffectList<NewEff, Eff>>
    where
        NewEff: FreeEffect<In = Eff::Out>,
    {
        Free::<_> {
            start_effect: EffectList::from_pair(effect, self.start_effect),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::typeclasses::free_effect::{
        effect_list::EffectList,
        free::{Free, free_bind, free_map, new_free},
        free_bind::FreeBind,
        free_map::FreeMap,
        identity::Identity,
    };

    #[test]
    fn test_new_with_identity() {
        let input = Some(34u32);
        let free = new_free::<Option<_>, u32>();
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_new_with_effect_identity() {
        let input = Some(34u32);
        let ident = Identity::<Option<_>, u32>::new();
        let free = Free::new_effect(ident);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_new_with_effect_list() {
        let input = Some(34u32);
        let list = EffectList::from_pair(
            Identity::<Option<_>, u32>::new(),
            Identity::<Option<_>, u32>::new(),
        );
        let free = Free::new_effect(list);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_add_effect_from_new() {
        let input = Some(34u32);
        let free = new_free::<Option<u32>, u32>();
        let new_effect = Identity::<Option<_>, u32>::new();
        let free = free.add(new_effect);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_add_effect_from_list() {
        let input = Some(34u32);
        let list = EffectList::from_pair(
            Identity::<Option<_>, u32>::new(),
            Identity::<Option<_>, u32>::new(),
        );
        let free = Free::new_effect(list);

        let new_effect = Identity::<Option<_>, u32>::new();
        let free = free.add(new_effect);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_new_with_effect_map_same_type() {
        let input = Some(34u32);
        let mapping = FreeMap::<u32, u32, Option<_>>::new(|t| t);
        let free = Free::new_effect(mapping);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_new_with_effect_map_change_type() {
        let input = Some("dog".to_string());
        let mapping = FreeMap::<String, u32, Option<_>>::new(|t| t.len() as u32);
        let free = Free::new_effect(mapping);
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some(3))
    }

    #[test]
    fn test_add_map_effect_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, u32>();
        let mapping = FreeMap::<String, u32, Option<_>>::new(|t| t.len() as u32);
        let free = free.add(mapping);
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some(3))
    }

    #[test]
    fn test_add_two_map_effects_changing_type() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, ()>();
        let mapping = FreeMap::<String, u32, Option<_>>::new(|t| t.len() as u32);
        let free = free.add(mapping);
        let mapping2 = FreeMap::<u32, String, Option<_>>::new(|t| t.to_string());
        let free = free.add(mapping2);
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some("3".to_string()))
    }

    #[test]
    fn test_map_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, u32>();
        let free = free_map(free, |t: String| t.len());
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some(3))
    }

    #[test]
    fn test_two_maps_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<String>, ()>();
        let free = free_map(free, |t| t.len());
        let free = free_map(free, |t| t.to_string());
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some("3".to_string()))
    }

    #[test]
    fn test_new_with_effect_bind() {
        let input = Some(34u32);
        let mapping = FreeBind::<u32, u32, Option<_>>::new(|t| Some(t));
        let free = Free::new_effect(mapping);
        let out = free.fold_map(input.clone());
        assert_eq!(out, input)
    }

    #[test]
    fn test_add_bind_effect_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, ()>();
        let mapping = FreeBind::<String, u32, Option<_>>::new(|t| Some(t.len() as u32));
        let free = free.add(mapping);
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some(3))
    }

    #[test]
    fn test_add_two_bind_effects_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, ()>();
        let mapping = FreeBind::<String, u32, Option<_>>::new(|t| Some(t.len() as u32));
        let free = free.add(mapping);
        let mapping2 = FreeBind::<u32, String, Option<_>>::new(|t| Some(t.to_string()));
        let free = free.add(mapping2);
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some("3".to_string()))
    }

    #[test]
    fn test_add_two_bind_effects_empty_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<_>, ()>();
        let mapping = FreeBind::<String, u32, Option<_>>::new(|t| Some(t.len() as u32));
        let free = free.add(mapping);
        let mapping2 = FreeBind::<u32, String, Option<_>>::new(|_t| None);
        let free = free.add(mapping2);
        let out = free.fold_map(input.clone());
        assert!(out.is_none())
    }

    #[test]
    fn test_bind_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<String>, usize>();
        let free = free_bind(free, |t| Some(t.len()));
        let out = free.fold_map(input.clone());
        assert_eq!(out, Some(3))
    }

    #[test]
    fn test_two_binds_from_new() {
        let input = Some("dog".to_string());

        let free = new_free::<Option<String>, ()>();
        let free = free_bind(free, |t| Some(t.len()));
        let free = free_bind(free, |t| Some(t.to_string()));
        let out = free.fold_map(input);
        assert_eq!(out, Some("3".to_string()))
    }
}
