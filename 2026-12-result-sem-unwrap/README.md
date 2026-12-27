# Erros em Rust sem `unwrap`: `Result` e o operador `?`

A mesma função lê a porta de um servidor de duas formas: com `unwrap`, que derruba o programa numa entrada inválida, e com `Result` e `?`, que devolve o erro para quem chamou.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` é instalada sozinha pelo `rustup`.

## Subir as dependências

Nenhuma dependência externa.

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Demonstrações

### 01: o `unwrap` entra em pânico

```sh
cargo run -q --example 01_unwrap_panico
```

A saída deve mostrar: a porta válida (`8080`) e, na entrada inválida (`80a`), o programa terminando em pânico, com código de saída 101:

```text
lida: 8080

thread 'main' (12345) panicked at examples/01_unwrap_panico.rs:7:23:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

O número depois de `'main'` muda a cada execução.

### 02: a mesma função com `Result` e `?`

```sh
cargo run -q --example 02_result_interrogacao
```

A saída deve mostrar: as mesmas entradas, agora sem pânico. O programa termina normalmente.

```text
lida: 8080
ok: 8080
✗ invalid digit found in string
```

## Derrubar

Nada a derrubar.
