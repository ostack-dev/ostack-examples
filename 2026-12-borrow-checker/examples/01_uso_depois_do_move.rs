// Corrigido: `greet` só pega `nome` emprestado, e `main` continua sendo o dono.
fn greet(name: &str) {
    println!("Olá, {name}!");
}

fn main() {
    let nome = String::from("Ana");
    greet(&nome);
    println!("{nome} tem {} letras", nome.len());
}
