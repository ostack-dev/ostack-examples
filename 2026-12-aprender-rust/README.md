# Como aprender a linguagem Rust em 2027

Um contador de palavras que cresce de etapa em etapa do roteiro de estudo: as ferramentas, ownership e borrowing (E0382), tipos com `enum`, `match` e `Result`, traits, iterators e closures, e o primeiro contato com lifetimes (E0106). Vídeo: o link entra na publicação.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` (1.100.1, com `rustfmt` e `clippy`) é instalada sozinha pelo `rustup`.

Todos os comandos abaixo rodam dentro desta pasta:

```sh
cd 2026-12-aprender-rust
```

## Subir as dependências

Nenhuma dependência externa.

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

O `cargo test` roda os testes de `src/lib.rs` e o `tests/ui.rs`, que usa o `trybuild` para conferir que cada arquivo de `tests/ui/` falha com exatamente a mensagem do `.stderr` ao lado. As mensagens são as do Rust 1.100.1: ao subir a versão do toolchain, gere de novo com `TRYBUILD=overwrite cargo test` e revise o diff.

## Demonstrações

O texto das Demonstrações 03 e 04 está em `dados/texto.txt`.

### 01: as ferramentas (etapa 1)

O contador mais simples, com a função `count_words` de `src/lib.rs`:

```sh
cargo run --example 01_contador
```

A saída deve mostrar:

```text
7 palavras
```

Os testes da biblioteca:

```sh
cargo test --lib
```

A saída deve mostrar, entre as linhas de compilação e o tempo de execução:

```text
running 3 tests
test tests::counts_words ... ok
test tests::empty_text_is_its_own_case ... ok
test tests::ties_are_alphabetical ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

O tempo no fim da última linha pode variar.

O formatador e o linter:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

O `cargo fmt --check` não imprime nada e o `cargo clippy` termina com `Finished`, sem nenhum `warning`.

### 02: ownership e borrowing (etapa 2, E0382)

O código de `tests/ui/02_uso_depois_do_move.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/02_uso_depois_do_move.rs
```

O erro esperado está em `tests/ui/02_uso_depois_do_move.stderr`:

```text
error[E0382]: borrow of moved value: `texto`
 --> tests/ui/02_uso_depois_do_move.rs:9:38
  |
7 |     let texto = String::from("Rust é rápido e Rust é seguro");
  |         ----- move occurs because `texto` has type `String`, which does not implement the `Copy` trait
8 |     let total = count_words(texto);
  |                             ----- value moved here
9 |     println!("{total} palavras em \"{texto}\"");
  |                                      ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `count_words` to borrow instead if owning the value isn't necessary
 --> tests/ui/02_uso_depois_do_move.rs:2:22
  |
2 | fn count_words(text: String) -> usize {
  |    -----------       ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
8 |     let total = count_words(texto.clone());
  |                                  ++++++++
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0382`.
```

`count_words` recebe a `String` por valor, então `texto` muda de dono na chamada e não pode ser usado no `println!` seguinte.

A versão corrigida passa `&texto` para a `count_words` de `src/lib.rs`, que recebe `&str`:

```sh
cargo run --example 02_uso_depois_do_move
```

A saída deve mostrar:

```text
7 palavras em "Rust é rápido e Rust é seguro"
```

### 03: `enum`, `match`, `Result` e `?` (etapa 3)

`count_file` lê o arquivo com `?`, que devolve o erro de leitura para quem chamou, e o resultado é o `enum` `WordCount` (`Empty` ou `Words(n)`). O exemplo trata cada caso com `match`, sem `unwrap` e sem pânico:

```sh
cargo run --example 03_result
```

A saída deve mostrar:

```text
dados/texto.txt: 28 palavras
dados/vazio.txt: texto vazio
dados/nao_existe.txt: erro ao ler (entity not found)
```

O `dados/nao_existe.txt` não existe de propósito. O `entity not found` é o tipo do erro (`io::ErrorKind::NotFound`), que sai igual em Linux, macOS e Windows.

### 04: traits, iterators e closures (etapa 4)

`top_words` conta as palavras com `split_whitespace`, `map`, `filter` e um `HashMap`, e ordena com `sort_by`: da mais frequente para a menos frequente e, no empate, em ordem alfabética. O trait `Summary` está implementado para dois tipos, `WordCount` (uma linha) e `TopWords` (o relatório):

```sh
cargo run --example 04_iterators
```

A saída deve mostrar:

```text
28 palavras
1. rust: 3
2. aprende: 2
3. compilador: 2
```

Quatro palavras aparecem 2 vezes (`aprende`, `compilador`, `erro` e `quem`). A ordem alfabética desempata, então a saída é sempre a mesma.

### 05: lifetimes (etapa 5, E0106)

O código de `tests/ui/05_maior_palavra.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/05_maior_palavra.rs
```

O erro esperado está em `tests/ui/05_maior_palavra.stderr`:

```text
error[E0106]: missing lifetime specifier
 --> tests/ui/05_maior_palavra.rs:2:33
  |
2 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
2 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0106`.
```

`longest` devolve uma referência, e a assinatura não diz se ela vem de `a` ou de `b`.

A versão corrigida usa `<'a>`, como o próprio `help` do erro sugere:

```sh
cargo run --example 05_maior_palavra
```

A saída deve mostrar:

```text
a maior palavra: compilador
```

## Derrubar

Nada a derrubar.
