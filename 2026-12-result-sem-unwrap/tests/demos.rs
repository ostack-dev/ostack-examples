// Confere a saída e o código de
// saída de cada Demonstração.
use std::process::{
    Command, Output,
};

fn run(name: &str) -> Output {
    Command::new(env!("CARGO"))
        .args([
            "run",
            "-q",
            "--example",
            name,
        ])
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b)
        .into_owned()
}

#[test]
fn unwrap_entra_em_panico() {
    let out =
        run("01_unwrap_panico");
    assert_eq!(
        out.status.code(),
        Some(101)
    );
    assert_eq!(
        text(&out.stdout),
        "lida: 8080\n"
    );
    let err = text(&out.stderr);
    assert!(err.contains(
        "called `Result::unwrap()` \
         on an `Err` value"
    ));
    assert!(err.contains(
        "InvalidDigit"
    ));
}

#[test]
fn interrogacao_devolve_o_erro()
{
    let out = run(
        "02_result_interrogacao",
    );
    assert!(
        out.status.success()
    );
    assert_eq!(
        text(&out.stdout),
        "lida: 8080\n\
         ok: 8080\n\
         ✗ invalid digit found \
         in string\n"
    );
}
