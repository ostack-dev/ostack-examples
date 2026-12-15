//! O contador de palavras que cresce de etapa em etapa.
//! Cada Demonstração em `examples/` usa uma parte desta biblioteca.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

/// Etapa 1: conta as palavras separadas por espaço.
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Etapa 3: o resultado da contagem como tipo. Texto vazio é um caso, não um zero perdido.
#[derive(Debug, PartialEq, Eq)]
pub enum WordCount {
    Empty,
    Words(usize),
}

impl WordCount {
    pub fn from_text(text: &str) -> Self {
        match count_words(text) {
            0 => WordCount::Empty,
            n => WordCount::Words(n),
        }
    }
}

/// Etapa 3: lê o arquivo e conta. O `?` devolve o erro de leitura para quem chamou.
pub fn count_file(path: &Path) -> Result<WordCount, io::Error> {
    let text = fs::read_to_string(path)?;
    Ok(WordCount::from_text(&text))
}

/// Etapa 4: as palavras mais frequentes, da mais para a menos frequente.
#[derive(Debug, PartialEq, Eq)]
pub struct TopWords(pub Vec<(String, usize)>);

/// Etapa 4: as `n` palavras mais frequentes com 3 letras ou mais, sem pontuação e em minúsculas.
/// O empate é decidido pela ordem alfabética, então a saída é sempre a mesma.
pub fn top_words(text: &str, n: usize) -> TopWords {
    let mut counts: HashMap<String, usize> = HashMap::new();
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| word.chars().count() >= 3)
        .for_each(|word| *counts.entry(word).or_insert(0) += 1);

    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|(word_a, count_a), (word_b, count_b)| {
        count_b.cmp(count_a).then_with(|| word_a.cmp(word_b))
    });
    ranked.truncate(n);
    TopWords(ranked)
}

/// Etapa 4: um trait pequeno, implementado para dois tipos.
pub trait Summary {
    fn summary(&self) -> String;
}

impl Summary for WordCount {
    fn summary(&self) -> String {
        match self {
            WordCount::Empty => String::from("texto vazio"),
            WordCount::Words(1) => String::from("1 palavra"),
            WordCount::Words(n) => format!("{n} palavras"),
        }
    }
}

impl Summary for TopWords {
    fn summary(&self) -> String {
        self.0
            .iter()
            .enumerate()
            .map(|(i, (word, count))| format!("{}. {word}: {count}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words() {
        assert_eq!(count_words("o rato roeu a roupa"), 5);
        assert_eq!(count_words("  "), 0);
    }

    #[test]
    fn empty_text_is_its_own_case() {
        assert_eq!(WordCount::from_text(""), WordCount::Empty);
        assert_eq!(WordCount::from_text("olá mundo"), WordCount::Words(2));
    }

    #[test]
    fn ties_are_alphabetical() {
        let top = top_words("beta alfa beta alfa gama", 3);
        assert_eq!(
            top.0,
            vec![
                (String::from("alfa"), 2),
                (String::from("beta"), 2),
                (String::from("gama"), 1)
            ]
        );
    }
}
