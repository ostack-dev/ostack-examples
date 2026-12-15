// Não compila: o resultado de `maior` pode vir de `y`, que é liberado no fim do bloco antes do `println!`.
fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let x = String::from("borrow");
    let resultado;
    {
        let y = String::from("lifetime");
        resultado = maior(&x, &y);
    }
    println!("a mais longa: {resultado}");
}
