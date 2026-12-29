// A prioridade vira um
// `ValueEnum`: só entram os
// valores da lista.
use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(bin_name = "tarefas")]
struct Cli {
    title: String,

    #[arg(
        short,
        long,
        value_enum,
        default_value_t
    )]
    priority: Priority,

    #[arg(short, long)]
    done: bool,
}

#[derive(
    Clone,
    Copy,
    Default,
    ValueEnum,
)]
enum Priority {
    #[value(name = "baixa")]
    Low,
    #[default]
    #[value(name = "media")]
    Medium,
    #[value(name = "alta")]
    High,
}

impl Priority {
    fn label(
        self,
    ) -> &'static str {
        use Priority::*;
        match self {
            Low => "baixa",
            Medium => "media",
            High => "alta",
        }
    }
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
        cli.priority.label()
    );
    println!(
        "Concluída: {done}"
    );
}
