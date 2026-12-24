// Relógio controlado pela demonstração: o tempo só anda
// quando ela manda, e a saída é sempre a mesma.

use std::cell::Cell;

use crate::output::event;

#[derive(Default)]
pub struct Clock {
    seconds: Cell<u64>,
}

impl Clock {
    pub fn now(&self) -> u64 {
        self.seconds.get()
    }

    pub fn advance(
        &self,
        seconds: u64,
    ) {
        self.seconds.set(self.now() + seconds);
        event(
            "relógio",
            "avança",
            format!("t = {} s", self.now()),
        );
    }
}
