// Write-through: cinco mudanças de preço, cinco escritas no
// banco, e a leitura seguinte já acerta o último preço.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::cache_aside::get_price;
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{KEY, part, report};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::write_through::set_price;

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));

    part("Cinco mudanças de preço");
    for reais in [110, 120, 130, 140, 150] {
        let price = Price::reais(reais);
        set_price(&cache, &db, KEY, price);
    }
    report(&cache, &db);

    part("A leitura seguinte");
    get_price(&cache, &db, KEY);
    report(&cache, &db);
}
