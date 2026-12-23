//! B's harness: A's form on poses read from a file.
use geom_brep::pair_section::gap::probe::{Pose, gap};
#[test]
fn file() {
    let path = std::env::var("POSES").unwrap();
    let mode: u8 = std::env::var("MODE").ok().map_or(3, |m| m.parse().unwrap());
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let f: Vec<f64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let v = |i: usize| [f[i], f[i + 1], f[i + 2]];
        let p = Pose { c: v(2), a: v(5), u: v(8), big: f[11], kind: f[1] as u8, o: v(12), d: v(15), size: f[18], radii: [f[19], f[20]] };
        let r = gap(&p, f[0], mode);
        println!("V {} {:.1} {}", r.0, r.1, r.2);
    }
}
