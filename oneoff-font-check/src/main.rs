fn main() { for p in std::env::args().skip(1) { let f = std::fs::read(&p).unwrap(); println!("{} {} {}", probe::hex(&f), probe::answers(&f), p.rsplit('/').next().unwrap()); } }
