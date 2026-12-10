// Corrigido: `primeiro` é uma cópia do valor, não uma referência para dentro de `v`.
fn main() {
    let mut v = vec![1, 2, 3];
    let primeiro = v[0];
    v.push(4);
    println!("primeiro: {primeiro}, v: {v:?}");
}
