//! Probe: whole bodies, main's chain against the head's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::old_chain_probe::OLD;
use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, identity_map, prism_ops, prism_z,
};
use geom_core::Tol;

fn n() -> usize {
    std::env::var("RVA_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300)
}

type P = (f64, f64);

/// `p` turned so that sides leaving the origin `apex` apart both lean up
/// and right, their boxes overlapping, and moved well off the origin.
fn turned(p: &[P], by: f64) -> Vec<P> {
    let (s, c) = by.sin_cos();
    p.iter()
        .map(|&(x, y)| (x * c - y * s, x * s + y * c))
        .collect()
}

fn verdicts(poly: &[P]) -> [Result<(), String>; 2] {
    [true, false].map(|old| {
        OLD.with(|o| o.set(old));
        let tol = Tol::witness();
        let r = std::panic::catch_unwind(|| {
            let body = prism_z::<f64>(poly, 0.0, 1.0, tol).body;
            crate::finish(crate::Built::of(body), tol)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        })
        .unwrap_or_else(|_| Err("panic".into()));
        OLD.with(|o| o.set(false));
        r
    })
}

fn orient(a: P, b: P, c: P) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Whether the polygon's non-adjacent sides are free of proper crossings (f64 signs; near-zero counts as none).
fn simple(p: &[P]) -> bool {
    let k = p.len();
    for i in 0..k {
        for j in i + 2..k {
            if (j + 1) % k == i {
                continue;
            }
            let (a, b, c, d) = (p[i], p[(i + 1) % k], p[j], p[(j + 1) % k]);
            if orient(a, b, c) * orient(a, b, d) < 0.0 && orient(c, d, a) * orient(c, d, b) < 0.0 {
                return false;
            }
        }
    }
    true
}

fn compare(label: &str, polys: impl Iterator<Item = (String, Vec<P>)>) {
    let mut t = [[0usize; 2]; 2];
    let mut bad_ok = 0;
    let mut shown = [0; 3];
    for (what, p) in polys {
        let [old, new] = verdicts(&p);
        t[usize::from(old.is_ok())][usize::from(new.is_ok())] += 1;
        if new.is_ok() && !simple(&p) {
            bad_ok += 1;
            if shown[0] < 4 {
                shown[0] += 1;
                println!(
                    "  {label}: PASSES THOUGH CROSSED (main {:?}) {what}",
                    old.as_ref().err().map(|e| &e[..e.len().min(200)])
                );
            }
        }
        if old.is_ok() && new.is_err() && shown[1] < 6 {
            shown[1] += 1;
            println!(
                "  {label}: NEWLY REFUSED simple={} {what}: {}",
                simple(&p),
                &new.as_ref().unwrap_err()[..500.min(new.as_ref().unwrap_err().len())]
            );
        }
        if old.is_err() && new.is_ok() && shown[2] < 4 {
            shown[2] += 1;
            println!(
                "  {label}: newly passes simple={} {what}: main {}",
                simple(&p),
                &old.as_ref().unwrap_err()[..300.min(old.as_ref().unwrap_err().len())]
            );
        }
    }
    println!(
        "{label}: [main refuses/passes][head refuses/passes] {t:?}; head passes a crossed polygon {bad_ok}"
    );
}

/// A wedge cut off just under its apex.
#[test]
fn rva_body_truncated_wedge() {
    let eps = Tol::witness().get().eps;
    let mut polys = Vec::new();
    for deg in [40.0f64, 55.0, 62.0, 65.0, 70.0, 75.0, 80.0, 85.0] {
        for r in [9.0, 10.05, 10.2, 10.4, 10.6, 11.0, 11.5, 13.0, 16.0] {
            let (s, c) = (deg.to_radians() / 2.0).sin_cos();
            let at = |l: f64, side: f64| (side * l * s, -l * c);
            let p = vec![
                at(1.0, -1.0),
                at(1.0, 1.0),
                at(r * eps, 1.0),
                at(r * eps, -1.0),
            ];
            polys.push((
                format!(
                    "apex {deg}°, r {r} eps, top {:.2} eps, off {:.2} eps",
                    2.0 * r * s,
                    r * deg.to_radians().sin()
                ),
                p,
            ));
        }
    }
    for by in [45.0f64, 135.0, 225.0, 315.0] {
        let polys: Vec<_> = polys
            .iter()
            .map(|(w, p)| (format!("turned {by}°: {w}"), turned(p, by.to_radians())))
            .collect();
        compare("truncated wedge", polys.into_iter());
    }
    assert!(std::env::var("CI").is_err(), "probe done");
}

/// A slot whose two walls near each other at a neck of two facing corners.
#[test]
fn rva_body_neck() {
    let eps = Tol::witness().get().eps;
    let mut polys = Vec::new();
    for deg in [40.0f64, 55.0, 62.0, 65.0, 70.0, 75.0, 80.0, 85.0] {
        for r in [9.0, 10.05, 10.2, 10.4, 10.6, 11.0, 11.5, 13.0, 16.0] {
            for shift in [0.0, 0.3] {
                let h = (deg.to_radians() / 2.0).tan();
                let d = r * eps * (deg.to_radians() / 2.0).sin();
                // slot open at the top: right wall in, down to its corner, out again to the floor
                let p = vec![
                    (-3.0, -2.0),
                    (3.0, -2.0),
                    (3.0, 1.0),
                    (d + h, 1.0),
                    (d, 0.0),
                    (d + 0.5 * h, -0.5 - shift),
                    (-d - 0.5 * h, -0.5),
                    (-d, 0.0),
                    (-d - h, 1.0),
                    (-3.0, 1.0),
                ];
                polys.push((
                    format!("opening {deg}°, r {r} eps, neck {:.2} eps", 2.0 * d / eps),
                    p,
                ));
            }
        }
    }
    for by in [45.0f64, 135.0, 225.0, 315.0] {
        let polys: Vec<_> = polys
            .iter()
            .map(|(w, p)| (format!("turned {by}°: {w}"), turned(p, by.to_radians())))
            .collect();
        compare("neck", polys.into_iter());
    }
    assert!(std::env::var("CI").is_err(), "probe done");
}

/// A notch's corner and its shallow flank about a side of the same outline.
#[test]
fn rva_body_flank() {
    let eps = Tol::witness().get().eps;
    let mut r = test_utils::fuzz::start("rva_flank");
    for (label, span) in [
        ("flank within 3 zeros", 3.0),
        ("flank within 30 zeros", 30.0),
        ("flank within 300", 300.0),
    ] {
        let polys: Vec<_> = (0..n())
            .map(|_| {
                let (d1, d2) = (r.range(-span, span) * eps, r.range(-span, span) * eps);
                let (x1, x2) = (r.range(0.45, 0.6), r.range(0.05, 0.4));
                let p = vec![
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.7, 1.0),
                    (x1, d1),
                    (x2, d2),
                    (0.02, 1.0),
                    (0.0, 1.0),
                ];
                (
                    format!("d1 {:.3} d2 {:.3} eps x1 {x1} x2 {x2}", d1 / eps, d2 / eps),
                    p,
                )
            })
            .collect();
        compare(label, polys.into_iter());
    }
    assert!(std::env::var("CI").is_err(), "probe done");
}

/// Two long prisms in one body, the second's corner on the first's side,
/// leaving at a small angle: what the census says of them.
#[test]
fn rva_body_long_t() {
    let tol = Tol::witness();
    let eps = tol.get().eps;
    for (len, share, off) in [
        (100.0, 0.5, 0.5),
        (300.0, 0.5, 0.5),
        (300.0, 0.3, 0.5),
        (0.5, 0.0, 0.5),
    ] {
        // sine: `share` of the band's far edge (per metre); short edges take thirty bands of tilt.
        let phi: f64 = if share == 0.0 {
            300.0 * eps / len
        } else {
            share * 10.0 * eps
        };
        let low = [(0.0, -10.0), (len, -10.0), (len, 0.0), (0.0, 0.0)];
        // Starts `off` zeros under y = 0 and rises through it.
        let (s, c) = phi.sin_cos();
        let at = |u: f64, v: f64| (0.2 * len + u * c - v * s, -off * eps + u * s + v * c);
        let l2 = 0.7 * len;
        let high = [at(0.0, 0.0), at(l2, 0.0), at(l2, 5.0), at(0.0, 5.0)];
        let mut body = Body::<f64>::new();
        for (p, z) in [(&low, (-1.0, 0.0)), (&high, (0.0, 1.0))] {
            prism_ops(&mut body, p, z, identity_map, FaceGeometry::Certified, tol);
        }
        describe_as_intersections(&mut body, tol);
        let kinds = |errors: &[ValidationError]| -> Vec<String> {
            errors
                .iter()
                .map(|e| match e {
                    ValidationError::UnrecordedContact { contact, .. } => format!("{contact:?}"),
                    other => format!("{other:?}").chars().take(160).collect(),
                })
                .collect()
        };
        let r = crate::validate_pseudomanifold(&body, &ContactRecords::default(), tol);
        println!(
            "len {len} phi {phi:e}, sine*len/eps {:.1}, crossing {:.3} m along:",
            phi * l2 / eps,
            off * eps / phi
        );
        match r {
            Ok(()) => println!("   ok"),
            Err(e) => {
                for k in kinds(&e) {
                    println!("   {k}")
                }
            }
        }
    }
    assert!(std::env::var("CI").is_err(), "probe done");
}

fn clip(poly: &[P], a: P, b: P) -> Vec<P> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dp, dq) = (orient(a, b, p), orient(a, b, q));
        if dp >= 0.0 {
            out.push(p);
        }
        if (dp > 0.0 && dq < 0.0) || (dp < 0.0 && dq > 0.0) {
            let t = dp / (dp - dq);
            out.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
        }
    }
    out
}

/// Two coplanar tops on one surface key about a shallow crossing: whether
/// they share interior, against the clipped overlap's thickness.
#[test]
fn rva_tops_one_record() {
    let tol = Tol::witness();
    let eps = tol.get().eps;
    let band = Band::linear(tol).unwrap();
    let mut r = test_utils::fuzz::start("rva_tops");
    for one_key in [true, false] {
        let mut t = [[0usize; 3]; 3];
        let mut wrong = [0usize; 2];
        let mut shown = 0;
        for _ in 0..n() {
            let low = [(-1.0, -1.0), (1.0, -1.0), (1.0, 0.0), (-1.0, 0.0)];
            let len = r.log_uniform(1e-3, 1.5);
            let phi = r.log_uniform(3.0 * eps / len, (300.0 * eps / len).min(0.5));
            let phi = if r.unit() < 0.5 { phi } else { -phi };
            let (s, c) = phi.sin_cos();
            let (x, y) = (r.range(-1.2, 0.9), r.range(-3.0, 3.0) * eps);
            let depth = if r.unit() < 0.5 { 0.3 } else { -0.3 };
            let mut high: Vec<P> = [(0.0, 0.0), (len, 0.0), (len, depth), (0.0, depth)]
                .iter()
                .map(|&(u, v)| (x + u * c - v * s, y + u * s + v * c))
                .collect();
            if depth < 0.0 {
                high.reverse();
            }
            let mut body = Body::<f64>::new();
            let a = prism_ops(
                &mut body,
                &low,
                (-1.0, 0.0),
                identity_map,
                FaceGeometry::Certified,
                tol,
            );
            let b = prism_ops(
                &mut body,
                &high,
                (-1.0, 0.0),
                identity_map,
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            if one_key {
                body.faces[b.seed.face].surface = body.faces[a.seed.face].surface;
            }
            let geo = snapshot(&body);
            let (Some(fa), Some(fb)) = (
                planar_face(&geo, a.seed.face),
                planar_face(&geo, b.seed.face),
            ) else {
                continue;
            };
            let read = |old: bool| {
                OLD.with(|o| o.set(old));
                let v = planar_interiors_meet(&body, &geo, fa, fb, Facing::Same, band);
                OLD.with(|o| o.set(false));
                match v {
                    Ok(true) => 0,
                    Ok(false) => 1,
                    Err(_) => 2,
                }
            };
            let (old, new) = (read(true), read(false));
            t[old][new] += 1;
            let mut lens = high.clone();
            for i in 0..4 {
                lens = clip(&lens, low[i], low[(i + 1) % 4]);
            }
            // The overlap's greatest depth under y = 0 bounds its thickness from above;
            // twice its area over its perimeter bounds its inradius from below.
            let k = lens.len();
            let area: f64 = (0..k)
                .map(|i| {
                    let (p, q) = (lens[i], lens[(i + 1) % k]);
                    p.0 * q.1 - q.0 * p.1
                })
                .sum::<f64>()
                / 2.0;
            let round: f64 = (0..k)
                .map(|i| {
                    let (p, q) = (lens[i], lens[(i + 1) % k]);
                    (p.0 - q.0).hypot(p.1 - q.1)
                })
                .sum();
            let inr = if k > 2 { area / round } else { 0.0 };
            for (i, v) in [old, new].into_iter().enumerate() {
                if v == 1 && inr > 5.0 * eps {
                    wrong[i] += 1;
                    if i == 1 && shown < 5 {
                        shown += 1;
                        println!(
                            "  key {one_key}: read apart (main {old}) with inradius over {:.1} eps: phi*len {:.2} eps y {:.2} eps x {x} len {len} depth {depth}",
                            inr / eps,
                            phi * len / eps,
                            y / eps
                        );
                    }
                }
            }
        }
        println!(
            "tops, one key {one_key}: main x head [meet, apart, unread] {t:?}; read apart though thick, main and head {wrong:?}"
        );
    }
    assert!(std::env::var("CI").is_err(), "probe done");
}

/// What the chain says of the mouth's two sides, and the whole body's census.
#[test]
fn rva_mouth_detail() {
    let tol = Tol::witness();
    let eps = tol.get().eps;
    let band = Band::linear(tol).unwrap();
    for (deg, r) in [(65.0f64, 10.4), (75.0, 10.2), (85.0, 10.03)] {
        let (s, c) = (deg.to_radians() / 2.0).sin_cos();
        let at = |l: f64, side: f64| (side * l * s, -l * c);
        let p = vec![
            at(1.0, -1.0),
            at(1.0, 1.0),
            at(r * eps, 1.0),
            at(r * eps, -1.0),
        ];
        let p = turned(&p, 45f64.to_radians());
        let body = prism_z::<f64>(&p, 0.0, 1.0, tol).body;
        let geo = snapshot(&body);
        let sides: Vec<_> = geo
            .edges
            .iter()
            .filter(|e| {
                e.len > 0.9
                    && e.p0.z == 0.0
                    && e.p1.z == 0.0
                    && e.p0.x.hypot(e.p0.y).min(e.p1.x.hypot(e.p1.y)) < 1e-3
            })
            .collect();
        assert_eq!(sides.len(), 2);
        let least = |e: &EdgeGeo<f64>| {
            if e.p0.x.hypot(e.p0.y) < 1e-3 {
                e.p0
            } else {
                e.p1
            }
        };
        println!(
            "deg {deg} r {r}: one record {}, corners {:.2} eps apart",
            on_one_plane_record(&body, sides[0], sides[1]),
            (least(sides[0]) - least(sides[1])).norm() / eps
        );
        for old in [true, false] {
            OLD.with(|o| o.set(old));
            let mut errors = Vec::new();
            let read =
                lines_meeting(&body, sides[0], sides[1], band, &mut errors).map(|m| m.is_some());
            let whole = crate::validate_pseudomanifold(&body, &ContactRecords::default(), tol);
            OLD.with(|o| o.set(false));
            let whole = whole.map_err(|e| {
                e.iter()
                    .map(|e| format!("{e:?}").chars().take(260).collect::<String>())
                    .collect::<Vec<_>>()
            });
            println!(
                "   main {old}: pair {read:?} {}; body {whole:?}",
                errors.len()
            );
        }
    }
}
