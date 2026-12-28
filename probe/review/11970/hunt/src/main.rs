#![allow(clippy::all, dead_code)]
mod common;
mod flat;
mod draws;
mod entries;
mod one;
mod boxes;
mod bools;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|_| {}));
    let n = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a[1].as_str() {
        "flat" => flat::run(n(2, 0), n(3, 100)),
        "draws" => draws::run(n(2, 0), n(3, 100)),
        "entries" => entries::run(n(2, 0), n(3, 100)),
        "bools" => bools::run(n(2, 0), n(3, 100)),
        "boxslab" => boxes::slab(),
        "coplanar" => one::coplanar(n(2, 0)),
        "milli" => one::milli(),
        "least" => one::least(),
        "boxes" => boxes::run(n(2, 0), n(3, 100)),
        "pose" => one::pose(),
        "apex" => one::apex(),
        _ => panic!(),
    }
}
