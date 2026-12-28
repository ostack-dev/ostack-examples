// A saída das demonstrações: o título de cada parte, um
// evento por linha e o fechamento. Com um número depois do
// comando (`-- 2`), só aquela parte é impressa; as outras
// rodam em silêncio, para o estado ser o mesmo.

use std::cell::Cell;
use std::env;
use std::fmt::Display;

use crate::cache::MemoryCache;
use crate::database::MemoryDatabase;
use crate::price::Price;

/// A chave de todas as demonstrações.
pub const KEY: &str = "produto:42";

thread_local! {
    static PART: Cell<u32> = const { Cell::new(0) };
    // As leituras e escritas já contadas por um fechamento.
    static COUNTED: Cell<(u32, u32)> =
        const { Cell::new((0, 0)) };
    // O próximo evento imprime o cabeçalho antes dele.
    static HEADER: Cell<bool> = const { Cell::new(false) };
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
    HEADER.set(true);
}

/// Começa uma requisição dentro de uma parte, com o próprio
/// cabeçalho.
pub fn request(n: u32) {
    print(format!("\n  {n}ª requisição"));
    HEADER.set(true);
}

/// Um evento: quem agiu, o que fez e com o quê.
pub fn event(
    who: &str,
    action: &str,
    what: impl Display,
) {
    if HEADER.replace(false) {
        let columns =
            format!("{:<10}  {:>9}", "CHAVE", "PREÇO");
        event("QUEM", "AÇÃO", columns);
    }
    print(format!("  {who:<9}{action:<9}{what}"));
}

/// A chave e o preço de um evento, com o preço alinhado à
/// direita.
pub fn priced(
    key: &str,
    price: Price,
) -> String {
    format!("{key}  {:>9}", price.to_string())
}

/// O fechamento: o preço nos dois lados, um embaixo do
/// outro, e as leituras e escritas no banco desde o
/// fechamento anterior. Toda parte termina com um.
pub fn report(
    cache: &MemoryCache,
    db: &MemoryDatabase,
) {
    print(format!("  {}", "-".repeat(39)));
    print(format!(
        "  {:<9}{:>9}  ACESSOS AO BANCO",
        "ONDE", "PREÇO"
    ));

    let cached = cache.peek(KEY).map(|p| p.to_string());
    let cached = cached.as_deref().unwrap_or("vazio");
    print(format!("  {:<9}{cached:>9}", "cache"));

    let stored = db.peek(KEY).map(|p| p.to_string());
    let stored = stored.as_deref().unwrap_or("vazio");
    let total = (db.reads(), db.writes());
    let counted = COUNTED.replace(total);
    let reads = count(total.0 - counted.0, "leitura");
    let writes = count(total.1 - counted.1, "escrita");
    print(format!(
        "  {:<9}{stored:>9}  {reads}, {writes}",
        "banco"
    ));
}

fn count(
    n: u32,
    name: &str,
) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {name}{plural}")
}
