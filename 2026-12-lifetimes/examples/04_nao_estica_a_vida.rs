// Corrigido: a função devolve a `String` (o dono), e não uma referência para ela.
fn greeting(name: &str) -> String {
    format!("Olá, {name}!")
}

fn main() {
    println!("{}", greeting("Ana"));
}
