// Não compila: `x` é liberado no fim do bloco, mas `r` ainda aponta para ele depois.
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("r: {r}");
}
