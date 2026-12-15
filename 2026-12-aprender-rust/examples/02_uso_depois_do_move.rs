// Etapa 2, corrigido: `count_words` só pega `texto` emprestado (`&texto`), e `main` continua dona dele.
use aprender_rust::count_words;

fn main() {
    let texto = String::from("Rust é rápido e Rust é seguro");
    let total = count_words(&texto);
    println!("{total} palavras em \"{texto}\"");
}
