mod ends;
mod dump;
mod meets;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("ends") => ends::run(),
        Some("sym") => ends::sym(),
        Some("meets") => meets::run(),
        Some("dump") => dump::run(),
        _ => panic!("ends | dump"),
    }
}
