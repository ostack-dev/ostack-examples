// Write-behind: a escrita responde depois do cache e de uma
// fila em memória. O banco recebe o lote mais tarde.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;
use crate::queue::WriteQueue;

// Em segundos, como o EX do Redis.
pub const TTL: u64 = 60;

pub fn set_price(
    cache: &dyn Cache,
    queue: &mut WriteQueue,
    key: &str,
    price: Price,
) {
    cache.set(key, price, TTL);
    queue.push(key, price);
}

// Roda em segundo plano.
pub fn flush(
    db: &dyn Database,
    queue: &mut WriteQueue,
) {
    let batch = queue.drain();
    for (key, price) in batch {
        db.write(&key, price);
    }
}
