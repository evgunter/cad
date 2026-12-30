//! The prisms of `prisms.py`: each pair's operations against the areas outside the kernel.
use super::ops::*;
use topo::{BooleanError, BooleanResult};
#[test]
fn prisms() {
    let dir = std::env::var("PRISMS").unwrap();
    let only = std::env::var("ONLY").unwrap_or_default();
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap()
        .filter_map(|e| e.unwrap().file_name().to_str().unwrap().strip_suffix(".want").map(String::from))
        .filter(|n| n.contains(&only)).collect();
    names.sort();
    let names = std::sync::Mutex::new(names.into_iter());
    std::thread::scope(|s| {
        let (names, dir) = (&names, &dir);
        for _ in 0..3 { s.spawn(move || loop {
            let Some(n) = names.lock().unwrap().next() else { break };
            let f = |x: &str| std::fs::read_to_string(format!("{dir}/{n}{x}")).unwrap();
            let want: Vec<f64> = f(".want").split(' ').map(|x| x.parse().unwrap()).collect();
            let (Some(a), Some(b)) = (read(&n, &f("_a.step")), read(&n, &f("_b.step"))) else { println!("PRISM {n}: no import"); continue };
            for (t, a, b) in [("", a.clone(), b.clone()), ("TURNED ", turn(&a), turn(&b))] {
                let all: [(&str, Op, &Solid, &Solid, f64); 6] = [
                    ("a|b", topo::union, &a, &b, want[0]), ("b|a", topo::union, &b, &a, want[0]),
                    ("a&b", topo::intersect, &a, &b, want[1]), ("b&a", topo::intersect, &b, &a, want[1]),
                    ("a-b", topo::subtract, &a, &b, want[2]), ("b-a", topo::subtract, &b, &a, want[3])];
                for (o, op, x, y, w) in all {
                    let at = std::time::Instant::now();
                    let got = op(x, y, tol());
                    let says = match &got {
                        Ok(BooleanResult::Body(k)) => { let v = vol(&k.body); format!("{} {v:.9} want {w:.9}", if (v - w).abs() < 1e-5 * (1.0 + w) { "right" } else { "WRONG" }) }
                        Ok(BooleanResult::Empty) => format!("{} empty want {w:.9}", if w < 1e-6 { "right" } else { "WRONG" }),
                        Err(e) => format!("REFUSED want {w:.6} {}", format!("{e:?}").chars().take(150).collect::<String>()),
                    };
                    println!("PRISM {t}{n} {o}: {says} [{:.1}s]", at.elapsed().as_secs_f64());
                }
            }
        }); }
    });
}
