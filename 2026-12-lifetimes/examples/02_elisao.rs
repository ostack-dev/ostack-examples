// Compila sem `'a`: com uma referência só na entrada, ou com `&self`, o compilador deduz o lifetime da saída.
fn primeira_palavra(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

struct Sentence {
    text: String,
}

impl Sentence {
    fn last_word(&self) -> &str {
        self.text.split_whitespace().last().unwrap_or("")
    }
}

fn main() {
    let frase = Sentence {
        text: String::from("Rust confere cada referência"),
    };
    println!("primeira palavra: {}", primeira_palavra(&frase.text));
    println!("última palavra: {}", frase.last_word());
}
