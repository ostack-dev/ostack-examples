// Corrigido: o resultado é usado dentro do bloco, enquanto `x` e `y` ainda estão vivos.
fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let x = String::from("borrow");
    {
        let y = String::from("lifetime");
        let resultado = maior(&x, &y);
        println!("a mais longa: {resultado}");
    }
}
