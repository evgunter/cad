#![allow(clippy::all, dead_code)]
mod common;
mod flat;
mod draws;
mod entries;
mod one;
mod boxes;
mod bools;
mod own;
mod repro;
mod blame;
mod own_boxes;
mod again;
mod curv;
mod blib;
mod slivers;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if std::env::var_os("LOUD").is_none() { std::panic::set_hook(Box::new(|_| {})) }
    let n = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a[1].as_str() {
        "own" => own::run(n(2, 0), n(3, 100), a.get(4).is_some()),
        "slivers" => slivers::thin_faces_beside_an_edge_in_the_plane(),
        "aflat" => again::flat(n(2, 0), n(3, 100)),
        "bslabs" => again::slabs(n(2, 1) as usize),
        "curv" => curv::run(n(2, 0), n(3, 100), a.get(4).is_some()),
        "blean" => own_boxes::lean(n(2, 0), n(3, 100)),
        "bhalf" => own_boxes::half(n(2, 0), n(3, 100)),
        "blame" => own::blame(n(2, 0), n(3, 100)),
        "keels" => own::keels(n(2, 0), n(3, 100), a.get(4).is_some()),
        "slim" => own::slim(n(2, 0), n(3, 100), a.get(4).is_some()),
        "loud" => repro::loud(),
        "posts" => repro::posts(n(2, 0), n(3, 100)),
        "lpost" => repro::lpost(),
        "repro" => repro::run(),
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
