//! Review probes of PR 9639: the chart ends `Rim::plane_chart` reads over
//! a box hold every member's, by dense sampling, on the tilted brick over
//! wide boxes and on a notched prism whose moving tip turns two walls'
//! planes (frames that move, references off the axes), in two poses.

use super::*;
use crate::test_support_fixtures::{FaceGeometry, prism_ops};

const DENSE: usize = 40;

fn holds_members(name: &str, boxed: &Ends, member: impl Fn(f64) -> Ends) -> (usize, f64) {
    let mut narrowed = 0;
    let mut worst = f64::NEG_INFINITY;
    for i in 0..=DENSE {
        let f = -1.0 + 2.0 * (i as f64) / (DENSE as f64);
        let m = member(f);
        assert_eq!(m.len(), boxed.len(), "{name}: one edge list");
        for ((key, read, _), (mkey, at, _)) in boxed.iter().zip(&m) {
            assert_eq!(key, mkey, "{name}: the member's keys are the box's");
            for (k, (r, a)) in coords(*read).iter().zip(coords(*at)).enumerate() {
                let out = (r.lo() - a.hi()).max(a.lo() - r.hi());
                worst = worst.max(out);
                assert!(
                    out <= 0.0,
                    "{name} {key:?} coordinate {k} at member {f}: {a:?} misses the box's {r:?}"
                );
            }
        }
    }
    for (_, read, value) in boxed {
        for (r, v) in coords(*read).iter().zip(coords(*value)) {
            if r.hi() - r.lo() < 0.75 * (v.hi() - v.lo()) {
                narrowed += 1;
            }
        }
    }
    (narrowed, worst)
}

#[test]
fn review_the_tilted_bricks_chart_ends_hold_dense_members_over_wide_boxes() {
    let tol = Tol::witness();
    for tilt in TILTS {
        for half in [1e-6, 0.1, 0.25, 0.45] {
            for inside_out in [false, true] {
                let boxed = over_tilted(half, tilt, inside_out, |b, _| ends_of(b));
                let (narrowed, worst) = holds_members(
                    &format!("tilt {tilt:?} half {half} inside_out {inside_out}"),
                    &boxed,
                    |f| ends_of(&tilted::<f64>(1.0 + f * half, tilt, inside_out, tol)),
                );
                println!(
                    "tilt {tilt:?} ±{half} io={inside_out}: {narrowed} coordinates narrowed, \
                     closest member {worst:e} inside"
                );
            }
        }
    }
}

/// The notched plate, its tip at `(1.5 + a·t, t)`, in `pose`.
fn notched<T: Decide + crate::props::AtRestPolicy>(t: T, slide: f64, pose: usize) -> Body<T> {
    const MARK: f64 = 0.625;
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, 2.0),
        (1.5, MARK),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    // A rotation with no zero entry (unit quaternion (1, 2, 3, 4)/√30).
    let rot = [
        [-2.0 / 3.0, 2.0 / 15.0, 11.0 / 15.0],
        [2.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0],
        [1.0 / 3.0, 14.0 / 15.0, 2.0 / 15.0],
    ];
    let c = T::from_f64;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let (px, py) = if y == MARK {
                (c(x) + t * c(slide), t)
            } else {
                (c(x), c(y))
            };
            let p = [px, py, c(z)];
            if pose == 0 {
                Point3::new(p[0], p[1], p[2])
            } else {
                let row = |r: [f64; 3]| p[0] * c(r[0]) + p[1] * c(r[1]) + p[2] * c(r[2]);
                Point3::new(row(rot[0]), row(rot[1]), row(rot[2]))
            }
        },
        FaceGeometry::Certified,
        Tol::witness(),
    );
    body
}

#[test]
fn review_a_notched_prisms_chart_ends_hold_dense_members_in_two_poses() {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for pose in [0, 1] {
        for slide in [0.0, 0.7] {
            for (mid, half) in [(0.6, 1e-3), (0.6, 0.1), (0.6, 0.4), (0.1, 0.1)] {
                let boxed = geom_core::sym::with_session(budget, || {
                    let t = Sym::param_over(
                        ParamSymbol::new(test_utils::symbol_id("review_notched_tip")),
                        Interval::from_bounds(mid - half, mid + half),
                        mid - half,
                        mid + half,
                    );
                    ends_of(&notched::<Boxed>(t, slide, pose))
                })
                .0;
                let (narrowed, worst) = holds_members(
                    &format!("pose {pose} slide {slide} t {mid} ± {half}"),
                    &boxed,
                    |f| ends_of(&notched::<f64>(mid + f * half, slide, pose)),
                );
                println!(
                    "pose {pose} slide {slide} t {mid}±{half}: {} edges, {narrowed} coordinates \
                     narrowed, closest member {worst:e} inside",
                    boxed.len()
                );
            }
        }
    }
}

/// **What `plane_chart` returns where the lifted image is no certified
/// value.** The lifted span's start is given a `Trv` decoration with its
/// bounds kept (a root over a radicand that reaches below zero, added as
/// zero); the pair reading stands as built. Printed: whether the chart end
/// reads certified with the pair reading in, and with it out.
#[test]
fn review_what_plane_chart_reads_of_an_uncertified_lifted_end() {
    let found = over_tilted(HALF, (0.0, 0.0), false, |body, _| {
        let mut found = Vec::new();
        for (face, _) in body.faces() {
            let b: Boundary = boundary_for_rows(body, face).expect("lifts");
            let Some(Ok(Surface::Plane { frame })) = body.face(face).map(|f| f.surface().cloned())
            else {
                panic!("planar");
            };
            let frame = frame.map_scalar(|x: Boxed| Interval::from_certified(x));
            for rim in &b.edges {
                if rim.pair_chart[0].iter().all(Option::is_none) {
                    continue;
                }
                let trv = geom_core::Real::sqrt(Interval::from_bounds(-1.0, 0.0));
                assert!(!trv.is_certified(), "a root over a negative radicand is uncertified");
                let mut poisoned = rim.clone();
                poisoned.arc = poisoned
                    .arc
                    .take()
                    .map(|(c, (t0, t1))| (c, (t0 + trv - trv, t1)));
                let with = poisoned.plane_chart(&frame).expect("a line");
                let mut bare = poisoned.clone();
                bare.pair_chart = Default::default();
                let without = bare.plane_chart(&frame).expect("a line");
                found.push((
                    [with[0].x.is_certified(), with[0].y.is_certified()],
                    [without[0].x.is_certified(), without[0].y.is_certified()],
                    rim.pair_chart[0].map(|c| c.is_some()),
                ));
            }
        }
        found
    });
    let laundered = found
        .iter()
        .filter(|(with, without, pair)| {
            (0..2).any(|k| pair[k] && with[k] && !without[k])
        })
        .count();
    println!(
        "{} moving starts; {laundered} read certified off an uncertified lifted end: {:?}",
        found.len(),
        found.first()
    );
    assert_eq!(
        laundered, 0,
        "an uncertified lifted chart end reads certified once it is met with the pair reading"
    );
}

/// The embedding verdict on [`tilted`] with its height over `[lo, hi]`,
/// or the stage that refused it first.
fn tilted_verdict(tilt: (f64, f64), lo: f64, hi: f64) -> String {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let top = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("review_tilted_top")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let body = tilted::<Boxed>(top, tilt, false, tol);
        let g = match crate::geometric(&body, tol) {
            Ok(g) => g,
            Err(e) => return format!("tier 3 refused: {e:?}").chars().take(140).collect(),
        };
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 16_384,
        };
        match embedded(&g, body.faces().map(|(k, _)| k).collect(), band, budgets).verdict {
            Embedding::Embedded => "EMBEDDED".to_string(),
            other => format!("{other:?}").chars().take(140).collect(),
        }
    })
    .0
}

/// **A brick whose cap reaches its base at some member is never
/// Embedded.** The controls (the cap a unit up, over `± 0.1`) are printed.
/// The square cap reaches the base whole at height 0; the cap tilted
/// `(-0.45, 0.6)` stands at `h − 0.45` over the corner `(1, 0)`, so it
/// touches the base there at `h = 0.45` and has passed through below it.
#[test]
fn review_a_brick_whose_cap_reaches_its_base_at_a_member_is_never_embedded() {
    for tilt in TILTS {
        for half in [1e-3, 0.1] {
            let start = std::time::Instant::now();
            let got = tilted_verdict(tilt, 1.0 - half, 1.0 + half);
            println!("control {tilt:?} 1 ± {half}: {got} ({:.1?})", start.elapsed());
        }
    }
    let mut wrong = Vec::new();
    let families: [((f64, f64), f64, f64); 9] = [
        ((0.0, 0.0), 0.0, 0.2),
        ((0.0, 0.0), 3e-9, 0.2),
        ((0.0, 0.0), -0.1, 0.1),
        ((0.0, 0.0), 2e-9, 1e-3),
        ((-0.45, 0.6), 0.45, 0.65),
        ((-0.45, 0.6), 0.45 + 3e-9, 0.65),
        ((-0.45, 0.6), 0.4, 0.6),
        ((-0.45, 0.6), 0.449, 0.451),
        ((0.3, 0.2), -0.1, 0.1),
    ];
    for (tilt, lo, hi) in families {
        let start = std::time::Instant::now();
        let got = tilted_verdict(tilt, lo, hi);
        println!("{tilt:?} h in [{lo}, {hi}]: {got} ({:.1?})", start.elapsed());
        if got == "EMBEDDED" {
            wrong.push((tilt, lo, hi));
        }
    }
    assert!(wrong.is_empty(), "Embedded over a family with a touching member: {wrong:?}");
}

/// A plate `[0, 3] × [0, 2]` with a slot `[1, 2]` wide cut from its top
/// edge down to `y = t`, one unit thick, in `pose`. The slot's floor moves
/// along its own normal and its walls' edges have one moving end each, as
/// the slab's do; at `t = 0` the floor lies on the plate's base face.
fn slotted<T: Decide + crate::props::AtRestPolicy>(t: T, pose: usize) -> Body<T> {
    const MARK: f64 = 0.625;
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, 2.0),
        (2.0, MARK),
        (1.0, MARK),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let c = T::from_f64;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let py = if y == MARK { t } else { c(y) };
            match pose {
                0 => Point3::new(c(x), py, c(z)),
                // A quarter turn about the diagonal's cycle: (x, y, z) to (z, x, y).
                _ => Point3::new(c(z), c(x), py),
            }
        },
        FaceGeometry::Certified,
        Tol::witness(),
    );
    crate::test_support_fixtures::describe_as_intersections(&mut body, Tol::witness());
    body
}

fn slotted_verdict(pose: usize, lo: f64, hi: f64, pairs: usize) -> String {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let run = std::panic::catch_unwind(|| {
        geom_core::sym::with_session(budget, || {
            let t = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("review_slot_floor")),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            );
            let body = slotted::<Boxed>(t, pose);
            let g = match crate::geometric(&body, tol) {
                Ok(g) => g,
                Err(e) => return format!("tier 3 refused: {e:?}").chars().take(140).collect(),
            };
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: pairs,
            };
            match embedded(&g, body.faces().map(|(k, _)| k).collect(), band, budgets).verdict {
                Embedding::Embedded => "EMBEDDED".to_string(),
                other => format!("{other:?}").chars().take(140).collect(),
            }
        })
        .0
    });
    run.unwrap_or_else(|_| "the fixture did not build".to_string())
}

/// **A slot whose floor reaches the base at some member is never
/// Embedded**; the controls (the floor clear at every member) are printed,
/// with the `f64` member's verdict at the box's middle.
#[test]
fn review_a_slot_whose_floor_reaches_the_base_at_a_member_is_never_embedded() {
    let mut wrong = Vec::new();
    for pose in [0, 1] {
        for (lo, hi) in [(1.0, 1.0), (0.999, 1.001), (0.95, 1.05), (0.9, 1.1), (0.5, 1.5)] {
            let start = std::time::Instant::now();
            let got = slotted_verdict(pose, lo, hi, 65_536);
            println!("control pose {pose} t in [{lo}, {hi}]: {got} ({:.1?})", start.elapsed());
        }
        for (lo, hi) in [
            (0.0, 0.2),
            (3e-9, 0.2),
            (-0.1, 0.1),
            (1e-10, 1e-3),
            (5e-9, 2e-8),
            (0.0, 1.0),
            (-1e-3, 1.0),
        ] {
            let start = std::time::Instant::now();
            let got = slotted_verdict(pose, lo, hi, 16_384);
            println!("pose {pose} t in [{lo}, {hi}]: {got} ({:.1?})", start.elapsed());
            if got == "EMBEDDED" {
                wrong.push((pose, lo, hi));
            }
        }
    }
    assert!(wrong.is_empty(), "Embedded over a family with a touching member: {wrong:?}");
}
