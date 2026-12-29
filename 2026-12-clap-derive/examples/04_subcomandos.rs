// Três subcomandos num enum:
// add, list e done.
// `rustfmt::skip` mantém as
// linhas curtas para o vídeo.
use clap::ValueEnum;
use clap::{Parser, Subcommand};
use std::fs;

#[rustfmt::skip]
const FILE: &str =
    "tarefas.txt";

#[derive(Parser)]
#[command(bin_name = "tarefas")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add {
        title: String,

        #[arg(short, long)]
        #[arg(value_enum)]
        #[arg(default_value_t)]
        priority: Priority,
    },
    List,
    Done {
        id: usize,
    },
}

#[rustfmt::skip]
#[derive(Clone, Copy)]
#[derive(Default, ValueEnum)]
enum Priority {
    #[value(name = "baixa")]
    Low,
    #[default]
    #[value(name = "media")]
    Medium,
    #[value(name = "alta")]
    High,
}

#[rustfmt::skip]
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

#[rustfmt::skip]
fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Add {
            title,
            priority,
        } => {
            add(title, priority)
        }
        Command::List => list(),
        Command::Done {
            id,
        } => done(id),
    }
}

#[rustfmt::skip]
fn add(
    title: String,
    priority: Priority,
) {
    let mut tasks = load();
    let p = priority.label();
    let task = format!(
        "[ ] {title} ({p})"
    );
    tasks.push(task);
    save(&tasks);
    println!("Adicionada!");
}

#[rustfmt::skip]
fn list() {
    for (id, task) in
        (1..).zip(load())
    {
        println!("{id} {task}");
    }
}

#[rustfmt::skip]
fn done(id: usize) {
    let mut tasks = load();
    // O id começa em 1.
    let i = id.wrapping_sub(1);
    let Some(task) =
        tasks.get_mut(i)
    else {
        eprintln!("Não achei.");
        return;
    };
    *task = task.replacen(
        "[ ]", "[x]", 1,
    );
    save(&tasks);
    println!("Concluída!");
}

// Uma tarefa por linha.
#[rustfmt::skip]
fn load() -> Vec<String> {
    fs::read_to_string(FILE)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

#[rustfmt::skip]
fn save(tasks: &[String]) {
    let text = tasks.join("\n");
    fs::write(FILE, text)
        .expect("não salvou");
}
