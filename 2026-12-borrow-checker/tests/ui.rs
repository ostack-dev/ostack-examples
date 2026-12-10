// Confere que cada arquivo de `tests/ui/` falha com exatamente a mensagem do `.stderr` ao lado.
#[test]
fn erros_de_compilacao() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
