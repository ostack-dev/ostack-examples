# Lifetimes sem medo: de onde vem o `'a`

Os três erros que aparecem quando uma função ou uma struct trabalha com referências (E0106, E0597 e E0515), cada um com o código que não compila e a versão corrigida, e uma Demonstração de quando o `'a` não precisa ser escrito (elisão). Vídeo: o link entra na publicação.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` (1.100.1, com `rustfmt` e `clippy`) é instalada sozinha pelo `rustup`.

Todos os comandos abaixo rodam dentro desta pasta:

```sh
cd 2026-12-lifetimes
```

## Subir as dependências

Nenhuma dependência externa.

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

O `cargo test` roda o `tests/ui.rs`, que usa o `trybuild` para conferir que cada arquivo de `tests/ui/` falha com exatamente a mensagem do `.stderr` ao lado. As mensagens são as do Rust 1.100.1: ao subir a versão do toolchain, gere de novo com `TRYBUILD=overwrite cargo test` e revise o diff.

## Demonstrações

### 01: duas entradas, uma saída (E0106)

O código de `tests/ui/01_maior.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/01_maior.rs
```

O erro esperado está em `tests/ui/01_maior.stderr`:

```text
error[E0106]: missing lifetime specifier
 --> tests/ui/01_maior.rs:2:31
  |
2 | fn maior(x: &str, y: &str) -> &str {
  |             ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
2 | fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
  |         ++++     ++          ++          ++
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0106`.
```

`maior` recebe duas referências e devolve uma, e a assinatura não diz se ela vem de `x` ou de `y`. O `help` sugere introduzir um parâmetro de lifetime.

A versão corrigida usa `fn maior<'a>(x: &'a str, y: &'a str) -> &'a str`:

```sh
cargo run --example 01_maior
```

A saída deve mostrar:

```text
a mais longa: lifetime
```

### 02: quando não precisa anotar (elisão)

`primeira_palavra` recebe uma referência só, e o método `last_word` recebe `&self`. Nos dois casos o compilador deduz o lifetime da saída, então o código compila sem `'a`. Não tem par em `tests/ui/`.

```sh
cargo run --example 02_elisao
```

A saída deve mostrar:

```text
primeira palavra: Rust
última palavra: referência
```

As assinaturas que o compilador deduz (não é código para rodar, é o que ele lê no lugar do que está escrito):

```rust
fn primeira_palavra<'a>(s: &'a str) -> &'a str
fn last_word<'a>(&'a self) -> &'a str
```

### 03: o `'a` cobra do chamador (E0597)

O código de `tests/ui/03_cobra_do_chamador.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/03_cobra_do_chamador.rs
```

O erro esperado está em `tests/ui/03_cobra_do_chamador.stderr`:

```text
error[E0597]: `y` does not live long enough
  --> tests/ui/03_cobra_do_chamador.rs:11:31
   |
10 |         let y = String::from("lifetime");
   |             - binding `y` declared here
11 |         resultado = maior(&x, &y);
   |                               ^^ borrowed value does not live long enough
12 |     }
   |     - `y` dropped here while still borrowed
13 |     println!("a mais longa: {resultado}");
   |                              --------- borrow later used here
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0597`.
```

Pelo `'a`, o `resultado` de `maior` pode vir de `y`, que é liberado no fim do bloco interno, mas o `resultado` é usado depois dele.

A versão corrigida usa o `resultado` dentro do bloco, enquanto `x` e `y` ainda estão vivos:

```sh
cargo run --example 03_cobra_do_chamador
```

A saída deve mostrar:

```text
a mais longa: lifetime
```

### 04: o `'a` não estica a vida (E0515)

O código de `tests/ui/04_nao_estica_a_vida.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/04_nao_estica_a_vida.rs
```

O erro esperado está em `tests/ui/04_nao_estica_a_vida.stderr`:

```text
error[E0515]: cannot return reference to local variable `message`
 --> tests/ui/04_nao_estica_a_vida.rs:4:5
  |
4 |     &message
  |     ^^^^^^^^ returns a reference to data owned by the current function
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0515`.
```

`greeting` monta a `String` `message` com `format!` e tenta devolver uma referência para ela, mas `message` é liberada no fim da função. Nenhuma anotação de lifetime muda isso.

A versão corrigida devolve a `String`, ou seja, o dono:

```sh
cargo run --example 04_nao_estica_a_vida
```

A saída deve mostrar:

```text
Olá, Ana!
```

### 05: struct que guarda uma referência (E0106)

O código de `tests/ui/05_struct_trecho.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/05_struct_trecho.rs
```

O erro esperado está em `tests/ui/05_struct_trecho.stderr`:

```text
error[E0106]: missing lifetime specifier
 --> tests/ui/05_struct_trecho.rs:3:12
  |
3 |     texto: &str,
  |            ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
2 ~ struct Trecho<'a> {
3 ~     texto: &'a str,
  |
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0106`.
```

O campo `texto` de `Trecho` é uma referência, e a struct precisa dizer quanto tempo ela vale.

A versão corrigida usa `struct Trecho<'a> { texto: &'a str }` e um `impl<'a> Trecho<'a>` com o método `texto`, que devolve o trecho:

```sh
cargo run --example 05_struct_trecho
```

A saída deve mostrar:

```text
primeira frase: Rust não tem garbage collector
```

## Derrubar

Nada a derrubar.
