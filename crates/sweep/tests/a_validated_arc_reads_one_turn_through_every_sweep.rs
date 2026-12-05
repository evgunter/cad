//! **A validated arc's span, turn and derived sweep say one thing, and
//! every sweep door reads it**: over profiles holding counterclockwise
//! arcs, clockwise arcs (a concave arc of an outer loop, a hole, an
//! outer authored clockwise), full turns of either authored sense and a
//! constructed fillet.
//!
//! The first row asserts, per validated arc, that the span is positive
//! and is the derived sweep's magnitude to the bit, that the derived
//! sweep's sign is the turn's, and that the plain arc value and a
//! reversal agree with them; and that each blend arc is its segment's
//! arc, turn and radials included.
//!
//! The second row is evidence for a differential between two trees: it
//! prints a digest of every stored segment and of every body the
//! extrude, revolve, tube and loft doors build from those profiles, and
//! writes the full dumps under `REVIEW_ARC_TURN_OUT` when that is set.
//! A third row prints the symbolic tier's counts over a box of two
//! bulges, the same way. Neither asserts anything. Run them with
//! `REVIEW_ARC_TURN_OUT=<dir> cargo nextest run -p sweep --run-ignored only -E 'test(/a_validated_arc_reads_one_turn/)' --no-capture`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};

use geom_core::{Arc2, ArcSweep, Point2, Point3, RigidMotion, Tol, Vec2};
use profile::{
    ConstructedProfile, Open, Profile, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane,
    Start, ValidatedProfile, test_support::bulge_loop,
};
use sweep::{
    ExtrudeSide, Extrusion, Revolution, RevolveAxis, TubeWindow, extrude, loft_profiles, revolve,
    tube_along_arc, tube_along_arc_hollow,
};

/// One arc's stored reading: centre, radius, signed sweep, turn and
/// radials.
type ArcReading = (Point2<f64>, f64, f64, char, [Vec2<f64>; 2]);

/// The arc reading of a kind, `None` for a line.
fn arc_reading(kind: &SegmentKind<f64>) -> Option<ArcReading> {
    match *kind {
        SegmentKind::Line { .. } => None,
        SegmentKind::Arc { arc, radials } => Some((
            arc.centre,
            arc.radius,
            arc.sweep(),
            match arc.turn {
                ArcSweep::Ccw => '+',
                ArcSweep::Cw => '-',
            },
            radials,
        )),
    }
}

/// The blend arcs of a loop as (segment, reading).
fn blend_readings(lp: &profile::ValidatedLoop<f64>) -> Vec<(usize, ArcReading)> {
    lp.blend_arcs()
        .into_iter()
        .map(|b| {
            let kind = SegmentKind::Arc {
                arc: b.arc,
                radials: b.radials,
            };
            (b.segment, arc_reading(&kind).expect("an arc"))
        })
        .collect()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// tan(π/8): the bulge of a quarter arc.
fn quarter() -> f64 {
    (core::f64::consts::PI / 8.0).tan()
}

/// A rounded rectangle at `x0`, counterclockwise arcs.
fn rounded(x0: f64) -> ProfileLoop<f64> {
    let (w, h, r, b) = (4.0, 2.0, 0.5, quarter());
    bulge_loop(vec![
        (p(x0 + r, 0.0), 0.0),
        (p(x0 + w - r, 0.0), b),
        (p(x0 + w, r), 0.0),
        (p(x0 + w, h - r), b),
        (p(x0 + w - r, h), 0.0),
        (p(x0 + r, h), b),
        (p(x0, h - r), 0.0),
        (p(x0, r), b),
    ])
}

/// A rectangle at `x0` whose top side holds a concave (clockwise) arc.
fn notched(x0: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (p(x0, 0.0), 0.0),
        (p(x0 + 4.0, 0.0), 0.0),
        (p(x0 + 4.0, 2.0), 0.0),
        (p(x0 + 3.0, 2.0), -0.6),
        (p(x0 + 1.0, 2.0), 0.0),
        (p(x0, 2.0), 0.0),
    ])
}

/// A circle of two semicircles about `(cx, 1)`, authored with bulge `b`
/// (±1).
fn two_arc_circle(cx: f64, r: f64, b: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![(p(cx - r, 1.0), b), (p(cx + r, 1.0), b)])
}

/// A one-segment full turn about `(cx, 1)`.
fn full_turn(cx: f64, r: f64, sweep: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        p(cx + r, 1.0),
        Segment::Arc(Arc2 {
            centre: p(cx, 1.0),
            radius: r,
            sweep,
        }),
    )])
}

fn square(x0: f64) -> ProfileLoop<f64> {
    ProfileLoop::polygon([p(x0, 0.0), p(x0 + 4.0, 0.0), p(x0 + 4.0, 2.0), p(x0, 2.0)])
}

/// The filleted bracket, through the path lattice (a constructed
/// blend), validated by construction.
fn bracket(plane: SketchPlane<f64>) -> ValidatedProfile<f64> {
    let t = Tol::witness();
    let closed = Open
        .at(p(3.0, 0.0))
        .line_to(p(6.0, 0.0), t)
        .unwrap()
        .line_to(p(6.0, 1.0), t)
        .unwrap()
        .toward(-1.0, 0.0, t)
        .unwrap()
        .fillet(0.5, t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .to(p(4.0, 3.0), t)
        .unwrap()
        .line_to(p(3.0, 3.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    ConstructedProfile::new(plane, vec![closed.loop_])
        .validate(t)
        .expect("the bracket validates")
}

/// The corpus on `plane`, every loop in `x ≥ 3` (clear of the y axis).
fn corpus(plane: SketchPlane<f64>) -> Vec<(&'static str, ValidatedProfile<f64>)> {
    let table = |loops: Vec<ProfileLoop<f64>>| {
        Profile::new(plane, loops)
            .validate(Tol::witness())
            .expect("the table validates")
    };
    vec![
        ("rounded", table(vec![rounded(3.0)])),
        ("notched", table(vec![notched(3.0)])),
        ("circle_ccw", table(vec![two_arc_circle(5.0, 1.0, 1.0)])),
        ("circle_cw", table(vec![two_arc_circle(5.0, 1.0, -1.0)])),
        (
            "holed_ccw",
            table(vec![square(3.0), two_arc_circle(5.0, 0.5, 1.0)]),
        ),
        (
            "holed_cw",
            table(vec![square(3.0), two_arc_circle(5.0, 0.5, -1.0)]),
        ),
        ("turn_ccw", table(vec![full_turn(5.0, 1.0, TAU)])),
        ("turn_cw", table(vec![full_turn(5.0, 1.0, -TAU)])),
        (
            "holed_turn_ccw",
            table(vec![square(3.0), full_turn(5.0, 0.5, TAU)]),
        ),
        (
            "holed_turn_cw",
            table(vec![square(3.0), full_turn(5.0, 0.5, -TAU)]),
        ),
        ("bracket", bracket(plane)),
    ]
}

fn bits2(v: Point2<f64>) -> String {
    format!("{:016x},{:016x}", v.x.to_bits(), v.y.to_bits())
}

fn reading_text((c, r, sweep, turn, [rs, re]): ArcReading) -> String {
    format!(
        "A c={} r={:016x} sweep={:016x} turn={turn} radials={},{}|{},{}",
        bits2(c),
        r.to_bits(),
        sweep.to_bits(),
        format_args!("{:016x}", rs.x.to_bits()),
        format_args!("{:016x}", rs.y.to_bits()),
        format_args!("{:016x}", re.x.to_bits()),
        format_args!("{:016x}", re.y.to_bits()),
    )
}

/// Every stored segment of a validated profile, as bits.
fn stored(vp: &ValidatedProfile<f64>) -> String {
    let mut out = String::new();
    for (li, lp) in vp.loops().iter().enumerate() {
        let _ = writeln!(out, "loop {li} {:?}", lp.role());
        for (j, s) in lp.segments().iter().enumerate() {
            let kind = match arc_reading(&s.kind) {
                Some(reading) => reading_text(reading),
                None => "L".to_string(),
            };
            let _ = writeln!(out, " {j} {} -> {} {kind}", bits2(s.start), bits2(s.end));
        }
        for (j, reading) in blend_readings(lp) {
            let _ = writeln!(out, " blend {j} {}", reading_text(reading));
        }
    }
    out
}

#[test]
fn a_validated_arcs_span_turn_and_sweep_say_one_thing() {
    let mut arcs = 0;
    let mut clockwise = 0;
    for (name, vp) in corpus(SketchPlane::xy()) {
        for lp in vp.loops() {
            for s in lp.segments() {
                let SegmentKind::Arc { arc, .. } = s.kind else {
                    continue;
                };
                arcs += 1;
                assert!(arc.span > 0.0, "{name}: span {}", arc.span);
                assert!(arc.span <= TAU, "{name}: span {} past a turn", arc.span);
                assert_eq!(
                    arc.span.to_bits(),
                    arc.sweep().abs().to_bits(),
                    "{name}: the span is the sweep's magnitude"
                );
                let positive = arc.sweep() > 0.0;
                match arc.turn {
                    ArcSweep::Ccw => assert!(positive, "{name}: a ccw arc's sweep"),
                    ArcSweep::Cw => {
                        clockwise += 1;
                        assert!(!positive, "{name}: a cw arc's sweep");
                    }
                }
                assert_eq!(arc.arc().sweep.to_bits(), arc.sweep().to_bits(), "{name}");
                assert_eq!(arc.arc().radius.to_bits(), arc.radius.to_bits(), "{name}");
                let back = arc.reversed();
                assert_eq!(back.span.to_bits(), arc.span.to_bits(), "{name}");
                assert_eq!(
                    back.sweep().to_bits(),
                    (-arc.sweep()).to_bits(),
                    "{name}: a reversal negates the sweep"
                );
            }
        }
    }
    // A blend arc is its segment's arc, turn and radials included.
    let mut blends = 0;
    for (name, vp) in corpus(SketchPlane::xy()) {
        for lp in vp.loops() {
            for (j, reading) in blend_readings(lp) {
                blends += 1;
                let of_segment = arc_reading(&lp.segments()[j].kind);
                assert_eq!(
                    of_segment.map(reading_text),
                    Some(reading_text(reading)),
                    "{name}: blend arc {j} is segment {j}'s arc"
                );
            }
        }
    }
    assert_eq!(blends, 13, "the corpus holds its blend arcs");
    assert_eq!(arcs, 18, "the corpus holds its arcs");
    assert_eq!(clockwise, 8, "and its clockwise ones");
}

fn digest(text: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

#[test]
#[ignore = "evidence-only: dumps for a differential between two trees (run command in the file header)"]
fn the_sweep_doors_dump_for_a_differential() {
    let tol = Tol::witness();
    let out_dir = std::env::var("REVIEW_ARC_TURN_OUT").ok();
    let emit = |name: &str, text: String| {
        println!(
            "DUMP {name} len={} digest={:016x}",
            text.len(),
            digest(&text)
        );
        if let Some(dir) = &out_dir {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(format!("{dir}/{name}.txt"), text).unwrap();
        }
    };
    let axis = RevolveAxis {
        origin: p(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    for (name, vp) in corpus(SketchPlane::xy()) {
        emit(&format!("{name}.stored"), stored(&vp));
        for side in ExtrudeSide::ALL {
            let built = extrude(&vp, Extrusion::Distance { depth: 1.5, side }, tol);
            emit(&format!("{name}.extrude.{side:?}"), format!("{built:#?}"));
        }
        for (tag, rev) in [
            ("full", Revolution::Full),
            ("quarter", Revolution::Partial(FRAC_PI_2)),
            ("back_quarter", Revolution::Partial(-FRAC_PI_2)),
        ] {
            let built = revolve(&vp, axis, rev, tol);
            emit(&format!("{name}.revolve.{tag}"), format!("{built:#?}"));
        }
    }
    // The loft's sub-arc pieces, over sections holding a clockwise arc.
    let at = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    for name in ["rounded", "notched", "holed_cw", "bracket"] {
        let sections: Vec<ValidatedProfile<f64>> = [0.0, 1.0, 2.5]
            .into_iter()
            .map(|z| {
                corpus(at(z))
                    .into_iter()
                    .find(|(n, _)| *n == name)
                    .expect("a corpus name")
                    .1
            })
            .collect();
        for degree in [1, 2] {
            let built = loft_profiles(&sections, degree, tol);
            emit(&format!("{name}.loft.{degree}"), format!("{built:#?}"));
        }
    }
    // The tube: its circle traversals and half turns.
    let frame = RigidMotion::axes_xy(Point3::new(0.0, 0.0, 0.0));
    for (tag, window) in [
        ("full", TubeWindow::Full),
        ("window", TubeWindow::Arc { t0: 0.25, t1: 1.75 }),
    ] {
        let solid = tube_along_arc(frame, 2.0, window, 0.5, tol);
        emit(&format!("tube.{tag}"), format!("{solid:#?}"));
        let hollow = tube_along_arc_hollow(frame, 2.0, window, 0.5, 0.125, tol);
        emit(&format!("tube_hollow.{tag}"), format!("{hollow:#?}"));
    }
}

/// The profile of the symbolic row, through the path lattice (whose
/// lowering registers its arcs' endpoint facts): a rectangle whose
/// right side is a convex (counterclockwise) arc of bulge `c` and whose
/// top holds a concave (clockwise) arc of bulge `0 − b`.
fn boxed_loop<T: profile::ArcCarrierScalar>(
    b: T,
    c: T,
    tol: Tol,
) -> Result<profile::ConstructedLoop<T>, String> {
    let q = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let text = |e: &dyn core::fmt::Debug| format!("{e:?}");
    let closed = Open
        .at(q(3.0, 0.0))
        .line_to(q(7.0, 0.0), tol)
        .map_err(|e| text(&e))?
        .arc_to(
            profile::Bulge {
                p: q(7.0, 2.0),
                b: c,
            },
            tol,
        )
        .map_err(|e| text(&e))?
        .line_to(q(6.0, 2.0), tol)
        .map_err(|e| text(&e))?
        .arc_to(
            profile::Bulge {
                p: q(4.0, 2.0),
                b: T::zero() - b,
            },
            tol,
        )
        .map_err(|e| text(&e))?
        .line_to(q(3.0, 2.0), tol)
        .map_err(|e| text(&e))?
        .line_to(Start, tol)
        .map_err(|e| text(&e))?;
    Ok(closed.loop_)
}

/// [`boxed_loop`] validated at `T` under the structure its nominal
/// `f64` build recorded, as a document's replay over a box is.
fn boxed_profile<T: profile::ArcCarrierScalar>(
    b: T,
    c: T,
    tol: Tol,
) -> Result<ValidatedProfile<T>, String> {
    let nominal = boxed_loop::<f64>(0.6, 0.3, tol)?;
    let (_, structure) = ConstructedProfile::new(SketchPlane::xy(), vec![nominal])
        .validate_recording(tol)
        .map_err(|e| format!("the nominal: {e:?}"))?;
    ConstructedProfile::new(SketchPlane::xy(), vec![boxed_loop(b, c, tol)?])
        .validate_guided(tol, &structure)
        .map_err(|e| format!("validate: {e:?}"))
}

#[test]
#[ignore = "evidence-only: the symbolic tier's counts for a differential between two trees (run command in the file header)"]
fn the_symbolic_tier_counts_for_a_differential() {
    use geom_core::sym::with_session_rules;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules};
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    type Door = (
        &'static str,
        fn(&ValidatedProfile<Sym<Interval>>, Tol) -> String,
    );
    let doors: [Door; 6] = [
        ("validate", |_, _| "validated".to_string()),
        ("extrude.along", |vp, tol| {
            let depth = <Sym<Interval> as geom_core::Real>::from_f64(1.5);
            let side = ExtrudeSide::Along;
            match extrude(vp, Extrusion::Distance { depth, side }, tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("{e:?}"),
            }
        }),
        ("extrude.against", |vp, tol| {
            let depth = <Sym<Interval> as geom_core::Real>::from_f64(1.5);
            let side = ExtrudeSide::Against;
            match extrude(vp, Extrusion::Distance { depth, side }, tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("{e:?}"),
            }
        }),
        ("revolve.full", |vp, tol| {
            let f = <Sym<Interval> as geom_core::Real>::from_f64;
            let axis = RevolveAxis {
                origin: Point2::new(f(0.0), f(0.0)),
                dir: Vec2::new(f(0.0), f(1.0)),
            };
            match revolve(vp, axis, Revolution::Full, tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("{e:?}"),
            }
        }),
        ("revolve.quarter", |vp, tol| {
            let f = <Sym<Interval> as geom_core::Real>::from_f64;
            let axis = RevolveAxis {
                origin: Point2::new(f(0.0), f(0.0)),
                dir: Vec2::new(f(0.0), f(1.0)),
            };
            match revolve(vp, axis, Revolution::Partial(f(FRAC_PI_2)), tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("{e:?}"),
            }
        }),
        ("revolve.back_quarter", |vp, tol| {
            let f = <Sym<Interval> as geom_core::Real>::from_f64;
            let axis = RevolveAxis {
                origin: Point2::new(f(0.0), f(0.0)),
                dir: Vec2::new(f(0.0), f(1.0)),
            };
            match revolve(vp, axis, Revolution::Partial(f(-FRAC_PI_2)), tol) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("{e:?}"),
            }
        }),
    ];
    // The box's half-widths, `REVIEW_ARC_TURN_HALF_WIDTHS` (comma
    // separated) or a point, a leaf-sized box and a wider one.
    let widths: Vec<f64> = std::env::var("REVIEW_ARC_TURN_HALF_WIDTHS")
        .ok()
        .map_or_else(
            || vec![0.0, 1e-9, 1e-4],
            |s| s.split(',').map(|w| w.parse().unwrap()).collect(),
        );
    for w in widths {
        let box_name = format!("±{w:e}");
        let ((blo, bhi), (clo, chi)) = ((0.6 - w, 0.6 + w), (0.3 - w, 0.3 + w));
        for (name, door) in doors {
            let (outcome, counts) = with_session_rules(budget, SymRules::shipped(), || {
                let b = Sym::<Interval>::param(
                    ParamSymbol::new(test_utils::symbol_id("b")),
                    Interval::from_bounds(blo, bhi),
                );
                let c = Sym::<Interval>::param(
                    ParamSymbol::new(test_utils::symbol_id("c")),
                    Interval::from_bounds(clo, chi),
                );
                match boxed_profile(b, c, tol) {
                    Ok(vp) => door(&vp, tol),
                    Err(e) => e,
                }
            });
            let outcome: String = outcome.chars().take(160).collect();
            println!("SYM {box_name} {name}: {counts:?} -> {outcome}");
        }
    }
}
