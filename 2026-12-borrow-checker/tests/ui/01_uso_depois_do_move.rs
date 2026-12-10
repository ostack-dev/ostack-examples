// Não compila: `greet` recebe a `String` por valor, então `nome` muda de dono.
fn greet(name: String) {
    println!("Olá, {name}!");
}

fn main() {
    let nome = String::from("Ana");
    greet(nome);
    println!("{nome} tem {} letras", nome.len());
}
