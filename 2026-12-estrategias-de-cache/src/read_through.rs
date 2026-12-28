// Read-through: a camada de cache busca no banco na falta.
// Quem chama só conhece o `get` dela.

use crate::cache::Cache;
use crate::database::Database;
use crate::price::Price;

// Em segundos, como o EX do Redis.
pub const TTL: u64 = 60;

pub struct ReadThrough<'a> {
    cache: &'a dyn Cache,
    db: &'a dyn Database,
}

impl<'a> ReadThrough<'a> {
    pub fn new(
        cache: &'a dyn Cache,
        db: &'a dyn Database,
    ) -> Self {
        ReadThrough { cache, db }
    }

    pub fn get(
        &self,
        key: &str,
    ) -> Option<Price> {
        let cached = self.cache.get(key);
        if cached.is_some() {
            return cached;
        }
        let price = self.db.read(key)?;
        self.cache.set(key, price, TTL);
        Some(price)
    }
}
