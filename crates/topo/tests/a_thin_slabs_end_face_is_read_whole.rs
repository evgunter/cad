//! **A thin slab's end face is read whole.** The body pin: the tight rim's
//! slab (`crates/sweep/tests/review_fillet_h6_r1_probes.rs`), the
//! rectangle `2 × f·Kε` extruded by `(ε, 0, h·Kε)`. Its two end faces are
//! `f·Kε × h·Kε` parallelograms: every cell about one holds all four of
//! its edges at every depth (no edge of a face no wider than the band is
//! cleared from a cell's reach), so no presentation of one, two or three
//! edges reads it, and asked against the cap it shares an edge with, the
//! embedding question halves the pair to the pair budget
//! (`Budget(Pairs)`, the cap against the end face). Read whole, the slab
//! is embedded at the witness's own `f` and `h = 1`, where the caps stand
//! exactly `Kε` apart, and off that edge.
//!
//! Every row runs as built, turned about a generic axis, a hundred units
//! out, at non-dyadic coordinates and mirrored across a generic plane, at
//! `f64` and at `Interval`.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};
use topo::clearance::{
    Budgets, CellBudget, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
use topo::test_support::meeting::Pose;
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestBody, Body, FinishedBody as _, Reflection};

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

/// The poses but the mirror.
fn poses() -> [Pose; 4] {
    [
        Pose::turn("as built", [0.0, 0.0, 1.0], 0.0, [0.0, 0.0, 0.0]),
        Pose::turn(
            "turned about a generic axis",
            [1.0, 2.0, 3.0],
            0.7,
            [0.0, 0.0, 0.0],
        ),
        Pose::turn(
            "a hundred units out",
            [0.0, 0.0, 1.0],
            0.0,
            [100.0, -100.0, 100.0],
        ),
        Pose::turn(
            "at non-dyadic coordinates",
            [0.0, 0.0, 1.0],
            0.0,
            [1.0 / 3.0, 0.13, -0.7],
        ),
    ]
}

/// The slab `(f, h)` at `pose`, at `$t`, its points read by `$point`.
macro_rules! slab {
    ($t:ty, ($f:expr, $h:expr), $pose:expr, $point:expr, $tol:expr) => {{
        let (f, h, tol): (f64, f64, Tol) = ($f, $h, $tol);
        let (eps, k) = (tol.eps(), tol.k());
        let mut b = Body::<$t>::new();
        prism_ops(
            &mut b,
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, f * k * eps),
                (0.0, f * k * eps),
            ],
            (0.0, h * k * eps),
            |x, y, z| $point($pose.at([x + z / (h * k), y, z])),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut b, tol);
        finished("the slab", b, tol)
    }};
}

/// The embedding question over `$body`'s faces, its verdict as a word.
macro_rules! asked {
    ($body:expr, $tol:expr) => {{
        let body = $body;
        let band = Band::linear($tol).expect("the witness band");
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: MAX_CELL_PAIRS,
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        word(embedded(&body.geometric(), faces, band, budgets).verdict)
    }};
}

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

/// Each slab at each pose, then mirrored, its verdict, at `$t`.
macro_rules! verdicts {
    ($t:ty, $scalar:expr, $point:expr, $tol:expr) => {{
        let tol: Tol = $tol;
        let mut out = Vec::new();
        for fh in SLABS {
            for pose in poses() {
                let body: AtRestBody<$t> = slab!($t, fh, &pose, $point, tol);
                out.push(format!(
                    "{fh:?} {}, at {}: {}",
                    pose.label,
                    $scalar,
                    asked!(&body, tol)
                ));
            }
            let built: AtRestBody<$t> = slab!($t, fh, &poses()[0], $point, tol);
            let o = $point(Point3::new(0.1, -0.2, 0.3));
            let n = $point(Point3::new(1.0, 2.0, 3.0));
            let reflection =
                Reflection::across(o, Vec3::new(n.x, n.y, n.z), tol).expect("a mirror");
            let mirrored = built
                .mirrored(&reflection, tol)
                .expect("a mirror keeps it finished");
            out.push(format!(
                "{fh:?} mirrored across a generic plane, at {}: {}",
                $scalar,
                asked!(&mirrored, tol)
            ));
        }
        out
    }};
}

/// **A thin slab whose end faces are no wider than the band is
/// embedded**: each slab at each pose and its mirror, at `f64` and at
/// `Interval`. Red where a cell holding a convex face whole is read by no
/// presentation (the as-built slabs then spend the pair budget on a cap
/// against an end face, `Pairs FaceKey(1v1)/FaceKey(6v1)`), and where a
/// verdict moves.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose() {
    let tol = Tol::witness();
    let mut got = verdicts!(f64, "f64", |p: Point3<f64>| p, tol);
    got.extend(verdicts!(
        Interval,
        "Interval",
        |p: Point3<f64>| Point3::new(
            Interval::from_f64(p.x),
            Interval::from_f64(p.y),
            Interval::from_f64(p.z),
        ),
        tol
    ));
    let moved: Vec<&String> = got.iter().filter(|v| !v.ends_with(": Embedded")).collect();
    assert!(moved.is_empty(), "every slab is embedded: {moved:#?}");
}
