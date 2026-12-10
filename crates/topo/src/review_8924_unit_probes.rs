//! Review probes for PR 8924, unit level: the class reading against the
//! write gate with the kept record fixed. Not for merging.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::one_record::{Wearer, mint};
use crate::test_support_fixtures::prism_z;
use geom_core::Tol;
use std::collections::BTreeSet;

fn tol() -> Tol {
    Tol::witness()
}

/// Strips `moved` of the wall offered strip 0's record; returns
/// "class:<reading>", "gate:<error>" or "ok".
fn act(y: &[f64], moved: &[usize]) -> String {
    let eps = tol().eps();
    let n = y.len() - 1;
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.extend([(n as f64, 1.0), (0.0, 1.0)]);
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let (mut body, strips) = (prism.body, prism.side_faces);
    let band = geom_core::Band::linear(tol()).unwrap();
    let k = body.get_face(strips[0]).unwrap();
    let mut class = vec![Wearer {
        record: k.surface,
        face: strips[0],
        facing: k.sense,
        worn_outside: false,
        may_keep: true,
        moves: BTreeSet::new(),
    }];
    for &m in moved {
        let f = body.get_face(strips[m]).unwrap();
        class.push(Wearer {
            record: f.surface,
            face: strips[m],
            facing: f.sense,
            worn_outside: false,
            may_keep: false,
            moves: [strips[m]].into(),
        });
    }
    match mint(&body, &class, band) {
        Err(r) => format!("class:{:?}", core::mem::discriminant(&r.reading)),
        Ok(None) => "none".into(),
        Ok(Some(token)) => {
            match body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol()) {
                Ok(()) => "ok".into(),
                Err(e) => format!("gate:{e:?}"),
            }
        }
    }
}

fn scan(name: &str, shape: &[f64], moved: &[usize]) {
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut bad = Vec::new();
    for &s in &[0.0, 0.5, 0.3, 0.123, 1.9, 7.3, 0.77, 2.2] {
        for k in 0..300 {
            let d = 1.0 - 2e-6 + 1e-8 * f64::from(k);
            let y: Vec<f64> = shape
                .iter()
                .enumerate()
                .map(|(i, &o)| s * i as f64 + d * o)
                .collect();
            let o = act(&y, moved);
            *tally.entry(o.chars().take(40).collect()).or_default() += 1;
            if o.starts_with("gate") {
                bad.push(format!("s={s} d={d:.10}: {o}"));
            }
        }
    }
    eprintln!("{name} tally: {tally:#?}");
    for b in bad.iter().take(6) {
        eprintln!("{name}: {b}");
    }
    assert!(
        bad.is_empty(),
        "{name}: {} gate refusals after the class held",
        bad.len()
    );
}

/// The knife-edge vertex is shared by two moved strips: the edge between
/// them collapses onto the kept chart and is certified by the chart arm.
#[test]
fn probe_u1_collapsed_edge() {
    scan(
        "u1",
        &[0.0, 0.0, -0.25, -0.75, -1.0, -0.75, -0.25, 0.0, 0.0],
        &[3, 4],
    );
}

/// The knife-edge vertex borders one moved strip and one unmoved: the
/// edge carries an Intersection onto the kept record.
#[test]
fn probe_u2_carried_edge() {
    scan(
        "u2",
        &[0.0, 0.0, -0.25, -0.75, -1.0, -0.75, -0.25, 0.0, 0.0],
        &[3],
    );
}

/// A level strip at the band edge, both neighbours moved too.
#[test]
fn probe_u3_level_strip() {
    scan(
        "u3",
        &[0.0, 0.0, -0.25, -0.75, -1.0, -1.0, -0.75, -0.25, 0.0, 0.0],
        &[3, 4, 5],
    );
}

/// The arc row's half disc, acted at its largest holding tilt: the class
/// holds, does the gate certify? (The PR's arc row reads the class only.)
#[test]
fn probe_u4_arc_at_the_largest_holding_tilt() {
    use geom::Surface;
    use geom_core::{Point3, Vec3};
    let eps = tol().eps();
    let band = geom_core::Band::linear(tol()).unwrap();
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut bad = Vec::new();
    for j in 0..48 {
        let th = core::f64::consts::PI * (f64::from(j) + 0.37) / 48.0;
        let run = |t: f64, act: bool| -> String {
            let (mut body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
            let n = Vec3::new(-t * th.cos(), -t * th.sin(), 1.0);
            let n = n * (1.0 / n.norm());
            let x = Vec3::new(1.0, 0.0, -n.x / n.z);
            let x = x * (1.0 / x.norm());
            let kept = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), n, x),
            });
            let f = body.get_face(cap).unwrap();
            let class = [
                Wearer {
                    record: kept,
                    face: cap,
                    facing: f.sense,
                    worn_outside: false,
                    may_keep: true,
                    moves: BTreeSet::new(),
                },
                Wearer {
                    record: f.surface,
                    face: cap,
                    facing: f.sense,
                    worn_outside: false,
                    may_keep: false,
                    moves: [cap].into(),
                },
            ];
            match mint(&body, &class, band) {
                Err(r) => format!("class:{:?}", core::mem::discriminant(&r.reading)),
                Ok(None) => "none".into(),
                Ok(Some(_)) if !act => "holds".into(),
                Ok(Some(token)) => {
                    match body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol())
                    {
                        Ok(()) => "ok".into(),
                        Err(e) => format!("gate:{e:?}"),
                    }
                }
            }
        };
        let (mut lo, mut hi) = (0.9 * eps, 1.3 * eps);
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if run(mid, false) == "holds" {
                lo = mid
            } else {
                hi = mid
            }
        }
        for k in 0..6 {
            let t = lo * (1.0 - 1e-9 * f64::from(k));
            let o = run(t, true);
            *tally.entry(o.chars().take(40).collect()).or_default() += 1;
            if o.starts_with("gate") {
                bad.push(format!("th={th} t={}ε: {o}", t / eps));
            }
        }
    }
    eprintln!("u4 tally: {tally:#?}");
    for b in bad.iter().take(6) {
        eprintln!("u4: {b}");
    }
    assert!(
        bad.is_empty(),
        "u4: {} gate refusals after the class held",
        bad.len()
    );
}
