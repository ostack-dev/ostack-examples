// As filas do trabalho em segundo plano. Nada sai delas
// sozinho: a demonstração decide a hora, e a saída não
// depende da ordem das threads.

use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use crate::output::{event, priced};
use crate::price::Price;

/// Chaves à espera de renovação. Cada chave entra uma vez.
#[derive(Default)]
pub struct RefreshQueue {
    keys: BTreeSet<String>,
}

impl RefreshQueue {
    pub fn push(
        &mut self,
        key: &str,
    ) {
        self.keys.insert(key.into());
        event("fila", "agenda", key);
    }

    pub fn drain(&mut self) -> BTreeSet<String> {
        mem::take(&mut self.keys)
    }
}

/// Escritas à espera do banco. Uma escrita nova na mesma
/// chave substitui a anterior: só o último preço fica.
#[derive(Default)]
pub struct WriteQueue {
    prices: BTreeMap<String, Price>,
}

impl WriteQueue {
    pub fn push(
        &mut self,
        key: &str,
        price: Price,
    ) {
        self.prices.insert(key.into(), price);
        event("fila", "guarda", priced(key, price));
    }

    pub fn drain(&mut self) -> BTreeMap<String, Price> {
        mem::take(&mut self.prices)
    }
}
