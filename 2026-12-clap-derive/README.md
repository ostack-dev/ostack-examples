# Sua primeira CLI em Rust com clap e derive

A CLI `tarefas`, uma lista de tarefas no terminal, cresce uma peça por vez: do primeiro argumento aos subcomandos, com o `#[derive(Parser)]` do [clap](https://docs.rs/clap/4.6.10) 4.6.10. Vídeo: o link entra na publicação.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` (1.101.0, com `rustfmt` e `clippy`) é instalada sozinha pelo `rustup`.

Todos os comandos abaixo rodam dentro desta pasta:

```sh
cd 2026-12-clap-derive
```

## Subir as dependências

Nenhuma dependência externa.

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

O `cargo test` inclui o teste da Demonstração 6.

## Demonstrações

O `-q` esconde as mensagens de compilação do `cargo`: sobra só a saída da CLI. Tudo depois do `--` vai para a CLI.

### 00: sem clap, lendo à mão (só para comparar)

```sh
cargo run -q --example 00_na_mao -- "Comprar café"
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
```

Sem clap, até o `--help` vira uma tarefa:

```sh
cargo run -q --example 00_na_mao -- --help
```

A saída deve mostrar:

```text
Nova tarefa: --help
```

### 01: um argumento

```sh
cargo run -q --example 01_um_argumento -- "Comprar café"
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
```

Sem o argumento, o clap gera o erro sozinho (o comando termina com código 2):

```sh
cargo run -q --example 01_um_argumento
```

A saída deve mostrar:

```text
error: the following required arguments were not provided:
  <TITLE>

Usage: tarefas <TITLE>

For more information, try '--help'.
```

### 02: opção, flag e valor padrão

```sh
cargo run -q --example 02_opcoes_e_flags -- "Comprar café"
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
Prioridade: media
Concluída: não
```

A forma curta:

```sh
cargo run -q --example 02_opcoes_e_flags -- "Comprar café" -p alta -d
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
Prioridade: alta
Concluída: sim
```

A forma longa, com o mesmo resultado:

```sh
cargo run -q --example 02_opcoes_e_flags -- "Comprar café" --priority alta --done
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
Prioridade: alta
Concluída: sim
```

Por enquanto a prioridade é uma `String`, então qualquer texto passa:

```sh
cargo run -q --example 02_opcoes_e_flags -- "Comprar café" -p urgente
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
Prioridade: urgente
Concluída: não
```

A Demonstração 03 resolve isso.

### 03: valores validados

Um valor aceito:

```sh
cargo run -q --example 03_valores_validados -- "Comprar café" -p alta
```

A saída deve mostrar:

```text
Nova tarefa: Comprar café
Prioridade: alta
Concluída: não
```

Um valor inválido (o comando termina com código 2):

```sh
cargo run -q --example 03_valores_validados -- "Comprar café" -p urgente
```

A saída deve mostrar:

```text
error: invalid value 'urgente' for '--priority <PRIORITY>'
  [possible values: baixa, media, alta]

For more information, try '--help'.
```

### 04: subcomandos

As tarefas ficam no arquivo `tarefas.txt`, criado nesta pasta. A flag `--done` das Demonstrações anteriores sai: quem conclui agora é o subcomando `done`. Comece do zero:

```sh
rm -f tarefas.txt
```

```sh
cargo run -q --example 04_subcomandos -- add "Comprar café"
```

A saída deve mostrar:

```text
Adicionada!
```

```sh
cargo run -q --example 04_subcomandos -- add "Estudar Rust" -p alta
```

A saída deve mostrar:

```text
Adicionada!
```

```sh
cargo run -q --example 04_subcomandos -- list
```

A saída deve mostrar:

```text
1 [ ] Comprar café (media)
2 [ ] Estudar Rust (alta)
```

```sh
cargo run -q --example 04_subcomandos -- done 1
```

A saída deve mostrar:

```text
Concluída!
```

```sh
cargo run -q --example 04_subcomandos -- list
```

A saída deve mostrar:

```text
1 [x] Comprar café (media)
2 [ ] Estudar Rust (alta)
```

Um id que não existe (o comando termina com código 1):

```sh
cargo run -q --example 04_subcomandos -- done 99
```

A saída deve mostrar:

```text
Não achei.
```

### 05: a ajuda gerada

```sh
cargo run -q --example 05_ajuda -- --help
```

A saída deve mostrar:

```text
Lista de tarefas no terminal

Usage: tarefas <COMMAND>

Commands:
  add   Adiciona uma tarefa
  list  Lista todas as tarefas
  done  Marca uma tarefa como concluída
  help  Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

A ajuda de um subcomando:

```sh
cargo run -q --example 05_ajuda -- add --help
```

A saída deve mostrar:

```text
Adiciona uma tarefa

Usage: tarefas add [OPTIONS] <TITLE>

Arguments:
  <TITLE>  O que precisa ser feito

Options:
  -p, --priority <PRIORITY>  Importância da tarefa [default: media] [possible values: baixa, media, alta]
  -h, --help                 Print help
```

A versão:

```sh
cargo run -q --example 05_ajuda -- --version
```

A saída deve mostrar:

```text
tarefas 0.1.0
```

### 06: o teste da CLI

```sh
cargo test -q --example 06_teste
```

A saída deve mostrar (o tempo no fim pode variar):

```text

running 1 test
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## Derrubar

Não há serviços para derrubar. Para apagar o arquivo da Demonstração 4:

```sh
rm -f tarefas.txt
```
