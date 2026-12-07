//! The relay: a stub for now that only answers `version`.

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("version") => println!("{}", cope_gate::version_line()),
        _ => {
            eprintln!("usage: cope-relay version");
            std::process::exit(2);
        }
    }
}
