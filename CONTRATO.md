# Contrato do Exemplo

Toda pasta deste repositório segue estas regras. O Revisor Técnico executa o `README.md` da pasta ao pé da letra, num clone limpo e com os containers subidos do zero. Se um passo falhar, o Exemplo é reprovado, mesmo que o código esteja certo.

## Pasta

- Cada peça tem uma pasta com o id dela: `AAAA-MM-<slug>/`. Exemplo: `2026-12-borrow-checker/`.
- A pasta roda sozinha, com o próprio `Cargo.toml` e, quando precisa de serviços, o próprio `docker-compose.yml`.
- Cada demonstração é um arquivo em `examples/NN_<nome>.rs`, como `examples/01_conexao_direta.rs`.

## README da pasta

Não há `Makefile`: quem diz o que fazer é o `README.md` da pasta. Ele é escrito em pt-BR, parte do [modelo](_modelo/README.md) e tem estas seções, nesta ordem:

1. **Pré-requisitos**
2. **Subir as dependências**
3. **Verificar**: fmt, clippy com `-D warnings` e testes.
4. **Demonstrações**: uma por `examples/NN_*`, com o comando e o que a saída deve mostrar.
5. **Derrubar**

Todo comando fica num bloco de código. Uma seção que não se aplica continua no README e diz isso ("Nenhuma dependência externa.").

## Flashcards

A pasta de um vídeo longo pode trazer um `flashcards.txt`, com os cartões do vídeo para importar no Anki. Ele é opcional e entra depois do código, sem mover a tag da peça.

- O arquivo é gerado e revisado fora deste repositório. Não o edite aqui: uma correção chega num PR com o arquivo novo.
- Quando ele existe, a abertura do `README.md` da pasta termina com a nota **Flashcards** do [modelo](_modelo/README.md): quantos cartões são, o que eles cobrem e como importar.

## Idioma

- Identificadores em inglês.
- Comentários, nomes dos exemplos e READMEs em pt-BR.

## Versões fixadas

- O `Cargo.lock` entra no repositório.
- O toolchain fica em `rust-toolchain.toml`, com uma versão exata.
- As imagens Docker usam tag exata, nunca `latest`.

## Exemplos que demonstram erro de compilação

Quando a peça mostra um código que **não compila** (um erro do borrow checker, por exemplo), o par fica assim:

- **O código que não compila** fica em `tests/ui/NN_<nome>.rs`. A mensagem esperada do compilador fica ao lado, em `tests/ui/NN_<nome>.stderr`, versionada.
- **O par corrigido** fica em `examples/NN_<nome>.rs`, com o mesmo `NN_<nome>`, e é uma demonstração normal do README.
- Um teste com o [`trybuild`](https://crates.io/crates/trybuild) confere que cada arquivo de `tests/ui/` falha **com exatamente** a mensagem do `.stderr`:

  ```rust
  // tests/ui.rs
  #[test]
  fn erros_de_compilacao() {
      let t = trybuild::TestCases::new();
      t.compile_fail("tests/ui/*.rs");
  }
  ```

  O `trybuild` entra em `[dev-dependencies]`, então a seção **Verificar** (`cargo test`) já roda esse teste.
- A mensagem do compilador muda entre versões do Rust. Por isso o `rust-toolchain.toml` é obrigatório aqui. Ao subir a versão do toolchain, gere de novo os `.stderr` com `TRYBUILD=overwrite cargo test` e revise o diff: o texto que aparece no vídeo é o do `.stderr`.
- Na seção **Demonstrações** do README, cada erro traz, nesta ordem:
  1. **O comando que reproduz o erro**, rodado de dentro da pasta: `rustc --edition 2024 tests/ui/NN_<nome>.rs`. É o comando que a Tela automatizada grava.
  2. **A saída esperada inteira**, copiada do `.stderr` (não escrita à mão), com todas as marcações. Só a primeira linha do erro não basta: o roteiro aponta as marcações, e quem assiste compara com o próprio terminal. Depois dela, o `rustc` imprime `error: aborting due to 1 previous error` e a dica do `rustc --explain`; o README avisa disso.
  3. O comando do par corrigido (`cargo run --example NN_<nome>`) e a saída dele.
