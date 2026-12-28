// As 7 estratégias de cache, uma por módulo, e o que
// elas usam: cache, banco e relógio, todos em memória.

// Leitura
pub mod cache_aside;
pub mod read_through;
pub mod refresh_ahead;
pub mod stale_while_revalidate;

// Escrita
pub mod write_around;
pub mod write_behind;
pub mod write_through;

// Apoio
pub mod cache;
pub mod clock;
pub mod database;
pub mod output;
pub mod price;
pub mod queue;
