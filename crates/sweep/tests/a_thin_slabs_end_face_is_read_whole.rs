//! **A thin slab's end face is read whole.** The body pin of
//! `present_plane`'s whole-face reading: the tight rim's slab
//! (`review_fillet_h6_r1_probes`), the rectangle `2 × f·Kε` extruded by
//! `(ε, 0, h·Kε)`. Its two end faces are `f·Kε × h·Kε` parallelograms.
//! Every cell about one holds all four of its edges at every depth (no
//! edge of a face no wider than the band is cleared from a cell's reach),
//! so no presentation of one, two or three edges reads it. Asked against
//! the cap it shares an edge with, the embedding question then halves the
//! pair until the pair budget runs out (`Pairs FaceKey(1v1)/FaceKey(6v1)`
//! as built). Read whole, the slab is embedded at the witness's own `f`
//! and `h = 1`, where the caps stand exactly `Kε` apart, and off that
//! edge.
//!
//! Every slab is extruded as built, turned about a generic axis, a
//! hundred units out and at non-dyadic coordinates (its sketch plane and
//! its extrusion vector so placed), and the as-built slab mirrored across
//! a generic plane, at `f64` and at `Interval`. Off the edge (`h = 1.01`,
//! `1.1`) every placement at `f64` is embedded. On it, the caps `1v1` and
//! `2v1` stand exactly `Kε` apart and share nothing: as built and at
//! non-dyadic coordinates they are decided; turned, mirrored or a hundred
//! units out the rounding puts their least distance in the band and the
//! pair refuses typed (`BracketBudget`, `BandGap`), or, at `f = 1.002` a
//! hundred units out, spends the pair budget (`Pairs 1v1/2v1`, the caps,
//! not an end face). Which of these an on-edge placement reads moves with
//! the `ε` row (at `1e-12` the turned slab refuses at the `f64` extrude
//! door, `extrusion_obliquity`), so only the default row pins them; every
//! row pins the as-built slab embedded and no refusal naming an end face. At `Interval` the extrude door refuses every slab:
//! the shear `ε` against the band's zero (`extrusion_obliquity`), or,
//! turned, the height `Kε` against its escalation
//! (`extrusion_normal_component`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, FinishedBody as _, Reflection};

/// The pair budget the embedding question is asked at: the cavity door's
/// and the document door's (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
const MAX_CELL_PAIRS: usize = 65_536;

/// The slabs: `(f, h)`, the end face's width and the slab's height in
/// `Kε`. The witness's three widths at `h = 1`, and off that edge.
const SLABS: [(f64, f64); 5] = [
    (1.002, 1.0),
    (1.1, 1.0),
    (1.5, 1.0),
    (1.002, 1.01),
    (1.5, 1.1),
];

/// Each slab's verdict at the default `ε`, as measured on the gate
/// (whose extrude door asks the embedding question as it finishes, and
/// refuses there with the same refusal). Only the as-built rows are pinned
/// at every `ε` row; the others move with the rounding (see
/// [`a_verdict_the_slab_may_read`]).
const VERDICTS: [&str; 50] = [
    "(1.002, 1.0) as built, at f64: Embedded",
    "(1.002, 1.0) turned about a generic axis, at f64: BracketBudget 1v1/2v1",
    "(1.002, 1.0) a hundred units out, at f64: Pairs 1v1/2v1",
    "(1.002, 1.0) at non-dyadic coordinates, at f64: Embedded",
    "(1.002, 1.0) mirrored across a generic plane, at f64: BracketBudget 1v1/2v1",
    "(1.1, 1.0) as built, at f64: Embedded",
    "(1.1, 1.0) turned about a generic axis, at f64: BracketBudget 1v1/2v1",
    "(1.1, 1.0) a hundred units out, at f64: BandGap 1v1/2v1",
    "(1.1, 1.0) at non-dyadic coordinates, at f64: Embedded",
    "(1.1, 1.0) mirrored across a generic plane, at f64: BracketBudget 1v1/2v1",
    "(1.5, 1.0) as built, at f64: Embedded",
    "(1.5, 1.0) turned about a generic axis, at f64: BracketBudget 1v1/2v1",
    "(1.5, 1.0) a hundred units out, at f64: BandGap 1v1/2v1",
    "(1.5, 1.0) at non-dyadic coordinates, at f64: Embedded",
    "(1.5, 1.0) mirrored across a generic plane, at f64: BracketBudget 1v1/2v1",
    "(1.002, 1.01) as built, at f64: Embedded",
    "(1.002, 1.01) turned about a generic axis, at f64: Embedded",
    "(1.002, 1.01) a hundred units out, at f64: Embedded",
    "(1.002, 1.01) at non-dyadic coordinates, at f64: Embedded",
    "(1.002, 1.01) mirrored across a generic plane, at f64: Embedded",
    "(1.5, 1.1) as built, at f64: Embedded",
    "(1.5, 1.1) turned about a generic axis, at f64: Embedded",
    "(1.5, 1.1) a hundred units out, at f64: Embedded",
    "(1.5, 1.1) at non-dyadic coordinates, at f64: Embedded",
    "(1.5, 1.1) mirrored across a generic plane, at f64: Embedded",
    "(1.002, 1.0) as built, at Interval: extrusion_obliquity",
    "(1.002, 1.0) turned about a generic axis, at Interval: extrusion_normal_component",
    "(1.002, 1.0) a hundred units out, at Interval: extrusion_obliquity",
    "(1.002, 1.0) at non-dyadic coordinates, at Interval: extrusion_obliquity",
    "(1.002, 1.0) mirrored across a generic plane, at Interval: extrusion_obliquity",
    "(1.1, 1.0) as built, at Interval: extrusion_obliquity",
    "(1.1, 1.0) turned about a generic axis, at Interval: extrusion_normal_component",
    "(1.1, 1.0) a hundred units out, at Interval: extrusion_obliquity",
    "(1.1, 1.0) at non-dyadic coordinates, at Interval: extrusion_obliquity",
    "(1.1, 1.0) mirrored across a generic plane, at Interval: extrusion_obliquity",
    "(1.5, 1.0) as built, at Interval: extrusion_obliquity",
    "(1.5, 1.0) turned about a generic axis, at Interval: extrusion_normal_component",
    "(1.5, 1.0) a hundred units out, at Interval: extrusion_obliquity",
    "(1.5, 1.0) at non-dyadic coordinates, at Interval: extrusion_obliquity",
    "(1.5, 1.0) mirrored across a generic plane, at Interval: extrusion_obliquity",
    "(1.002, 1.01) as built, at Interval: extrusion_obliquity",
    "(1.002, 1.01) turned about a generic axis, at Interval: extrusion_obliquity",
    "(1.002, 1.01) a hundred units out, at Interval: extrusion_obliquity",
    "(1.002, 1.01) at non-dyadic coordinates, at Interval: extrusion_obliquity",
    "(1.002, 1.01) mirrored across a generic plane, at Interval: extrusion_obliquity",
    "(1.5, 1.1) as built, at Interval: extrusion_obliquity",
    "(1.5, 1.1) turned about a generic axis, at Interval: extrusion_obliquity",
    "(1.5, 1.1) a hundred units out, at Interval: extrusion_obliquity",
    "(1.5, 1.1) at non-dyadic coordinates, at Interval: extrusion_obliquity",
    "(1.5, 1.1) mirrored across a generic plane, at Interval: extrusion_obliquity",
];

/// A refusal as a word: its kind and the faces it names, read off its
/// debug form, so a refusal at the extrude door (where the door's finish
/// asks the embedding question) and one the question gives words alike.
fn refusal_word(debug: &str) -> String {
    let kind = [
        "BracketBudget",
        "BandGap",
        "Pairs",
        "Depth",
        "Uncertified",
        "Crosses",
        "extrusion_obliquity",
    ]
    .into_iter()
    .find(|k| debug.contains(k))
    .map(str::to_owned)
    .or_else(|| {
        let (_, rest) = debug.split_once("predicate: Some(\"")?;
        rest.split_once('"').map(|(name, _)| name.to_owned())
    })
    .unwrap_or_else(|| debug.split([' ', '{', '(']).next().unwrap_or("").to_owned());
    let face = |at: &str| {
        debug.split_once(at).and_then(|(_, rest)| {
            rest.split_once(')')
                .map(|(key, _)| key.trim_start_matches("FaceKey(").to_owned())
        })
    };
    match (face("a: FaceKey("), face("b: FaceKey(")) {
        (Some(a), Some(b)) => format!("{kind} {a}/{b}"),
        _ => kind.to_owned(),
    }
}

/// A verdict as a word.
fn word(verdict: &Embedding) -> String {
    match verdict {
        Embedding::Embedded => "Embedded".to_owned(),
        other => refusal_word(&format!("{other:?}")),
    }
}

/// Each slab in each placement, and mirrored, its verdict, at `$t`, an
/// `f64` read into `$t` by `$c`.
macro_rules! verdicts {
    ($t:ty, $scalar:expr, $c:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: MAX_CELL_PAIRS,
        };
        let c = $c;
        let ask = |body: Result<AtRestBody<$t>, String>| match body {
            Ok(body) => {
                let faces = body.faces().map(|(k, _)| k).collect();
                word(&embedded(&body.geometric(), faces, band, budgets).verdict)
            }
            Err(door) => door,
        };
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let p3 = |x: f64, y: f64, z: f64| Point3::new(c(x), c(y), c(z));
        let unit = |x: f64, y: f64, z: f64| {
            UnitVec3::new(v3(x, y, z), "a slab's placement", band).expect("an axis")
        };
        let placements: [(&str, RigidMotion<$t>); 4] = [
            ("as built", RigidMotion::identity()),
            (
                "turned about a generic axis",
                RigidMotion::rotation(unit(1.0, 2.0, 3.0), c(0.7)).expect("a turn"),
            ),
            (
                "a hundred units out",
                RigidMotion::translation(v3(100.0, -100.0, 100.0)).expect("a shift"),
            ),
            (
                "at non-dyadic coordinates",
                RigidMotion::translation(v3(1.0 / 3.0, 0.13, -0.7)).expect("a shift"),
            ),
        ];
        let (eps, k) = (tol.eps(), tol.k());
        let slab = |(f, h): (f64, f64), frame: RigidMotion<$t>| -> Result<AtRestBody<$t>, String> {
            let w = f * k * eps;
            let profile = Profile::new(
                SketchPlane::from_frame(frame),
                vec![ProfileLoop::polygon([
                    Point2::new(c(0.0), c(0.0)),
                    Point2::new(c(2.0), c(0.0)),
                    Point2::new(c(2.0), c(w)),
                    Point2::new(c(0.0), c(w)),
                ])],
            )
            .validate(tol)
            .expect("the rectangle validates");
            let along = frame.transform_vec(v3(eps, 0.0, h * k * eps));
            let built = extrude(&profile, Extrusion::Vector(along), tol)
                .map_err(|e| refusal_word(&format!("{e:?}")))?;
            Ok(topo::test_support::finished("the slab", built.body, tol))
        };
        let mut out = Vec::new();
        for fh in SLABS {
            for (how, frame) in placements {
                out.push(format!(
                    "{fh:?} {how}, at {}: {}",
                    $scalar,
                    ask(slab(fh, frame))
                ));
            }
            let reflection =
                Reflection::across(p3(0.1, -0.2, 0.3), v3(1.0, 2.0, 3.0), tol).expect("a mirror");
            let mirrored = slab(fh, RigidMotion::identity()).map(|built| {
                built
                    .mirrored(&reflection, tol)
                    .expect("a mirror keeps it finished")
            });
            out.push(format!(
                "{fh:?} mirrored across a generic plane, at {}: {}",
                $scalar,
                ask(mirrored)
            ));
        }
        out
    }};
}

/// A verdict the slab may read in any placement at any `ε` row: embedded,
/// refused at the extrude door (`extrusion_*`: the turned slab at `f64` at
/// `ε = 1e-12`, every slab at `Interval`), or, on the edge (`h = 1`, where
/// the caps stand exactly `Kε` apart and share nothing), a refusal of the
/// caps `1v1` and `2v1` alone. Never a refusal naming an end face, and
/// never one off the edge. Turned, mirrored, a hundred units out or at
/// non-dyadic coordinates the rounding moves the on-edge caps' verdict
/// between these with the `ε` row and the runner (hosted, PR 9513: a
/// hundred units out reads `Embedded` at `1e-6` and `Pairs`/`BandGap` at
/// the default; at non-dyadic coordinates the other way about).
fn a_verdict_the_slab_may_read(row: &str) -> bool {
    let (slab, verdict) = row.split_once(": ").expect("a row reads `slab: verdict`");
    let on_edge = slab.starts_with("(1.002, 1.0)")
        || slab.starts_with("(1.1, 1.0)")
        || slab.starts_with("(1.5, 1.0)");
    verdict == "Embedded"
        || verdict.starts_with("extrusion_")
        || (on_edge && verdict.ends_with(" 1v1/2v1") && !verdict.starts_with("Crosses"))
}

/// The default `ε` row's tolerance, at which [`VERDICTS`] was measured.
fn at_the_default_eps() -> bool {
    Tol::witness().eps() == geom_core::tolerance::DEFAULT_EPS
}

/// **A thin slab whose end faces are no wider than the band reads them
/// whole**: each slab's verdict in each placement and mirrored, at `f64`
/// and at `Interval`. At every `ε` row the as-built slab at `f64` is
/// embedded and every other verdict is one [`a_verdict_the_slab_may_read`]
/// admits; at the default row every verdict is the measured one. Red where
/// a cell holding a convex face whole is read by no presentation (the
/// as-built slab then spends the pair budget on the top cap against an end
/// face, `Pairs 1v1/6v1`, and `(1.002, 1.01)` on an end against a long
/// wall, `Pairs 4v1/5v1`).
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose() {
    let mut got = verdicts!(f64, "f64", |x: f64| x);
    got.extend(verdicts!(
        Interval,
        "Interval",
        |x: f64| Interval::from_f64(x)
    ));
    let as_built: Vec<&String> = got
        .iter()
        .filter(|row| row.contains(" as built, at f64: "))
        .collect();
    assert_eq!(as_built.len(), SLABS.len(), "each slab as built");
    for row in &as_built {
        assert!(
            row.ends_with(": Embedded"),
            "the as-built slab reads whole: {row}"
        );
    }
    let refused: Vec<&String> = got
        .iter()
        .filter(|row| !a_verdict_the_slab_may_read(row))
        .collect();
    assert!(
        refused.is_empty(),
        "verdicts the slab may not read: {refused:#?}"
    );
    if at_the_default_eps() {
        assert_eq!(got, VERDICTS, "each slab's verdict at the default eps");
    }
}

/// REVIEW PROBE (measurement only, not for merge): the slab as built at
/// `f64` over a grid of end-face widths and heights in `K eps`, past
/// twice the band on either or both.
#[test]
fn review_probe_widths_past_twice_the_band() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: MAX_CELL_PAIRS,
    };
    let (eps, k) = (tol.eps(), tol.k());
    let mut rows = Vec::new();
    for f in [1.002, 1.05, 1.2, 1.4, 1.6, 1.8, 1.95, 2.0, 2.05, 2.2, 2.6] {
        for h in [
            1.01, 1.05, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.95, 2.0, 2.05, 2.2, 2.6,
        ] {
            let w = f * k * eps;
            let profile = Profile::new(
                SketchPlane::from_frame(RigidMotion::<f64>::identity()),
                vec![ProfileLoop::polygon([
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, w),
                    Point2::new(0.0, w),
                ])],
            )
            .validate(tol)
            .expect("the rectangle validates");
            let along = Vec3::new(eps, 0.0, h * k * eps);
            let started = std::time::Instant::now();
            let verdict = match extrude(&profile, Extrusion::Vector(along), tol) {
                Ok(built) => {
                    let body: AtRestBody<f64> =
                        topo::test_support::finished("the slab", built.body, tol);
                    let faces = body.faces().map(|(k, _)| k).collect();
                    word(&embedded(&body.geometric(), faces, band, budgets).verdict)
                }
                Err(e) => refusal_word(&format!("{e:?}")),
            };
            rows.push(format!(
                "f {f} h {h}: {verdict} ({} ms)",
                started.elapsed().as_millis()
            ));
        }
    }
    let refused: Vec<&String> = rows.iter().filter(|r| !r.contains(": Embedded")).collect();
    println!("[probe] {rows:#?}");
    assert!(
        refused.is_empty(),
        "[probe] not embedded: {refused:#?}\nall: {rows:#?}"
    );
}
