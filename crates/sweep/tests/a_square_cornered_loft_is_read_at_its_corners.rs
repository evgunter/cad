//! **A loft whose sections are squares square to the axes, cut and set in a
//! plate, is read at its spline corners**
//! (`work/embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run.md`):
//! the degree-2 loft of a square of half-width `½z` flared to `0.6875z` and
//! drawn in again, `z = 20 mm` high, its sides square to `x` and `y`. Where a
//! plane meets it, each corner of the cut is two spline edges meeting square
//! to the plane's chart axes, and each corner of the loft's walls at the cut
//! is two spline edges meeting square to the wall's own. The run that reads a
//! corner across the next edge asks it to advance along the columns, which an
//! edge held in the vertex's column does not; the fold-back past a curved
//! edge (`injective.rs`'s `graph_read`) reads such a corner.
//!
//! **What these rows pin.** The bodies' verdicts, which were the same before
//! the fold-back was there: the five bodies are embedded without it too, and
//! no row here goes red where it is dropped. They are a net for these bodies,
//! not evidence of the reading; the reading is pinned by `topo`'s unit rows
//! (`injective::presentation_rows::curved_fold_rows`).
//!
//! The six bodies: a plate `(−z, z)² × (0.6z, 0.8z)` less the loft and with
//! it, the loft cut level at `0.6z` and leaning `0.3` rad there (each the half
//! below and the half above), and the loft less a box over the corner
//! `(0.2z, 0.1z, 0.4z)` (the bite). Each is read through the door in the
//! program's five poses at `f64`; both plates draft. At `Interval` every
//! boolean refuses at its own door, before any body is built.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Affine3, Angle, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, UnitVec3,
    Vec3,
};
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{brick, finished};
use topo::clearance::{Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal};
use topo::{AtRestBody, Body, BooleanError, Draft, NeutralPlane};

/// The default whole-query budget the document door runs at.
const BUDGET: usize = 65_536;

/// The loft's height.
const Z: f64 = 0.02;

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The square of half-width `half` about the origin, its sides square to
/// `x` and `y`.
fn square(half: f64) -> ProfileLoop<f64> {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};
    profile::test_support::bulge_loop(
        (0..4)
            .map(|k| {
                let a = FRAC_PI_4 + f64::from(k) * FRAC_PI_2;
                (
                    Point2::new(half * SQRT_2 * a.cos(), half * SQRT_2 * a.sin()),
                    0.0,
                )
            })
            .collect(),
    )
}

/// The loft, at degree 2 through its three sections.
fn loft<T: Scalar>() -> AtRestBody<T> {
    let sections: Vec<Vec<ProfileLoop<T>>> = [0.5, 0.6875, 0.5]
        .iter()
        .map(|&h| vec![square(h * Z).fixture_at(T::from_f64)])
        .collect();
    let places: Vec<_> = [0.0, 0.5 * Z, Z]
        .iter()
        .map(|&h| {
            SketchPlane::from_frame(geom_core::test_support::rigid(
                &SketchPlane::<f64>::xy_at(Point3::new(0.0, 0.0, h))
                    .placement()
                    .map(T::from_f64),
                tol(),
            ))
        })
        .collect();
    let lofted = sweep::test_support::loft_body_construction::<T>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the sections loft");
    finished("the loft", lofted.body, tol())
}

fn boxed<T: Scalar>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<T> {
    finished("the box", brick::<T>(x, y, z, tol()), tol())
}

/// A brick wider than the loft under the plane through `(0, 0, 0.6z)`
/// leaning `lean` off level toward `x`.
fn under<T: Scalar>(lean: f64) -> AtRestBody<T> {
    let r = 8.0 * Z;
    let place = Affine3::translation(Vec3::new(0.0, 0.0, 0.6 * Z))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), lean);
    let rigid = geom_core::test_support::rigid(&place, tol()).fixture_at(T::from_f64);
    let under = topo::transform_rigid(&boxed::<T>((-r, r), (-r, r), (-r, 0.0)), &rigid)
        .expect("the brick moves");
    finished("the brick", under, tol())
}

/// The six booleans, each with its name.
fn booleans<T: Scalar>() -> Vec<(&'static str, Result<topo::BooleanResult<T>, BooleanError>)> {
    let p = loft::<T>();
    let plate = || boxed::<T>((-Z, Z), (-Z, Z), (0.6 * Z, 0.8 * Z));
    let (level, lean) = (under::<T>(0.0), under::<T>(0.3));
    let bite = boxed::<T>((0.2 * Z, 2.0 * Z), (0.1 * Z, 2.0 * Z), (0.4 * Z, 2.0 * Z));
    vec![
        (
            "the plate less the loft",
            topo::subtract(&plate(), &p, tol()),
        ),
        ("the plate with the loft", topo::union(&plate(), &p, tol())),
        (
            "the loft below a level cut",
            topo::intersect(&p, &level, tol()),
        ),
        (
            "the loft above a level cut",
            topo::subtract(&p, &level, tol()),
        ),
        (
            "the loft below a leaning cut",
            topo::intersect(&p, &lean, tol()),
        ),
        (
            "the loft above a leaning cut",
            topo::subtract(&p, &lean, tol()),
        ),
        (
            "the loft bitten at a corner",
            topo::subtract(&p, &bite, tol()),
        ),
    ]
}

fn built<T: Scalar>(what: &str, r: Result<topo::BooleanResult<T>, BooleanError>) -> AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("{what} builds: {other:?}"),
    }
}

fn moved<T: Scalar>(b: &AtRestBody<T>, m: &Affine3<f64>) -> AtRestBody<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}

/// `b` mirrored across a generic plane, its image's rows completed.
fn mirrored<T: Scalar>(b: &AtRestBody<T>) -> Body<T> {
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    topo::test_support::completed(topo::mirror_body(b, &across, tol()).unwrap(), tol())
        .expect("the mirror image's rows complete")
}

/// `body` in the program's five poses.
fn poses<T: Scalar>(body: &AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    vec![
        ("as built", body.clone().into_body()),
        (
            "turned about a generic axis",
            moved(body, &turn).into_body(),
        ),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body(),
        ),
        (
            "on non-dyadic coordinates",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))).into_body(),
        ),
        ("mirrored across a generic plane", mirrored(body)),
    ]
}

/// The door's verdict on every face of `body`, at the document door's
/// budgets.
fn verdict<T: Scalar>(what: &str, body: &Body<T>) -> Embedding {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
        },
    )
    .verdict
}

/// Where the bite refuses in each pose of [`poses`]: the edge between the
/// loft's `+y` wall and a face of the box, by its two ends as built, in units
/// of `z`, and that face's plane, by its normal's axis and its offset along
/// it, in units of `z`.
type BiteAt = (&'static str, [[f64; 3]; 2], (usize, f64));

/// The edge where the box's side `x = 0.2z` leaves the wall.
const BY_THE_SIDE: [[f64; 3]; 2] = [[0.2, 0.5, 1.0], [0.2, 0.68, 0.4]];

/// The bite's refusals, measured (hosted `probe.yml` on this test's build).
const BITE: [BiteAt; 5] = [
    ("as built", BY_THE_SIDE, (0, 0.2)),
    (
        "turned about a generic axis",
        [[0.68, 0.68, 0.4], [0.2, 0.68, 0.4]],
        (2, 0.4),
    ),
    ("a hundred units out", BY_THE_SIDE, (0, 0.2)),
    ("on non-dyadic coordinates", BY_THE_SIDE, (0, 0.2)),
    ("mirrored across a generic plane", BY_THE_SIDE, (0, 0.2)),
];

/// The edge of `body` (as built) with `ends`, and its two faces, the loft's
/// spline wall and the box's face on `plane`.
fn bite_edge(
    body: &Body<f64>,
    ends: [[f64; 3]; 2],
    (axis, offset): (usize, f64),
) -> (topo::EdgeKey, [topo::FaceKey; 2]) {
    let points: std::collections::HashMap<_, _> = body.vertex_points().collect();
    let at = |v, [x, y, z]: [f64; 3]| {
        let p: Point3<f64> = points[&v];
        (p.x - x * Z).abs() < 1e-9 && (p.y - y * Z).abs() < 1e-9 && (p.z - z * Z).abs() < 1e-9
    };
    let found: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            body.edge_vertices(e).is_some_and(|(p, q)| {
                (at(p, ends[0]) && at(q, ends[1])) || (at(p, ends[1]) && at(q, ends[0]))
            })
        })
        .collect();
    let [e] = found[..] else {
        panic!("one edge from {:?} to {:?}: {found:?}", ends[0], ends[1]);
    };
    let (p, q) = body.edge_vertices(e).unwrap();
    let at_q = body.faces_of_vertex(q).unwrap();
    let faces: Vec<_> = body
        .faces_of_vertex(p)
        .unwrap()
        .into_iter()
        .filter(|f| at_q.contains(f))
        .collect();
    let [f, g] = faces[..] else {
        panic!("two faces on {e:?}: {faces:?}");
    };
    let on_plane = |f| {
        topo::face_normal::face_plane(body, f).is_some_and(|pl| {
            let (n, o) = (
                [pl.normal.x, pl.normal.y, pl.normal.z],
                [pl.origin.x, pl.origin.y, pl.origin.z],
            );
            (n[axis].abs() - 1.0).abs() < 1e-9 && (o[axis] - offset * Z).abs() < 1e-9
        })
    };
    let wall = |f| topo::query::face_surface_kind(body, f) == Some(geom::SurfaceKind::Nurbs);
    assert!(
        (wall(f) && on_plane(g)) || (wall(g) && on_plane(f)),
        "{e:?} is between the loft's wall and the box's face on {axis}, {offset}z"
    );
    (e, [f, g])
}

/// **The loft cut and set in a plate is embedded in every pose, but where it
/// is bitten at a corner.** Five bodies are embedded as built, turned about a
/// generic axis, a hundred units out, on non-dyadic coordinates and mirrored
/// across a generic plane. The bite refuses `Departure` at the depth budget
/// in every pose, across the edge where a face of the box leaves the loft's
/// `+y` wall ([`BITE`]): the box's side `x = 0.2z`, and turned about the
/// generic axis its floor `z = 0.4z`. The wall's corner there is reflex, a
/// spline wall has no implicit carrier, and no plane through the edge parts
/// the two faces
/// (`work/embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading.md`).
/// Never `Crosses`.
#[test]
fn a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose() {
    let mut wrong = Vec::new();
    for (what, r) in booleans::<f64>() {
        let body = built(what, r);
        let bitten = what.contains("bitten");
        let as_built = body.clone().into_body();
        for ((pose, posed), (at_pose, ends, plane)) in poses(&body).into_iter().zip(BITE) {
            assert_eq!(pose, at_pose, "the bite's table follows the poses");
            let got = verdict(what, &posed);
            println!("[square loft] {what}, {pose}: {got:?}");
            let right = match &got {
                Embedding::Embedded => !bitten,
                Embedding::Refused(EngineRefusal::Uncertified {
                    a,
                    b,
                    arm: CertificateArm::Departure,
                    shared: topo::clearance::SharedCell::Edge(e),
                    spent: Some(DEFAULT_MAX_CELL_DEPTH),
                }) if bitten => {
                    let (at, [f, g]) = bite_edge(&as_built, ends, plane);
                    *e == at && ((*a, *b) == (f, g) || (*a, *b) == (g, f))
                }
                _ => false,
            };
            if !right {
                wrong.push(format!("{what}, {pose}: {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **The plate less the loft and the plate with it draft**: the plate's `+x`
/// side, pulled along `+z` about the plane `z = 0.6z` at 2°, builds. Its
/// edges along the plate's top and bottom meet the loft's cut at no corner;
/// the bodies' corners where the loft meets the plate are read at rest
/// ([`a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose`]).
#[test]
fn a_plate_less_or_with_a_square_cornered_loft_drafts() {
    for (what, r) in booleans::<f64>().into_iter().take(2) {
        let body = built(what, r);
        let walls: Vec<_> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&f| {
                topo::face_normal::face_plane(&body, f).is_some_and(|p| {
                    (p.normal.x - 1.0).abs() < 1e-9 && (p.origin.x - Z).abs() < 1e-9
                })
            })
            .collect();
        assert_eq!(walls.len(), 1, "{what}: the plate's +x side");
        let draft = Draft {
            pull: UnitVec3::exact_z(),
            neutral: NeutralPlane {
                origin: Point3::new(0.0, 0.0, 0.6 * Z),
                normal: UnitVec3::exact_z(),
            },
            angle: Angle::radians(2f64.to_radians()),
        };
        if let Err(e) = topo::draft_faces(&body, &walls, draft, tol()) {
            panic!("{what} drafts: {e:?}");
        }
    }
}

/// **At `Interval` each boolean refuses at its own door.** The plate's and
/// the cuts' sections of a plane across a spline wall are marched, which no
/// enclosure scalar does (`GermSectionUnbuilt`, `NoMarch`); the bite's box
/// pierces the loft's curved wall with a straight edge
/// (`CurvedPierceUnsupported`). No body is built, so none reaches the gate.
#[test]
fn a_square_cornered_loft_refuses_each_boolean_at_its_door_at_interval() {
    let mut wrong = Vec::new();
    for (what, r) in booleans::<Interval>() {
        let right = match &r {
            Err(BooleanError::GermSectionUnbuilt {
                why: topo::SectionUnbuilt::Refused(geom_brep::SectionError::NoMarch { scalar }),
                ..
            }) => !what.contains("bitten") && *scalar == "interval",
            Err(BooleanError::CurvedPierceUnsupported { .. }) => what.contains("bitten"),
            _ => false,
        };
        if !right {
            wrong.push(format!("{what}: {:?}", r.map(|_| "built")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// MEASUREMENT ONLY: the bite's edges and verdicts.
#[test]
fn measure_the_bite() {
    let (what, r) = booleans::<f64>().pop().unwrap();
    let body = built(what, r);
    let b = body.clone().into_body();
    let points: std::collections::HashMap<_, _> = b.vertex_points().collect();
    let fmt = |p: Point3<f64>| format!("({:.4}, {:.4}, {:.4})", p.x / Z, p.y / Z, p.z / Z);
    for (f, _) in b.faces() {
        let kind = topo::query::face_surface_kind(&b, f);
        let plane = topo::face_normal::face_plane(&b, f).map(|pl| {
            format!(
                "n=({:.3},{:.3},{:.3}) o=({:.4},{:.4},{:.4})",
                pl.normal.x,
                pl.normal.y,
                pl.normal.z,
                pl.origin.x / Z,
                pl.origin.y / Z,
                pl.origin.z / Z
            )
        });
        println!("[measure] face {f:?}: {kind:?} {plane:?}");
    }
    for (e, _) in b.edges() {
        let (p, q) = b.edge_vertices(e).unwrap();
        let fp = b.faces_of_vertex(p).unwrap();
        let fq = b.faces_of_vertex(q).unwrap();
        let faces: Vec<_> = fp.into_iter().filter(|f| fq.contains(f)).collect();
        println!(
            "[measure] edge {e:?}: {:?} {} -> {:?} {} faces {faces:?}",
            p,
            fmt(points[&p]),
            q,
            fmt(points[&q])
        );
    }
    for (_, ends, plane) in BITE {
        let (e, fs) = bite_edge(&b, ends, plane);
        println!("[measure] BITE {ends:?} -> {e:?} {fs:?}");
    }
    let of = topo::geometric(&b, tol()).unwrap();
    for no_fold in [false, true] {
        topo::MEASURE_NO_CURVED_FOLD.store(no_fold, core::sync::atomic::Ordering::Relaxed);
        for (e, _) in b.edges() {
            let (p, q) = b.edge_vertices(e).unwrap();
            let fq = b.faces_of_vertex(q).unwrap();
            let faces: Vec<_> = b
                .faces_of_vertex(p)
                .unwrap()
                .into_iter()
                .filter(|f| fq.contains(f))
                .collect();
            let got = topo::clearance::embedded(
                &of,
                faces.clone(),
                geom_core::Band::linear(tol()).unwrap(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: BUDGET,
                },
            )
            .verdict;
            println!("[measure] no_fold={no_fold} pair across {e:?} {faces:?}: {got:?}");
        }
    }
    for (no_fold, old_clip) in [(false, false), (true, false), (true, true)] {
        topo::MEASURE_NO_CURVED_FOLD.store(no_fold, core::sync::atomic::Ordering::Relaxed);
        topo::MEASURE_OLD_STRAIGHT_CLIP.store(old_clip, core::sync::atomic::Ordering::Relaxed);
        for (pose, posed) in poses(&body) {
            let got = verdict(what, &posed);
            println!("[measure] no_fold={no_fold} old_clip={old_clip} {pose}: {got:?}");
        }
    }
    panic!("MEASUREMENT ONLY: red so that its output shows");
}
