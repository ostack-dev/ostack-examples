// Write-through: a escrita só responde depois de gravar no
// banco e no cache. O banco vem primeiro: se ele falhar, o
// cache não fica com um preço que não existe.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;

// Em segundos, como o EX do Redis.
pub const TTL: u64 = 60;

pub fn set_price(
    cache: &dyn Cache,
    db: &dyn Database,
    key: &str,
    price: Price,
) {
    db.write(key, price);
    cache.set(key, price, TTL);
}
