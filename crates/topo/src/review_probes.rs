//! Review probes: heads against a closed-form distance to the trimmed face.
use super::*;
use crate::clearance::old_head_on;

/// Distance from `p` to a side.
fn to_side(s: &Side, p: Point3<f64>) -> f64 {
    let ends = s.ends.iter().map(|e| (p - *e).norm()).fold(f64::INFINITY, f64::min);
    match &s.circle {
        None => {
            let d = s.ends[1] - s.ends[0];
            let f = ((p - s.ends[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            (p - (s.ends[0] + d * f)).norm()
        }
        Some((c, n, r, x)) => {
            let y = n.cross(*x);
            let w = p - *c;
            let a = w.dot(y).atan2(w.dot(*x));
            let (lo, hi) = (s.t.0.min(s.t.1), s.t.0.max(s.t.1));
            let a = a + TAU * ((lo - a) / TAU).ceil();
            if a <= hi {
                (p - (*c + (*x * a.cos() + y * a.sin()) * *r)).norm().min(ends)
            } else {
                ends
            }
        }
    }
}

fn to_face(patch: &Patch, sides: &[Side], p: Point3<f64>) -> f64 {
    let (u, v) = patch.chart(p);
    let inside = (patch.u.0..=patch.u.1).contains(&u) && (patch.v.0..=patch.v.1).contains(&v);
    let trim = sides.iter().map(|s| to_side(s, p)).fold(f64::INFINITY, f64::min);
    if inside { trim.min(patch.off(p)) } else { trim }
}

fn patches() -> Vec<(&'static str, Patch)> {
    let cone = |a: f64, u, v| Patch { kind: Kind::Cone(a), u, v, ..CONE };
    vec![
        ("sphere", SPHERE),
        ("polar", Patch { v: (0.5, FRAC_PI_2), ..SPHERE }),
        ("torus", TORUS),
        ("inner", Patch { v: (PI - 0.25, PI + 0.25), ..TORUS }),
        ("cone", CONE),
        ("tip", cone(0.5, (-0.6, 0.6), (0.0, 1.5))),
        ("fan", cone(0.5, (-1.4, 1.4), (0.0, 1.5))),
        ("flat fan", cone(1.5, (-1.4, 1.4), (0.0, 1.5))),
        ("sharp fan", cone(0.05, (-1.4, 1.4), (0.0, 1.5))),
        ("flat", cone(1.5, (-0.3, 0.4), (0.2, 0.9))),
    ]
}

/// Claims 1, 2, 3, 9: every point of a head within the level, and none
/// shorter than the head the parent commit reads.
#[test]
fn rv_heads_are_within_and_no_shorter() {
    let mut rng = test_utils::fuzz::start("rv_heads");
    let level = head_level(band());
    let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let (mut bad, mut short) = (Vec::new(), Vec::new());
    for (what, patch) in patches() {
        for pose in [Pose::as_built(), Pose::turned()] {
            let patch = posed(patch, pose);
            let (body, [face, _]) = patch.body::<f64>();
            let sides = patch.sides();
            let (mut long, mut same, mut far, mut worst) = (0, 0, 0, 0.0f64);
            for k in 0..n {
                let pick = |rng: &mut test_utils::fuzz::Rng, (a, b): (f64, f64)| {
                    let off = rng.log_uniform(1e-10, 0.2);
                    match rng.below(4) {
                        0 => a,
                        1 => b - off,
                        2 => a + off,
                        _ => rng.range(a, b),
                    }
                };
                let mut uv = (pick(&mut rng, patch.u), pick(&mut rng, patch.v));
                if what == "polar" && uv.1 > FRAC_PI_2 - 1e-7 { uv.1 = FRAC_PI_2; }
                let sine = rng.log_uniform(1e-9, 1.0)
                    * if rng.below(2) == 0 { 1.0 } else { -1.0 };
                let sine = if rng.below(5) == 0 { 0.0 } else { sine };
                let bend = (rng.below(3) == 0).then(|| rng.log_uniform(0.01, 3.0));
                let phi = match rng.below(3) {
                    0 => FRAC_PI_2 * f64::from(u32::try_from(rng.below(4)).unwrap()),
                    _ => rng.range(0.0, TAU),
                };
                let edge = patch.leaving(uv, phi, sine, bend);
                let len = rng.log_uniform(1e-3, 2.0).min(bend.map_or(9.0, |r| 3.0 * r));
                let (curve, per) = edge.curve();
                let t = std::time::Instant::now();
                let got = head_on(&body, face, &curve, (0.0, len * per), band()).unwrap();
                worst = worst.max(t.elapsed().as_secs_f64());
                let new = got.reached / per;
                far += usize::from(new > 1e-6);
                for i in 0..=300 {
                    let f = f64::from(i) / 300.0;
                    let s = if i % 2 == 0 { f * new } else { new * (1.0 - 10f64.powf(-8.0 * f)) };
                    let d = to_face(&patch, &sides, edge.at(s));
                    if d > level + 5e-14 {
                        bad.push(format!("{what} #{k} {uv:?} phi {phi} sine {sine:e} {bend:?} len {len:e}: head {new:e}, {d:e} off at {s:e}"));
                        break;
                    }
                }
                let old = old_head_on(&body, face, &curve, (0.0, len * per), band()).unwrap() / per;
                if new > old * 1.001 { long += 1 } else if new < old * 0.999 - 5e-14 {
                    let at = to_face(&patch, &sides, edge.at(new));
                    short.push(format!("{what} #{k} {uv:?} phi {phi} sine {sine:e} {bend:?}: {new:e} was {old:e}, {:.3} eps off there, {:?}", at / band().zero(), got.stop));
                } else { same += 1 }
            }
            println!("{what}: {far}/{n} past 1e-6; longer {long}, same {same}; worst {:.0} ms", worst * 1e3);
        }
    }
    for s in &short { println!("SHORTER {s}"); }
    for s in bad.iter().take(20) { println!("BAD {s}"); }
    println!("shorter {}, bad {}", short.len(), bad.len());
    assert!(bad.is_empty());
}

/// Claim 3: a cone's cap with its apex inside and no vertex there.
#[test]
fn rv_a_path_through_an_apex_that_is_no_stop() {
    let (cone, tip) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
    let nappe = Patch { kind: Kind::Cone(0.5), pose: Pose::as_built(), u: (-PI, PI), v: (0.0, 1.0 / 0.5f64.cos()) };
    println!("tier 3: {:?}", crate::validate::validate_geometric(&cone, tol()).map(|_| ()));
    for sine in [0.0, 1e-9, 1e-8, 1e-7] {
        let edge = nappe.leaving((0.3, 0.5), -FRAC_PI_2, sine, None);
        let (curve, per) = edge.curve();
        for start in [0.0, 0.4] {
            let new = head_on(&cone, tip, &curve, (start * per, 0.9 * per), band()).unwrap().reached / per;
            let old = old_head_on(&cone, tip, &curve, (start * per, 0.9 * per), band()).unwrap() / per;
            // Past the apex the cap's nearest point is the apex.
            let p = edge.at(new);
            println!("APEX sine {sine:e} from {start}: new {new:e} old {old:e}; end at {p:?}, {:e} from the apex", (p - Point3::origin()).norm());
        }
    }
}

/// Claim 10: a spindle sheet's patch.
#[test]
fn rv_a_spindle_sheet() {
    for (big, r, v) in [(0.4, 1.0, (-0.3, 0.6)), (-0.1, 0.9, (-0.3, 0.6)), (0.4, 1.0, (0.6, 1.9))] {
        let patch = Patch { kind: Kind::Torus(big, r), pose: Pose::turned(), u: (-0.5, 0.7), v };
        let built = std::panic::catch_unwind(|| patch.body::<f64>());
        let Ok((body, [face, _])) = built else { println!("SPINDLE {big} {r}: no body"); continue };
        let level = head_level(band());
        for corner in [(-0.5, v.0), (0.7, v.1)] {
            for sine in [1e-4, 0.01, 0.1, 0.5, 0.8] {
                let phi = if corner.0 < 0.0 { FRAC_PI_4 } else { -3.0 * FRAC_PI_4 };
                let edge = patch.leaving(corner, phi, sine, None);
                let (curve, per) = edge.curve();
                match head_on(&body, face, &curve, (0.0, 0.05 * per), band()) {
                    Ok(h) => println!("SPINDLE {big} {r} {corner:?} sine {sine}: {:e}, off {:.2} eps of {:.1}, {:?}", h.reached / per, patch.off(edge.at(h.reached / per)) / band().zero(), level / band().zero(), h.stop),
                    Err(e) => { println!("SPINDLE {big} {r}: {e:?}"); break }
                }
            }
        }
    }
}

/// Claims 9, 10: heads from a face's own corners, at any direction into it.
#[test]
fn rv_heads_from_corners() {
    let mut rng = test_utils::fuzz::start("rv_corners");
    let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut all: Vec<_> = patches().into_iter().filter(|(w, _)| *w != "polar").collect();
    all.push(("lemon", Patch { kind: Kind::Torus(-0.1, 0.9), pose: Pose::as_built(), u: (-0.5, 0.7), v: (-0.3, 0.6) }));
    all.push(("apple", Patch { kind: Kind::Torus(0.4, 1.0), pose: Pose::as_built(), u: (-0.5, 0.7), v: (-0.3, 0.6) }));
    for (what, patch) in all {
        let patch = posed(patch, Pose::turned());
        let (body, [face, _]) = patch.body::<f64>();
        let sides = patch.sides();
        let eps = band().zero();
        let (mut bad, mut inside, mut full, mut old_inside, mut panics) = (0, 0, 0, 0, 0);
        let mut worst: Vec<(f64, String)> = Vec::new();
        for _ in 0..n {
            let (iu, iv) = (rng.below(2) == 0, rng.below(2) == 0);
            let corner = (if iu { patch.u.0 } else { patch.u.1 }, if iv { patch.v.0 } else { patch.v.1 });
            if corner.1 == 0.0 && matches!(patch.kind, Kind::Cone(_)) { continue; }
            let q = rng.range(0.02, FRAC_PI_2 - 0.02);
            let phi = match (iu, iv) { (true, true) => q, (false, true) => PI - q, (true, false) => -q, _ => q - PI };
            let sine = rng.log_uniform(1e-7, 0.5) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let edge = patch.leaving(corner, phi, sine, None);
            let (curve, per) = edge.curve();
            let read = std::panic::catch_unwind(|| {
                (head_on(&body, face, &curve, (0.0, 0.1 * per), band()).unwrap().reached / per,
                 old_head_on(&body, face, &curve, (0.0, 0.1 * per), band()).unwrap() / per)
            });
            let Ok((new, old)) = read else { panics += 1; println!("PANIC {what} {corner:?} {phi} {sine:e}"); continue };
            let d = to_face(&patch, &sides, edge.at(new)) / eps;
            if d > 11.0 + 1e-4 { bad += 1 }
            if d > 10.99 || new >= 0.0999 { full += 1 } else if d <= 10.0 { inside += 1 }
            let o = to_face(&patch, &sides, edge.at(old)) / eps;
            if o <= 10.0 && old < 0.0999 { old_inside += 1 }
            worst.push((d, format!("{corner:?} phi {phi:.3} sine {sine:.2e} head {new:.3e} was {old:.3e}")));
        }
        worst.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("CORNER {what}: {full} at leave of {}, {inside} inside 10 eps (old {old_inside}), bad {bad}, panics {panics}", worst.len());
        for (d, s) in worst.iter().take(3).filter(|w| w.0 <= 10.0) { println!("   {d:.2} eps {s}"); }
    }
}
