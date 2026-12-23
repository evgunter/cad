#![allow(clippy::all)]

/// Runs the rows `RV_RUN` names, comma-parted.
#[test]
fn rows() {
    let mut red = Vec::new();
    for name in std::env::var("RV_RUN").unwrap().split(',') {
        let t = std::time::Instant::now();
        let ok = std::panic::catch_unwind(|| assert!(topo::review_run(name), "no such row {name}")).is_ok();
        println!("ROW {name} {} {:?}", if ok { "ok" } else { "RED" }, t.elapsed());
        if !ok { red.push(name.to_string()); }
    }
    println!("RED {red:?}");
}
