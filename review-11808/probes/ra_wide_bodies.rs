//! Review probe of PR 11808 (a reviewer's own file): random arc lofts over boxes of their bulges.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use std::sync::Arc;
use topo::AtRestBody;

trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = AtRestBody<Self>>
{
}
impl Scalar for f64 {}
impl Scalar for Interval {}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}
fn tol() -> Tol {
    Tol::witness()
}
type V = (f64, f64, f64);
fn section<T: Decide>(at: &[V], b: impl Fn(usize, f64) -> T) -> Vec<ProfileLoop<T>> {
    vec![bulge_loop(
        at.iter()
            .enumerate()
            .map(|(k, &(x, y, c))| (Point2::new(T::from_f64(x), T::from_f64(y)), b(k, c)))
            .collect(),
    )]
}
fn loft<T: Scalar>(
    sections: &[Vec<V>],
    zs: &[f64],
    v_degree: usize,
    b: impl Fn(usize, f64) -> T,
) -> Result<Arc<AtRestBody<T>>, String> {
    let secs: Vec<_> = sections.iter().map(|s| section(s, &b)).collect();
    let planes: Vec<_> = zs
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(*z))))
        .collect();
    let made = sweep::loft_body::<T>(&secs, &planes, &sweep::LoftMatch::InOrder, v_degree, tol())
        .map_err(|e| format!("loft {e:?}"))?;
    T::take(&Arc::new(made.body), tol()).map_err(|e| format!("finish {e:?}"))
}
fn measured<T: Scalar>(body: &AtRestBody<T>) -> Result<(Interval, Interval), String> {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .map_err(|e| format!("measure {e:?}"))?;
    Ok((m.enclosure.volume_bracket(), m.enclosure.area_bracket()))
}
#[test]
fn ra_random_arc_lofts_over_their_boxes_hold_their_members() {
    let seed: u64 = std::env::var("CAD_FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let cases: usize = std::env::var("RA_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(24);
    let mut r = Rng((seed ^ 0x5151).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let eps = tol().eps();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    for case in 0..cases {
        let shares = [0.0, 1e-3, 0.03, 0.3, 3.0];
        let shares = std::env::var("RA_SHARE").map_or(shares, |s| [s.parse().unwrap(); 5]);
        let half = eps * shares[case % 5];
        let n = 3 + case % 3;
        let turned = r.within(0.0, 1.0);
        let size = [0.1, 1.0, 10.0][(r.next() * 3.0) as usize % 3];
        let same = r.next() < 0.4;
        let one = |r: &mut Rng, grow: f64| -> Vec<V> {
            (0..n)
                .map(|k| {
                    let a = turned + core::f64::consts::TAU * k as f64 / n as f64;
                    let b = if r.next() < 0.5 {
                        0.0
                    } else {
                        r.within(0.05, 0.95)
                    };
                    (size * grow * a.cos(), size * grow * a.sin(), b)
                })
                .collect()
        };
        let first = one(&mut r, 1.0);
        let grow = r.within(0.9, 1.25);
        let mut second = one(&mut r, grow);
        for (a, b) in first.iter().zip(&mut second) {
            // a side is an arc in both sections or in neither
            if a.2 == 0.0 {
                b.2 = 0.0
            } else if b.2 == 0.0 || same {
                b.2 = a.2
            }
        }
        let sections = [first, second];
        let only: Option<usize> = std::env::var("RA_ONLY").ok().map(|s| s.parse().unwrap());
        let zs = [0.0, size * r.within(0.5, 1.5)];
        if only.is_some_and(|o| o != case) {
            continue;
        }
        if only.is_some() {
            eprintln!("{sections:?} {zs:?}");
        }
        let spread = |b: f64, t: f64| if b == 0.0 { 0.0 } else { b + t * half };
        let members: Vec<_> = [-1.0, 0.0, 1.0]
            .map(|t| loft::<f64>(&sections, &zs, 1, |_, b| spread(b, t)).and_then(|b| measured(&b)))
            .into_iter()
            .collect();
        let wide = loft::<Interval>(&sections, &zs, 1, |_, b| {
            Interval::from_bounds(spread(b, -1.0), spread(b, 1.0))
        })
        .and_then(|b| measured(&b));
        let share = shares[case % 5];
        match (&wide, members.iter().all(Result::is_ok)) {
            (Ok(w), _) => {
                *tally.entry(format!("{share}: built")).or_default() += 1;
                for m in members.iter() {
                    let Ok(m) = m else {
                        eprintln!("RA case {case}: wide built, member {m:?}");
                        bad += 1;
                        continue;
                    };
                    for (w, m, what) in [(w.0, m.0, "volume"), (w.1, m.1, "area")] {
                        if !(w.lo() <= m.hi() && m.lo() <= w.hi()) {
                            eprintln!("RA case {case} BAD {what}: {m:?} outside {w:?}");
                            bad += 1;
                        }
                    }
                }
                eprintln!(
                    "RA case {case} share {share} size {size} width {:.2e}",
                    (w.0.hi() - w.0.lo()) / size.powi(3)
                );
            }
            (Err(e), true) => {
                let s: String = e.chars().take(900).collect();
                eprintln!(
                    "RA case {case} share {share} size {size}: refused where members build: {s}"
                );
                *tally.entry(format!("{share}: refused")).or_default() += 1;
            }
            (Err(_), false) => {
                *tally
                    .entry(format!("{share}: members refuse too"))
                    .or_default() += 1;
            }
        }
    }
    eprintln!("RA tally {tally:?}");
    assert_eq!(bad, 0);
}

/// f64 bodies, their measures' bits: run on two commits and compared.
#[test]
fn ra_f64_bits() {
    let mut r = Rng((11u64 ^ 0x5151).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    for case in 0..60 {
        let n = 2 + case % 4;
        let turned = r.within(0.0, 1.0);
        let size = [0.1, 1.0, 10.0][case % 3];
        let count = 2 + case % 3;
        let arcs: Vec<bool> = (0..n).map(|k| k == 0 || r.next() < 0.6).collect();
        let one = |r: &mut Rng, grow: f64| -> Vec<V> {
            (0..n)
                .map(|k| {
                    let a = turned + core::f64::consts::TAU * k as f64 / n as f64;
                    let b = if arcs[k] || n == 2 {
                        r.within(0.05, 1.3)
                    } else {
                        0.0
                    };
                    (size * grow * a.cos(), size * grow * a.sin(), b)
                })
                .collect()
        };
        let sections: Vec<_> = (0..count)
            .map(|_| {
                let g = r.within(0.9, 1.25);
                one(&mut r, g)
            })
            .collect();
        let zs: Vec<f64> = (0..count)
            .map(|k| size * k as f64 * r.within(0.9, 1.1))
            .collect();
        let got = loft::<f64>(&sections, &zs, 1 + case % 2, |_, b| b).and_then(|b| measured(&b));
        match got {
            Ok((v, a)) => println!(
                "BITS {case} {:x} {:x} {:x} {:x}",
                v.lo().to_bits(),
                v.hi().to_bits(),
                a.lo().to_bits(),
                a.hi().to_bits()
            ),
            Err(e) => println!("BITS {case} {}", e.chars().take(300).collect::<String>()),
        }
        if count == 2 {
            let block = loft::<f64>(
                &core::array::from_fn::<_, 2, _>(|_| {
                    vec![
                        (-0.3 * size, -0.3 * size, 0.0),
                        (0.2 * size, -0.3 * size, 0.0),
                        (0.2 * size, 5.0 * size, 0.0),
                        (-0.3 * size, 5.0 * size, 0.0),
                    ]
                }),
                &[-size, 3.0 * size],
                1,
                |_, b| b,
            )
            .unwrap();
            if let Ok(body) = loft::<f64>(&sections, &zs, 1, |_, b| b) {
                let cut = topo::subtract(&*body, &*block, tol())
                    .map_err(|e| format!("{e:?}"))
                    .and_then(|c| match c.body() {
                        Some(b) => measured(&b.body)
                            .map(|m| format!("{:x} {:x}", m.0.lo().to_bits(), m.0.hi().to_bits())),
                        None => Ok("empty".into()),
                    });
                println!(
                    "BITS {case} cut {}",
                    format!("{cut:?}").chars().take(300).collect::<String>()
                );
            }
        }
    }
}

/// Which loft walls say that their weights do not change from section to section.
#[test]
fn ra_marks_of_loft_walls() {
    fn say<T: Scalar + geom_core::spline::SpanLocate>(
        what: &str,
        tops: usize,
        v: usize,
        b: impl Fn(usize, f64) -> T,
    ) {
        let s: Vec<V> = vec![(1.0, 0.0, 0.4), (0.0, 1.0, 0.0), (-1.0, -1.0, 0.0)];
        let zs: Vec<f64> = (0..tops).map(|k| k as f64).collect();
        let secs: Vec<_> = (0..tops).map(|_| section(&s, &b)).collect();
        let planes: Vec<_> = zs
            .iter()
            .map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(*z))))
            .collect();
        let made = sweep::loft_body::<T>(&secs, &planes, &sweep::LoftMatch::InOrder, v, tol())
            .unwrap()
            .body;
        for (k, _) in made.faces() {
            if let Ok(geom::Surface::Nurbs(n)) = made.face_surface(k) {
                eprintln!(
                    "RA mark {what} v {v}: numbers {} constant along (u, v) {:?}",
                    n.point_weights().is_some(),
                    (
                        n.weights_constant_along(true),
                        n.weights_constant_along(false)
                    )
                );
            }
        }
    }
    say::<f64>("f64", 2, 1, |_, b| b);
    say::<Interval>("Interval", 2, 1, |_, b| Interval::from_bounds(b, b));
    say::<Interval>("Interval", 3, 2, |_, b| Interval::from_bounds(b, b));
}

fn bulge() -> f64 {
    std::env::var("RA_BULGE").map_or(0.4, |b| b.parse().unwrap())
}
/// `offset_derive` on real bodies: each plane face of an arc loft moved, at `f64` and at `Interval`.
#[test]
fn ra_plane_faces_of_an_arc_loft_move() {
    fn moved<T: Scalar + geom_core::PlaneUnitTarget>(
        what: &str,
        k: usize,
        d: f64,
        tops: [f64; 2],
    ) -> Option<Result<(), String>> {
        let s = |g: f64| -> Vec<V> { vec![(g, 0.0, bulge()), (0.0, g, 0.0), (-g, -g, 0.0)] };
        let b = |_: usize, b: f64| T::from_f64(b);
        let secs: Vec<_> = tops.iter().map(|g| section(&s(*g), b)).collect();
        let planes: Vec<_> = [0.0, 1.0]
            .iter()
            .map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(*z))))
            .collect();
        let mut body = sweep::test_support::loft_body_construction::<T>(
            &secs,
            &planes,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap()
        .body;
        let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let face = *faces.get(k)?;
        let kind = match body.face_surface(face) {
            Ok(geom::Surface::Plane { .. }) => "plane",
            Ok(geom::Surface::Nurbs(_)) => "nurbs",
            _ => "other",
        };
        let got = topo::replace_face_offset(
            &mut body,
            face,
            T::from_f64(d),
            tol(),
            geom_core::WorkAllowance::ONE,
        );
        eprintln!(
            "RA move {what} face {k} ({kind}) by {d} tops {tops:?}: {}",
            format!("{:?}", got.as_ref().map(|_| ()))
                .chars()
                .take(420)
                .collect::<String>()
        );
        Some(
            got.map(|_| ())
                .map_err(|_| "refused".to_string())
                .and_then(|()| {
                    topo::validate_geometric(&body, tol())
                        .map(|_| ())
                        .map_err(|e| format!("tier 3 {e:?}"))
                }),
        )
    }
    for tops in [[1.0, 1.0], [1.0, 1.2]] {
        for k in 0..6 {
            for d in [0.05, -0.05] {
                let (Some(a), Some(b)) = (
                    moved::<f64>("f64", k, d, tops),
                    moved::<Interval>("Interval", k, d, tops),
                ) else {
                    continue;
                };
                eprintln!(
                    "RA moved face {k}: f64 {} Interval {}",
                    format!("{a:?}").chars().take(200).collect::<String>(),
                    format!("{b:?}").chars().take(300).collect::<String>()
                );
            }
        }
    }
}
