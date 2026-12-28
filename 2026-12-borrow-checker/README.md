# Borrow checker sem medo: as regras por trás de cada erro

Os quatro erros do borrow checker que todo iniciante encontra (E0382, E0502, E0499 e E0597), cada um com o código que não compila e a versão corrigida, e uma Demonstração de que o empréstimo acaba no último uso. Vídeo: o link entra na publicação.

**Flashcards:** o arquivo [`flashcards.txt`](flashcards.txt) traz 5 cartões do vídeo para o Anki: a correção de cada um dos quatro erros e a escolha entre `clone` e referência. Baixe o arquivo e, no Anki do computador, abra Arquivo > Importar.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` (1.100.1, com `rustfmt` e `clippy`) é instalada sozinha pelo `rustup`.

Todos os comandos abaixo rodam dentro desta pasta:

```sh
cd 2026-12-borrow-checker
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

### 01: uso depois do move (E0382)

O código de `tests/ui/01_uso_depois_do_move.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/01_uso_depois_do_move.rs
```

O erro esperado está em `tests/ui/01_uso_depois_do_move.stderr`:

```text
error[E0382]: borrow of moved value: `nome`
 --> tests/ui/01_uso_depois_do_move.rs:9:38
  |
7 |     let nome = String::from("Ana");
  |         ---- move occurs because `nome` has type `String`, which does not implement the `Copy` trait
8 |     greet(nome);
  |           ---- value moved here
9 |     println!("{nome} tem {} letras", nome.len());
  |                                      ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `greet` to borrow instead if owning the value isn't necessary
 --> tests/ui/01_uso_depois_do_move.rs:2:16
  |
2 | fn greet(name: String) {
  |    -----       ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
8 |     greet(nome.clone());
  |               ++++++++
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0382`.
```

`greet` recebe a `String` por valor, então `nome` muda de dono na chamada e não pode ser usado na linha seguinte.

A versão corrigida passa `&nome`:

```sh
cargo run --example 01_uso_depois_do_move
```

A saída deve mostrar:

```text
Olá, Ana!
Ana tem 3 letras
```

### 02: referência viva durante o push (E0502)

O código de `tests/ui/02_push_com_referencia.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/02_push_com_referencia.rs
```

O erro esperado está em `tests/ui/02_push_com_referencia.stderr`, com as três marcações (empréstimo imutável, empréstimo mutável e uso posterior):

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> tests/ui/02_push_com_referencia.rs:5:5
  |
4 |     let primeiro = &v[0];
  |                     - immutable borrow occurs here
5 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
6 |     println!("primeiro: {primeiro}");
  |                          -------- immutable borrow later used here
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0502`.
```

`primeiro` é uma referência para dentro de `v` e ainda é usado depois do `v.push(4)`, que pede `v` como mutável.

A versão corrigida copia o valor (`let primeiro = v[0];`):

```sh
cargo run --example 02_push_com_referencia
```

A saída deve mostrar:

```text
primeiro: 1, v: [1, 2, 3, 4]
```

A explicação oficial do erro, usada na Cena "Como ler qualquer erro do borrow checker":

```sh
rustc --explain E0502
```

A saída deve começar com `A variable already borrowed with a certain mutability (either mutable or immutable) was borrowed again with a different mutability.`, seguida de um exemplo errado e da correção.

### 03: dois `&mut` ao mesmo tempo (E0499)

O código de `tests/ui/03_dois_mut.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/03_dois_mut.rs
```

O erro esperado está em `tests/ui/03_dois_mut.stderr`:

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> tests/ui/03_dois_mut.rs:5:14
  |
4 |     let r1 = &mut s;
  |              ------ first mutable borrow occurs here
5 |     let r2 = &mut s;
  |              ^^^^^^ second mutable borrow occurs here
6 |     r1.push_str(", mundo");
  |     -- first borrow later used here
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0499`.
```

`r1` e `r2` são `&mut s` ao mesmo tempo, e `r1` ainda é usado depois que `r2` nasce.

A versão corrigida usa uma `&mut` de cada vez:

```sh
cargo run --example 03_dois_mut
```

A saída deve mostrar:

```text
olá, mundo!
```

### 04: o empréstimo acaba no último uso

É o código de `tests/ui/02_push_com_referencia.rs` com o `println!` de `primeiro` uma linha acima, antes do `push`. Compila, porque o empréstimo dura até o último uso de `primeiro`, não até o fim do bloco. Não tem par em `tests/ui/`.

```sh
cargo run --example 04_ultimo_uso
```

A saída deve mostrar:

```text
primeiro: 1
v: [1, 2, 3, 4]
```

### 05: não vive o suficiente (E0597)

O código de `tests/ui/05_nao_vive_o_suficiente.rs` não compila. Para ver o erro:

```sh
rustc --edition 2024 tests/ui/05_nao_vive_o_suficiente.rs
```

O erro esperado está em `tests/ui/05_nao_vive_o_suficiente.stderr`:

```text
error[E0597]: `x` does not live long enough
 --> tests/ui/05_nao_vive_o_suficiente.rs:6:13
  |
5 |         let x = 5;
  |             - binding `x` declared here
6 |         r = &x;
  |             ^^ borrowed value does not live long enough
7 |     }
  |     - `x` dropped here while still borrowed
8 |     println!("r: {r}");
  |                   - borrow later used here
```

Depois dele, o `rustc` imprime o rodapé abaixo e termina com código de saída 1:

```text
error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0597`.
```

`x` é liberado no fim do bloco interno, mas `r` ainda aponta para ele depois do bloco.

A versão corrigida declara `x` no escopo de fora:

```sh
cargo run --example 05_nao_vive_o_suficiente
```

A saída deve mostrar:

```text
r: 5
```

## Derrubar

Nada a derrubar.
