use rust_effects::{
    prelude::*,
    typeclasses::free_effect::free::{self, free_bind, free_map, new_free},
    types::cfuture::CFuture,
};

pub fn foo<'a, M>(input: impl Monad<u32, MonadT = String, MonadOut = M>) -> M
where
    M: Monad<MonadT = u32> + Monoid + Applicative,
{
    Monad::bind(input, |a| {
        if a.len() % 2 == 1 {
            M::pure(a.len() as u32)
        } else {
            M::empty()
        }
    })
}

pub fn bar<F>(input: impl Functor<String, T = u32, Out = F>) -> F
where
    F: Functor<(), T = String> + Monoid + 'static,
{
    Functor::fmap(
        input,
        |a| {
            if a > 3 { a.to_string() } else { "".to_string() }
        },
    )
}

#[tokio::main]
async fn main() {
    println!(
        "Should be '' (odd <= 3): {}",
        bar(foo(Some("dog".to_string()))).map_or("No".to_string(), |s| s.to_string())
    );
    println!(
        "Should be no (even): {}",
        bar(foo(Some("crow".to_string()))).map_or("No".to_string(), |s| s.to_string())
    );
    println!(
        "Should be (5) (odd > 3): {}",
        bar(foo(Some("raven".to_string()))).map_or("No".to_string(), |s| s.to_string())
    );
    println!(
        "Should be No (None): {}",
        bar(foo(None::<String>)).map_or("No".to_string(), |s| s.to_string())
    );

    println!(
        "Should be list(5, ''): {:?}",
        bar(foo(vec!["donkey", "raven", "fox"]
            .into_iter()
            .map(|a| a.to_string())
            .collect::<Vec<String>>()))
    );
    println!(
        "Should be '' (Future even = 0 < 3): {:?}",
        bar(foo(CFuture::lazy("donkey".to_string()))).await
    );
    println!(
        "Should be (5): {:?}",
        bar(foo(CFuture::lazy("tiger".to_string()))).await
    );

    let startv = vec!["dog", "cat", "fox", "crow", "raven", "pigeon", "donkey"];
    let startv = lift_m1![Vec](str::to_string)(startv);

    let free = new_free::<Vec<_>, u32>();
    let free = free_bind(free, |i: String| {
        vec![(i.len() as u32), (i.matches("o").count() as u32)]
    });
    let free = free_bind(free, |i| if i <= 4 { vec![i] } else { vec![] });
    let free = free_map(free, |i| i.to_string());
    println!("FREE output: {:?}", free.fold_map(startv));
}

async fn free_func() {
    let foo = 54;
    let foo2 = 55;
    let foo_fn = |a| async { foo + a };
    let foo_afn = async |a| a + foo2;
    let ap = 2;
    let a = foo_fn(ap);
    let b = foo_afn(4);
}
