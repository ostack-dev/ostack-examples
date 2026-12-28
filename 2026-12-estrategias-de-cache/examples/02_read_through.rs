// Read-through: a contagem é a do cache aside, mas quem lê
// o preço só conhece a camada de cache.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{
    KEY, part, report, request,
};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::read_through::ReadThrough;

// A aplicação: o banco não aparece aqui.
fn show_product(prices: &ReadThrough) {
    prices.get(KEY);
}

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));
    let prices = ReadThrough::new(&cache, &db);

    part("Duas leituras seguidas");
    request(1);
    show_product(&prices);
    report(&cache, &db);
    request(2);
    show_product(&prices);
    report(&cache, &db);
}
