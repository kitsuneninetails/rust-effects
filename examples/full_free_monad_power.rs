use rust_effects::prelude::*;

use rust_effects::example_helper::mockdb::{MockDb, MockRow};

use lazy_static::lazy_static;

lazy_static! {
    static ref mock_db: MockDb = MockDb::build_mnock_db_data();
}

free! {
    program,
    String => pure::<M1>,
    yield (u32) String => |a| a.len() as u32
}

pub fn foo<'a, M>(input: M) -> M::Out<u32>
where
    M: Monad<T = String> + Monoid + Applicative,
    M::Out<u32>: Monad<T = u32> + Monoid,
{
    Monad::bind(input, |a| {
        if a.len() % 2 == 1 {
            M::Out::pure(a.len() as u32)
        } else {
            M::Out::empty()
        }
    })
}

pub fn bar<F>(input: impl Functor<T = u32, Out<String> = F>) -> F
where
    F: Functor<T = String> + Monoid + 'static,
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

    let free = new_free::<Vec<_>>()
        .free_bind(|i: String| vec![(i.len() as u32), (i.matches("o").count() as u32)])
        .free_bind(|i| if i <= 4 { vec![i] } else { vec![] })
        .free_map(|i| i.to_string());
    println!("FREE output: {:?}", free.fold_map(startv));
}
