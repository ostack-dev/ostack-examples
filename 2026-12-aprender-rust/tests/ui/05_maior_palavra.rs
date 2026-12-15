// Não compila: a função devolve uma referência, e o compilador não sabe se ela vem de `a` ou de `b`.
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("a maior palavra: {}", longest("compilador", "erro"));
}
