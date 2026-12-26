//! Reviewer probes of PR 11587 on the torus's lane.
use super::*;

#[test]
fn torus_first_readings_hold_closed_forms() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut s = 77u64;
    let mut rnd = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        #[allow(clippy::cast_precision_loss)]
        let x = (s >> 11) as f64 / (1u64 << 53) as f64;
        x
    };
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..250 {
        let d = Donut::tilted(Point3::new(rnd(), -rnd(), rnd()), 1.0 + rnd(), 0.2 + 0.6 * rnd());
        let about = Point3::new(rnd(), rnd(), rnd());
        let (us, vs) = ((0.3, 1.9), (-0.7, 1.1));
        // The fixture's carrier must mint: clear of the band in length.
        let h = 10f64.powf(-1.0 - 6.0 * rnd()).max(100.0 * Tol::witness().k() * Tol::witness().eps());
        let (cu, cv) = (0.6 + rnd(), -0.4 + rnd());
        let (ru, rv) = ((cu - h, cu + h), (cv - h, cv + h));
        let swap = [rnd() < 0.8, rnd() < 0.8, rnd() < 0.8, rnd() < 0.8];
        for outward in [true, false] {
            for (hole, whole) in [(true, false), (false, false), (true, true), (false, true)] {
                let mut loops = patch(d, us, vs, outward, [false; 4]);
                loops.extend(patch(d, ru, rv, outward != hole, swap));
                if whole { loops.remove(0); }
                let (o, r) = (d.rectangle(us, vs), d.rectangle(ru, rv));
                let region = match (hole, whole) {
                    (true, false) => Some([o[0] - r[0], o[1] - r[1]]),
                    (false, false) => None,
                    (true, true) => Some(complement(d, r)),
                    (false, true) => Some(r),
                };
                let label = format!("{i} h {h:e} out {outward} hole {hole} whole {whole} {swap:?}");
                let Ok(Ok(face)) = std::panic::catch_unwind(|| torus_face(d, outward, &loops, about)) else { *tally.entry("fixture".into()).or_default() += 1; continue };
                let at0 = rotational_cut_face_rounds::<f64>(&face, band, RoundWindow::at(0), &mut |_, _| Ok(false));
                let got = rotational_cut_face_rounds::<f64>(&face, band, RoundWindow::first_enclosure(), &mut |_, _| Ok(false));
                match got {
                    Ok(run) => {
                        *tally.entry(format!("ok rounds {} at0 {}", run.rounds, at0.is_ok())).or_default() += 1;
                        let region = region.unwrap_or_else(|| panic!("{label}: wrong ring read {run:?}"));
                        let va = loops.iter().flatten().fold(Vec3::zero(), |va, e| va + e.arc.vector_area(d.c));
                        let sg = if outward { 1.0 } else { -1.0 };
                        let flux = sg * region[1] + (d.c - about).dot(va);
                        let near = |x: Interval, t: f64| x.lo() - 1e-11 <= t && t <= x.hi() + 1e-11;
                        assert!(near(run.bounds.flux, flux), "{label} flux {flux} {run:?}");
                        assert!(near(run.bounds.area, region[0]), "{label} area {region:?} {run:?}");
                        if let Ok(z) = at0 { assert_eq!((format!("{:?}", z.bounds), z.spent, z.rounds), (format!("{:?}", run.bounds), run.spent, run.rounds)); }
                    }
                    Err(e) => { let t: String = match &e { PropsError::Escalated { cause, .. } => format!("Escalated {:?} sliver {}", cause.predicate, cause.terminal_sliver), o => format!("{o:?}").chars().take(60).collect() };
                        *tally.entry(t).or_default() += 1; }
                }
            }
        }
    }
    println!("eps {:e}", Tol::witness().eps());
    for (k, n) in tally { println!("  {n:5} {k}"); }
}
