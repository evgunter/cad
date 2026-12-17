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
//! a generic plane, at `f64` and at `Interval`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};
use topo::clearance::{
    Budgets, CellBudget, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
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

/// A verdict as a word.
fn word(verdict: Embedding) -> String {
    match verdict {
        Embedding::Embedded => "Embedded".to_owned(),
        Embedding::Refused(EngineRefusal::Budget { stop, a, b }) => {
            let stop = match stop {
                CellBudget::Depth { .. } => "Depth",
                CellBudget::Pairs { .. } => "Pairs",
                _ => "Budget",
            };
            format!("{stop} {a:?}/{b:?}")
        }
        other => format!("{other:?}"),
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
        let ask = |body: &AtRestBody<$t>| {
            let faces = body.faces().map(|(k, _)| k).collect();
            word(embedded(&body.geometric(), faces, band, budgets).verdict)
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
        let slab = |(f, h): (f64, f64), frame: RigidMotion<$t>| -> AtRestBody<$t> {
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
                .unwrap_or_else(|e| panic!("({f}, {h}): the rectangle extrudes, refused: {e:?}"));
            topo::test_support::finished("the slab", built.body, tol)
        };
        let mut out = Vec::new();
        for fh in SLABS {
            for (how, frame) in placements {
                let body = slab(fh, frame);
                out.push(format!("{fh:?} {how}, at {}: {}", $scalar, ask(&body)));
            }
            let reflection =
                Reflection::across(p3(0.1, -0.2, 0.3), v3(1.0, 2.0, 3.0), tol).expect("a mirror");
            let mirrored = slab(fh, RigidMotion::identity())
                .mirrored(&reflection, tol)
                .expect("a mirror keeps it finished");
            out.push(format!(
                "{fh:?} mirrored across a generic plane, at {}: {}",
                $scalar,
                ask(&mirrored)
            ));
        }
        out
    }};
}

/// **A thin slab whose end faces are no wider than the band is
/// embedded**: each slab in each placement and mirrored, at `f64` and at
/// `Interval`. Red where a cell holding a convex face whole is read by no
/// presentation (the as-built slabs then spend the pair budget on the top
/// cap against an end face, `Pairs FaceKey(1v1)/FaceKey(6v1)`), and where
/// a verdict moves.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose() {
    let mut got = verdicts!(f64, "f64", |x: f64| x);
    got.extend(verdicts!(
        Interval,
        "Interval",
        |x: f64| Interval::from_f64(x)
    ));
    let moved: Vec<&String> = got.iter().filter(|v| !v.ends_with(": Embedded")).collect();
    assert!(moved.is_empty(), "every slab is embedded: {moved:#?}");
}
