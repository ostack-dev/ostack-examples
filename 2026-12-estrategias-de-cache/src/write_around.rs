// Write-around: a escrita vai só ao banco. O cache não
// recebe o preço novo nem perde o antigo.

use crate::database::Database;
use crate::price::Price;

pub fn set_price(
    db: &dyn Database,
    key: &str,
    price: Price,
) {
    db.write(key, price);
}
