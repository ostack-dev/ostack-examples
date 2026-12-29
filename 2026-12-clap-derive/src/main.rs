// A CLI cresce em examples/, um arquivo por Demonstração.
use clap::Parser;

/// Lista de tarefas no terminal
#[derive(Parser)]
#[command(bin_name = "tarefas")]
struct Cli {}

fn main() {
    Cli::parse();
    println!(
        "Siga as Demonstrações do README.md."
    );
}
