// Cache aside: a aplicação cuida do cache sozinha. Ela
// fala com o cache e com o banco.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;

// Em segundos, como o EX do Redis.
pub const TTL: u64 = 60;

pub fn get_price(
    cache: &dyn Cache,
    db: &dyn Database,
    key: &str,
) -> Option<Price> {
    let cached = cache.get(key);
    if cached.is_some() {
        return cached;
    }
    let price = db.read(key)?;
    cache.set(key, price, TTL);
    Some(price)
}

pub fn set_price(
    cache: &dyn Cache,
    db: &dyn Database,
    key: &str,
    price: Price,
) {
    db.write(key, price);
    cache.del(key);
}
