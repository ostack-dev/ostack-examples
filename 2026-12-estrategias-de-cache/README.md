# As 7 estratégias de cache

Sete formas de usar um cache na frente do banco, quatro de leitura e três de escrita, cada uma implementada em Rust e rodando no mesmo cenário: ler e mudar o preço do `produto:42`. A contagem de leituras e escritas no banco mostra a diferença entre elas. Vídeo: link acrescentado na publicação.

**O cache e o banco são em memória.** Não há Redis nem Postgres aqui, para o exemplo rodar em qualquer máquina e ter sempre a mesma saída:

- O **cache** (`src/cache.rs`) guarda chave, valor e TTL, com as operações do Redis: `get`, `set` com TTL, `del` e `ttl`.
- O **banco** (`src/database.rs`) guarda o preço e conta leituras e escritas.
- O **relógio** (`src/clock.rs`) só anda quando a demonstração manda, então nenhuma delas espera um TTL de verdade.
- O **trabalho em segundo plano** (refresh-ahead, stale-while-revalidate e write-behind) fica numa fila (`src/queue.rs`), e a demonstração decide quando ele roda. Não há threads.

As estratégias falam com o cache e o banco pelos traits `Cache` e `Database`.

| Nº | Estratégia | Lado | Código |
|---|---|---|---|
| 01 | Cache aside | leitura | `src/cache_aside.rs` |
| 02 | Read-through | leitura | `src/read_through.rs` |
| 03 | Refresh-ahead | leitura | `src/refresh_ahead.rs` |
| 04 | Stale-while-revalidate | leitura | `src/stale_while_revalidate.rs` |
| 05 | Write-through | escrita | `src/write_through.rs` |
| 06 | Write-behind | escrita | `src/write_behind.rs` |
| 07 | Write-around | escrita | `src/write_around.rs` |

**Flashcards:** o arquivo [`flashcards.txt`](flashcards.txt) traz 8 cartões do vídeo para o Anki: um cenário para cada uma das 6 estratégias que ele mostra, um de cache distribuído e um de eviction. Baixe o arquivo e, no Anki do computador, abra Arquivo > Importar.

## Pré-requisitos

- Rust: a versão em `rust-toolchain.toml` é instalada sozinha pelo `rustup`.

Rode todos os comandos de dentro desta pasta.

## Subir as dependências

Nenhuma dependência externa.

## Verificar

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

O `cargo test` confere a contagem e os preços finais de cada estratégia (`tests/estrategias.rs`) e roda cada comando da seção Demonstrações, comparando a saída com a deste README (`tests/demonstracoes.rs`).

## Demonstrações

Cada linha da saída é um evento: quem agiu, o que fez e com qual chave e preço. O fechamento, abaixo da linha tracejada, tem o próprio cabeçalho e traz o preço dos dois lados e as leituras e escritas no banco só daquela parte, ou daquela requisição, quando a parte tem mais de uma.

O comando sem número roda a demonstração inteira, com uma linha em branco entre as partes. Com um número no fim (`-- 2`), só aquela parte é impressa; as outras rodam em silêncio, para o resultado ser o mesmo.

### 01: Cache aside

A aplicação cuida do cache sozinha: procura nele, na falta lê o banco e preenche. Na escrita, grava no banco e apaga a chave.

```sh
cargo run --example 01_cache_aside
```

A demonstração tem três partes.

Duas requisições seguidas leem o mesmo preço. A primeira é falta: lê o banco e grava no cache. A segunda é acerto e não vai ao banco: 0 leituras. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 1
```

```text
1. Duas leituras seguidas

  1ª requisição
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 100,00
  cache    grava    produto:42  R$ 100,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 100,00  1 leitura, 0 escritas

  2ª requisição
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    acerto   produto:42  R$ 100,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 100,00  0 leituras, 0 escritas
```

Quando o preço muda, a chave sai do cache. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 2
```

```text
2. O preço muda
  QUEM     AÇÃO     CHAVE           PREÇO
  banco    escrita  produto:42  R$ 120,00
  cache    apaga    produto:42
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache        vazio
  banco    R$ 120,00  0 leituras, 1 escrita
```

Por isso a leitura seguinte é uma falta e traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 3
```

```text
3. A leitura seguinte
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 0 escritas
```

### 02: Read-through

A camada de cache busca no banco na falta. A contagem é a mesma do cache aside; o que muda é quem chama: a função `show_product`, em `examples/02_read_through.rs`, não conhece o banco. A saída deve mostrar:

```sh
cargo run --example 02_read_through
```

```text
1. Duas leituras seguidas

  1ª requisição
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 100,00
  cache    grava    produto:42  R$ 100,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 100,00  1 leitura, 0 escritas

  2ª requisição
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    acerto   produto:42  R$ 100,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 100,00  0 leituras, 0 escritas
```

### 03: Refresh-ahead

O TTL é de 60 s. Uma leitura nos últimos 15 s ainda é acerto e agenda a renovação, que roda em segundo plano antes de o valor expirar.

```sh
cargo run --example 03_refresh_ahead
```

A demonstração tem quatro partes.

A primeira leitura preenche o cache, e outro sistema muda o preço direto no banco (a escrita que aparece na contagem). A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 1
```

```text
1. O cache enche e o preço muda
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 100,00
  cache    grava    produto:42  R$ 100,00
  banco    escrita  produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 120,00  1 leitura, 1 escrita
```

A leitura aos 50 s devolve o preço que está no cache e agenda a renovação. Os dois últimos eventos são a renovação, depois da resposta: ela lê o banco e grava o preço novo no cache. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 2
```

```text
2. Leitura a 10 s do fim do TTL
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 50 s
  cache    acerto   produto:42  R$ 100,00
  fila     agenda   produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 0 escritas
```

Aos 70 s, o TTL original já teria acabado, mas a leitura é acerto e traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 3
```

```text
3. Depois do TTL original
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 70 s
  cache    acerto   produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  0 leituras, 0 escritas
```

O limite: a renovação só acontece se alguém ler a chave perto do fim. Sem leitura ali, ela expira aos 110 s, e a leitura aos 130 s é falta. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 4
```

```text
4. Ninguém leu perto do fim
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 130 s
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 0 escritas
```

### 04: Stale-while-revalidate

O valor é fresco por 60 s. Nos 30 s seguintes ele está vencido, mas ainda é servido: a leitura responde com ele e agenda a renovação. O cache guarda a chave pelos 90 s.

```sh
cargo run --example 04_stale_while_revalidate
```

A demonstração tem quatro partes.

A primeira leitura preenche o cache, e outro sistema muda o preço direto no banco. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 1
```

```text
1. O cache enche e o preço muda
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 100,00
  cache    grava    produto:42  R$ 100,00
  banco    escrita  produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 100,00
  banco    R$ 120,00  1 leitura, 1 escrita
```

A leitura aos 70 s responde com o preço antigo, já vencido, sem esperar o banco. Os dois últimos eventos são a renovação, depois da resposta: ela lê o banco e grava o preço novo no cache. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 2
```

```text
2. Leitura 10 s depois do frescor
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 70 s
  cache    acerto   produto:42  R$ 100,00
  fila     agenda   produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 0 escritas
```

A leitura seguinte já traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 3
```

```text
3. A leitura seguinte
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    acerto   produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  0 leituras, 0 escritas
```

A renovação aos 70 s vale até os 160 s. Aos 170 s, a janela inteira passou, e a leitura espera o banco. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 4
```

```text
4. Passou a janela inteira
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 170 s
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 0 escritas
```

### 05: Write-through

Cada mudança de preço é gravada no banco e no cache antes de responder.

```sh
cargo run --example 05_write_through
```

A demonstração tem duas partes.

Cinco mudanças de preço, cinco escritas no banco. A saída deve mostrar:

```sh
cargo run --example 05_write_through -- 1
```

```text
1. Cinco mudanças de preço
  QUEM     AÇÃO     CHAVE           PREÇO
  banco    escrita  produto:42  R$ 110,00
  cache    grava    produto:42  R$ 110,00
  banco    escrita  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  banco    escrita  produto:42  R$ 130,00
  cache    grava    produto:42  R$ 130,00
  banco    escrita  produto:42  R$ 140,00
  cache    grava    produto:42  R$ 140,00
  banco    escrita  produto:42  R$ 150,00
  cache    grava    produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 150,00  0 leituras, 5 escritas
```

A leitura seguinte é acerto, com o último preço, e não vai ao banco. A saída deve mostrar:

```sh
cargo run --example 05_write_through -- 2
```

```text
2. A leitura seguinte
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    acerto   produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 150,00  0 leituras, 0 escritas
```

### 06: Write-behind

Cada mudança vai para o cache e para uma fila em memória. O banco recebe a fila mais tarde, em lote, e a fila guarda só o último preço de cada chave.

```sh
cargo run --example 06_write_behind
```

A demonstração tem quatro partes.

As mesmas cinco mudanças da Demonstração 05, e nenhuma escrita no banco ainda. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 1
```

```text
1. Cinco mudanças de preço
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    grava    produto:42  R$ 110,00
  fila     guarda   produto:42  R$ 110,00
  cache    grava    produto:42  R$ 120,00
  fila     guarda   produto:42  R$ 120,00
  cache    grava    produto:42  R$ 130,00
  fila     guarda   produto:42  R$ 130,00
  cache    grava    produto:42  R$ 140,00
  fila     guarda   produto:42  R$ 140,00
  cache    grava    produto:42  R$ 150,00
  fila     guarda   produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 100,00  0 leituras, 0 escritas
```

O lote grava uma vez só. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 2
```

```text
2. A gravação em lote
  QUEM     AÇÃO     CHAVE           PREÇO
  banco    escrita  produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 150,00  0 leituras, 1 escrita
```

O preço muda para R$ 80,00, e o processo cai antes do lote. A fila some com o processo, e o banco fica com o preço antigo. O cache continua de pé, como um Redis num servidor à parte. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 3
```

```text
3. O processo cai antes do lote
  QUEM     AÇÃO     CHAVE           PREÇO
  cache    grava    produto:42   R$ 80,00
  fila     guarda   produto:42   R$ 80,00
  app      cai      a fila se perde
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache     R$ 80,00
  banco    R$ 150,00  0 leituras, 0 escritas
```

Quando o TTL vence, o único lugar com o preço de R$ 80,00 some também. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 4
```

```text
4. Depois do TTL, o preço some
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 60 s
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 150,00
  cache    grava    produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 150,00  1 leitura, 0 escritas
```

### 07: Write-around

A escrita vai só ao banco. O cache não recebe o preço novo nem perde o antigo.

```sh
cargo run --example 07_write_around
```

A demonstração tem três partes.

Com a chave fora do cache, a primeira leitura é falta e traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 07_write_around -- 1
```

```text
1. Escrita com a chave fora do cache
  QUEM     AÇÃO     CHAVE           PREÇO
  banco    escrita  produto:42  R$ 120,00
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 120,00
  cache    grava    produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 120,00  1 leitura, 1 escrita
```

Com a chave já no cache, a leitura devolve o preço antigo, de R$ 120,00. A saída deve mostrar:

```sh
cargo run --example 07_write_around -- 2
```

```text
2. Escrita com a chave no cache
  QUEM     AÇÃO     CHAVE           PREÇO
  banco    escrita  produto:42  R$ 150,00
  cache    acerto   produto:42  R$ 120,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 120,00
  banco    R$ 150,00  0 leituras, 1 escrita
```

Só depois do TTL, de 60 s, a leitura volta ao banco. A saída deve mostrar:

```sh
cargo run --example 07_write_around -- 3
```

```text
3. Depois do TTL
  QUEM     AÇÃO     CHAVE           PREÇO
  relógio  avança   t = 60 s
  cache    falta    produto:42
  banco    leitura  produto:42  R$ 150,00
  cache    grava    produto:42  R$ 150,00
  ---------------------------------------
  ONDE         PREÇO  ACESSOS AO BANCO
  cache    R$ 150,00
  banco    R$ 150,00  1 leitura, 0 escritas
```

## Derrubar

Nada a derrubar.
