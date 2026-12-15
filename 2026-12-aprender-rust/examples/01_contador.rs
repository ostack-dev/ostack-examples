// Etapa 1: o contador de palavras mais simples, usando a função de `src/lib.rs`.
use aprender_rust::count_words;

fn main() {
    let texto = "Rust é rápido e Rust é seguro";
    println!("{} palavras", count_words(texto));
}
