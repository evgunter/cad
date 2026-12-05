
/// REVIEW PROBE (never merged): battery body Corner#135 with its short
/// edge scaled and its long edge's lift varied.
#[test]
fn rv_class_probe_short_edge_beside_a_long_one() {
    for lift in [3.0e-8, 1.0e-7, 3.0e-7, 1.0e-6] {
        for s in [1.0, 3.0, 10.0] {
            let e2 = [0.02261115 * s, -0.028405169999999997 * s, -0.01598697 * s];
            let edges = [[-0.3, lift, 0.0], [-0.297972, -0.2743023, -0.23102699999999998], e2];
            let c = Point3::new(0.3, 0.2, 0.0);
            let got = std::panic::catch_unwind(move || {
                let (body, corner, ties) = seat(c, Seat::Corner, edges);
                let (_, v) = read(&body, corner, &ties);
                format!("{v:?}")
            })
            .unwrap_or_else(|_| "PANIC".into());
            crate::link::rv_log("CLASS", format!("lift {lift:e}\tshort x{s}\t{got}"));
            eprintln!("RVCLASS lift {lift:e} short x{s}: {got}");
        }
    }
}
