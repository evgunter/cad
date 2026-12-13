
/// Reviewer probe (review-9159-r2): the BUILDS rows perturbed — an ulp
/// of `d` either way, the mirror `−d`, a few translations — printed, not
/// asserted.
#[test]
fn rv_probe_builds_perturbed() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let cyl = cylinder(tol);
    let cut = |t: f64, d: f64| {
        let normal = Vec3::new(t, 0.0, 1.0);
        let plane =
            topo::test_support::split_plane(Point3::new(1.0, 0.0, d), normal / normal.norm(), tol);
        split(&cyl, &plane, tol)
    };
    let tag = |r: &Result<topo::SplitResult<f64>, SplitError>| match r {
        Ok(_) => "BUILDS".to_string(),
        Err(SplitError::Join(JoinError::SectionEndEscalated { reading, diag, .. })) => {
            format!("refuses {reading:?} {:?}", diag.predicate)
        }
        Err(e) => format!("ERR {}", format!("{e:?}").chars().take(160).collect::<String>()),
    };
    for (_, t, d) in BUILDS.iter().filter(|r| (r.0 - eps).abs() <= 1e-3 * eps) {
        let (t, d) = (*t, *d);
        let up = f64::from_bits(d.to_bits() + 1);
        let dn = f64::from_bits(d.to_bits() - 1);
        for (what, dd) in [("d", d), ("d+ulp", up), ("d-ulp", dn), ("-d", -d), ("d*(1+1e-12)", d * (1.0 + 1e-12)), ("d*(1-1e-12)", d * (1.0 - 1e-12)), ("d*(1-1e-7)", d * (1.0 - 1e-7)), ("d*(1-2e-7)", d * (1.0 - 2e-7))] {
            eprintln!("RV eps {eps:e} t {t:e} {what} {dd:e}: {}", tag(&cut(t, dd)));
        }
        for x0 in [0.0, 1.0, 30.0, 900.0, -500.0] {
            let mc = moved_cut((x0, 0.0), t, tol);
            eprintln!("RV eps {eps:e} t {t:e} x0 {x0} d {d:e}: {}", tag(&mc(d)));
            eprintln!("RV eps {eps:e} t {t:e} x0 {x0} -d: {}", tag(&mc(-d)));
        }
        for z0 in [0.25, 7.0] {
            let mc = moved_cut((0.0, z0), t, tol);
            eprintln!("RV eps {eps:e} t {t:e} z0 {z0} d {d:e}: {}", tag(&mc(d + z0)));
        }
    }
}
