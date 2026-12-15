// Etapa 5, corrigido: `<'a>` diz que a referência devolvida vem de `a` ou de `b`.
// É só o gancho para o vídeo dos lifetimes.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("a maior palavra: {}", longest("compilador", "erro"));
}
