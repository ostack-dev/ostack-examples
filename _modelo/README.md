# <Título da peça>

<Uma ou duas frases: o que este código demonstra.> Vídeo: <link, acrescentado na publicação>.

**Flashcards:** o arquivo [`flashcards.txt`](flashcards.txt) traz <N> cartões do vídeo para o Anki: <o que eles cobrem>. Baixe o arquivo e, no Anki do computador, abra Arquivo > Importar. <Remova se a pasta não tem `flashcards.txt`.>

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` é instalada sozinha pelo `rustup`.
- Docker com Compose. <Remova se a pasta não sobe serviços.>

## Subir as dependências

```sh
docker compose up -d --wait
```

<Ou: "Nenhuma dependência externa.">

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Demonstrações

### 01: <nome>

```sh
cargo run --example 01_<nome>
```

A saída deve mostrar: <o que o espectador vê>.

<Para um erro de compilação, antes do comando acima: "O código de `tests/ui/01_<nome>.rs` não compila. Para ver o erro:", o bloco com `rustc --edition 2024 tests/ui/01_<nome>.rs`, "O erro esperado está em `tests/ui/01_<nome>.stderr`:", o bloco `text` com o `.stderr` inteiro, copiado dele, e "Depois dele, o `rustc` imprime `error: aborting due to 1 previous error` e a dica do `rustc --explain`. A versão corrigida:".>

## Derrubar

```sh
docker compose down -v
```

<Ou: "Nada a derrubar.">
