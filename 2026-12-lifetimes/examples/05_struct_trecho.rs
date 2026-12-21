// Corrigido: `Trecho<'a>` não pode viver mais que o texto para o qual `texto` aponta.
struct Trecho<'a> {
    texto: &'a str,
}

impl<'a> Trecho<'a> {
    fn texto(&self) -> &'a str {
        self.texto
    }
}

fn main() {
    let livro =
        String::from("Rust não tem garbage collector. O compilador confere as referências.");
    let primeira_frase = livro.split('.').next().unwrap_or("");
    let trecho = Trecho {
        texto: primeira_frase,
    };
    println!("primeira frase: {}", trecho.texto());
}
