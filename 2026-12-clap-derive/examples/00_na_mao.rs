// Comparação: lendo o argumento à mão, sem clap.
use std::env;

fn main() {
    // O primeiro item é o nome do programa, por isso o `nth(1)`.
    match env::args().nth(1) {
        Some(title) => {
            println!(
                "Nova tarefa: {title}"
            )
        }
        None => eprintln!(
            "uso: tarefas <TITLE>"
        ),
    }
}
