// Não compila: duas referências entram, uma sai, e a assinatura não diz de qual delas ela vem.
fn maior(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("a mais longa: {}", maior("borrow", "lifetime"));
}
