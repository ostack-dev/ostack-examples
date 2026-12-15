// Não compila: `message` é liberada no fim da função, e nenhum lifetime faz a referência durar mais.
fn greeting(name: &str) -> &str {
    let message = format!("Olá, {name}!");
    &message
}

fn main() {
    println!("{}", greeting("Ana"));
}
