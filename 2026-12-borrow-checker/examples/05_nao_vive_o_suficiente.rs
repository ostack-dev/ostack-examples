// Corrigido: `x` é declarado no escopo de fora e vive tanto quanto `r`.
fn main() {
    let x = 5;
    let r;
    {
        r = &x;
    }
    println!("r: {r}");
}
