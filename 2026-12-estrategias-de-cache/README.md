# As 7 estratégias de cache

Sete formas de usar um cache na frente do banco, quatro de leitura e três de escrita, cada uma implementada em Rust e rodando no mesmo cenário: ler e mudar o preço do `product:42`. A contagem de leituras e escritas no banco mostra a diferença entre elas. Vídeo: link acrescentado na publicação.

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

Cada linha da saída é um evento: quem agiu, o que fez e com qual chave e preço. Gravar no cache não gera evento: o valor que ficou nele aparece no fechamento, que traz a contagem do banco desde o começo da demonstração e o preço dos dois lados.

O comando sem número roda a demonstração inteira, com uma linha em branco entre as partes. Com um número no fim (`-- 2`), só aquela parte é impressa; as outras rodam em silêncio, para o resultado ser o mesmo.

### 01: Cache aside

A aplicação cuida do cache sozinha: procura nele, na falta lê o banco e preenche. Na escrita, grava no banco e apaga a chave.

```sh
cargo run --example 01_cache_aside
```

A demonstração tem três partes.

Duas leituras seguidas, uma falta e um acerto, custam uma leitura no banco. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 1
```

```text
1. Duas leituras seguidas
cache   falta   product:42
banco   leitura product:42 R$ 100,00
cache   acerto  product:42 R$ 100,00
banco: 1 leitura, 0 escritas
cache R$ 100,00 | banco R$ 100,00
```

Quando o preço muda, a chave sai do cache. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 2
```

```text
2. O preço muda
banco   escrita product:42 R$ 120,00
cache   apaga   product:42
banco: 1 leitura, 1 escrita
cache vazio | banco R$ 120,00
```

Por isso a leitura seguinte é uma falta e traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 01_cache_aside -- 3
```

```text
3. A leitura seguinte
cache   falta   product:42
banco   leitura product:42 R$ 120,00
banco: 2 leituras, 1 escrita
cache R$ 120,00 | banco R$ 120,00
```

### 02: Read-through

A camada de cache busca no banco na falta. A contagem é a mesma do cache aside; o que muda é quem chama: a função `show_product`, em `examples/02_read_through.rs`, não conhece o banco. A saída deve mostrar:

```sh
cargo run --example 02_read_through
```

```text
1. Duas leituras seguidas
cache   falta   product:42
banco   leitura product:42 R$ 100,00
cache   acerto  product:42 R$ 100,00
banco: 1 leitura, 0 escritas
cache R$ 100,00 | banco R$ 100,00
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
cache   falta   product:42
banco   leitura product:42 R$ 100,00
banco   escrita product:42 R$ 120,00
banco: 1 leitura, 1 escrita
cache R$ 100,00 | banco R$ 120,00
```

A leitura aos 50 s devolve o preço que está no cache e agenda a renovação. A última linha é a renovação lendo o banco, depois da resposta. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 2
```

```text
2. Leitura a 10 s do fim do TTL
relógio avança  t = 50 s
cache   acerto  product:42 R$ 100,00
fila    agenda  product:42
banco   leitura product:42 R$ 120,00
```

Aos 70 s, o TTL original já teria acabado, mas a leitura é acerto e traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 3
```

```text
3. Depois do TTL original
relógio avança  t = 70 s
cache   acerto  product:42 R$ 120,00
banco: 2 leituras, 1 escrita
cache R$ 120,00 | banco R$ 120,00
```

O limite: a renovação só acontece se alguém ler a chave perto do fim. Sem leitura ali, ela expira aos 110 s, e a leitura aos 130 s é falta. A saída deve mostrar:

```sh
cargo run --example 03_refresh_ahead -- 4
```

```text
4. Ninguém leu perto do fim
relógio avança  t = 130 s
cache   falta   product:42
banco   leitura product:42 R$ 120,00
banco: 3 leituras, 1 escrita
cache R$ 120,00 | banco R$ 120,00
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
cache   falta   product:42
banco   leitura product:42 R$ 100,00
banco   escrita product:42 R$ 120,00
banco: 1 leitura, 1 escrita
cache R$ 100,00 | banco R$ 120,00
```

A leitura aos 70 s responde com o preço antigo, já vencido, sem esperar o banco. A última linha é a renovação, depois da resposta. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 2
```

```text
2. Leitura 10 s depois do frescor
relógio avança  t = 70 s
cache   acerto  product:42 R$ 100,00
fila    agenda  product:42
banco   leitura product:42 R$ 120,00
```

A leitura seguinte já traz o preço novo. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 3
```

```text
3. A leitura seguinte
cache   acerto  product:42 R$ 120,00
banco: 2 leituras, 1 escrita
cache R$ 120,00 | banco R$ 120,00
```

A renovação aos 70 s vale até os 160 s. Aos 170 s, a janela inteira passou, e a leitura espera o banco. A saída deve mostrar:

```sh
cargo run --example 04_stale_while_revalidate -- 4
```

```text
4. Passou a janela inteira
relógio avança  t = 170 s
cache   falta   product:42
banco   leitura product:42 R$ 120,00
banco: 3 leituras, 1 escrita
cache R$ 120,00 | banco R$ 120,00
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
banco   escrita product:42 R$ 110,00
banco   escrita product:42 R$ 120,00
banco   escrita product:42 R$ 130,00
banco   escrita product:42 R$ 140,00
banco   escrita product:42 R$ 150,00
```

A leitura seguinte é acerto, com o último preço, e não vai ao banco. A saída deve mostrar:

```sh
cargo run --example 05_write_through -- 2
```

```text
2. A leitura seguinte
cache   acerto  product:42 R$ 150,00
banco: 0 leituras, 5 escritas
cache R$ 150,00 | banco R$ 150,00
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
fila    guarda  product:42 R$ 110,00
fila    guarda  product:42 R$ 120,00
fila    guarda  product:42 R$ 130,00
fila    guarda  product:42 R$ 140,00
fila    guarda  product:42 R$ 150,00
```

O lote grava uma vez só. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 2
```

```text
2. A gravação em lote
banco   escrita product:42 R$ 150,00
banco: 0 leituras, 1 escrita
cache R$ 150,00 | banco R$ 150,00
```

O preço muda para R$ 80,00, e o processo cai antes do lote. A fila some com o processo, e o banco fica com o preço antigo. O cache continua de pé, como um Redis num servidor à parte. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 3
```

```text
3. O processo cai antes do lote
fila    guarda  product:42 R$ 80,00
app     cai     a fila se perde
banco: 0 leituras, 1 escrita
cache R$ 80,00 | banco R$ 150,00
```

Quando o TTL vence, o único lugar com o preço de R$ 80,00 some também. A saída deve mostrar:

```sh
cargo run --example 06_write_behind -- 4
```

```text
4. Depois do TTL, o preço some
relógio avança  t = 60 s
cache   falta   product:42
banco   leitura product:42 R$ 150,00
banco: 1 leitura, 1 escrita
cache R$ 150,00 | banco R$ 150,00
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
banco   escrita product:42 R$ 120,00
cache   falta   product:42
banco   leitura product:42 R$ 120,00
banco: 1 leitura, 1 escrita
cache R$ 120,00 | banco R$ 120,00
```

Com a chave já no cache, a leitura devolve o preço antigo, de R$ 120,00. A saída deve mostrar:

```sh
cargo run --example 07_write_around -- 2
```

```text
2. Escrita com a chave no cache
banco   escrita product:42 R$ 150,00
cache   acerto  product:42 R$ 120,00
banco: 1 leitura, 2 escritas
cache R$ 120,00 | banco R$ 150,00
```

Só depois do TTL, de 60 s, a leitura volta ao banco. A saída deve mostrar:

```sh
cargo run --example 07_write_around -- 3
```

```text
3. Depois do TTL
relógio avança  t = 60 s
cache   falta   product:42
banco   leitura product:42 R$ 150,00
banco: 2 leituras, 2 escritas
cache R$ 150,00 | banco R$ 150,00
```

## Derrubar

Nada a derrubar.
