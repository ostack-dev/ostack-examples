// Cache aside: duas leituras custam uma ida ao banco, e a
// escrita apaga a chave para a próxima leitura buscar de novo.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::cache_aside::{
    get_price, set_price,
};
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{
    KEY, part, report, request,
};
use estrategias_de_cache::price::Price;

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));

    part("Duas leituras seguidas");
    request(1);
    get_price(&cache, &db, KEY);
    report(&cache, &db);
    request(2);
    get_price(&cache, &db, KEY);
    report(&cache, &db);

    part("O preço muda");
    set_price(&cache, &db, KEY, Price::reais(120));
    report(&cache, &db);

    part("A leitura seguinte");
    get_price(&cache, &db, KEY);
    report(&cache, &db);
}
