// Com `Result` e `?`, o erro
// volta para quem chamou.

use std::num::ParseIntError;

fn read_server_port(
    s: &str,
) -> Result<u16, ParseIntError>
{
    let p = s.parse()?;
    println!("lida: {p}");
    Ok(p)
}

fn run(s: &str) {
    match read_server_port(s) {
        Ok(p) => {
            println!("ok: {p}")
        }
        Err(e) => {
            println!("✗ {e}")
        }
    }
}

fn main() {
    run("8080");
    run("80a");
}
