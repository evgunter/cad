//! Bodies and openings read from a file, so a probe needs no rebuild. A line
//! is a verb, the name it makes, and its arguments; lengths are millimetres.
use crate::*;
use std::collections::BTreeMap;

fn nums(a: &[&str]) -> Vec<f64> { a.iter().map(|s| s.parse().unwrap()).collect() }
fn pts(a: &[&str]) -> Vec<(f64, f64, f64)> {
    a.iter().map(|s| { let v = nums(&s.split(',').collect::<Vec<_>>()); (v[0], v[1], v.get(2).copied().unwrap_or(0.)) }).collect()
}
pub fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let text = std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap();
    let mut m: BTreeMap<String, AtRestBody<f64>> = BTreeMap::new();
    for line in text.lines() {
        let a: Vec<&str> = line.split_whitespace().collect();
        if a.is_empty() || a[0].starts_with('#') { continue }
        let (verb, name, rest) = (a[0], a[1], &a[2..]);
        let missing = || format!("{line}: an operand is missing");
        let boolean = |k: u8| -> Result<AtRestBody<f64>, String> {
            let (x, y) = (m.get(rest[0]).ok_or_else(missing)?, m.get(rest[1]).ok_or_else(missing)?);
            let r = quiet(|| match k { 0 => topo::subtract(x, y, tol()), 1 => topo::union(x, y, tol()), _ => topo::intersect(x, y, tol()) })?.map_err(|e| e.to_string())?;
            let b = r.body().ok_or("empty")?;
            Ok(b.body.clone())
        };
        let made: Result<AtRestBody<f64>, String> = match verb {
            "bar" => { let h: f64 = rest[0].parse().unwrap(); quiet(|| bar(&pts(&rest[1..]), h)) }
            "rev" => { let g: f64 = rest[0].parse().unwrap(); quiet(|| rev(&pts(&rest[1..]), if g == 0. { Revolution::Full } else { Revolution::Partial(g) })) }
            "frustum" => { let v = nums(rest); quiet(|| frustum([v[0], v[1], v[2], v[3]], [v[4], v[5], v[6], v[7]], v[8])).and_then(|b| b.ok_or("no frustum".into())) }
            "box" => { let v = nums(rest); quiet(|| posed_box("box", [(v[0] * 1e-3, v[1] * 1e-3), (v[2] * 1e-3, v[3] * 1e-3), (v[4] * 1e-3, v[5] * 1e-3)], &Pose::rest(), tol())) }
            "pyr" => {
                let v = nums(rest);
                let q: Vec<[f64; 3]> = v.chunks(3).map(|c| [c[0] * 1e-3, c[1] * 1e-3, c[2] * 1e-3]).collect();
                let mut base = q[1..].to_vec();
                let one = quiet(|| topo::test_support::meeting::posed_pyramid(&base, q[0], &Pose::rest(), tol()));
                one.or_else(|_| { base.reverse(); quiet(|| topo::test_support::meeting::posed_pyramid(&base, q[0], &Pose::rest(), tol())) })
            }
            "move" => match m.get(rest[0]) { None => Err(missing()), Some(b) => { let v = nums(&rest[1..]); quiet(|| redo(&posed(b, [v[0], v[1], v[2]], v[3], [v[4], v[5], v[6]]))) } },
            "fillet" => match m.get(rest[0]) {
                None => Err(missing()),
                Some(b) => {
                    let (r, z): (f64, f64) = (rest[1].parse().unwrap(), rest[3].parse().unwrap());
                    fillet_some(b, r, |a, b| match rest[2] {
                        "all" => true, "upright" => (a[2] - b[2]).abs() > 1e-3, "at" => (a[2] - z).abs() < 1e-6 && (b[2] - z).abs() < 1e-6,
                        _ => !((a[2] - z).abs() < 1e-6 && (b[2] - z).abs() < 1e-6),
                    }).ok_or("no fillet".into())
                }
            },
            "sub" => boolean(0), "uni" => boolean(1), "int" => boolean(2),
            // patch <any> <opened> <operand> t px py pz nx ny nz
            "patch" => { if let (Some(c), Some(b)) = (m.get(rest[0]), m.get(rest[1])) { let v = nums(&rest[2..]); patch::check(name, c, b, v[0], [v[1], v[2], v[3]], [v[4], v[5], v[6]]); } continue }
            // wind <any> <body> then `x,y,z` points: the winding number of the body's mesh at each
            "wind" => {
                let Some(b) = m.get(rest[0]) else { println!("{}", missing()); continue };
                let tri = meshed(b, 0.005).unwrap();
                for q in pts(&rest[1..]) { let q = [q.0, q.1, q.2]; println!("   wind {} at {q:?}: {:.4} dist {:.4}", rest[0], tri.winding(q), tri.dist(q)); }
                continue;
            }
            // open <name> <body> <t> then `p x y z nx ny nz` or `f i` or `k Kind`, repeated
            "open" => {
                let Some(b) = m.get(rest[0]) else { println!("{}", missing()); continue };
                let t: f64 = rest[1].parse().unwrap();
                let (mut f, mut i) = (vec![], 2);
                while i < rest.len() {
                    match rest[i] {
                        "p" => { let v = nums(&rest[i + 1..i + 7]); f.extend(on_plane(b, [v[0], v[1], v[2]], [v[3], v[4], v[5]])); i += 7; }
                        "f" => { f.push(b.faces().nth(rest[i + 1].parse().unwrap()).unwrap().0); i += 2; }
                        _ => { f.extend(b.faces().map(|(k, _)| k).filter(|&k| format!("{:?}", b.face_surface(k).unwrap().kind()) == rest[i + 1])); i += 2; }
                    }
                }
                match audit(&format!("{name}({} faces)", f.len()), b, &f, t, None, None) { Some(b) => Ok(b), None => continue }
            }
            "use" => { if let Some(b) = m.get(name) { let v = nums(rest); cups::uses(name, b, v[0], v[1]); } continue }
            "info" => {
                if let Some(b) = m.get(name) {
                    println!("{name}: vol {:.6} solids {} shells {}", volume(b), b.solids().count(), b.shells().count());
                    for (i, (k, _)) in b.faces().enumerate() { println!("  f{i} {:?}", b.face_surface(k).map(|s| match s { geom::Surface::Plane { frame } => format!("Plane {:?} n {:?}", frame.origin(), frame.axis()), s => format!("{:?}", s.kind()) }).unwrap()); }
                }
                continue
            }
            other => { println!("no verb {other}"); continue }
        };
        match made { Ok(b) => { m.insert(name.to_owned(), b); } Err(e) => println!("NOBODY {name}: {}", e.chars().take(250).collect::<String>()) }
    }
}
