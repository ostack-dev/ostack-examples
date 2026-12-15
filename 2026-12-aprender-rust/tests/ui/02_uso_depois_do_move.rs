// Não compila: `count_words` recebe a `String` por valor, então `texto` muda de dono.
fn count_words(text: String) -> usize {
    text.split_whitespace().count()
}

fn main() {
    let texto = String::from("Rust é rápido e Rust é seguro");
    let total = count_words(texto);
    println!("{total} palavras em \"{texto}\"");
}
