//! **The far placement at the three `Sym` lanes** — the first of the
//! two mechanisms that put a theorem and a definite numeric sign in
//! contradiction: an ordinary body placed far from the origin, where
//! the point channel's rounding exceeds the band while the form's
//! cancellation is exact.
//!
//! Three bodies, each on a sketch plane at `(d, d, d)`: a stadium (two
//! lines, two semicircles) extruded, the M10-9 washer —
//! `sweep::revolve_washer`'s parametric annulus — revolved, and a
//! triangle extruded. The triangle and the placement `d = 3.7e7` are
//! adopted from R2's review probe. Every placement off the origin is past
//! the session box, and the box refuses each far body at its first
//! edge's certification, at every lane, before the mechanism is reached
//! ([`TABLE`]).
//!
//! Driven at `Sym<f64>`, `Sym<Probe>` and `Sym<Interval>` inside a
//! session, with the contradiction instrument (`geom_core::sym::contradiction`)
//! reading the session's definite decisions after the build, and at bare
//! `f64` so the same doors are exercised where a shipped run exercises
//! them.
//!
//! **The table is [`TABLE`] and lives there once.** Every claim this
//! file makes about which (ε, `d`) point refuses what is read out of
//! it, so there is no second copy in prose to go stale: what the rows
//! assert is exactly what it says, per lane, per body, completely — a
//! `built` in a cell is as much an assertion as a check name is.
//!
//! One process per ε row: `CAD_TOLERANCE_EPS` is read at runtime, and
//! the rounding that trips this mechanism is measured against the
//! run's band.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::linalg::RigidMotion;
use geom_core::sym::contradiction::{self, Report};
use geom_core::sym::revalue::record;
use geom_core::sym::with_session_rules;
use geom_core::{Decide, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, SymRules, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::{Extrusion, Revolution, RevolveAxis};

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

/// A stadium — two lines and two semicircles — on the sketch plane at
/// `(d, d, d)`, extruded by one unit along the plane normal: four
/// arc-arm registrants per lamina rim (two arcs × {bottom, top} ×
/// {rim, span}) plus the side walls'.
fn stadium_extrude<T: Decide + topo::AtRestPolicy>(d: T, r: T) -> Result<usize, String> {
    let lit = |v: f64| T::from_f64(v);
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(d, d, d)));
    let lp = bulge_loop(vec![
        (Point2::new(lit(-1.0), lit(0.0) - r), lit(0.0)),
        (Point2::new(lit(1.0), lit(0.0) - r), lit(0.5)),
        (Point2::new(lit(1.0), r), lit(0.0)),
        (Point2::new(lit(-1.0), r), lit(0.5)),
    ]);
    let vp = Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .map_err(|e| format!("validate: {e:?}"))?;
    sweep::extrude(
        &vp,
        Extrusion::Distance {
            depth: lit(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .map(|e| e.body.faces().count())
    .map_err(|e| format!("extrude: {e:?}"))
}

/// **The M10-9 washer** — `sweep::revolve_washer`'s parametric
/// annulus, inner radius `r` — on a sketch plane at `(d, d, d)`,
/// revolved a full turn about the sketch's y axis: every vertex is a
/// latitude carrier, aimed along the revolve's seam direction.
fn washer_revolve<T: Decide + topo::AtRestPolicy>(d: T, r: T) -> Result<usize, String> {
    let lit = |v: f64| T::from_f64(v);
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(d, d, d)));
    let lp = ProfileLoop::polygon([
        Point2::new(r, lit(0.0)),
        Point2::new(lit(2.0), lit(0.0)),
        Point2::new(lit(2.0), lit(1.0)),
        Point2::new(r, lit(1.0)),
    ]);
    let vp = Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .map_err(|e| format!("validate: {e:?}"))?;
    sweep::revolve(
        &vp,
        RevolveAxis {
            origin: Point2::new(lit(0.0), lit(0.0)),
            dir: Vec2::new(lit(0.0), lit(1.0)),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .map(|r| r.body.faces().count())
    .map_err(|e| format!("revolve: {e:?}"))
}

/// **R2's triangle**, adopted from that review's own e2e probe: three
/// straight edges and no arc, so it carries no arc registrant at all —
/// which is why its column moves independently of the other two.
fn triangle_extrude<T: Decide + topo::AtRestPolicy>(d: T, _r: T) -> Result<usize, String> {
    let lit = |v: f64| T::from_f64(v);
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(d, d, d)));
    let lp = ProfileLoop::polygon([
        Point2::new(lit(0.0), lit(0.0)),
        Point2::new(lit(1.0), lit(0.0)),
        Point2::new(lit(0.3), lit(0.9)),
    ]);
    let vp = Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .map_err(|e| format!("validate: {e:?}"))?;
    sweep::extrude(
        &vp,
        Extrusion::Distance {
            depth: lit(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .map(|e| e.body.faces().count())
    .map_err(|e| format!("extrude: {e:?}"))
}

/// The three bodies, in the order [`TABLE`]'s cells list them.
const BODIES: [&str; 3] = ["stadium", "washer", "triangle"];

/// What one lane did with the three bodies at one (ε, `d`) point:
/// `built`, or the certification CHECK that refused, exactly as
/// [`outcome`] names it.
struct Lane {
    bodies: [&'static str; 3],
    /// The contradictions the instrument reports over the session that
    /// built all three, every event counted (`Rounded` at the point
    /// lanes, `Enclosure` or `Registration` at either). Not read for
    /// the bare lift, which has no session.
    disputes: u64,
}

/// One (ε, `d`) point at all four lanes.
struct Cell {
    bare: Lane,
    inexact: Lane,
    exact: Lane,
}

const fn lane(bodies: [&'static str; 3], disputes: u64) -> Lane {
    Lane { bodies, disputes }
}

/// The ε row this run is on, as the index into [`TABLE`]; any other ε
/// has no measured row and fails loud rather than reading a
/// neighbour's (the idiom is `m10_10_pins_interval`'s `eps_row`).
fn eps_row(eps: f64) -> usize {
    [1.0e-6, 1.0e-9, test_utils::least_eps()]
        .iter()
        .position(|&e| (eps / e - 1.0).abs() < 1.0e-3)
        .unwrap_or_else(|| panic!("no measured row at eps = {eps:e}: measure one and add it"))
}

/// The placements, in the order [`TABLE`]'s rows list them: the origin
/// as the control, R2's `3.7e7` between the two the item names, and
/// those two.
const PLACEMENTS: [f64; 4] = [0.0, 1.0e6, 3.7e7, 1.0e9];

/// **THE MEASURED TABLE**, `[eps_row][placement]`, and the only copy of
/// it in this file.
///
/// **Every placement here but the origin is past the session box** (D4
/// ¶4 bounds each coordinate: `(d, d, d)` has every coordinate `d`, past
/// 1 km from `d = 1e6`). Each body's first edge's certification asks the
/// box of the edge before any residual is read on it, at every scalar, so
/// at every lane and every ε each far body refuses there, by the box,
/// and no theorem is disputed: the mechanism this file measures (the
/// point channel's rounding past the band on a form the tier proves
/// zero) is not reached through a door. The cells it once measured past
/// the box (the bare lift's `SurfaceResidual` and `MappedSource`, the
/// `Sym<f64>` lane's rescue at `(1e-9, 3.7e7)`, the four disputing
/// cells, the certified lane's `EndpointStart`) are each a body past the
/// box, and each now reads the box's refusal. The origin builds at every
/// lane.
/// The far cells' three bodies, each refused by the session box.
const BOXED: [&str; 3] = [
    "OutsideSessionBox",
    "OutsideSessionBox",
    "OutsideSessionBox",
];

#[rustfmt::skip]
const TABLE: [[Cell; 4]; 3] = [
    // ε = 1e-6.
    [
        Cell { bare: lane(["built", "built", "built"], 0), inexact: lane(["built", "built", "built"], 0), exact: lane(["built", "built", "built"], 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
    ],
    // ε = 1e-9 (the shipped default).
    [
        Cell { bare: lane(["built", "built", "built"], 0), inexact: lane(["built", "built", "built"], 0), exact: lane(["built", "built", "built"], 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
    ],
    // ε = 1e-12.
    [
        Cell { bare: lane(["built", "built", "built"], 0), inexact: lane(["built", "built", "built"], 0), exact: lane(["built", "built", "built"], 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
        Cell { bare: lane(BOXED, 0), inexact: lane(BOXED, 0), exact: lane(BOXED, 0) },
    ],
];

fn cell(d: f64) -> &'static Cell {
    let placement = PLACEMENTS
        .iter()
        .position(|&p| p == d)
        .expect("every placement this file drives has a row in TABLE");
    &TABLE[eps_row(Tol::witness().eps())][placement]
}

/// `built`, or the certification CHECK a refusal named — or, for a
/// rung-3 limb refusal, which names no check, its variant and limb
/// (`Rung3Escalated(HullValue)`) — the one thing about an outcome this
/// file pins, because the sample index and the enclosure's digits in
/// the rest of the message are a document's arithmetic and not its
/// verdict.
fn outcome(r: &Result<usize, String>) -> String {
    let word = |t: &str| {
        t.split(|c: char| !c.is_alphanumeric())
            .next()
            .map(str::to_owned)
    };
    let rung3 = |e: &str| {
        let rest = e.split("AnalyticRung3(").nth(1)?;
        let variant = word(rest)?;
        Some(match rest.split("limb: ").nth(1).and_then(word) {
            Some(limb) => format!("Rung3{variant}({limb})"),
            None => format!("Rung3{variant}"),
        })
    };
    match r {
        Ok(_) => "built".to_owned(),
        Err(e) if e.contains("OutsideSessionBox") => "OutsideSessionBox".to_owned(),
        Err(e) => e
            .split("check: ")
            .nth(1)
            .and_then(word)
            .or_else(|| rung3(e))
            .unwrap_or_else(|| "refused".to_owned()),
    }
}

fn build_all<T>(d: Sym<T>, r: Sym<T>) -> [Result<usize, String>; 3]
where
    T: Real + Decide,
    Sym<T>: topo::AtRestPolicy,
{
    [
        stadium_extrude(d, r * Sym::from_f64(0.5)),
        washer_revolve(d, r),
        triangle_extrude(d, r),
    ]
}

struct Built {
    outcomes: [Result<usize, String>; 3],
    report: Report,
}

impl Built {
    /// Every contradiction the instrument reports over the session, after
    /// asserting that it asked: definite decisions it could read, none on
    /// a node the session does not hold.
    fn disputes(&self, name: &str, d: f64) -> u64 {
        assert!(
            self.report.checked > 0 && self.report.absent == 0,
            "[{name}] d={d:e}: the instrument must have asked something it could read: {:?}",
            self.report
        );
        self.report.contradictions.len() as u64
    }
}

/// One placement's three bodies at one `Sym` lane, ON ITS OWN THREAD.
/// A panic inside `with_session_rules` leaves that thread's session
/// installed and the next placement would refuse to nest, so the
/// thread is what makes the next case runnable — and since SYM-11 it
/// is what catches a REGRESSION rather than a design
/// ([`test_utils::own_thread`], which keeps the panic's own message).
fn drive_on_a_thread<T>(d: f64, lift: fn(f64) -> (Sym<T>, Sym<T>)) -> Result<Built, String>
where
    T: Real + Decide + topo::AtRestPolicy + Send + 'static,
    Sym<T>: topo::AtRestPolicy,
{
    test_utils::own_thread::caught(move || {
        let ((outcomes, report), counts) =
            with_session_rules(budget(), SymRules::shipped(), || {
                let (outcomes, decisions) = record(|| {
                    let (dd, rr) = lift(d);
                    build_all(dd, rr)
                });
                let report = contradiction::check(&decisions).expect("inside the session");
                (outcomes, report)
            });
        println!("   d={d:e}: {counts:?} | {report:?}");
        Built { outcomes, report }
    })
}

/// Asserts one lane's three outcomes and its dispute count against the
/// cell, printing the measured row either way.
fn assert_lane(name: &str, d: f64, want: &Lane, got: &[Result<usize, String>; 3], disputes: u64) {
    let eps = Tol::witness().eps();
    let at_origin = [
        stadium_extrude::<f64>(0.0, 0.5),
        washer_revolve::<f64>(0.0, 1.0),
        triangle_extrude::<f64>(0.0, 1.0),
    ];
    for (((body, expected), r), origin) in BODIES.iter().zip(want.bodies).zip(got).zip(&at_origin) {
        let measured = outcome(r);
        println!("   [{name}] eps={eps:e} d={d:e} {body}: {measured}");
        // A cell that builds builds the body: the face census of the
        // bare lift at the origin, not merely an `Ok`.
        if let (Ok(faces), Ok(want_faces)) = (r, origin) {
            assert_eq!(
                faces, want_faces,
                "[{name}] eps={eps:e} d={d:e}: the {body} built with {faces} faces where the \
                 origin's bare lift builds {want_faces}"
            );
        }
        assert_eq!(
            measured, expected,
            "[{name}] eps={eps:e} d={d:e}: the {body} answered `{measured}` where TABLE says \
             `{expected}`. A cell that moved is this document's verdict moving, which is a \
             finding and not a number to refresh: {r:?}"
        );
    }
    println!("   [{name}] eps={eps:e} d={d:e} disputes: {disputes}");
    assert_eq!(
        disputes, want.disputes,
        "[{name}] eps={eps:e} d={d:e}: {disputes} theorem(s) disputed where TABLE says {}. \
         The count is the point channel's rounding exceeding the band on a form the \
         tier proves zero, so a count that moved means the rounding, the band or the fold \
         did",
        want.disputes
    );
}

/// **The bare lifts**, which is where a shipped run exercises these
/// doors: no session, nothing counted, and the column that says what
/// the placement costs downstream anyway. Its refusals are TYPED at
/// exactly the points [`TABLE`] names and it builds everywhere else.
#[test]
fn sym11_the_bare_lifts_answer_typed_at_every_placement() {
    for d in PLACEMENTS {
        let outs = [
            stadium_extrude::<f64>(d, 0.5),
            washer_revolve::<f64>(d, 1.0),
            triangle_extrude::<f64>(d, 1.0),
        ];
        assert_lane("f64", d, &cell(d).bare, &outs, 0);
    }
}

/// `Sym<f64>` — the inexact witness in a session. Where [`TABLE`]
/// expects no dispute the documents BUILD (or refuse for a reason of
/// their own), and where it expects one the numeric answer is what
/// comes back: before SYM-11 the four disputing cells aborted here and
/// this row had to be `#[ignore]`d. Every placement off the origin now
/// stands past the session box and refuses there, at its first edge's
/// certification, with no dispute counted (`BOXED`); the mechanism's
/// loss is `work/sym/the-far-placement-mechanism-is-reached-only-past-the-session-box.md`.
#[test]
fn sym11_the_far_placement_answers_its_table_at_sym_f64() {
    for d in PLACEMENTS {
        let built = drive_on_a_thread::<f64>(d, |d| {
            (
                Sym::param(ParamSymbol::new(test_utils::symbol_id("d")), d),
                Sym::param(ParamSymbol::new(test_utils::symbol_id("r")), 1.0),
            )
        })
        .unwrap_or_else(|m| panic!("[Sym<f64>] d={d:e}: the build panicked: {m}"));
        assert_lane(
            "Sym<f64>",
            d,
            &cell(d).inexact,
            &built.outcomes,
            built.disputes("Sym<f64>", d),
        );
    }
}

/// `Sym<Probe>` — the recording scalar, whose value channel IS an
/// `f64`, so the same rounding reaches the same door and the table's
/// inexact column is its column too.
#[cfg(feature = "probe")]
#[test]
fn sym11_the_far_placement_answers_its_table_at_sym_probe() {
    use geom_core::Probe;
    for d in PLACEMENTS {
        let built = drive_on_a_thread::<Probe>(d, |d| {
            (
                Sym::param(
                    ParamSymbol::new(test_utils::symbol_id("d")),
                    <Probe as Real>::from_f64(d),
                ),
                Sym::param(
                    ParamSymbol::new(test_utils::symbol_id("r")),
                    <Probe as Real>::from_f64(1.0),
                ),
            )
        })
        .unwrap_or_else(|m| panic!("[Sym<Probe>] d={d:e}: the build panicked: {m}"));
        assert_lane(
            "Sym<Probe>",
            d,
            &cell(d).inexact,
            &built.outcomes,
            built.disputes("Sym<Probe>", d),
        );
    }
}

/// `Sym<Interval>` — the EXACT witness, and the lane the driver
/// replays in: a definite non-zero sign here is a certified proof, so a
/// theorem it contradicts is a soundness defect in one of the two
/// channels, and the instrument finds none in any cell.
#[test]
fn sym11_the_far_placement_never_contradicts_at_sym_interval() {
    use geom_core::Interval;
    for d in PLACEMENTS {
        let built = drive_on_a_thread::<Interval>(d, |d| {
            let eps = Tol::witness().eps();
            (
                Sym::param(
                    ParamSymbol::new(test_utils::symbol_id("d")),
                    Interval::from_bounds(d - eps / 64.0, d + eps / 64.0),
                ),
                Sym::param(
                    ParamSymbol::new(test_utils::symbol_id("r")),
                    Interval::from_bounds(1.0 - eps / 64.0, 1.0 + eps / 64.0),
                ),
            )
        })
        .unwrap_or_else(|m| {
            panic!(
                "d={d:e}: the build panicked at the EXACT witness — a symbolic zero whose \
                 certified enclosure excludes 0 is a soundness defect in a channel: {m}"
            )
        });
        assert_lane(
            "Sym<Interval>",
            d,
            &cell(d).exact,
            &built.outcomes,
            built.disputes("Sym<Interval>", d),
        );
    }
}
