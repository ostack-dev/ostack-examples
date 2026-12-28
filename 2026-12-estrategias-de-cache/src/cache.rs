// O cache: o trait que as estratégias usam, com o
// vocabulário do Redis, e a versão em memória.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::clock::Clock;
use crate::output::{event, priced};
use crate::price::Price;

pub trait Cache {
    /// GET: o valor, se a chave existe e não expirou.
    fn get(
        &self,
        key: &str,
    ) -> Option<Price>;
    /// SET com EX: grava o valor, que expira em `ttl` segundos.
    fn set(
        &self,
        key: &str,
        price: Price,
        ttl: u64,
    );
    /// DEL: apaga a chave.
    fn del(
        &self,
        key: &str,
    );
    /// TTL: quantos segundos faltam para a chave expirar
    /// (zero, se ela não está no cache).
    fn ttl(
        &self,
        key: &str,
    ) -> u64;
}

struct Entry {
    price: Price,
    expires_at: u64,
}

pub struct MemoryCache<'a> {
    clock: &'a Clock,
    entries: RefCell<HashMap<String, Entry>>,
}

impl<'a> MemoryCache<'a> {
    pub fn new(clock: &'a Clock) -> Self {
        let entries = RefCell::default();
        MemoryCache { clock, entries }
    }

    /// O valor guardado, sem imprimir evento. É para o
    /// fechamento e os testes, não para as estratégias.
    pub fn peek(
        &self,
        key: &str,
    ) -> Option<Price> {
        let entries = self.entries.borrow();
        let entry = entries.get(key)?;
        let alive = self.clock.now() < entry.expires_at;
        alive.then_some(entry.price)
    }
}

impl Cache for MemoryCache<'_> {
    fn get(
        &self,
        key: &str,
    ) -> Option<Price> {
        let price = self.peek(key);
        match price {
            Some(price) => {
                event("cache", "acerto", priced(key, price))
            }
            None => event("cache", "falta", key),
        }
        price
    }

    fn set(
        &self,
        key: &str,
        price: Price,
        ttl: u64,
    ) {
        let expires_at = self.clock.now() + ttl;
        let entry = Entry { price, expires_at };
        self.entries.borrow_mut().insert(key.into(), entry);
        event("cache", "grava", priced(key, price));
    }

    fn del(
        &self,
        key: &str,
    ) {
        self.entries.borrow_mut().remove(key);
        event("cache", "apaga", key);
    }

    fn ttl(
        &self,
        key: &str,
    ) -> u64 {
        let entries = self.entries.borrow();
        entries.get(key).map_or(0, |entry| {
            entry
                .expires_at
                .saturating_sub(self.clock.now())
        })
    }
}
