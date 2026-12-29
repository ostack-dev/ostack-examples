// Uma opção com valor padrão (`--priority`) e uma flag (`--done`).
use clap::Parser;

#[derive(Parser)]
#[command(bin_name = "tarefas")]
struct Cli {
    title: String,

    #[arg(short, long, default_value_t = String::from("media"))]
    priority: String,

    #[arg(short, long)]
    done: bool,
}

fn main() {
    let cli = Cli::parse();
    let done = if cli.done {
        "sim"
    } else {
        "não"
    };
    println!(
        "Nova tarefa: {}",
        cli.title
    );
    println!(
        "Prioridade: {}",
        cli.priority
    );
    println!(
        "Concluída: {done}"
    );
}
