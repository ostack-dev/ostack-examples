// Três subcomandos num enum:
// add, list e done.
use clap::{
    Parser, Subcommand,
    ValueEnum,
};
use std::fs;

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

        #[arg(
            short,
            long,
            value_enum,
            default_value_t
        )]
        priority: Priority,
    },
    List,
    Done {
        id: usize,
    },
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

fn list() {
    for (id, task) in
        (1..).zip(load())
    {
        println!("{id} {task}");
    }
}

fn done(id: usize) {
    let mut tasks = load();
    // O id começa em 1.
    let i = id.wrapping_sub(1);
    let Some(task) =
        tasks.get_mut(i)
    else {
        eprintln!("Não achei.");
        std::process::exit(1);
    };
    *task = task.replacen(
        "[ ]", "[x]", 1,
    );
    save(&tasks);
    println!("Concluída!");
}

// Uma tarefa por linha.
fn load() -> Vec<String> {
    fs::read_to_string(FILE)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

fn save(tasks: &[String]) {
    let text = tasks.join("\n");
    fs::write(FILE, text)
        .expect("não salvou");
}
