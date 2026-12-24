// Preço em centavos, para não somar dinheiro em ponto
// flutuante. Imprime como "R$ 100,00".

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price(u64);

impl Price {
    pub const fn reais(reais: u64) -> Self {
        Price(reais * 100)
    }
}

impl fmt::Display for Price {
    fn fmt(
        &self,
        f: &mut fmt::Formatter,
    ) -> fmt::Result {
        write!(f, "R$ {},{:02}", self.0 / 100, self.0 % 100)
    }
}
