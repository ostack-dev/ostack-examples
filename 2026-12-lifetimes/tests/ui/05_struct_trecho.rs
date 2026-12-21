// Não compila: uma struct que guarda uma referência precisa dizer quanto tempo ela vale.
struct Trecho {
    texto: &str,
}

fn main() {
    let livro =
        String::from("Rust não tem garbage collector. O compilador confere as referências.");
    let primeira_frase = livro.split('.').next().unwrap_or("");
    let trecho = Trecho {
        texto: primeira_frase,
    };
    println!("primeira frase: {}", trecho.texto);
}
