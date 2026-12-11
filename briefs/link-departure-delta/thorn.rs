
/// REVIEW PROBE (never merged): battery two's Thorn#231 and variants.
#[test]
fn rv_thorn_231_variants() {
    let e0 = Vec3::new(2.44715e-5, 7.05144e-5, 3.5884300000000005e-5);
    let e1 = Vec3::new(-1e-5, -22.94289, 18.5775);
    let e2 = Vec3::new(-0.0001, 0.0, 7e-10);
    let rows: Vec<(&str, [Vec3<f64>; 3])> = vec![
        ("as found", [e0, e1, e2]),
        ("e2 lift 0", [e0, e1, Vec3::new(-0.0001, 0.0, 0.0)]),
        ("e2 lift 3e-8", [e0, e1, Vec3::new(-0.0001, 0.0, 3e-8)]),
        ("e2 x100", [e0, e1, e2 * 100.0]),
        ("e2 x1e4", [e0, e1, e2 * 1e4]),
        ("e1 x=-1e-3", [e0, Vec3::new(-1e-3, -22.94289, 18.5775), e2]),
        ("e1 x=0", [e0, Vec3::new(0.0, -22.94289, 18.5775), e2]),
        ("e1 /100", [e0, e1 * 0.01, e2]),
        ("e1 /1e4", [e0, e1 * 1e-4, e2]),
        ("e0 x100", [e0 * 100.0, e1, e2]),
        ("e0 x1e4", [e0 * 1e4, e1, e2]),
    ];
    for (what, e) in rows {
        let c = Point3::new(0.3, 0.2, 0.0);
        let got = std::panic::catch_unwind(move || {
            let (body, corner, ties) = thorn_and_corner(c, e);
            let (_, v) = read(&body, corner, &ties);
            format!("{v:?}")
        })
        .unwrap_or_else(|_| "PANIC".into());
        crate::link::rv_log("THORN", format!("{what}\t{got}"));
    }
}
