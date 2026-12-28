// Roda cada comando das Demonstrações do README e compara a
// saída com o bloco `text` que vem depois dele. O comando
// sem bloco roda todas as partes, uma depois da outra.

use std::process::Command;

const README: &str = include_str!("../README.md");

fn run(command: &str) -> String {
    let args = command.split_whitespace().skip(1);
    let output = Command::new(env!("CARGO"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{command}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_saida_e_a_que_o_readme_mostra() {
    let sections: Vec<_> =
        README.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), 7);

    for section in sections {
        let mut whole = None;
        let mut parts = Vec::new();
        for block in section.split("```sh\n").skip(1) {
            let (command, rest) =
                block.split_once("\n```").unwrap();
            let Some((_, text)) =
                rest.split_once("```text\n")
            else {
                whole = Some(command);
                continue;
            };
            let (expected, _) =
                text.split_once("```").unwrap();
            assert_eq!(run(command), expected, "{command}");
            parts.push(expected);
        }
        assert!(!parts.is_empty(), "{section}");
        if let Some(command) = whole {
            let expected = parts.join("\n");
            assert_eq!(run(command), expected, "{command}");
        }
    }
}
