//! REVIEW PROBE, never merge: random lofts, what each junction is held as
//! and whether the body finishes; and wrong images planted on a loft's walls.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]

use geom_core::{Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use topo::construction::Construct;

fn names(text: &str) -> Vec<String> {
    let mut out = std::collections::BTreeMap::<String, usize>::new();
    let mut word = String::new();
    for ch in text.chars().chain([' ']) {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            if word.len() > 4 && word.chars().next().unwrap().is_uppercase() {
                *out.entry(word.clone()).or_default() += 1;
            }
            word.clear();
        }
    }
    out.into_iter().map(|(k, n)| format!("{k}×{n}")).collect()
}

#[test]
fn random_lofts_build_and_finish() {
    let tol = Tol::witness();
    let part: u64 = std::env::var("RPART").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let count: u64 = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    for i in 0..count {
        let id = part * 1000 + i;
        let mut rng = test_utils::fuzz::Rng::from_seed(0x9e37_79b9 ^ (id * 7_919 + 13));
        let n = 3 + rng.below(3);
        let k = 2 + rng.below(3);
        let vdeg = 1 + rng.below(k - 1).min(2);
        let arcs: Vec<bool> = (0..n).map(|_| rng.below(2) == 0).collect();
        let mut twist = 0.0;
        let turning = rng.below(2) == 0;
        let sections: Option<Vec<_>> = (0..k)
            .map(|s| {
                if turning {
                    twist += rng.range(-0.4, 0.4);
                }
                let r = rng.range(0.6, 1.4);
                let chain: Vec<_> = (0..n)
                    .map(|j| {
                        let a = twist + core::f64::consts::TAU * (j as f64 + rng.range(-0.1, 0.1)) / n as f64;
                        let b = if arcs[j] { [0.3, 0.8, 1.0, 1.6, 0.05][rng.below(5)] } else { 0.0 };
                        (Point2::new(r * a.cos(), r * a.sin()), b)
                    })
                    .collect();
                Profile::new(
                    SketchPlane::xy_at(Point3::new(0.0, 0.0, 1.5 * s as f64)),
                    vec![bulge_loop(chain)],
                )
                .validate(tol)
                .ok()
            })
            .collect();
        let Some(sections) = sections else { continue };
        let line = match sweep::test_support::loft_profiles_construction(&sections, vdeg, tol) {
            Err(e) => format!("REFUSED {}", format!("{e:?}").chars().take(260).collect::<String>()),
            Ok(lofted) => {
                let mut held: Vec<String> =
                    lofted.one_wall_junctions.iter().map(|(_, w)| format!("{w:?}")).collect();
                held.sort();
                let fin = match topo::finish(topo::Built::of(lofted.body), tol) {
                    Ok(_) => "FINISHED".to_string(),
                    Err(e) => {
                        let mut v: Vec<String> = e
                            .as_slice()
                            .iter()
                            .map(|f| format!("{f:?}").chars().take_while(|c| c.is_alphanumeric()).collect())
                            .collect();
                        v.sort();
                        v.dedup();
                        format!("UNFINISHED {v:?}")
                    }
                };
                format!("built, held {held:?}, {fin}")
            }
        };
        println!("LOFT {id} n{n} k{k} v{vdeg}: {line}");
    }
}

/// A straight loft, one wall's strut image replaced.
#[test]
fn wrong_images_on_a_loft_wall() {
    use geom_brep::{Pcurve, PcurveCache};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let square = |z: f64, r: f64| {
        let c = [(-r, -r), (r, -r), (r, r), (-r, r)];
        Profile::new(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, z)),
            vec![bulge_loop(c.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec())],
        )
        .validate(tol)
        .unwrap()
    };
    let base = sweep::test_support::loft_profiles_construction(&[square(0.0, 1.0), square(1.0, 1.0)], 1, tol)
        .unwrap()
        .body;
    // The half-edges of one spline wall that is a strut between two walls.
    let wall_he: Vec<_> = base
        .pcurves()
        .map(|(he, _)| he)
        .filter(|&he| {
            let e = base.get_half_edge(he).unwrap().edge;
            let c = base.stored_curve(e).unwrap();
            let (t0, t1) = c.params();
            let (a, b) = (c.carrier().eval(t0), c.carrier().eval(t1));
            (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
        })
        .collect();
    let he = wall_he[0];
    let face = base.face_of_half_edge(he).unwrap();
    let other = wall_he
        .iter()
        .copied()
        .find(|&h| h != he && base.face_of_half_edge(h).unwrap() == face)
        .unwrap();
    let edge = base.get_half_edge(he).unwrap().edge;
    let curve = base.stored_curve(edge).unwrap().clone();
    let surface = base.face_surface(face).unwrap().clone();
    let (t0, t1) = curve.params();
    println!("carrier {:?} image {:?}", curve.carrier(), base.pcurve(he).unwrap().pcurve());
    let Pcurve::IsoLine { line, at0, rate } = base.pcurve(he).unwrap().pcurve().clone() else { panic!() };
    // The class an op reads, before any at-rest check of the image.
    let read = |what: &str, body: topo::Body<f64>| {
        let class = format!("{:?}", topo::edge_wedge(&body, edge, band)).chars().take(300).collect::<String>();
        let fin = match topo::finish(topo::Built::of(body), tol) {
            Ok(_) => "FINISHED".into(),
            Err(e) => e.as_slice().iter().map(|f| {
                let s = format!("{f:?}");
                let head: String = s.chars().take(420).collect();
                format!("\n    - {head}")
            }).collect::<String>(),
        };
        println!("PLANT {what}: class {class}\n  finish: {fin}");
    };
    read("nothing", base.clone());
    // Swapped with the wall's other strut.
    let mut b = base.clone();
    b.attach_pcurve(he, base.pcurve(other).unwrap().clone());
    b.attach_pcurve(other, base.pcurve(he).unwrap().clone());
    read("two struts of one wall swapped", b);
    let mut b = base.clone();
    b.attach_pcurve(he, base.pcurve(other).unwrap().clone());
    read("one strut holds the other's image", b);
    // Slid along the edge, certified on a carrier slid with it.
    for slide in [1e-3, 5e-9, 5e-10] {
        let image = Pcurve::IsoLine { line, at0: at0 + slide, rate };
        let certified = PcurveCache::certify(image.clone(), t0, t1, curve.carrier(), &surface, band);
        println!("slid {slide:e}: on its own edge certifies {}", certified.is_ok());
        if let Ok(c) = certified {
            let mut b = base.clone();
            b.attach_pcurve(he, c);
            read(&format!("slid {slide:e}"), b);
        }
    }
    // Run the other way: certified on the edge reversed.
    let back = Pcurve::IsoLine { line, at0: at0 + rate * (t0 + t1), rate: -rate };
    println!("reversed certifies {}", PcurveCache::certify(back, t0, t1, curve.carrier(), &surface, band).is_ok());
}

/// **The images' own check refuses a swapped pair**, whatever angle the
/// faces read: each image is certified again on its edge and is off it.
#[test]
fn what_refuses_the_swapped_pair_of_a_lofted_cylinder() {
    let tol = Tol::witness();
    let base = sweep::test_support::lofted_cylinder(2.0, tol);
    let mut by_face = std::collections::BTreeMap::<_, Vec<_>>::new();
    for (he, _) in base.pcurves() {
        by_face.entry(base.face_of_half_edge(he).unwrap()).or_default().push(he);
    }
    let hes = by_face.values().find(|v| v.len() >= 2).unwrap().clone();
    let (a, c) = (hes[0], hes[1]);
    let mut b = base.clone();
    b.attach_pcurve(a, base.pcurve(c).unwrap().clone());
    b.attach_pcurve(c, base.pcurve(a).unwrap().clone());
    let e = topo::finish(topo::Built::of(b), tol).err().unwrap();
    for f in e.as_slice() {
        let s = format!("{f:?}");
        println!("SWAP {}\n     names {:?}", s.chars().take(300).collect::<String>(), names(&s));
    }
    let of_images = |what: &str| {
        e.as_slice()
            .iter()
            .filter(|f| matches!(f, topo::ValidationError::Pcurve { .. }))
            .any(|f| format!("{f:?}").contains(what))
    };
    assert!(of_images("Certify") && of_images("LoopDiscontinuity"), "{e:?}");
}

/// Lofts of a loop of two or three segments whose arcs turn by one, two or
/// three sub-arcs from section to section.
#[test]
fn lofts_of_unequal_sub_arcs_build_and_finish() {
    let tol = Tol::witness();
    let part: u64 = std::env::var("RPART").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let count: u64 = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    for i in 0..count {
        let id = part * 1000 + i;
        let mut rng = test_utils::fuzz::Rng::from_seed(0x51_7cc1 ^ (id * 104_729 + 7));
        let k = 2 + rng.below(3);
        let vdeg = 1 + rng.below(k - 1).min(2);
        let n = 2 + rng.below(3);
        let which = rng.below(n);
        let sections: Option<Vec<_>> = (0..k)
            .map(|s| {
                let r = if rng.below(2) == 0 { 1.0 } else { rng.range(0.7, 1.3) };
                let chain: Vec<_> = (0..n)
                    .map(|j| {
                        let a = core::f64::consts::TAU * (j as f64) / n as f64;
                        let b = if j == which {
                            [0.2, 0.41, 0.6, 1.0, 1.4, 2.0, 2.3, 3.0][rng.below(8)]
                        } else if n == 2 {
                            [0.0, 1.0][rng.below(2)]
                        } else {
                            0.0
                        };
                        (Point2::new(r * a.cos(), r * a.sin()), b)
                    })
                    .collect();
                Profile::new(
                    SketchPlane::xy_at(Point3::new(0.0, 0.0, 1.5 * s as f64)),
                    vec![bulge_loop(chain)],
                )
                .validate(tol)
                .ok()
            })
            .collect();
        let Some(sections) = sections else { continue };
        let line = match sweep::test_support::loft_profiles_construction(&sections, vdeg, tol) {
            Err(e) => format!("REFUSED {}", format!("{e:?}").chars().take(400).collect::<String>()),
            Ok(lofted) => {
                let mut held = std::collections::BTreeMap::<String, usize>::new();
                for (_, w) in &lofted.one_wall_junctions {
                    *held.entry(format!("{w:?}")).or_default() += 1;
                }
                let fin = match topo::finish(topo::Built::of(lofted.body), tol) {
                    Ok(_) => "FINISHED".to_string(),
                    Err(e) => {
                        let mut v: Vec<String> = e
                            .as_slice()
                            .iter()
                            .map(|f| format!("{f:?}").chars().take_while(|c| c.is_alphanumeric()).collect())
                            .collect();
                        v.sort();
                        v.dedup();
                        format!("UNFINISHED {v:?}")
                    }
                };
                format!("built, held {held:?}, {fin}")
            }
        };
        println!("LOFT {id} n{n} k{k} v{vdeg}: {line}");
    }
}

/// REVIEW: what a loft's junctions are held as at `f64` and over a box, and
/// whether the box's record says that it took another branch. The first
/// section is a triangle, one side an arc of bulge `b`; its width moves, or
/// the bulge does.
#[test]
fn a_junction_over_a_box_and_at_its_witness() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Decide, Interval, Real, Sym, SymBudget};
    fn read<T: Decide + topo::AtRestPolicy>(what: &str, w: T, b: T, above: f64) {
        let tol = Tol::witness();
        let section = |z: f64, w: T, b: T| {
            let zero = T::zero();
            Profile::new(
                SketchPlane::xy_at(Point3::new(zero, zero, T::from_f64(z))),
                vec![bulge_loop(vec![
                    (Point2::new(zero, zero), b),
                    (Point2::new(w, zero), zero),
                    (Point2::new(T::from_f64(1.0), T::from_f64(2.0)), zero),
                ])],
            )
            .validate(tol)
        };
        let (Ok(lo), Ok(hi)) = (section(0.0, w, b), section(1.0, w, T::from_f64(above))) else {
            println!("BOX {what}: the section is refused");
            return;
        };
        let bracket = Bracket::open();
        let lofted = sweep::test_support::loft_profiles_construction(&[lo, hi], 1, tol);
        let log = bracket.finish();
        let left: std::collections::BTreeSet<_> = log.escalations.iter().map(|e| e.predicate()).collect();
        let held = match &lofted {
            Ok(l) => format!("{:?}", l.one_wall_junctions.iter().map(|(_, w)| *w).collect::<Vec<_>>()),
            Err(e) => format!("REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        };
        println!("BOX {what}: held {held}; {} verdicts; undecided {left:?}", log.verdicts.len());
    }
    for (b, above) in [(0.0, 0.0), (0.5, 0.5), (2.0, 1.0)] {
        read::<f64>(&format!("f64 bulge {b} under {above}"), 2.0, b, above);
        for half in [0.0, 1e-12, 1e-3] {
            let i = |x: f64| Interval::from_bounds(x - half, x + half);
            read::<Interval>(&format!("Interval width ±{half:e}, bulge {b} under {above}"), i(2.0), Interval::from_f64(b), above);
            let budget = SymBudget { max_terms: 512, max_degree: 32 };
            for bulge_moves in [false, true] {
                if bulge_moves && b == 0.0 { continue; }
                let ((), _) = geom_core::sym::with_session(budget, || {
                    let at = if bulge_moves { b } else { 2.0 };
                    let p: Sym<Interval> = Sym::param_over(
                        geom_core::ParamSymbol::new(test_utils::symbol_id("review_box")),
                        i(at), at - half, at + half,
                    );
                    let (w, bu) = if bulge_moves { (Sym::from_f64(2.0), p) } else { (p, Sym::from_f64(b)) };
                    read(&format!("Sym ±{half:e} bulge moves {bulge_moves}, bulge {b} under {above}"), w, bu, above);
                });
            }
        }
    }
}
