// Refresh-ahead: a leitura perto do fim do TTL renova o valor
// antes de ele expirar. Sem leitura ali, a chave expira.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::Database;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{KEY, part, report};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::queue::RefreshQueue;
use estrategias_de_cache::refresh_ahead::{
    get_price, refresh,
};

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));
    let mut queue = RefreshQueue::default();

    part("O cache enche e o preço muda");
    get_price(&cache, &db, &mut queue, KEY);
    // Outro sistema muda o preço direto no banco.
    db.write(KEY, Price::reais(120));
    report(&cache, &db);

    part("Leitura a 10 s do fim do TTL");
    clock.advance(50);
    get_price(&cache, &db, &mut queue, KEY);
    refresh(&cache, &db, &mut queue);
    report(&cache, &db);

    part("Depois do TTL original");
    clock.advance(20);
    get_price(&cache, &db, &mut queue, KEY);
    report(&cache, &db);

    part("Ninguém leu perto do fim");
    clock.advance(60);
    get_price(&cache, &db, &mut queue, KEY);
    report(&cache, &db);
}
