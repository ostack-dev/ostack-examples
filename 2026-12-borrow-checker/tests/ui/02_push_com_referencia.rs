// Não compila: `primeiro` ainda está em uso quando o `push` pede `v` como mutável.
fn main() {
    let mut v = vec![1, 2, 3];
    let primeiro = &v[0];
    v.push(4);
    println!("primeiro: {primeiro}");
    println!("v: {v:?}");
}
