// Corrigido: `<'a>` diz que a saída vem de `x` ou de `y` e vive no máximo o menor dos dois.
fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("a mais longa: {}", maior("borrow", "lifetime"));
}
