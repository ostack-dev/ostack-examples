// Confere, para cada estratégia, a contagem do banco e o
// preço que fica no cache e no banco.

use estrategias_de_cache::cache::{Cache, MemoryCache};
use estrategias_de_cache::clock::Clock;
use estrategias_de_cache::database::{
    Database, MemoryDatabase,
};
use estrategias_de_cache::output::KEY;
use estrategias_de_cache::price::Price;
use estrategias_de_cache::queue::{
    RefreshQueue, WriteQueue,
};
use estrategias_de_cache::read_through::ReadThrough;
use estrategias_de_cache::{
    cache_aside, refresh_ahead, stale_while_revalidate,
    write_around, write_behind, write_through,
};

const OLD: Price = Price::reais(100);
const NEW: Price = Price::reais(120);
const LAST: Price = Price::reais(150);

fn five_changes() -> impl Iterator<Item = Price> {
    [110, 120, 130, 140, 150].into_iter().map(Price::reais)
}

fn seeded() -> MemoryDatabase {
    MemoryDatabase::seeded(KEY, OLD)
}

#[test]
fn cache_aside_le_o_banco_uma_vez_e_apaga_na_escrita() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let get = || cache_aside::get_price(&cache, &db, KEY);

    assert_eq!((get(), get()), (Some(OLD), Some(OLD)));
    assert_eq!((db.reads(), db.writes()), (1, 0));

    cache_aside::set_price(&cache, &db, KEY, NEW);
    assert_eq!(cache.peek(KEY), None);
    assert_eq!(get(), Some(NEW));
    assert_eq!((db.reads(), db.writes()), (2, 1));
    assert_eq!(cache.peek(KEY), Some(NEW));
}

#[test]
fn read_through_tem_a_contagem_do_cache_aside() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let prices = ReadThrough::new(&cache, &db);

    assert_eq!(prices.get(KEY), Some(OLD));
    assert_eq!(prices.get(KEY), Some(OLD));
    assert_eq!((db.reads(), db.writes()), (1, 0));
    assert_eq!(cache.peek(KEY), Some(OLD));
}

#[test]
fn refresh_ahead_renova_antes_de_expirar() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let mut queue = RefreshQueue::default();

    refresh_ahead::get_price(&cache, &db, &mut queue, KEY);
    db.write(KEY, NEW);

    // Fora da janela, a leitura não agenda nada.
    clock.advance(
        refresh_ahead::TTL - refresh_ahead::WINDOW - 1,
    );
    refresh_ahead::get_price(&cache, &db, &mut queue, KEY);
    assert!(queue.drain().is_empty());

    // Dentro dela, responde com o valor atual e agenda.
    clock.advance(1);
    let price = refresh_ahead::get_price(
        &cache, &db, &mut queue, KEY,
    );
    assert_eq!((price, db.reads()), (Some(OLD), 1));
    refresh_ahead::refresh(&cache, &db, &mut queue);
    assert_eq!(db.reads(), 2);

    // Depois do TTL original, ainda é acerto, com o preço novo.
    clock.advance(refresh_ahead::WINDOW);
    let price = refresh_ahead::get_price(
        &cache, &db, &mut queue, KEY,
    );
    assert_eq!((price, db.reads()), (Some(NEW), 2));
}

#[test]
fn refresh_ahead_expira_sem_leitura_na_janela() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let mut queue = RefreshQueue::default();

    refresh_ahead::get_price(&cache, &db, &mut queue, KEY);
    clock.advance(refresh_ahead::TTL);
    assert_eq!(cache.peek(KEY), None);
    refresh_ahead::get_price(&cache, &db, &mut queue, KEY);
    assert_eq!(db.reads(), 2);
}

#[test]
fn stale_while_revalidate_serve_o_vencido_e_renova() {
    use stale_while_revalidate::{
        FRESH, STALE, get_price, refresh,
    };

    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let mut queue = RefreshQueue::default();

    get_price(&cache, &db, &mut queue, KEY);
    db.write(KEY, NEW);

    // Ainda fresco: não agenda nada.
    clock.advance(FRESH - 1);
    get_price(&cache, &db, &mut queue, KEY);
    assert!(queue.drain().is_empty());

    // Vencido: responde com o antigo, sem esperar o banco.
    clock.advance(1);
    let price = get_price(&cache, &db, &mut queue, KEY);
    assert_eq!((price, db.reads()), (Some(OLD), 1));
    refresh(&cache, &db, &mut queue);
    let price = get_price(&cache, &db, &mut queue, KEY);
    assert_eq!((price, db.reads()), (Some(NEW), 2));

    // Passada a janela inteira, a leitura espera o banco.
    clock.advance(FRESH + STALE);
    assert_eq!(cache.peek(KEY), None);
    get_price(&cache, &db, &mut queue, KEY);
    assert_eq!(db.reads(), 3);
}

#[test]
fn write_through_escreve_cinco_vezes_no_banco() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();

    for price in five_changes() {
        write_through::set_price(&cache, &db, KEY, price);
        assert_eq!(cache.peek(KEY), db.peek(KEY));
    }
    assert_eq!(cache.get(KEY), Some(LAST));
    assert_eq!((db.reads(), db.writes()), (0, 5));
}

#[test]
fn write_behind_junta_cinco_mudancas_numa_escrita() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let mut queue = WriteQueue::default();

    for price in five_changes() {
        write_behind::set_price(
            &cache, &mut queue, KEY, price,
        );
    }
    assert_eq!((db.writes(), db.peek(KEY)), (0, Some(OLD)));
    assert_eq!(cache.peek(KEY), Some(LAST));

    write_behind::flush(&db, &mut queue);
    assert_eq!(
        (db.writes(), db.peek(KEY)),
        (1, Some(LAST))
    );

    // A fila esvaziou: um lote novo não repete a escrita.
    write_behind::flush(&db, &mut queue);
    assert_eq!(db.writes(), 1);
}

#[test]
fn write_behind_perde_a_fila_na_queda() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let mut queue = WriteQueue::default();

    write_behind::set_price(&cache, &mut queue, KEY, NEW);
    drop(queue);
    assert_eq!(cache.peek(KEY), Some(NEW));
    assert_eq!((db.writes(), db.peek(KEY)), (0, Some(OLD)));

    clock.advance(write_behind::TTL);
    let price = cache_aside::get_price(&cache, &db, KEY);
    assert_eq!(price, Some(OLD));
}

#[test]
fn write_around_deixa_o_preco_antigo_ate_o_ttl() {
    let clock = Clock::default();
    let cache = MemoryCache::new(&clock);
    let db = seeded();
    let get = || cache_aside::get_price(&cache, &db, KEY);

    write_around::set_price(&db, KEY, NEW);
    assert_eq!(cache.peek(KEY), None);
    assert_eq!(get(), Some(NEW));

    write_around::set_price(&db, KEY, LAST);
    assert_eq!(get(), Some(NEW));
    assert_eq!((db.reads(), db.writes()), (1, 2));

    clock.advance(cache_aside::TTL);
    assert_eq!(get(), Some(LAST));
    assert_eq!((db.reads(), db.writes()), (2, 2));
}
