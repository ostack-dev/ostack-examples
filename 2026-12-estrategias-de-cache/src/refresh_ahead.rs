// Refresh-ahead: uma leitura perto do fim do TTL ainda é
// acerto e agenda a renovação, antes de o valor expirar.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;
use crate::queue::RefreshQueue;

// Em segundos, como o EX do Redis.
pub const TTL: u64 = 60;
// A janela de renovação: os últimos 15 s do TTL.
pub const WINDOW: u64 = 15;

pub fn get_price(
    cache: &dyn Cache,
    db: &dyn Database,
    queue: &mut RefreshQueue,
    key: &str,
) -> Option<Price> {
    let cached = cache.get(key);
    let left = cache.ttl(key);
    if cached.is_some() {
        if left <= WINDOW {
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
