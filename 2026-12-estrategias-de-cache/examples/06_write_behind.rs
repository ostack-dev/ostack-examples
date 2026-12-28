// Write-behind: as mesmas cinco mudanças viram uma escrita no
// banco. Se o processo cai antes do lote, o preço se perde.

use estrategias_de_cache::cache::MemoryCache;
use estrategias_de_cache::cache_aside::get_price;
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::MemoryDatabase;
use estrategias_de_cache::output::{
    KEY, event, part, report,
};
use estrategias_de_cache::price::Price;
use estrategias_de_cache::queue::WriteQueue;
use estrategias_de_cache::write_behind::{
    TTL, flush, set_price,
};

fn main() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = MemoryDatabase::seeded(KEY, Price::reais(100));
    let mut queue = WriteQueue::default();

    part("Cinco mudanças de preço");
    for reais in [110, 120, 130, 140, 150] {
        let price = Price::reais(reais);
        set_price(&cache, &mut queue, KEY, price);
    }
    report(&cache, &db);

    part("A gravação em lote");
    flush(&db, &mut queue);
    report(&cache, &db);

    part("O processo cai antes do lote");
    set_price(&cache, &mut queue, KEY, Price::reais(80));
    // A fila vive no processo e some com ele. O cache fica
    // fora dele, como um Redis, e continua de pé.
    drop(queue);
    event("app", "cai", "a fila se perde");
    report(&cache, &db);

    part("Depois do TTL, o preço some");
    clock.advance(TTL);
    get_price(&cache, &db, KEY);
    report(&cache, &db);
}
