// Stale-while-revalidate: passado o prazo de frescor, a
// leitura responde com o valor vencido e agenda a renovação.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;
use crate::queue::RefreshQueue;

// Em segundos, como o EX do Redis.
// Fresco por 60 s; vencido, mas
// ainda servido, por mais 30 s.
pub const FRESH: u64 = 60;
pub const STALE: u64 = 30;
const TTL: u64 = FRESH + STALE;

pub fn get_price(
    cache: &dyn Cache,
    db: &dyn Database,
    queue: &mut RefreshQueue,
    key: &str,
) -> Option<Price> {
    let cached = cache.get(key);
    let left = cache.ttl(key);
    if cached.is_some() {
        if left <= STALE {
            queue.push(key);
        }
        return cached;
    }
    load(cache, db, key)
}

// Roda em segundo plano.
pub fn refresh(
    cache: &dyn Cache,
    db: &dyn Database,
    queue: &mut RefreshQueue,
) {
    for key in queue.drain() {
        load(cache, db, &key);
    }
}

fn load(
    cache: &dyn Cache,
    db: &dyn Database,
    key: &str,
) -> Option<Price> {
    let price = db.read(key)?;
    cache.set(key, price, TTL);
    Some(price)
}
