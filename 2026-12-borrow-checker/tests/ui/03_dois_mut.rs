// Não compila: `r1` e `r2` são `&mut s` ao mesmo tempo, e as duas são usadas depois.
fn main() {
    let mut s = String::from("olá");
    let r1 = &mut s;
    let r2 = &mut s;
    r1.push_str(", mundo");
    r2.push('!');
    println!("{s}");
}
