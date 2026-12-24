// A saída das demonstrações: o título de cada parte, um
// evento por linha e o fechamento. Com um número depois do
// comando (`-- 2`), só aquela parte é impressa; as outras
// rodam em silêncio, para o estado ser o mesmo.

use std::cell::Cell;
use std::env;
use std::fmt::Display;

use crate::cache::MemoryCache;
use crate::database::MemoryDatabase;

/// A chave de todas as demonstrações.
pub const KEY: &str = "product:42";

thread_local! {
    static PART: Cell<u32> = const { Cell::new(0) };
}

fn selected() -> Option<u32> {
    env::args().nth(1)?.parse().ok()
}

fn print(line: impl Display) {
    if selected().is_none_or(|part| part == PART.get()) {
        println!("{line}");
    }
}

/// Começa uma parte da demonstração.
pub fn part(title: &str) {
    if selected().is_none() && PART.get() > 0 {
        println!();
    }
    PART.set(PART.get() + 1);
    print(format!("{}. {title}", PART.get()));
}

/// Um evento: quem agiu, o que fez e com o quê.
pub fn event(
    who: &str,
    action: &str,
    what: impl Display,
) {
    print(format!("{who:<8}{action:<8}{what}"));
}

/// A contagem do banco e o preço nos dois lados.
pub fn report(
    cache: &MemoryCache,
    db: &MemoryDatabase,
) {
    let reads = count(db.reads(), "leitura");
    let writes = count(db.writes(), "escrita");
    print(format!("banco: {reads}, {writes}"));

    let cached = cache.peek(KEY).map(|p| p.to_string());
    let cached = cached.as_deref().unwrap_or("vazio");
    let stored = db.peek(KEY).map(|p| p.to_string());
    let stored = stored.as_deref().unwrap_or("vazio");
    print(format!("cache {cached} | banco {stored}"));
}

fn count(
    n: u32,
    name: &str,
) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {name}{plural}")
}
