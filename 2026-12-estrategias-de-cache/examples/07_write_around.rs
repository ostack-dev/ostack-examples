// Write-around: a escrita ignora o cache. Se a chave já está
// lá, a leitura devolve o preço antigo até o TTL vencer.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::cache_aside::{TTL, get_price};
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{KEY, part, report};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::write_around::set_price;

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));

    part("Escrita com a chave fora do cache");
    set_price(&db, KEY, Price::reais(120));
    get_price(&cache, &db, KEY);
    report(&cache, &db);

    part("Escrita com a chave no cache");
    set_price(&db, KEY, Price::reais(150));
    get_price(&cache, &db, KEY);
    report(&cache, &db);

    part("Depois do TTL");
    clock.advance(TTL);
    get_price(&cache, &db, KEY);
    report(&cache, &db);
}
