// Um campo `String` vira um
// argumento obrigatório.
use clap::Parser;

#[derive(Parser)]
#[command(bin_name = "tarefas")]
struct Cli {
    title: String,
}

fn main() {
    let cli = Cli::parse();
    println!(
        "Nova tarefa: {}",
        cli.title
    );
}
