// Corrigido: uma `&mut` de cada vez. `r1` termina no último uso, antes de `r2` começar.
fn main() {
    let mut s = String::from("olá");
    let r1 = &mut s;
    r1.push_str(", mundo");
    let r2 = &mut s;
    r2.push('!');
    println!("{s}");
}
