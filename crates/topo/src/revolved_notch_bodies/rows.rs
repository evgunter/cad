//! **The revolved notch, a closed solid whose cone face has a reflex
//! chart corner on the line of a convex one**, read through the verdict
//! door ([`crate::clearance::embedded`]). The file is compiled once per
//! scalar, under a module that names its `Scalar` (`at_f64`,
//! `at_interval`).
//!
//! The walk cuts the cone face `S`'s cells at its reflex chart corner
//! `N1`'s line θ = −0.9 ([`crate::injective`]'s `corner_cut`). That line
//! is `N1`'s ruling edge, which runs on to `B1`, a convex corner of `S`
//! that `S` shares with the outer cylinder `back` along the arc
//! `B2–B1`. The cells past the cut hold `S` only along that ruling,
//! up to `B1` at their corner, and hold none of it beside `B1`
//! (`injective`'s `vacuous`).
//!
//! The builder ([`topology`], [`the_revolved_notch`]) is a copy of
//! `crates/topo/src/near_run_bodies/rows.rs` on `embed/near-run`
//! (`c96eff0be2`): fold the two when that lands
//! (`work/embed/log.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, CellBudget, Embedding, EngineRefusal};
use crate::construction::FaceSurface;
use crate::polyhedron_by_euler_ops::P;
use crate::test_support_fixtures::line;
use crate::{FaceKey, FinishedBody as _};
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::BTreeMap;

use super::{SCALAR, Scalar as T};

fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

type Built = crate::polyhedron_by_euler_ops::Built<T>;
use crate::polyhedron_by_euler_ops::{Faces, topology};

/// 0.7 rad about `(1, 2, 3)` through `(0.3, −0.2, 0.1)`.
fn turned(p: P) -> P {
    let c = [0.3, -0.2, 0.1];
    let w = turn([p[0] - c[0], p[1] - c[1], p[2] - c[2]]);
    core::array::from_fn(|i| c[i] + w[i])
}

/// [`turned`]'s linear part: 0.7 rad about `(1, 2, 3)`.
fn turn(w: P) -> P {
    let n = 14.0_f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let (sin, cos) = 0.7_f64.sin_cos();
    let dot = k[0] * w[0] + k[1] * w[1] + k[2] * w[2];
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos))
}

/// **Where the body is built**: each point stated at `place`, each
/// direction turned by `turn`, so a pose is a body stated at its own
/// coordinates.
#[derive(Clone, Copy)]
struct Pose {
    name: &'static str,
    place: fn(P) -> P,
    turn: fn(P) -> P,
}

/// The poses the body is built in; its mirror image is the as-built
/// body's, finished ([`crate::FinishedBody::mirrored`]).
const POSES: [Pose; 4] = [
    Pose {
        name: "as built",
        place: |p| p,
        turn: |v| v,
    },
    Pose {
        name: "turned about a generic axis",
        place: turned,
        turn,
    },
    Pose {
        name: "a hundred units out",
        place: |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        turn: |v| v,
    },
    Pose {
        name: "at non-dyadic coordinates",
        place: |p| [p[0] + 1.0 / 3.0, p[1] + 0.13, p[2] - 0.7],
        turn: |v| v,
    },
];

/// The band the run decides with, `K·ε`.
fn band() -> f64 {
    Band::linear(tol()).unwrap().escalate()
}

/// The sine at which `S` leaves `P`: `5e-5`, and more at an ε past
/// `1e-9`, by the root of the ratio, so that the control's narrow arm
/// stays narrow.
fn sine() -> f64 {
    5e-5 * (tol().eps() / 1e-9).sqrt().max(1.0)
}

/// The narrow arm's width: its end five bands over `P`.
fn clear() -> f64 {
    5.0 * band() / sine()
}

/// `S`'s slope, its width `a` laid flat, and the height of the wall
/// that closes the body above the narrow arm.
fn slope(a_width: f64) -> (f64, f64, f64) {
    let sine = sine();
    let t = sine / (1.0 - sine * sine).sqrt();
    let a = a_width * (1.0 - sine * sine).sqrt();
    (t, a, a * t + (1.0 - a))
}

const NOTCH_CORNERS: fn(f64) -> [(&'static str, P); 12] = |a_width| {
    let (t, a, h) = slope(a_width);
    [
        ("P0", [0.0, 0.0, 0.0]),
        ("P1", [2.0, 0.0, 0.0]),
        ("P2", [2.0, 1.0, 0.0]),
        ("P3", [0.0, 1.0, 0.0]),
        ("A0", [0.0, 1.0, t]),
        ("A1", [0.5, 1.0, t]),
        ("N0", [0.5, a, a * t]),
        ("N1", [1.5, a, a * t]),
        ("B1", [1.5, 1.0, t]),
        ("B2", [2.0, 1.0, t]),
        ("T0", [0.5, 1.0, h]),
        ("T1", [1.5, 1.0, h]),
    ]
};

const NOTCH_FACES: &Faces = &[
    ("S", &["P0", "P1", "B2", "B1", "N1", "N0", "A1", "A0"]),
    ("P", &["P0", "P3", "P2", "P1"]),
    ("T", &["N0", "N1", "T1", "T0"]),
    ("stepL", &["N0", "T0", "A1"]),
    ("stepR", &["N1", "B1", "T1"]),
    ("end0", &["P0", "A0", "P3"]),
    ("end2", &["P1", "P2", "B2"]),
    ("back", &["P3", "A0", "A1", "T0", "T1", "B1", "B2", "P2"]),
];

/// **The notch revolved**: the notch's `(x, y, z)` is the cylindrical
/// `(θ = −0.6·x, r = 1 + y, z)`, placed by `pose`. `P` is a plane
/// annular sector; `S` the flat cone leaving it about its inner arc at
/// the same sine, narrow over the middle of the sector; `T` the 45°
/// cone from `S`'s narrow far ARC up to the outer cylinder; the walls
/// in planes through the axis. The first end of `S` is an arc of two
/// cones, with two radial edges that end beside the shared arc.
fn the_revolved_notch(a_width: f64, pose: Pose) -> Built {
    use geom::{Curve3, Surface};
    use geom_core::Vec3;
    const K: f64 = 0.6;
    let (t, a, _) = slope(a_width);
    let local = NOTCH_CORNERS(a_width);
    let moved = pose.place;
    let to3 = |[x, y, z]: P| {
        let (r, th) = (1.0 + y, -K * x);
        moved([r * th.cos(), r * th.sin(), z])
    };
    let corners: Vec<(&'static str, P)> = local.iter().map(|&(n, p)| (n, to3(p))).collect();
    let loc: BTreeMap<&str, P> = local.iter().copied().collect();
    // (radius, height, θ0, θ1) of an arc: both ends at one r and z.
    let arc_of = |p: P, q: P| {
        (p[1] == q[1] && p[2] == q[2] && p[0] != q[0])
            .then(|| (1.0 + p[1], p[2], -K * p[0], -K * q[0]))
    };
    let mid_of = |a_: &str, b_: &str| -> Point3<T> {
        let (p, q) = (loc[a_], loc[b_]);
        if arc_of(p, q).is_some() {
            pt(to3([f64::midpoint(p[0], q[0]), p[1], p[2]]))
        } else {
            let (u, v) = (to3(p), to3(q));
            pt(core::array::from_fn(|i| f64::midpoint(u[i], v[i])))
        }
    };
    let vec = |v: P| {
        let v = (pose.turn)(v);
        Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
    };
    let spec = |a_: &str, b_: &str| -> geom_brep::EdgeCurveSpec<T> {
        let (p, q) = (loc[a_], loc[b_]);
        match arc_of(p, q) {
            Some((r, z, th0, th1)) => {
                let (n, t0, t1) = if th0 < th1 {
                    ([0.0, 0.0, 1.0], th0, th1)
                } else {
                    ([0.0, 0.0, -1.0], -th0, -th1)
                };
                let c = Curve3::circle(
                    pt(moved([0.0, 0.0, z])),
                    vec(n),
                    geom_core::Size::fixture(T::from_f64(r)),
                    vec([1.0, 0.0, 0.0]),
                );
                geom_brep::EdgeCurveSpec::arc_of_circle(c, T::from_f64(t0), T::from_f64(t1))
                    .expect("a circle")
            }
            None => line(pt(to3(p)), pt(to3(q))),
        }
    };
    let (mut built, edges) = topology(&corners, NOTCH_FACES, &spec);
    let tl = tol();
    let frame = |origin: P, axis: P, u: P| geom::Frame::new(pt(moved(origin)), vec(axis), vec(u));
    let wall = |th: f64, out: f64| Surface::Plane {
        frame: frame(
            [0.0; 3],
            [-th.sin() * out, th.cos() * out, 0.0],
            [0.0, 0.0, 1.0],
        ),
    };
    let z = [0.0, 0.0, 1.0];
    let x = [1.0, 0.0, 0.0];
    let surfaces: Vec<(&str, Surface<T>, bool)> = vec![
        (
            "P",
            Surface::Plane {
                frame: frame([0.0; 3], [0.0, 0.0, -1.0], x),
            },
            true,
        ),
        (
            "S",
            Surface::Cone {
                frame: frame([0.0, 0.0, -t - D2_OFF.with(std::cell::Cell::get)], z, x),
                half_angle: geom::HalfAngle::fixture(T::from_f64((1.0 / t).atan())),
            },
            false,
        ),
        (
            "T",
            Surface::Cone {
                frame: frame([0.0, 0.0, a * t - 1.0 - a], z, x),
                half_angle: geom::HalfAngle::fixture(T::from_f64(core::f64::consts::FRAC_PI_4)),
            },
            false,
        ),
        (
            "back",
            Surface::Cylinder {
                frame: frame([0.0; 3], z, x),
                radius: geom::Radius::fixture(T::from_f64(2.0), tol()),
            },
            true,
        ),
        ("end0", wall(0.0, 1.0), true),
        ("stepL", wall(-0.5 * K, 1.0), true),
        ("stepR", wall(-1.5 * K, -1.0), true),
        ("end2", wall(-2.0 * K, -1.0), true),
    ];
    for (name, surface, sense) in surfaces {
        let f = built.faces[name];
        built
            .body
            .lifting_rechart_refusals_for_tests(|body| {
                body.set_face_surface(f, FaceSurface::New { surface, sense })
            })
            .unwrap_or_else(|e| panic!("surface of {name}: {e:?}"));
    }
    for (e, a_, b_) in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, e)
            .unwrap()
            .surfaces();
        let mut sp = spec(a_, b_);
        sp.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(mid_of(a_, b_)),
        };
        built
            .body
            .lifting_rechart_refusals_for_tests(|body| body.set_edge_curve(e, sp, tl))
            .unwrap_or_else(|err| panic!("edge {a_}-{b_}: {err:?}"));
    }
    crate::pcurves::mint_pcurves(&mut built.body, tl).expect("pcurves");
    built
}

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// The door's verdict over `faces` of `body`, by name, every face where
/// `faces` is empty.
fn ask(
    body: &crate::AtRestBody<T>,
    faces: &BTreeMap<&'static str, FaceKey>,
    of: &[&str],
) -> Embedding {
    let band = Band::linear(tol()).unwrap();
    let scope: Vec<FaceKey> = if of.is_empty() {
        body.faces().map(|(k, _)| k).collect()
    } else {
        of.iter().map(|name| faces[name]).collect()
    };
    crate::clearance::embedded(&body.geometric(), scope, band, budgets()).verdict
}

/// A pose's body, named, with its faces by name.
type Asked = (
    String,
    crate::AtRestBody<T>,
    BTreeMap<&'static str, FaceKey>,
);

/// The pairs read alone in every pose: `back` against `S`, which hold
/// the arc `B2–B1`; `P` against `T`, which stands five bands over it at
/// `S`'s narrow rim; and `S` against `P`, which leave their shared arc
/// at a sine of `5e-5`.
const PAIRS: [[&str; 2]; 3] = [["back", "S"], ["P", "T"], ["S", "P"]];

/// **The revolved notch is embedded across the arc `B2–B1` in every
/// pose**: as built, turned about a generic axis, a hundred units out,
/// at non-dyadic coordinates, and mirrored across a generic plane, each
/// of [`PAIRS`] read alone and every face pair. Red where a cell the
/// walk cuts at `S`'s reflex corner's line holds the convex corner `B1`
/// at its own corner and is read `Local`: its side's ruling stored a
/// rounding short of the arc through `B1`, it splits beside `B1` to the
/// depth floor (`Uncertified { Departure }` across `B2–B1`, a hundred
/// units out at `f64`, the one pose and scalar that reaches it). Red
/// too where a cell's support along a direction depends on the pose
/// ([`geom::Surface::cover_over`]): turned or mirrored, `P` against
/// `T` runs to the depth floor and `S` against `P` spends the pair
/// budget.
#[test]
fn the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose() {
    let mut bodies: Vec<Asked> = POSES
        .iter()
        .map(|pose| {
            let built = the_revolved_notch(clear(), *pose);
            let what = format!("the revolved notch {}, at {SCALAR}", pose.name);
            let body = crate::test_support::finished(&what, built.body, tol());
            (what, body, built.faces)
        })
        .collect();
    let (_, as_built, faces) = &bodies[0];
    let reflection = crate::Reflection::across(
        pt([0.1, -0.2, 0.3]),
        geom_core::Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)),
        tol(),
    )
    .expect("a mirror");
    let mirrored = as_built
        .mirrored(&reflection, tol())
        .expect("a mirror keeps it finished");
    let faces = faces.clone();
    bodies.push((
        format!("the revolved notch mirrored across a generic plane, at {SCALAR}"),
        mirrored,
        faces,
    ));
    for (what, body, faces) in &bodies {
        for pair in PAIRS {
            let verdict = ask(body, faces, &pair);
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{what}, {pair:?}: {verdict:?}"
            );
        }
        let whole = ask(body, faces, &[]);
        assert!(
            matches!(whole, Embedding::Embedded),
            "{what}, every pair: {whole:?}"
        );
    }
}

/// **What a pinned ask reads**: `Embedded`, or the verdict and the two
/// faces it names.
#[derive(Clone, Copy, Debug)]
enum Reads {
    Embedded,
    Crosses([&'static str; 2]),
    /// The pair budget spent, the first pair still open on the named
    /// face.
    Pairs(&'static str),
}

impl Reads {
    fn holds(self, verdict: &Embedding, faces: &BTreeMap<&'static str, FaceKey>) -> bool {
        let names = |[a, b]: [&str; 2], x: FaceKey, y: FaceKey| {
            [x, y].contains(&faces[a]) && [x, y].contains(&faces[b])
        };
        match (self, verdict) {
            (Self::Embedded, Embedding::Embedded) => true,
            (Self::Crosses(f), Embedding::Crosses(c)) => names(f, c.faces().0, c.faces().1),
            (
                Self::Pairs(f),
                Embedding::Refused(EngineRefusal::Budget {
                    stop: CellBudget::Pairs { .. },
                    a,
                    b,
                }),
            ) => [*a, *b].contains(&faces[f]),
            _ => false,
        }
    }
}

/// The notch with `T`'s rim `bands` bands over `P` (the control's is
/// five), finished in every pose and mirrored across a generic plane,
/// each named.
fn every_pose(bands: f64) -> Vec<Asked> {
    let width = bands * band() / sine();
    let mut bodies: Vec<_> = POSES
        .iter()
        .map(|pose| {
            let built = the_revolved_notch(width, *pose);
            let what = format!("the notch {bands} bands over P, {}, at {SCALAR}", pose.name);
            let body = crate::test_support::finished(&what, built.body, tol());
            (what, body, built.faces)
        })
        .collect();
    let reflection = crate::Reflection::across(
        pt([0.1, -0.2, 0.3]),
        geom_core::Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)),
        tol(),
    )
    .expect("a mirror");
    let mirrored = bodies[0]
        .1
        .mirrored(&reflection, tol())
        .expect("a mirror keeps it finished");
    let faces = bodies[0].2.clone();
    bodies.push((
        format!("the notch {bands} bands over P, mirrored, at {SCALAR}"),
        mirrored,
        faces,
    ));
    bodies
}

/// **The notch whose rim stands inside the band over its plate is
/// refused in every pose, each ask on what it reads**: `T`'s rim 0.03
/// and 0.3 bands over `P`, and the control's five, as built, turned, a
/// hundred units out, at non-dyadic coordinates and mirrored, `P`
/// against `T` alone and every face, at every ε. The 0.03 band's `P`,
/// `T` crosses, and its whole body crosses at `P` against `stepR`, whose
/// corner `N1` stands the same gap over `P`, or under an ε of `1e-10` at
/// `P` against `T` first; the 0.3 band's spends the pair budget on both,
/// the whole body's first open pair on `P`; the control is `Embedded`.
/// The walk's depth floor is each cell's own (`crate::clearance`'s
/// `at_floor`), so the pairs no depth decides run on to the pair
/// budget, and a pair split as deep in all as one cell may go is probed
/// for its crossing on the way.
/// Red if the distance arm's support along a direction reads a gap the
/// cells do not have, by about two bands or more at ε `1e-12` (a pull
/// of half a band stays green there): pulled in by `2e-8` at each end,
/// the 0.3 band's pairs read apart.
#[test]
fn a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose() {
    let tight = tol().eps() < 1e-10;
    for (bands, which) in [(0.03, 0), (0.3, 1), (5.0, 2)] {
        for (what, body, faces) in every_pose(bands) {
            let (pair, whole) = match which {
                0 => (
                    Reads::Crosses(["P", "T"]),
                    if tight {
                        Reads::Crosses(["P", "T"])
                    } else {
                        Reads::Crosses(["P", "stepR"])
                    },
                ),
                1 => (Reads::Pairs("P"), Reads::Pairs("P")),
                _ => (Reads::Embedded, Reads::Embedded),
            };
            let verdict = ask(&body, &faces, &["P", "T"]);
            assert!(
                pair.holds(&verdict, &faces),
                "{what}, P against T: {verdict:?}, not {pair:?}"
            );
            let verdict = ask(&body, &faces, &[]);
            assert!(
                whole.holds(&verdict, &faces),
                "{what}, every pair: {verdict:?}, not {whole:?}"
            );
        }
    }
}

/// **The notch turned, its rim 0.03 bands over its plate, crosses at
/// `P` against `stepR`**: the whole body read once, at an ε from
/// `1e-10` up (the walk finds the crossing within a few dozen cells
/// there; under it the walk meets `P` against `T`'s crossing first, which
/// [`a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`]
/// pins). Red if the distance arm's support reads a gap the cells do
/// not have.
#[test]
fn the_turned_notch_whose_rim_is_a_thirtieth_of_a_band_over_its_plate_crosses() {
    let eps = tol().eps();
    if eps < 1e-10 {
        println!(
            "SKIPPED at ε {eps:e}: this row reads ε from 1e-10 up; \
             a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose \
             pins the tight ε"
        );
        return;
    }
    let built = the_revolved_notch(0.03 * band() / sine(), POSES[1]);
    let what = format!("the notch 0.03 bands over P, turned, at {SCALAR}");
    let body = crate::test_support::finished(&what, built.body, tol());
    let verdict = ask(&body, &built.faces, &[]);
    let crosses = Reads::Crosses(["P", "stepR"]);
    assert!(crosses.holds(&verdict, &built.faces), "{what}: {verdict:?}");
}

thread_local! {
    /// Reviewer delta-2 probe: how far under its stored rim the cone `S`
    /// is set.
    static D2_OFF: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// Reviewer delta-2 probe (embed/wedge-clears-review-1a7fe8-delta2): the
/// notch with its flat cone `S` set `off` under the arc it shares with
/// `P`, so `S`'s carrier crosses `P`'s inside both faces while the stored
/// arc stays within ε of both. No pose of it may be told a crossing.
#[test]
fn the_revolved_notch_is_embedded_d2_probe_with_its_cone_stored_off() {
    let eps = tol().eps();
    let mut bad = Vec::new();
    for off in [0.0, 0.8, -0.8] {
        for pose in POSES {
            D2_OFF.with(|c| c.set(off * eps));
            let got = std::panic::catch_unwind(|| {
                let built = the_revolved_notch(clear(), pose);
                let names: BTreeMap<FaceKey, &str> =
                    built.faces.iter().map(|(n, k)| (*k, *n)).collect();
                let geometric = match crate::geometric(&built.body, tol()) {
                    Ok(g) => g,
                    Err(e) => {
                        let mut s = format!("TIER3 {e:?}");
                        s.truncate(140);
                        return s;
                    }
                };
                let word = |faces: Vec<FaceKey>| {
                    let r = crate::clearance::embedded(
                        &geometric,
                        faces,
                        Band::linear(tol()).unwrap(),
                        budgets(),
                    );
                    let mut s = match &r.verdict {
                        Embedding::Embedded => "Embedded".to_string(),
                        Embedding::Crosses(c) => format!(
                            "CROSSES {}/{} {c:?}",
                            names[&c.faces().0],
                            names[&c.faces().1]
                        ),
                        other => format!("{other:?}"),
                    };
                    s.truncate(300);
                    format!("{s} [{} splits]", r.receipt.splits)
                };
                format!(
                    "S,P {} | whole {}",
                    word(vec![built.faces["S"], built.faces["P"]]),
                    word(built.body.faces().map(|(k, _)| k).collect())
                )
            });
            D2_OFF.with(|c| c.set(0.0));
            let line = got.unwrap_or_else(|p| {
                let mut text = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                    .unwrap_or_default();
                text.truncate(150);
                format!("NOBUILD {text}")
            });
            println!("[d2 notch] {SCALAR} off={off}eps {}: {line}", pose.name);
            if line.contains("CROSSES") {
                bad.push(format!("off={off}eps {}: {line}", pose.name));
            }
        }
    }
    assert!(bad.is_empty(), "{SCALAR}: the notch was told a crossing: {bad:#?}");
}
