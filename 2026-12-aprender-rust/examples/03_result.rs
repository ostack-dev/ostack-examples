// Etapa 3: `enum` e `match` para o resultado, e `Result` com `?` para ler o arquivo, sem `unwrap`.
use aprender_rust::{WordCount, count_file};
use std::path::Path;

fn main() {
    for name in ["texto.txt", "vazio.txt", "nao_existe.txt"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("dados")
            .join(name);
        match count_file(&path) {
            Ok(WordCount::Words(n)) => println!("dados/{name}: {n} palavras"),
            Ok(WordCount::Empty) => println!("dados/{name}: texto vazio"),
            Err(error) => println!("dados/{name}: erro ao ler ({})", error.kind()),
        }
    }
}
