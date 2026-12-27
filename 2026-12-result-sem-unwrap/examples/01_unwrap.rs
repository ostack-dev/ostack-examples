// Com `unwrap`, uma entrada
// inválida derruba o programa.

fn read_server_port(
    s: &str,
) -> u16 {
    let p = s.parse().unwrap();
    println!("lida: {p}");
    p
}

fn main() {
    read_server_port("8080");
    read_server_port("80a");
}
