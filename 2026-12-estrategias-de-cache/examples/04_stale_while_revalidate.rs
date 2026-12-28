// Stale-while-revalidate: a leitura recebe o preço vencido na
// hora, e a renovação deixa o novo para a leitura seguinte.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::Database;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{KEY, part, report};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::queue::RefreshQueue;
use estrategias_de_cache::stale_while_revalidate::{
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

    part("Leitura 10 s depois do frescor");
    clock.advance(70);
    get_price(&cache, &db, &mut queue, KEY);
    refresh(&cache, &db, &mut queue);
    report(&cache, &db);

    part("A leitura seguinte");
    get_price(&cache, &db, &mut queue, KEY);
    report(&cache, &db);

    part("Passou a janela inteira");
    clock.advance(100);
    get_price(&cache, &db, &mut queue, KEY);
    report(&cache, &db);
}
