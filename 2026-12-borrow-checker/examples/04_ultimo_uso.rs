// O mesmo código de `tests/ui/02_push_com_referencia.rs`, com o `println!` de `primeiro`
// uma linha acima: o empréstimo acaba no último uso de `primeiro`, antes do `push`.
fn main() {
    let mut v = vec![1, 2, 3];
    let primeiro = &v[0];
    println!("primeiro: {primeiro}");
    v.push(4);
    println!("v: {v:?}");
}
