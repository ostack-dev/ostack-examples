// Etapa 4: iterators e closures em `top_words`, e o trait `Summary` implementado para dois tipos.
use aprender_rust::{Summary, WordCount, top_words};

fn main() {
    let texto = include_str!("../dados/texto.txt");
    println!("{}", WordCount::from_text(texto).summary());
    println!("{}", top_words(texto, 3).summary());
}
