# <Título da peça>

<Uma ou duas frases: o que este código demonstra.> Vídeo: <link, acrescentado na publicação>.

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

<Para um erro de compilação: "O código de `tests/ui/01_<nome>.rs` não compila, e o erro esperado está em `tests/ui/01_<nome>.stderr`. A versão corrigida:" seguido do comando acima.>

## Derrubar

```sh
docker compose down -v
```

<Ou: "Nada a derrubar.">
