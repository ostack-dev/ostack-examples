// O banco: o trait que as estratégias usam e a versão em
// memória, que conta cada leitura e cada escrita.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::output::event;
use crate::price::Price;

pub trait Database {
    fn read(
        &self,
        key: &str,
    ) -> Option<Price>;
    fn write(
        &self,
        key: &str,
        price: Price,
    );
}

pub struct MemoryDatabase {
    prices: RefCell<HashMap<String, Price>>,
    reads: Cell<u32>,
    writes: Cell<u32>,
}

impl MemoryDatabase {
    /// Um banco que já tem um preço. Ele não entra na
    /// contagem de escritas.
    pub fn seeded(
        key: &str,
        price: Price,
    ) -> Self {
        MemoryDatabase {
            prices: RefCell::new(HashMap::from([(
                key.into(),
                price,
            )])),
            reads: Cell::new(0),
            writes: Cell::new(0),
        }
    }

    pub fn reads(&self) -> u32 {
        self.reads.get()
    }

    pub fn writes(&self) -> u32 {
        self.writes.get()
    }

    /// O preço guardado, sem contar leitura nem imprimir
    /// evento. É para o fechamento e os testes.
    pub fn peek(
        &self,
        key: &str,
    ) -> Option<Price> {
        self.prices.borrow().get(key).copied()
    }
}

impl Database for MemoryDatabase {
    fn read(
        &self,
        key: &str,
    ) -> Option<Price> {
        self.reads.update(|n| n + 1);
        let price = self.peek(key)?;
        event("banco", "leitura", format!("{key} {price}"));
        Some(price)
    }

    fn write(
        &self,
        key: &str,
        price: Price,
    ) {
        self.writes.update(|n| n + 1);
        self.prices.borrow_mut().insert(key.into(), price);
        event("banco", "escrita", format!("{key} {price}"));
    }
}
