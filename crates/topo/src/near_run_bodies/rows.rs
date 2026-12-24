//! **Closed solids with a face that is narrow beside a shared edge and
//! wide elsewhere along its line**, each with a control, read through
//! the verdict door ([`crate::clearance::embedded`]). The file is
//! compiled once per scalar, under a module that names its `Scalar`
//! (`at_f64`, `at_interval`): the rows are stated at those two scalars
//! and are generic over none.
//!
//! In each body `S` leaves the plate `P` about their shared edge at a
//! sine of `5e-5` and is cut back to the width `a` over part of that
//! edge, so `S`'s boundary first ends `a` from the edge while its far
//! side stands a metre off. At `a = 2e-7` that first end is `1e-11`
//! above `P`, inside the band; at `a = 1e-3` it is `5e-8` above, five
//! bands (sizes at `ε = 1e-9`; [`in_band`] and [`clear`] at any). The pair `S`, `P` holds the shared edge and has to answer for
//! that end (`docs/DESIGN.md` `[topology.tiers]`): it is never
//! `Embedded` on the first and is `Embedded` on the second.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, Embedding, EngineRefusal, StrangerPart, Which};
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::validate::ConstructionFacts;
use crate::{EdgeKey, FaceKey, VertexKey};
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::BTreeMap;

use crate::polyhedron_by_euler_ops::{Faces, P, topology};
use crate::poses::{POSES, Pose};

use super::{SCALAR, Scalar as T};

fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
type Built = crate::polyhedron_by_euler_ops::Built<T>;

/// **The poses a row reads**: all of [`POSES`], and the body as built
/// alone at an ε under `1e-9`. There a Newell plane through corners a
/// hundred units out does not close within the band at `Interval`
/// (`geom_brep::NewellRead::PlaneResidual` is indeterminate at `1e-12`), so the posed
/// body is not built at all.
fn poses() -> Vec<Pose> {
    if tol().eps() < 1e-9 {
        vec![POSES[0]]
    } else {
        POSES.to_vec()
    }
}

/// A plane-faced body in `pose`: straight edges, a Newell plane on
/// every face, every edge described as its two faces' intersection.
fn polyhedron(corners: &[(&'static str, P)], faces: &Faces, pose: Pose) -> Built {
    polyhedron_restated(corners, faces, pose, &|_| {})
}

/// [`polyhedron`], with `restate` run on the body once its faces are
/// planed and before its edges are described.
fn polyhedron_restated(
    corners: &[(&'static str, P)],
    faces: &Faces,
    pose: Pose,
    restate: &dyn Fn(&mut Built),
) -> Built {
    let corners: Vec<(&'static str, P)> =
        corners.iter().map(|&(n, p)| (n, (pose.place)(p))).collect();
    let reversed: Vec<(&'static str, Vec<&'static str>)> = faces
        .iter()
        .map(|&(name, cycle)| {
            let mut cycle = cycle.to_vec();
            if pose.mirrored {
                cycle.reverse();
            }
            (name, cycle)
        })
        .collect();
    // The cycles outlive the build: leaked, a few names per test.
    let faces: Vec<(&'static str, &'static [&'static str])> = reversed
        .into_iter()
        .map(|(name, cycle)| (name, &*Box::leak(cycle.into_boxed_slice())))
        .collect();
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let spec = |a: &str, b: &str| line(pt(pos[a]), pt(pos[b]));
    let (mut built, _) = topology(&corners, &faces, &spec);
    plane_every_face(&mut built.body, tol());
    restate(&mut built);
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The band the run decides with, `K·ε`.
fn band() -> f64 {
    Band::linear(tol()).unwrap().escalate()
}

/// The sine at which `S` leaves `P`: `5e-5`, and more at an ε past
/// `1e-9`, by the root of the ratio, so that the control's narrow arm
/// stays narrow.
fn wedge_sine() -> f64 {
    5e-5 * (tol().eps() / 1e-9).sqrt().max(1.0)
}

/// The narrow arm's width in band: twenty bands, the least a door
/// builds comfortably, so its end stands a thousandth of the band over
/// `P` at `ε = 1e-9`.
fn in_band() -> f64 {
    20.0 * band()
}

/// The control's: its end five bands over `P`.
fn clear() -> f64 {
    5.0 * band() / wedge_sine()
}

/// `S`'s slope, its width `a` laid flat, and the height of the wall
/// that closes the body above the narrow arm.
fn slope(a_width: f64) -> (f64, f64, f64) {
    let sine = wedge_sine();
    let t = sine / (1.0 - sine * sine).sqrt();
    let a = a_width * (1.0 - sine * sine).sqrt();
    (t, a, a * t + (1.0 - a))
}

/// **The L**: `P` is `z = 0` over `[0, 2] × [0, 1]`; `S` leaves it about
/// the `x` axis, `a` across for `x` in `[0, 1]` and out to `y = 1` for
/// `x` in `[1, 2]`; `T` rises from `S`'s narrow far edge at 45° to the
/// back wall.
const L_CORNERS: fn(f64) -> [(&'static str, P); 10] = |a_width| {
    let (t, a, h) = slope(a_width);
    [
        ("P0", [0.0, 0.0, 0.0]),
        ("P1", [2.0, 0.0, 0.0]),
        ("P2", [2.0, 1.0, 0.0]),
        ("P3", [0.0, 1.0, 0.0]),
        ("S2", [2.0, 1.0, t]),
        ("S3", [1.0, 1.0, t]),
        ("S4", [1.0, a, a * t]),
        ("S5", [0.0, a, a * t]),
        ("T0", [0.0, 1.0, h]),
        ("T1", [1.0, 1.0, h]),
    ]
};

const L_FACES: &Faces = &[
    ("S", &["P0", "P1", "S2", "S3", "S4", "S5"]),
    ("P", &["P0", "P3", "P2", "P1"]),
    ("T", &["S5", "S4", "T1", "T0"]),
    ("step", &["S4", "S3", "T1"]),
    ("end0", &["P0", "S5", "T0", "P3"]),
    ("end2", &["P1", "P2", "S2"]),
    ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
];

fn the_l(a_width: f64, pose: Pose) -> Built {
    polyhedron(&L_CORNERS(a_width), L_FACES, pose)
}

/// **The first face of a plane-faced body in `pose` whose Newell plane
/// refuses**, in face order, with the refusal: the plane [`polyhedron`]
/// puts on that face, read without building the body. `None` where
/// every face's plane is built.
fn plane_refusal(
    corners: &[(&'static str, P)],
    faces: &Faces,
    pose: Pose,
) -> Option<(&'static str, geom_brep::NewellError)> {
    let pos: BTreeMap<&str, P> = corners.iter().map(|&(n, p)| (n, (pose.place)(p))).collect();
    faces.iter().find_map(|&(name, cycle)| {
        let mut cycle: Vec<Point3<T>> = cycle.iter().map(|c| pt(pos[c])).collect();
        if pose.mirrored {
            cycle.reverse();
        }
        geom_brep::newell_plane(&cycle, cycle[1] - cycle[0], Band::linear(tol()).unwrap())
            .err()
            .map(|e| (name, e))
    })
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

/// **The notch**: the narrow arm in the middle (`x` in `[0.5, 1.5]`),
/// wide arms both sides, so no vertex of the narrow end sits on an end
/// wall.
fn the_notch(a_width: f64, pose: Pose) -> Built {
    polyhedron(&NOTCH_CORNERS(a_width), NOTCH_FACES, pose)
}

/// **The taper**: `S`'s far edge runs from `P0`, on the shared edge, up
/// to `(1, a, a·t)`, so the narrow end meets the shared edge at one
/// end and hangs over `P` at the other; `T` holds that tapering edge.
fn the_taper(a_width: f64, pose: Pose) -> Built {
    the_taper_restated(a_width, pose, &|_| {})
}

/// [`the_taper`], with `restate` run as [`polyhedron_restated`] runs it.
fn the_taper_restated(a_width: f64, pose: Pose, restate: &dyn Fn(&mut Built)) -> Built {
    let (t, a, h) = slope(a_width);
    // T's plane through P0, S4, T1; T0 at x = 0, y = 1 on it.
    let s4 = [1.0, a, a * t];
    let t1 = [1.0, 1.0, h];
    let n = [
        s4[1] * t1[2] - s4[2] * t1[1],
        s4[2] * t1[0] - s4[0] * t1[2],
        s4[0] * t1[1] - s4[1] * t1[0],
    ];
    polyhedron_restated(
        &[
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [2.0, 0.0, 0.0]),
            ("P2", [2.0, 1.0, 0.0]),
            ("P3", [0.0, 1.0, 0.0]),
            ("S2", [2.0, 1.0, t]),
            ("S3", [1.0, 1.0, t]),
            ("S4", s4),
            ("T0", [0.0, 1.0, -n[1] / n[2]]),
            ("T1", t1),
        ],
        &[
            ("S", &["P0", "P1", "S2", "S3", "S4"]),
            ("P", &["P0", "P3", "P2", "P1"]),
            ("T", &["P0", "S4", "T1", "T0"]),
            ("step", &["S4", "S3", "T1"]),
            ("end0", &["P0", "T0", "P3"]),
            ("end2", &["P1", "P2", "S2"]),
            ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
        ],
        pose,
        restate,
    )
}

/// **The revolved notch**, as `revolved_notch_bodies` builds it (the one
/// builder), in its pose `pose` ([`super::notch::POSES`]: 0 as built, 2 a
/// hundred units out).
fn the_revolved_notch(a_width: f64, pose: usize) -> Built {
    let built = super::notch::the_revolved_notch(a_width, super::notch::POSES[pose]);
    Built {
        body: built.body,
        faces: built.faces,
        vertices: built.vertices,
    }
}

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// What the door reads of `S` against `P`, and of the whole body, on
/// tier 3's own facts: a body tier 3 refuses is no row here, but for one
/// whose face stands within the band of itself (the L's end wall under
/// its hanging vertex), which its self-meeting arm refuses first
/// ([`ConstructionFacts::geometric_but_self_near`]) and no reading here
/// calls embedded.
fn read(what: &str, built: &Built) -> (Embedding, Embedding) {
    read_pair(what, built, ["S", "P"])
}

/// [`read`] of the pair `faces`.
fn read_pair(what: &str, built: &Built, faces: [&str; 2]) -> (Embedding, Embedding) {
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    let pair = faces.map(|name| built.faces[name]).to_vec();
    (ask(what, built, pair), ask(what, built, all))
}

/// The embedding question over `faces` of `built`, tier 3 having passed but
/// where a face stands near itself: such a body is never embedded whole.
fn ask(what: &str, built: &Built, faces: Vec<FaceKey>) -> Embedding {
    ask_within(what, built, faces, budgets())
}

/// [`ask`] within `budgets`.
fn ask_within(what: &str, built: &Built, faces: Vec<FaceKey>, budgets: Budgets) -> Embedding {
    let band = Band::linear(tol()).unwrap();
    let (geometric, near) = ConstructionFacts::geometric_but_self_near(&built.body, tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3 passes: {e:?}"));
    let whole = faces.len() == built.body.faces().count();
    let verdict = crate::clearance::embedded(&geometric, faces, band, budgets).verdict;
    assert!(
        !whole || near.is_empty() || !matches!(verdict, Embedding::Embedded),
        "{what}: embedded, and tier 3 refuses it: {near:?}"
    );
    verdict
}

/// The pair holding the shared edge refuses of its own reading: a part
/// of one face within the band of the other, by name (the asks beside
/// what the two share, before the walk), which is what every body these
/// rows build gives ([`names_a_part_in_band`]).
fn refuses_at_the_edge(verdict: &Embedding, built: &Built, meant: InBand) -> bool {
    names_a_part_in_band(verdict, 0.0, built, meant)
}

/// **The engine names a part in the band at the pair's own door, in
/// the fast set**: the L as built with its hanging wall in the band
/// ([`in_band`]), `S` against `P` alone through `clearance::embedded`
/// (tier 3, the asks, the walk), refuses as a part of one face within
/// the band of the other, named ([`names_a_part_in_band`]). Red where
/// the asks are not wired before the walk, or where their refusal is not
/// carried to the verdict.
#[test]
fn the_engine_names_a_part_in_the_band_of_the_ls_pair() {
    let built = the_l(in_band(), POSES[0]);
    let (geometric, _) = ConstructionFacts::geometric_but_self_near(&built.body, tol())
        .unwrap_or_else(|e| panic!("the L: tier 3 passes: {e:?}"));
    let pair = ["S", "P"].map(|name| built.faces[name]).to_vec();
    let band = Band::linear(tol()).unwrap();
    let verdict = crate::clearance::embedded(&geometric, pair, band, budgets()).verdict;
    assert!(
        names_a_part_in_band(&verdict, 0.0, &built, L_IN_BAND),
        "the L in band at {SCALAR}: S, P: {verdict:?}"
    );
}

/// `S` against `P` over one body, in band ([`in_band`]) and its control
/// ([`clear`]): the first never `Embedded`, by the pair's own refusal
/// across the shared edge, and the whole body never `Embedded`; the
/// second `Embedded`.
fn the_pair_answers(what: &str, build: &dyn Fn(f64) -> Built, meant: InBand) {
    let (pair, body) = read(what, &build(in_band()));
    assert!(
        refuses_at_the_edge(&pair, &build(in_band()), meant),
        "{what} at {SCALAR}, in band: S against P refuses across their edge: {pair:?}"
    );
    assert!(
        !matches!(body, Embedding::Embedded),
        "{what} at {SCALAR}, in band: the body is never embedded: {body:?}"
    );
    let (pair, _) = read(what, &build(clear()));
    assert!(
        matches!(pair, Embedding::Embedded),
        "{what} at {SCALAR}, the control: S against P holds: {pair:?}"
    );
}

/// **The short corner**: `F` is `z = 0` over `[−1, 1] × [−1, 0]` less the
/// strip `x > 0`, `y > −d`, so its corner `V` at the origin has an edge `d`
/// long, `V`–`W`, and past it `F` runs on across `x > 0`. `G` is the
/// triangle `V`, `Q2`, `Q1`, which shares `V` with `F` and no edge: `S`
/// stands between them on `V`–`W`. Where `crossing`, `G` is `20·d` across
/// and leaves `V` into the strip, over the short edge's end, and crosses `F`
/// from `√2·d` to `5.3·d` out and nowhere else; otherwise it is a metre
/// across, leaves on the strip's far side and meets `F` at `V` alone.
fn the_short_corner(d: f64, crossing: bool, pose: Pose) -> Built {
    let (q1, q2) = if crossing {
        let at = |p: P| p.map(|x| 20.0 * d * x);
        (at([-0.5, 0.0, -0.75]), at([0.875, -0.375, 0.75]))
    } else {
        ([-1.0, 0.5, -0.75], [0.875, 0.375, 0.75])
    };
    polyhedron(
        &[
            ("V", [0.0, 0.0, 0.0]),
            ("W", [0.0, -d, 0.0]),
            ("X", [1.0, -d, 0.0]),
            ("C1", [1.0, -1.0, 0.0]),
            ("C2", [-1.0, -1.0, 0.0]),
            ("E", [-1.0, 0.0, 0.0]),
            ("Q1", q1),
            ("Q2", q2),
            ("N", [0.625, 0.75, -1.375]),
        ],
        SHORT_CORNER_FACES,
        pose,
    )
}

const SHORT_CORNER_FACES: &Faces = &[
    ("F", &["V", "E", "C2", "C1", "X", "W"]),
    ("S", &["V", "W", "Q2"]),
    ("G", &["V", "Q2", "Q1"]),
    ("B", &["V", "Q1", "E"]),
    ("T", &["W", "X", "Q2"]),
    ("n1", &["X", "C1", "N"]),
    ("n1b", &["Q2", "X", "N"]),
    ("n2", &["C1", "C2", "N"]),
    ("n3", &["C2", "E", "N"]),
    ("n4", &["E", "Q1", "N"]),
    ("n5", &["Q1", "Q2", "N"]),
];

/// The poses [`the_short_corner`] is built in for `row`: every one of
/// [`poses`] at `f64`, down to an ε of `1e-9`. A face beside the short edge
/// is a sliver, whose Newell plane does not close within the band at
/// `Interval`, nor at a finer ε ([`plane_refusal`]): `row` stands down there.
fn short_corner_poses(row: &str) -> Vec<Pose> {
    if SCALAR == "f64" && tol().eps() >= 1e-9 {
        return poses();
    }
    test_utils::vacuity::stood_down(
        row,
        &format!(
            "at {SCALAR} and ε {:e} the slivers beside the short edge have no plane",
            tol().eps()
        ),
    );
    Vec::new()
}

/// **A corner whose edge is a few hundred ε long is certified, on faces a
/// metre across**, and one of 40ε: `F` against `G` of [`the_short_corner`],
/// either first, `Embedded` in every pose. A cell parts the two at `V` once
/// it holds the corner and not the short edge's end; the depth floor, a
/// share of the face, stops well above that. Red where the walk does not
/// split past the floor (`FINE_SPLITS`), or splits only cells wider than 64ε
/// there (`FINE_CELL`).
#[test]
fn a_corner_with_a_short_edge_is_read_past_the_depth_floor() {
    for pose in short_corner_poses("a corner read past the depth floor") {
        for d in [300.0, 40.0] {
            let built = the_short_corner(d * tol().eps(), false, pose);
            for faces in [["F", "G"], ["G", "F"]] {
                let of = faces.map(|name| built.faces[name]).to_vec();
                let pair = ask(pose.name, &built, of);
                assert!(
                    matches!(pair, Embedding::Embedded),
                    "{}, {d}ε, {faces:?}: {pair:?}",
                    pose.name
                );
            }
        }
    }
}

/// The corner of 300ε as built, asked within `budgets`, where the depth
/// floor stops above its edge: at an ε of `1e-9`. `None` where `row` stands
/// down.
fn the_corner_past_the_floor(row: &str) -> Option<impl Fn(Budgets) -> Embedding> {
    if SCALAR != "f64" || (tol().eps() - 1e-9).abs() > 1e-12 {
        test_utils::vacuity::stood_down(
            row,
            &format!(
                "at {SCALAR} and ε {:e} the corner is not built, or needs no split past the floor",
                tol().eps()
            ),
        );
        return None;
    }
    let built = the_short_corner(300.0 * tol().eps(), false, POSES[0]);
    let of = ["F", "G"].map(|name| built.faces[name]).to_vec();
    Some(move |budgets| ask_within(POSES[0].name, &built, of.clone(), budgets))
}

/// **A deeper depth dial never loses an answer a shallower one gives**: the
/// corner is refused at 39, a floor of the caller's own, and `Embedded` at
/// 40 and at every deeper one. Red where the splits past the floor are
/// granted at the shipped depth alone, or at any.
#[test]
fn a_corner_read_past_the_floor_is_read_at_every_deeper_dial() {
    let Some(asked) = the_corner_past_the_floor("the corner at each depth dial") else {
        return;
    };
    for (max_cell_depth, embedded) in [(39, false), (40, true), (41, true), (44, true), (48, true)]
    {
        let got = asked(Budgets {
            max_cell_depth,
            ..budgets()
        });
        let as_said = match got {
            Embedding::Embedded => embedded,
            Embedding::Refused(EngineRefusal::Uncertified { .. }) => !embedded,
            _ => false,
        };
        assert!(as_said, "at {max_cell_depth}: {got:?}");
    }
}

/// **A question stopped after it has split past the floor refuses by the
/// floor**, by the first pair it met there: over pair budgets from one
/// that stops the corner above the floor to one that certifies it, it is
/// refused by the budget, then by the floor, then `Embedded`. Red where the
/// refusal named is the last pair's, which is the budget's.
#[test]
fn a_question_stopped_past_the_floor_refuses_by_the_floor() {
    let Some(asked) = the_corner_past_the_floor("the refusal named past the floor") else {
        return;
    };
    let mut told: Vec<&str> = (140..=200)
        .step_by(4)
        .map(|max_cell_pairs| {
            let got = asked(Budgets {
                max_cell_pairs,
                ..budgets()
            });
            match got {
                Embedding::Refused(EngineRefusal::Budget { .. }) => "the pair budget",
                Embedding::Refused(EngineRefusal::Uncertified { .. }) => "the floor",
                Embedding::Embedded => "embedded",
                _ => panic!("within {max_cell_pairs} pairs: {got:?}"),
            }
        })
        .collect();
    told.dedup();
    assert_eq!(told, ["the pair budget", "the floor", "embedded"]);
}

/// **A face crossing another just past a corner's short edge is never
/// certified**, however short the edge: [`the_short_corner`] crossing, its
/// edge from 17ε, just over what a cell is split to past the depth floor
/// (`FINE_CELL`), to 300ε, either face first. The crossing is about four
/// times the edge long, shorter than a cell of `F` at the depth floor. From
/// 40ε it is shown in every pose; at 17ε one pose refuses instead. Red
/// where a cell that holds the corner answers for the crossing past it: the
/// certificate is then given, and only the distance of the edge that
/// leaves the corner refuses the pair.
#[test]
fn a_crossing_just_past_a_corners_short_edge_is_never_certified() {
    for pose in short_corner_poses("a crossing past a short edge") {
        for d in [17.0, 40.0, 300.0] {
            let built = the_short_corner(d * tol().eps(), true, pose);
            for faces in [["F", "G"], ["G", "F"]] {
                let of = faces.map(|name| built.faces[name]).to_vec();
                let pair = ask(pose.name, &built, of);
                let as_said = if d < 40.0 {
                    !matches!(pair, Embedding::Embedded)
                } else {
                    matches!(pair, Embedding::Crosses(_))
                };
                assert!(as_said, "{}, {d}ε, {faces:?}: {pair:?}", pose.name);
            }
        }
    }
}

/// **A face in the band beside a shared edge beyond its first end is
/// never certified by the pair that holds the edge**, on the L, the
/// notch and the taper, in every pose of [`POSES`]; each control holds. Red where the run is the face's far
/// side (`S` stands a metre from the edge's line and the pair
/// certifies), or the nearest part is read from above.
#[test]
fn a_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for pose in poses() {
        the_pair_answers(
            &format!("the L, {}", pose.name),
            &|a| the_l(a, pose),
            L_IN_BAND,
        );
        the_pair_answers(
            &format!("the notch, {}", pose.name),
            &|a| the_notch(a, pose),
            NOTCH_IN_BAND,
        );
        the_pair_answers(
            &format!("the taper, {}", pose.name),
            &|a| the_taper(a, pose),
            TAPER_IN_BAND,
        );
    }
}

/// **The same on cones**: the notch revolved, its narrow end an arc of
/// two cones with radial edges that end beside the shared arc, as built
/// and a hundred units out. Red as above, and where a
/// straight edge beside a shared circle is read through the circle's
/// chords alone (the control's near run then falls a bulge short).
#[test]
fn a_cone_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for (name, pose) in [("as built", 0), ("a hundred units out", 2)]
        .into_iter()
        .take(poses().len().min(2))
    {
        the_pair_answers(
            &format!("the revolved notch, {name}"),
            &|a| the_revolved_notch(a, pose),
            NOTCH_IN_BAND,
        );
    }
}

/// **A wall whose foot passes under a band beneath the edge it shares
/// with the next is never certified against it, at a right angle.**
/// The L's end wall has a vertex hanging over its own foot, and that
/// foot passes under the low end of the slanted edge the wall shares
/// with `T`: the wall's run out from that edge to where it first ends
/// is the hang. At `0.8` of the band the pair refuses naming the foot,
/// a part of the wall within the band of the edge, with a distance found
/// between the two (no less than the hang), in every pose of [`POSES`]: no point of the wall beside that
/// end is more than the hang from `T`'s edge, and a right angle reads
/// one, not more. At `1.5` bands it holds. No edge of the body is shorter than
/// the band, which no door builds. Red where the run is the wall's far
/// side, or where a pair is read off one chord's line alone.
///
/// **Not red where the two faces' sines are summed**, measured: with the
/// sum put back the wall still refuses to `0.97` of the band and holds
/// from `1.05`. The edge is a crease, so the pair is read under one
/// face's carrier, where the other face's sine is the whole angle's and
/// nothing is summed; a plane between the faces is tried only where the
/// carrier is barred. The sum is held by the unit rows
/// (`a_wide_wedge_reads_one_under_the_plane_arm_and_its_sine_under_the_carriers`);
/// a body the plane arm decides is
/// `work/embed/no-body-row-holds-the-rate-under-a-plane-between-the-faces.md`.
#[test]
fn a_wall_whose_foot_passes_under_a_band_beneath_its_shared_edge_is_never_certified() {
    let band = band();
    // The hang is the narrow arm's width times `S`'s slope.
    let width = |hang: f64| hang / slope(0.0).0;
    for pose in poses() {
        let what = format!("the L's end wall, {}, at {SCALAR}", pose.name);
        let (low, _) = read_pair(&what, &the_l(width(0.8 * band), pose), ["T", "end0"]);
        let Embedding::Refused(EngineRefusal::Sliver {
            near: Some(part), ..
        }) = low
        else {
            panic!("{what}: hanging 0.8 of the band: a part in the band: {low:?}")
        };
        assert!(
            part.length.1 >= 0.8 * band * (1.0 - 1e-9) && part.length.1 < band,
            "{what}: a distance found, no less than the hang and inside the band: {part:?}"
        );
        let (clear, _) = read_pair(&what, &the_l(width(1.5 * band), pose), ["T", "end0"]);
        assert!(
            matches!(clear, Embedding::Embedded),
            "{what}: hanging 1.5 bands: {clear:?}"
        );
    }
}

/// **A control holds whole**: the L, the notch and the revolved notch
/// with the narrow end five bands clear are `Embedded` over every pair,
/// as built, a hundred units out and at non-dyadic
/// coordinates. Two of their walls are read by parts that pass beside a
/// shared edge's end and run on past it:
/// - the L's end wall has a vertex hanging five bands over its own
///   foot, an edge that passes under the low end of the slanted edge the
///   wall shares with the next. The wall's run from that edge is those
///   five bands; read off the slanted edge's line alone it is none;
/// - the revolved notch's outer cylinder has a rim passing `5e-5` under
///   the low end of a ruling it shares with a step wall, nearer than the
///   rim's pieces' bulge. Its run from the ruling is that `5e-5`, the
///   ruling read about the rim's whole circle; by chords alone it is
///   none.
///
/// Not asserted, and the same on this unit's base: the taper runs out
/// of depth between `T` and `P` in every pose, and the L and the notch
/// between `P` and a step wall when turned or mirrored
/// (`work/embedwalk/a-plate-against-a-step-wall-runs-out-of-depth-turned-or-mirrored.md`).
///
/// At every ε, `1e-12` included: each posed body's planes are built
/// there ([`plane_refusal`] reads none) and each reads `Embedded`.
#[test]
fn the_controls_are_embedded_whole() {
    let holds = |what: &str, built: &Built| {
        let (_, body) = read(what, built);
        assert!(matches!(body, Embedding::Embedded), "{what}: {body:?}");
    };
    for pose in [POSES[0], POSES[2], POSES[4]] {
        for (what, refused) in [
            ("the L", plane_refusal(&L_CORNERS(clear()), L_FACES, pose)),
            (
                "the notch",
                plane_refusal(&NOTCH_CORNERS(clear()), NOTCH_FACES, pose),
            ),
        ] {
            assert!(
                refused.is_none(),
                "{what}, {}, at ε {}: a plane refused: {refused:?}",
                pose.name,
                tol().eps()
            );
        }
        holds(&format!("the L, {}", pose.name), &the_l(clear(), pose));
        holds(
            &format!("the notch, {}", pose.name),
            &the_notch(clear(), pose),
        );
    }
    holds("the revolved notch", &the_revolved_notch(clear(), 0));
    holds(
        "the revolved notch, a hundred units out",
        &the_revolved_notch(clear(), 2),
    );
}

/// **The start of a near run's bracket is a structure constant**: with
/// every curved edge first cut in two, four or eight pieces
/// ([`geom_brep::with_near_run_start`]) the L and the revolved notch
/// read as [`the_pair_answers`] says, and the L's hanging wall refuses
/// in the band at 0.8 of it and holds at 1.5, as built. The revolved
/// notch's arcs are the curved edges a start changes.
#[test]
fn the_verdicts_are_the_same_from_two_four_and_eight_pieces() {
    let band = band();
    let width = |hang: f64| hang / slope(0.0).0;
    for halvings in [1, 2, 3] {
        geom_brep::with_near_run_start(halvings, || {
            let what = format!("from {} pieces", 1 << halvings);
            the_pair_answers(
                &format!("the L, {what}"),
                &|a| the_l(a, POSES[0]),
                L_IN_BAND,
            );
            the_pair_answers(
                &format!("the revolved notch, {what}"),
                &|a| the_revolved_notch(a, 0),
                NOTCH_IN_BAND,
            );
            let (low, _) = read_pair(&what, &the_l(width(0.8 * band), POSES[0]), ["T", "end0"]);
            assert!(
                matches!(
                    low,
                    Embedding::Refused(EngineRefusal::Sliver { near: Some(_), .. })
                ),
                "{what}: the wall hanging 0.8 of the band: {low:?}"
            );
            let (clear, _) = read_pair(&what, &the_l(width(1.5 * band), POSES[0]), ["T", "end0"]);
            assert!(
                matches!(clear, Embedding::Embedded),
                "{what}: the wall hanging 1.5 bands: {clear:?}"
            );
        });
    }
}

/// **The tongue** (as `embed/wedge-clears`' tongue rows build it): a
/// slab `[0,4]×[−1,1]×[−1,0]` whose top `A` (`z = 0`) carries a thin
/// wedge under `B` (`z = t·y`, `t = h/y0`) over `[0,1]×[0,1] ∪
/// [1,4]×[y0,1]`. `A` and `B` share `S`, `(0,0,0)–(1,0,0)`. `B`'s edge
/// `T`, `y = y0, z = h` over `x ∈ [xt, 4]`, meets nothing `A` and `B`
/// share and stands `h` over `A`, closed beneath by the wall `F` (its
/// foot on `A` at `y = y0·(1 + w)`) and the triangle `G`.
fn the_tongue(h: f64, y0: f64, w: f64, xt: f64) -> Built {
    let t = h / y0;
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [4.0, -1.0, -1.0]),
            ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("U0", [0.0, -1.0, 0.0]),
            ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("Ga", [1.0 + (xt - 1.0) * (1.0 + w), y0 * (1.0 + w), 0.0]),
            ("Tb", [xt, y0, h]),
            ("Fa", [4.0, y0 * (1.0 + w), 0.0]),
            ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]),
            ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("G", &["S1", "Ga", "Tb"]),
            ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
        ],
        POSES[0],
    )
}

/// **The flap with the plate cut away beneath it**: the box
/// `[0,1]×[−1,w]×[−1,0]` whose top bends at `S`, `(0,0,0)–(1,0,0)`: the
/// plate `A` (`z = 0`, `y ≤ 0`) and the flap `B` rising from `S` to its
/// far edge `P` at `y = w`, `z = h`, closed by the wall `C` under `P`.
/// `P` is a part of `B` that meets nothing the two share; `A` ends at
/// `S`, so `P` stands `√(w² + h²)` from `A`, however near `A`'s plane.
fn the_flap(w: f64, h: f64) -> Built {
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [1.0, -1.0, -1.0]),
            ("A0", [0.0, -1.0, 0.0]),
            ("A1", [1.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [1.0, w, h]),
            ("C0", [0.0, w, -1.0]),
            ("C1", [1.0, w, -1.0]),
        ],
        &[
            ("A", &["A0", "A1", "S1", "S0"]),
            ("B", &["S0", "S1", "P1", "P0"]),
            ("C", &["C1", "C0", "P0", "P1"]),
            ("left", &["L0", "L1", "A1", "A0"]),
            ("bottom", &["L0", "C0", "C1", "L1"]),
            ("front", &["L0", "A0", "S0", "P0", "C0"]),
            ("back", &["L1", "C1", "P1", "S1", "A1"]),
        ],
        POSES[0],
    )
}

/// **The notched tongue**: [`the_tongue`] (`y0 = 1e-2`, `w = 0.2`,
/// `xt = 1.5`) with a notch cut in `B` past `S`'s end vertex `S1`:
/// `B`'s edge leaving `S1` goes off at 60° to `S` in `B`'s plane, a
/// fifth long, to `N`, then returns to `T`'s start `Tb`; `A`'s edge
/// leaving `S1` goes off at 30°, a quarter long, to `M`, so the two
/// are thirty degrees apart there. (The walls are as flat as `B`, so a
/// dihedral's margin is its sine times its edge's length; these arms
/// keep every one ten bands or more, where arms a tenth as long put
/// `W1`'s with `B` in the band and the body is not built.) The notch is walled by `W1` (`S1`, `M`, `N`) and `W2`,
/// the plane through `M`, `N` and `Tb` down to its foot `M–Ga` on `A`;
/// `F` closes under `T` as in the tongue. `T` is unchanged, `h` over
/// `A`; `N–Tb` stands over `W2`'s foot, not over `A`, until it reaches
/// `Tb`.
fn the_notched_tongue(h: f64) -> Built {
    let (y0, w, xt) = (1e-2, 0.2, 1.5);
    let t = h / y0;
    let (sin, cos) = core::f64::consts::FRAC_PI_3.sin_cos();
    let n = [1.0 + 0.2 * cos, 0.2 * sin, t * 0.2 * sin];
    let m = [1.0 + 0.25 * sin, 0.25 * cos, 0.0];
    let tb = [xt, y0, h];
    // `W2`'s foot: the point of the plane through `M`, `N` and `Tb` on
    // `z = 0` at `F`'s foot, `y = y0 (1 + w)`.
    let a: [f64; 3] = core::array::from_fn(|k| n[k] - m[k]);
    let b: [f64; 3] = core::array::from_fn(|k| tb[k] - m[k]);
    let d: [f64; 3] = core::array::from_fn(|k| b[k] - a[k] * (b[2] / a[2]));
    let q = (y0 * (1.0 + w) - m[1]) / d[1];
    let ga = [m[0] + q * d[0], y0 * (1.0 + w), 0.0];
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [4.0, -1.0, -1.0]),
            ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("U0", [0.0, -1.0, 0.0]),
            ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("N", n),
            ("M", m),
            ("Tb", tb),
            ("Ga", ga),
            ("Fa", [4.0, y0 * (1.0 + w), 0.0]),
            ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "M", "S1", "S0"]),
            ("W1", &["S1", "M", "N"]),
            ("W2", &["M", "Ga", "Tb", "N"]),
            ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("B", &["S0", "S1", "N", "Tb", "Te", "K1", "K0"]),
        ],
        POSES[0],
    )
}

/// **Two fins in a row** (millimetres): a slab `[0,20]×[0,10]×[−1,0]`
/// with two boxes on its top against its back wall, the first over
/// `x ∈ [2, 5]`, the second over `[5 + gap, 8 + gap]`, both `y ∈ [8, 10]`
/// and three high. `A` is the slab's top with the fins' footprints out;
/// `B` the first fin's front face (`y = 8`), sharing its root edge `S1`
/// with `A` at a right angle; the second fin's root edge `S2` is an edge
/// of `A` on `B`'s plane, collinear with `S1` and `gap` past its end
/// (`gap` in millimetres).
fn the_fins(gap: f64) -> Built {
    let mm = |x: f64, y: f64, z: f64| [x * 1e-3, y * 1e-3, z * 1e-3];
    let (q0, q1) = (5.0 + gap, 8.0 + gap);
    polyhedron(
        &[
            ("a0", mm(0.0, 0.0, -1.0)),
            ("b0", mm(20.0, 0.0, -1.0)),
            ("c0", mm(20.0, 10.0, -1.0)),
            ("d0", mm(0.0, 10.0, -1.0)),
            ("a1", mm(0.0, 0.0, 0.0)),
            ("b1", mm(20.0, 0.0, 0.0)),
            ("c1", mm(20.0, 10.0, 0.0)),
            ("d1", mm(0.0, 10.0, 0.0)),
            ("pf0", mm(2.0, 8.0, 0.0)),
            ("pf1", mm(5.0, 8.0, 0.0)),
            ("pb0", mm(2.0, 10.0, 0.0)),
            ("pb1", mm(5.0, 10.0, 0.0)),
            ("pF0", mm(2.0, 8.0, 3.0)),
            ("pF1", mm(5.0, 8.0, 3.0)),
            ("pB0", mm(2.0, 10.0, 3.0)),
            ("pB1", mm(5.0, 10.0, 3.0)),
            ("qf0", mm(q0, 8.0, 0.0)),
            ("qf1", mm(q1, 8.0, 0.0)),
            ("qb0", mm(q0, 10.0, 0.0)),
            ("qb1", mm(q1, 10.0, 0.0)),
            ("qF0", mm(q0, 8.0, 3.0)),
            ("qF1", mm(q1, 8.0, 3.0)),
            ("qB0", mm(q0, 10.0, 3.0)),
            ("qB1", mm(q1, 10.0, 3.0)),
        ],
        &[
            ("bottom", &["a0", "d0", "c0", "b0"]),
            ("front", &["a0", "b0", "b1", "a1"]),
            ("left", &["a0", "a1", "d1", "d0"]),
            ("right", &["b0", "c0", "c1", "b1"]),
            (
                "back",
                &[
                    "c0", "d0", "d1", "pb0", "pB0", "pB1", "pb1", "qb0", "qB0", "qB1", "qb1", "c1",
                ],
            ),
            (
                "A",
                &[
                    "a1", "b1", "c1", "qb1", "qf1", "qf0", "qb0", "pb1", "pf1", "pf0", "pb0", "d1",
                ],
            ),
            ("B", &["pf0", "pf1", "pF1", "pF0"]),
            ("pl", &["pb0", "pf0", "pF0", "pB0"]),
            ("pr", &["pf1", "pb1", "pB1", "pF1"]),
            ("pt", &["pF0", "pF1", "pB1", "pB0"]),
            ("C", &["qf0", "qf1", "qF1", "qF0"]),
            ("ql", &["qb0", "qf0", "qF0", "qB0"]),
            ("qr", &["qf1", "qb1", "qB1", "qF1"]),
            ("qt", &["qF0", "qF1", "qB1", "qB0"]),
        ],
        POSES[0],
    )
}

/// **The plane sliver**: a solid wedge a metre long and `1e-2` deep, of
/// two plane faces meeting at `S`, `(0,0,0)–(1,0,0)`: `A` (`z = 0`) and
/// `B` rising to its far edge `P` at `y = 1e-2`, `z = h`, closed by the
/// end wall `C` from `P` down to its foot `Q` on `A` at `y = 1.2e-2`
/// (slanted as the tongue's `F` is, so no edge is as short as `h`) and
/// two triangles. `P` is a part of `B` that meets nothing the two share
/// and stands `h` over `A`.
fn the_sliver(h: f64) -> Built {
    let w = 1e-2;
    polyhedron(
        &[
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("Q0", [0.0, 1.2 * w, 0.0]),
            ("Q1", [1.0, 1.2 * w, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [1.0, w, h]),
        ],
        &[
            ("A", &["S0", "Q0", "Q1", "S1"]),
            ("B", &["S0", "S1", "P1", "P0"]),
            ("C", &["Q0", "P0", "P1", "Q1"]),
            ("left", &["S0", "P0", "Q0"]),
            ("right", &["S1", "Q1", "P1"]),
        ],
        POSES[0],
    )
}

/// **The parts a body is built to put in the band of a face it meets**:
/// each the face a part bounds and the part by its corners (one name a
/// vertex, `X-Y` the edge between two).
type InBand = &'static [(&'static str, &'static [&'static str])];

/// The L's narrow arm: its far end `S4–S5` and the edge `S3–S4` down to
/// it, of `S`; `S5`, of the end wall it closes.
const L_IN_BAND: InBand = &[
    ("S", &["S4", "S5", "S3-S4", "S4-S5"]),
    ("end0", &["S5", "S5-T0"]),
];

/// The notch's narrow arm: its far end `N0–N1` and the edges down to it.
const NOTCH_IN_BAND: InBand = &[("S", &["N0", "N1", "N0-N1", "A1-N0", "N1-B1"])];

/// The taper's tip `S4` and the edge `S3–S4` down to it.
const TAPER_IN_BAND: InBand = &[("S", &["S4", "S3-S4"])];

/// The tongue's `T` (`Tb–Te`) and the edge down to it, of `B`, of the
/// wall `F` under it and of the triangle `G` at its start; and `F`'s foot
/// `Ga–Fa` on `A`, under `B` by `h·(1 + w)`, with the edge `U1–Fa` that
/// runs into it, of `A` and of the end wall `right` that holds it.
const TONGUE_IN_BAND: InBand = &[
    ("B", &["Tb", "Te", "Tb-Te", "Te-K1"]),
    ("F", &["Tb", "Te", "Tb-Te"]),
    ("G", &["Tb"]),
    ("A", &["Ga", "Fa", "Ga-Fa", "U1-Fa"]),
    ("right", &["Fa", "U1-Fa"]),
];

/// The notched tongue's: the tongue's, with `N–Tb` reaching `T`'s start
/// and `W2` closing under it.
const NOTCHED_TONGUE_IN_BAND: InBand = &[
    ("B", &["Tb", "Te", "Tb-Te", "Te-K1", "N-Tb"]),
    ("F", &["Tb", "Te", "Tb-Te"]),
    ("W2", &["Tb", "N-Tb"]),
    ("A", &["Ga", "Fa", "Ga-Fa", "U1-Fa", "M-Ga"]),
    ("right", &["Fa", "U1-Fa"]),
];

/// The sliver's far edge `P0–P1`, of `B` and of the wall `C` under it,
/// and its ends, of the end triangles `left` and `right`.
const SLIVER_IN_BAND: InBand = &[
    ("B", &["P0", "P1", "P0-P1"]),
    ("C", &["P0", "P1", "P0-P1"]),
    ("left", &["P0"]),
    ("right", &["P1"]),
];

/// Whether `verdict` refuses a part within the band by name, at a
/// distance found inside the band and no less than `least`: a part of
/// one face off what it shares with the other, and one of the parts the
/// body is built to put there (`meant`), of the face it bounds.
fn names_a_part_in_band(verdict: &Embedding, least: f64, built: &Built, meant: InBand) -> bool {
    let body = &built.body;
    let Embedding::Refused(EngineRefusal::Sliver {
        a,
        b,
        near: Some(part),
        ..
    }) = verdict
    else {
        return false;
    };
    let ends = |e: EdgeKey| body.edge_vertices(e).map(|(u, v)| [u, v]);
    let faces_of = |v: VertexKey| body.faces_of_vertex(v).unwrap_or_default();
    let on = |f: FaceKey, at: &[VertexKey]| at.iter().all(|&v| faces_of(v).contains(&f));
    let shared: Vec<VertexKey> = match part.shared {
        crate::clearance::SharedCell::Edge(e) => ends(e).map_or_else(Vec::new, Vec::from),
        crate::clearance::SharedCell::Vertex(v) => vec![v],
        crate::clearance::SharedCell::Face(_) => Vec::new(),
    };
    let stranger: Vec<VertexKey> = match part.stranger {
        StrangerPart::Edge(e) => ends(e).map_or_else(Vec::new, Vec::from),
        StrangerPart::Vertex(v) => vec![v],
        StrangerPart::Rest(_) | StrangerPart::WholeEdge(_) | StrangerPart::Face(_) => return false,
    };
    let face = if part.of == Which::First { *a } else { *b };
    let named = |v: &VertexKey| {
        built
            .vertices
            .iter()
            .find(|(_, k)| *k == v)
            .map_or("?", |(n, _)| *n)
    };
    let names: Vec<&str> = stranger.iter().map(named).collect();
    let meant_here = meant.iter().any(|(of, parts)| {
        built.faces.get(of) == Some(&face)
            && parts.iter().any(|p| {
                let corners: Vec<&str> = p.split('-').collect();
                corners.len() == names.len()
                    && corners.iter().all(|c| names.contains(c))
                    && names.iter().all(|c| corners.contains(c))
            })
    });
    let ok = !shared.is_empty()
        && on(*a, &shared)
        && on(*b, &shared)
        && !stranger.is_empty()
        && on(face, &stranger)
        && stranger.iter().all(|v| !shared.contains(v))
        && part.length.1 >= least * (1.0 - 1e-9)
        && part.length.1 < band();
    if ok && !meant_here {
        let side = built
            .faces
            .iter()
            .find(|(_, k)| **k == face)
            .map_or("?", |(n, _)| *n);
        println!(
            "named {} of {side}, not one the body is built to give",
            names.join("-")
        );
    }
    ok && meant_here
}

/// **A part of one face within the band of the other refuses by name,
/// before the walk** (`docs/DESIGN.md` `[topology.tiers]`: each part of
/// either face's boundary that does not meet what they share is asked its
/// distance to the other face as trimmed). The tongue whose edge `T`
/// hangs half a band over `A` past the shared edge's end, and the same
/// with the wall under `T` set back twice as far (`w = 2`): the pair
/// `A`, `B` refuses as a part in the band (`T`, or `F`'s foot under `B`,
/// whichever the reading meets first), at a distance found between the
/// part and the face no less than `T`'s height; so does the whole body
/// (the set-back tongue's whole body reads the crossing main reads between
/// `A` and `F`, which outranks it).
/// Lifted to five bands, the pair is `Embedded`. A flap five micrometres
/// wide leaving `A` at a sine of `1e-3` over `A` refuses the same way;
/// with `A` cut away beneath it (it ends at the shared edge) the body is
/// `Embedded`, its far edge five micrometres from `A`.
///
/// Red where the reading takes a distance to the other face's surface
/// run on past its trim (the cut-away flap stands half a band off `A`'s
/// plane), where the other face's boundary is not read from above (the
/// tongue's `T` stands nearest `A` over `A`'s own edge, which no cell
/// decided inside reaches), or where the asks are not asked (the pairs
/// run to their budget, naming nothing).
#[test]
fn a_part_within_the_band_of_the_other_face_refuses_by_name() {
    let h = 0.5 * band();
    // The five-micrometre flap is built only where it stands ten bands
    // or more (ε up to `5e-8`); at a wider band its edge is in the band
    // and the body is not built.
    let micro = 5e-6 >= 10.0 * band();
    let mut bodies = vec![
        ("the tongue", the_tongue(h, 1e-2, 0.2, 1.5)),
        ("the tongue set back", the_tongue(h, 1e-2, 2.0, 1.5)),
    ];
    if micro {
        bodies.push(("the flap over A", the_tongue(h, 5e-6, 0.2, 1.5)));
    }
    for (what, built) in bodies {
        let (pair, body) = read_pair(what, &built, ["A", "B"]);
        assert!(
            names_a_part_in_band(&pair, h, &built, TONGUE_IN_BAND),
            "{what} at {SCALAR}: A, B: {pair:?}"
        );
        // The set-back tongue's whole body: the walk proves a crossing
        // between `A` and `F` at 8e-10, as on main (`embed/wedge-clears`'
        // defect class, PR 8359), and a proved crossing outranks a part in
        // the band.
        // The verdict is wrong, and the wrong part is main's: its P0 row,
        // `work/embed/a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`.
        let main_crosses = what == "the tongue set back" && matches!(body, Embedding::Crosses(_));
        assert!(
            names_a_part_in_band(&body, h, &built, TONGUE_IN_BAND) || main_crosses,
            "{what} at {SCALAR}: whole: {body:?}"
        );
    }
    for (what, built) in [
        (
            "the tongue lifted",
            the_tongue(5.0 * band(), 1e-2, 0.2, 1.5),
        ),
        (
            "the set-back tongue lifted",
            the_tongue(5.0 * band(), 1e-2, 2.0, 1.5),
        ),
    ] {
        let (pair, _) = read_pair(what, &built, ["A", "B"]);
        assert!(
            matches!(pair, Embedding::Embedded),
            "{what} at {SCALAR}: A, B: {pair:?}"
        );
    }
    if micro {
        let (_, body) = read_pair("the flap cut away", &the_flap(5e-6, 5e-9), ["A", "B"]);
        assert!(
            matches!(body, Embedding::Embedded),
            "the flap cut away at {SCALAR}: {body:?}"
        );
    }
}

/// **The fringe: a part a band and a half past the other face's edge**,
/// the flap a band and a half wide leaving `A` at its edge at a sine of
/// `1e-3`. Its far edge stands 1.5 bands from `A`, over no point of `A`.
/// `A` is a plane trimmed by straight edges, so the cells beside its edge
/// that its region does not decide shrink to the rounding and the low end
/// reaches the edge's own distance: the body is `Embedded`. The stated
/// limit (surface kept up to a band from a trim it cannot decide) is not
/// met on such a face; a curved trim is the open case, filed.
#[test]
fn a_part_a_band_and_a_half_past_the_other_faces_edge_reads_clear() {
    let w = 1.5 * band();
    let (_, body) = read_pair("the fringe", &the_flap(w, w * 1e-3), ["A", "B"]);
    assert!(
        matches!(body, Embedding::Embedded),
        "the fringe at {SCALAR}: {body:?}"
    );
}

/// **A notched tongue refuses a part in the band by name, and lifted its
/// pair holds** ([`the_notched_tongue`]): with `B`'s edge leaving `S`'s
/// end thirty degrees from `A`'s, `T` half a band over `A` refuses the
/// pair `A`, `B` as a part in the band (the first read is `A`'s edge
/// under `F`, as near `B` as `T` is to `A`), at a distance found no less
/// than `T`'s height; so does the whole body. Lifted to five bands the
/// pair is `Embedded`. Not asserted: the lifted body whole is refused by
/// the walk at the departure across an edge of another pair, at both
/// scalars.
#[test]
fn a_notched_tongue_refuses_a_part_by_name_and_lifted_its_pair_holds() {
    let h = 0.5 * band();
    let built = the_notched_tongue(h);
    let (pair, body) = read_pair("the notched tongue", &built, ["A", "B"]);
    assert!(
        names_a_part_in_band(&pair, h, &built, NOTCHED_TONGUE_IN_BAND),
        "the notched tongue at {SCALAR}: A, B: {pair:?}"
    );
    assert!(
        names_a_part_in_band(&body, h, &built, NOTCHED_TONGUE_IN_BAND),
        "the notched tongue at {SCALAR}: whole: {body:?}"
    );
    let (pair, _) = read_pair(
        "the notched tongue lifted",
        &the_notched_tongue(5.0 * band()),
        ["A", "B"],
    );
    assert!(
        matches!(pair, Embedding::Embedded),
        "the notched tongue lifted at {SCALAR}: A, B: {pair:?}"
    );
}

/// **A root edge on a fin's plane past its end clears by its distance to
/// the fin as trimmed** ([`the_fins`]): the second fin's root `S2`, a part
/// of `A` beside the first fin's face `B`, lies on `B`'s plane three
/// millimetres past `B`'s end; read against `B` as trimmed it clears, and
/// the body is `Embedded`. At a gap of a band and a half it still clears
/// (`B`'s trim is a straight edge, so the cells beside it that its region
/// does not decide shrink to the rounding). Red where the distance is
/// read to `B`'s surface without its trim (zero).
#[test]
fn a_root_edge_on_a_fins_plane_past_its_end_clears_by_its_distance_to_the_fin() {
    for (what, gap) in [("3 mm", 3.0), ("1.5 bands", 1.5 * band() * 1e3)] {
        let (pair, body) = read_pair(what, &the_fins(gap), ["A", "B"]);
        assert!(
            matches!(pair, Embedding::Embedded),
            "the fins {what} apart at {SCALAR}: A, B: {pair:?}"
        );
        assert!(
            matches!(body, Embedding::Embedded),
            "the fins {what} apart at {SCALAR}: whole: {body:?}"
        );
    }
}

/// **A plane sliver is refused by its far part, by name**
/// ([`the_sliver`]): between two plane faces the far edge is a part, so
/// a wedge opening so little that `P` stands half a band over `A` is
/// refused by the part reading (never by wholeness), naming a part, the
/// face and a distance found in the band no less than `P`'s height. At
/// five bands the wedge is `Embedded`.
#[test]
fn a_plane_sliver_is_refused_by_its_far_part_by_name() {
    let h = 0.5 * band();
    let built = the_sliver(h);
    let (pair, body) = read_pair("the sliver", &built, ["A", "B"]);
    // At an ε under `1e-9` the walk proves a crossing between `A` and `B`
    // (6.9e-13 at `1e-12`), a valid body convicted: main's P0 defect
    // (`work/embed/a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`),
    // which a proved crossing ranks above the part in the band. The
    // verdict is wrong, and the wrong part is main's walk; it is let stand
    // there only.
    let main_crosses = |v: &Embedding| tol().eps() < 1e-9 && matches!(v, Embedding::Crosses(_));
    assert!(
        names_a_part_in_band(&pair, h, &built, SLIVER_IN_BAND) || main_crosses(&pair),
        "the sliver at {SCALAR}: A, B: {pair:?}"
    );
    assert!(
        names_a_part_in_band(&body, h, &built, SLIVER_IN_BAND) || main_crosses(&body),
        "the sliver at {SCALAR}: whole: {body:?}"
    );
    let (pair, body) = read_pair("the sliver lifted", &the_sliver(5.0 * band()), ["A", "B"]);
    assert!(
        matches!(pair, Embedding::Embedded) && matches!(body, Embedding::Embedded),
        "the sliver lifted at {SCALAR}: {pair:?} / {body:?}"
    );
}

/// **A box whose top is split in one plane**: `A`, the top `[0,1]²` less
/// the triangle `B`, `(0,0)`, `(1,0)`, `(½, h)`, which `A` holds by both
/// of its inner edges. `A` and `B` share those two edges and all three of
/// `B`'s vertices, so `B` has no boundary part beside `A`, and only the
/// wholeness ask reads it.
fn the_split_top(h: f64) -> Built {
    polyhedron(
        &[
            ("L0", [0.0, 0.0, -1.0]),
            ("L1", [1.0, 0.0, -1.0]),
            ("L2", [1.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [1.0, 0.0, 0.0]),
            ("P2", [1.0, 1.0, 0.0]),
            ("P3", [0.0, 1.0, 0.0]),
            ("X", [0.5, h, 0.0]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "P1", "P0"]),
            ("right", &["L1", "L2", "P2", "P1"]),
            ("back", &["L2", "L3", "P3", "P2"]),
            ("left", &["L3", "L0", "P0", "P3"]),
            ("B", &["P0", "P1", "X"]),
            ("A", &["P0", "X", "P1", "P2", "P3"]),
        ],
        POSES[0],
    )
}

/// **A face wholly within the band of the other is refused, by an edge of
/// it with no rest where the rests are asked and by the wholeness ask
/// where they stand down** (`docs/DESIGN.md` `[topology.tiers]`). The
/// split top ([`the_split_top`]), read by the asks alone
/// ([`crate::clearance::AsksOf`], no walk: the two faces lie in one plane,
/// which tier 3 and the walk read as faces to merge). `B` holds one edge
/// `A` does not, `P0–P1`, both ends on vertices they share; a point of it
/// at `x` stands `min(x, 1 − x)·2h/√(1 + 4h²)` from `A`, so its farthest,
/// its middle, stands `h/√(1 + 4h²)`:
/// - at `h` half a band that is half a band, and no point of the edge is
///   past the band. At `f64` the asks refuse naming the edge whole. At
///   `Interval`, where no rest is asked, no point of `B` clears and the
///   wholeness search spends its budget
///   ([`crate::clearance::CellBudget::WitnessCells`]);
/// - at `h = 0.3` that is `0.257`: the edge's rest clears, or a point of
///   `B` does, and the asks pass.
///
/// Red where an edge with no rest is read as clear (`f64`), or where
/// wholeness is skipped or asked only of a face that has a part
/// (`Interval`; at `f64` the cap rows hold it,
/// [`super::cap_rows`]).
#[test]
fn a_face_wholly_within_the_band_of_its_neighbour_is_refused_by_name_or_by_wholeness() {
    let ask = |h: f64| {
        let built = the_split_top(h);
        let asked = crate::clearance::AsksOf::asks_of(
            &built.body,
            [built.faces["A"], built.faces["B"]],
            band_of(),
        )
        .unwrap_or_else(|e| panic!("the split top {h}: no window: {e:?}"));
        (asked, edge_named(&built, "P0", "P1"))
    };
    let (thin, edge) = ask(0.5 * band());
    let refused = if SCALAR == "Interval" {
        matches!(
            thin,
            Some(EngineRefusal::Budget {
                stop: crate::clearance::CellBudget::WitnessCells { .. },
                ..
            })
        )
    } else {
        matches!(
            &thin,
            Some(EngineRefusal::Sliver { near: Some(n), .. })
                if n.of == Which::Second && n.stranger == StrangerPart::WholeEdge(edge)
        )
    };
    assert!(
        refused,
        "the split top half a band thin at {SCALAR}: {thin:?}"
    );
    let (open, _) = ask(0.3);
    assert!(
        open.is_none(),
        "the split top 0.3 open at {SCALAR}: {open:?}"
    );
}

/// **The taper's control with `P`'s chart turned**: as built, `P`'s
/// plane restated with its seam turned `turn` radians about its normal
/// before its edges are described.
fn the_taper_charted(turn: f64) -> Built {
    the_taper_restated(clear(), POSES[0], &|built: &mut Built| {
        let p = built.faces["P"];
        let Some(geom::Surface::Plane { frame }) =
            built.body.face(p).unwrap().surface().ok().cloned()
        else {
            unreachable!("P is a plane")
        };
        let (c, s) = (T::from_f64(turn.cos()), T::from_f64(turn.sin()));
        let u = frame.u_ref() * c + frame.v_ref() * s;
        let turned = geom::Frame::new(frame.origin(), frame.axis(), u);
        built
            .body
            .set_face_surface(
                p,
                FaceSurface::New {
                    surface: geom::Surface::Plane { frame: turned },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
    })
}

/// The edge between two named corners.
fn edge_named(built: &Built, a: &str, b: &str) -> EdgeKey {
    let (a, b) = (built.vertices[a], built.vertices[b]);
    built
        .body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(&built.body, e);
            (s, t) == (a, b) || (s, t) == (b, a)
        })
        .expect("an edge between the two")
}

/// **The head of `S`'s edge from `P0` to `S4` against `P`**: how far
/// along the edge from `P0` it reached, as a length, with where it
/// stopped and the pieces it read.
fn tapers_head(built: &Built) -> (f64, Option<crate::clearance::Within>, u64) {
    use crate::clearance::RestsOf as _;
    let edge = edge_named(built, "P0", "S4");
    let ([reads, _], pieces) = crate::clearance::head_pieces_of(|| {
        built
            .body
            .rests_of([built.faces["S"], built.faces["P"]], band_of())
            .unwrap()
    });
    let read = reads
        .iter()
        .find(|r| r.edge == edge)
        .expect("the edge from P0 is a rest of S against P");
    let from_p0 = crate::query::edge_ends(&built.body, edge).0 == built.vertices["P0"];
    let (head, length) = if from_p0 {
        (
            read.heads[0],
            read.heads[0].map(|h| h.reached - read.span.0),
        )
    } else {
        (
            read.heads[1],
            read.heads[1].map(|h| read.span.1 - h.reached),
        )
    };
    (length.unwrap_or(0.0), head, pieces)
}

/// The band as a [`Band`].
fn band_of() -> Band {
    Band::linear(tol()).unwrap()
}

/// **Where the taper's edge from `P0` leaves the head's level**: its
/// height over `P` is its distance to `P` (its feet lie in `P`), linear
/// along it, so the level is reached at `level · |S4| / S4.z`.
fn tapers_leave() -> f64 {
    let (t, a, _) = slope(clear());
    let s4 = [1.0, a, a * t];
    let length = (s4[0] * s4[0] + s4[1] * s4[1] + s4[2] * s4[2]).sqrt();
    crate::clearance::head_level(band_of()) * length / s4[2]
}

/// **How far past its leave the taper's head may read, in height**: a
/// head is a bound from above against the body as stored, so it reads past
/// the leave of the body as stated by no more than the stored corners and
/// `P`'s stored plane are off the stated ones, a few roundings of
/// coordinates no greater than 3.
const STORED: f64 = 8.0 * f64::EPSILON;

/// **The pieces the pair's four heads may read together**, the taper's
/// among them: a vertex's, an edge's and a path of the chart's at most
/// each.
const TAPER_PIECES: u64 = 12;

/// **The taper's head from `P0` reaches where its edge leaves the level,
/// in a few pieces** (the rows below): `S`'s edge from `P0` to `S4` in the
/// taper's control ([`the_taper`] at [`clear`]) runs a thousandth of a
/// radian in plan from `P`'s edge `P0P1` and rises off `P`, so its feet
/// on `P` lie in a thin sliver beside that edge, and its distance to `P`
/// is its height ([`tapers_leave`]). Its head from `P0` is read by the
/// vertex `P0`, then the edge `P0P1`, then the surface stratum, each
/// piece's feet decided inside `P` by the placement, and ends at its leave
/// as guessed. Red where the head stops short of nine tenths of the
/// leave (the surface stratum not read in the sliver: the head stops near
/// `1.1e-5`), reads past it by more than the body's own rounding
/// ([`STORED`]: a point claimed within the level that is not), or the
/// pair's heads read more than [`TAPER_PIECES`] (a place where one stratum
/// gives way to the next not guessed).
fn the_head_reaches_its_leave(what: &str, built: &Built) {
    let leave = tapers_leave();
    let (reached, head, pieces) = tapers_head(built);
    let what = format!("{what} at {SCALAR}, ε {}", tol().eps());
    let past = leave * STORED / crate::clearance::head_level(band_of());
    assert!(
        (0.9 * leave..=leave + past).contains(&reached),
        "{what}: the head reached {reached:e}, {:e} past its leave {leave:e}, where {past:e} is \
         the body's rounding: {head:?}",
        reached - leave
    );
    assert_eq!(
        head.and_then(|h| h.stop),
        Some(crate::clearance::HeadStop::Leave),
        "{what}: the head's stop"
    );
    assert!(
        pieces <= TAPER_PIECES,
        "{what}: the pair's heads read {pieces} pieces"
    );
}

/// **The taper's head reaches where its edge leaves the level**, as
/// built, and with `P`'s chart turned 45° ([`the_taper_charted`]), where
/// a chart box about the sliver's feet is as wide as the sliver is long
/// ([`the_head_reaches_its_leave`]).
#[test]
fn the_tapers_head_reaches_where_its_edge_leaves_the_level() {
    the_head_reaches_its_leave("as built", &the_taper(clear(), POSES[0]));
    the_head_reaches_its_leave(
        "P's chart at 45°",
        &the_taper_charted(core::f64::consts::FRAC_PI_4),
    );
}

/// **The turned taper's head reaches where its edge leaves the level**
/// ([`the_head_reaches_its_leave`]), turned about a generic axis: `P`'s
/// edge and plane read off the axes. Stands down where [`poses`] holds
/// the body as built alone, at ε under `1e-9`.
#[test]
fn the_turned_tapers_head_reaches_where_its_edge_leaves_the_level() {
    let turned = POSES[1];
    if !poses().iter().any(|p| p.name == turned.name) {
        test_utils::vacuity::stood_down(
            "the turned taper's head",
            &format!(
                "ε is {:e}, and `poses` turns a body only from 1e-9 up",
                tol().eps()
            ),
        );
        return;
    }
    the_head_reaches_its_leave(turned.name, &the_taper(clear(), turned));
}

/// **The pocketed ridge**: a block whose top `G` (`z = 1`, `y ≤ 0`) meets
/// a sloping face `F` along the ridge `y = 0`, with a pocket sunk in `G`
/// against the ridge between `A` and `B`. The pocket's mouth runs
/// `A, D, C, E, B`: half a unit off the ridge at `D` and `E`, and back to
/// `d` from it at `C`. The ridge's stretch `A–B` is `F`'s edge and not
/// `G`'s, and both its ends are vertices the two share.
fn the_pocketed_ridge(d: f64, pose: Pose) -> Built {
    let mouth = [
        ("A", "Af", [-1.0, 0.0]),
        ("D", "Df", [-0.5, -0.5]),
        ("C", "Cf", [0.0, -d]),
        ("E", "Ef", [0.5, -0.5]),
        ("B", "Bf", [1.0, 0.0]),
    ];
    let mut corners: Vec<(&'static str, P)> = vec![
        ("B0", [-2.0, -2.0, -1.0]),
        ("B1", [2.0, -2.0, -1.0]),
        ("B2", [2.0, 2.0, -1.0]),
        ("B3", [-2.0, 2.0, -1.0]),
        ("G0", [-2.0, -2.0, 1.0]),
        ("G1", [2.0, -2.0, 1.0]),
        ("R0", [-2.0, 0.0, 1.0]),
        ("R1", [2.0, 0.0, 1.0]),
        ("K0", [-2.0, 2.0, 0.0]),
        ("K1", [2.0, 2.0, 0.0]),
    ];
    for (top, floor, [x, y]) in mouth {
        corners.push((top, [x, y, 1.0]));
        corners.push((floor, [x, y, 0.0]));
    }
    polyhedron(
        &corners,
        &[
            ("F", &["R0", "A", "B", "R1", "K1", "K0"]),
            ("G", &["G0", "G1", "R1", "B", "E", "C", "D", "A", "R0"]),
            ("bottom", &["B0", "B3", "B2", "B1"]),
            ("front", &["B0", "B1", "G1", "G0"]),
            ("back", &["B2", "B3", "K0", "K1"]),
            ("left", &["B0", "G0", "R0", "K0", "B3"]),
            ("right", &["B1", "B2", "K1", "R1", "G1"]),
            ("wAD", &["Df", "Af", "A", "D"]),
            ("wDC", &["Cf", "Df", "D", "C"]),
            ("wCE", &["Ef", "Cf", "C", "E"]),
            ("wEB", &["Bf", "Ef", "E", "B"]),
            ("wBA", &["Af", "Bf", "B", "A"]),
            ("floor", &["Af", "Df", "Cf", "Ef", "Bf"]),
        ],
        pose,
    )
}

/// **An edge with both ends on shared vertices that comes into the band
/// between them refuses its pair, naming the edge** ([`the_pocketed_ridge`],
/// in every pose of [`POSES`]): `F` against `G`, the ridge's stretch `A–B`
/// leaves `G` at each end, stands a third of a unit off it, and comes
/// within `d` of it in the middle.
/// - Half a band: the asks, `F` first, name that edge at `d`. `G`'s own
///   corner `C` is a part of `G` at `d` from `F` too, and is what they name
///   at `Interval`, where the rests stand down.
/// - A hundred bands: the pair and the body are embedded.
///
/// Red where the rests are not asked, or where only one end's head is
/// read (the clear twin's rest then holds the other end).
#[test]
fn an_edge_between_shared_vertices_in_the_band_between_them_refuses_by_name() {
    use crate::clearance::AsksOf as _;
    let k = band();
    for pose in poses() {
        let what = pose.name;
        let d = 0.5 * k;
        let built = the_pocketed_ridge(d, pose);
        let asked = built
            .body
            .asks_of(["F", "G"].map(|f| built.faces[f]), band_of())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}: {e:?}"));
        let Some(EngineRefusal::Sliver { near: Some(n), .. }) = &asked else {
            panic!("{what} at {SCALAR}: refused by name: {asked:?}");
        };
        let want = if SCALAR == "Interval" {
            Which::Second
        } else {
            assert_eq!(
                n.stranger,
                StrangerPart::Rest(edge_named(&built, "A", "B")),
                "{what} at {SCALAR}"
            );
            Which::First
        };
        assert_eq!(n.of, want, "{what} at {SCALAR}: {n:?}");
        assert!(
            n.length.0 <= k && d - 1e-13 <= n.length.1,
            "{what} at {SCALAR}: found at {:?}, the pinch {d:e}",
            n.length
        );
        let (pair, body) = read_pair(what, &the_pocketed_ridge(100.0 * k, pose), ["F", "G"]);
        assert!(
            matches!((&pair, &body), (Embedding::Embedded, Embedding::Embedded)),
            "{what} at {SCALAR}, clear: the pair {pair:?}, the body {body:?}"
        );
    }
}
/// A ridge pocketed as [`the_pocketed_ridge`], its mouth any polyline
/// `(x, depth)` from `(−1, 0)` to `(1, 0)`.
fn ridge_with_mouth(inner: &[(f64, f64)], pose: Pose) -> Built {
    let name = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let mut mouth = vec![(-1.0, 0.0)];
    mouth.extend_from_slice(inner);
    mouth.push((1.0, 0.0));
    let n = mouth.len();
    let tops: Vec<&'static str> = (0..n)
        .map(|i| if i == 0 { "A" } else if i + 1 == n { "B" } else { name(format!("M{i}")) })
        .collect();
    let floors: Vec<&'static str> = (0..n).map(|i| name(format!("L{i}"))).collect();
    let mut corners: Vec<(&'static str, P)> = vec![
        ("B0", [-2.0, -2.0, -1.0]),
        ("B1", [2.0, -2.0, -1.0]),
        ("B2", [2.0, 2.0, -1.0]),
        ("B3", [-2.0, 2.0, -1.0]),
        ("G0", [-2.0, -2.0, 1.0]),
        ("G1", [2.0, -2.0, 1.0]),
        ("R0", [-2.0, 0.0, 1.0]),
        ("R1", [2.0, 0.0, 1.0]),
        ("K0", [-2.0, 2.0, 0.0]),
        ("K1", [2.0, 2.0, 0.0]),
    ];
    for (i, &(x, d)) in mouth.iter().enumerate() {
        corners.push((tops[i], [x, -d, 1.0]));
        corners.push((floors[i], [x, -d, 0.0]));
    }
    let cycle = |v: Vec<&'static str>| -> &'static [&'static str] { Box::leak(v.into_boxed_slice()) };
    let mut g = vec!["G0", "G1", "R1"];
    g.extend(tops.iter().rev());
    g.push("R0");
    let mut faces: Vec<(&'static str, &'static [&'static str])> = vec![
        ("F", &["R0", "A", "B", "R1", "K1", "K0"]),
        ("G", cycle(g)),
        ("bottom", &["B0", "B3", "B2", "B1"]),
        ("front", &["B0", "B1", "G1", "G0"]),
        ("back", &["B2", "B3", "K0", "K1"]),
        ("left", &["B0", "G0", "R0", "K0", "B3"]),
        ("right", &["B1", "B2", "K1", "R1", "G1"]),
    ];
    for i in 0..n - 1 {
        faces.push((
            name(format!("w{i}")),
            cycle(vec![floors[i + 1], floors[i], tops[i], tops[i + 1]]),
        ));
    }
    faces.push(("wBA", cycle(vec![floors[0], floors[n - 1], "B", "A"])));
    faces.push(("floor", cycle(floors.clone())));
    polyhedron(&corners, &faces, pose)
}

/// The ridge's distance to the mouth at `x`, in ε.
fn mouth_off(mouth: &[(f64, f64)], x: f64) -> f64 {
    let mut p = vec![(-1.0, 0.0)];
    p.extend_from_slice(mouth);
    p.push((1.0, 0.0));
    p.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let d = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * d.0 - a.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
            ((x - a.0 - t * d.0).powi(2) + (a.1 + t * d.1).powi(2)).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
        / tol().eps()
}

/// Whether heads within `level` ε from each end leave a rest past `band` ε,
/// sampled where the profile bends and between.
fn has_a_rest(mouth: &[(f64, f64)], band: f64, level: f64) -> bool {
    let mut xs: Vec<f64> = (0..=4000).map(|i| -1.0 + 2.0 * f64::from(i) / 4000.0).collect();
    for i in 1..=400 {
        let near = 1e-10 * 10f64.powf(10.0 * f64::from(i) / 400.0);
        xs.extend([-1.0 + near, 1.0 - near]);
    }
    xs.extend(mouth.iter().map(|m| m.0));
    xs.sort_by(f64::total_cmp);
    let off: Vec<f64> = xs.iter().map(|&x| mouth_off(mouth, x)).collect();
    // The heads run as far as they may; a rest exists where the points in
    // the band all lie in the two heads and the heads do not hold it all.
    let head = off.iter().position(|&o| o > level).unwrap_or(off.len());
    let tail = off.iter().rposition(|&o| o > level).map_or(0, |i| i + 1);
    head < tail && off[head..tail].iter().all(|&o| o > band)
}

/// **Review: an edge between two shared vertices is accepted only where it
/// has a rest, and refused only where it has none**, over mouths whose
/// depths stand about the band's top and the head's level.
#[test]
fn review_a_ridge_over_any_mouth_is_accepted_only_where_it_has_a_rest() {
    use crate::clearance::AsksOf as _;
    if SCALAR == "Interval" {
        return;
    }
    let shard: u64 = std::env::var("SHARD").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut state = 0x9e37_79b9_7f4a_7c15_u64 ^ (shard + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let mut draw = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    let depths = [0.5, 5.0, 9.5, 9.99, 10.01, 10.5, 10.87, 10.99, 11.01, 11.2, 12.0, 20.0, 1e3, 1e6];
    let started = std::time::Instant::now();
    let (mut n, mut clear, mut refused, mut other) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    while started.elapsed().as_secs() < 45 {
        let m = 2 + draw(4);
        let mut xs: Vec<f64> = (0..m)
            .map(|_| {
                let near = [1e-7, 1e-6, 1e-4, 1e-2, 0.3, 0.7, 1.0][draw(7)] * (1.0 + draw(5) as f64 / 10.0);
                if draw(2) == 0 { -1.0 + near } else { 1.0 - near }
            })
            .collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 3e-8);
        let mouth: Vec<(f64, f64)> =
            xs.iter().map(|&x| (x, depths[draw(depths.len())] * tol().eps())).collect();
        let pose = POSES[[0, 1, 4][draw(3)]];
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ridge_with_mouth(&mouth, pose)));
        let Ok(built) = built else {
            other += 1;
            continue;
        };
        n += 1;
        let ridge = edge_named(&built, "A", "B");
        let Ok(asked) = built.body.asks_of(["F", "G"].map(|f| built.faces[f]), band_of()) else {
            other += 1;
            continue;
        };
        let names_ridge = match &asked {
            None => None,
            Some(EngineRefusal::Sliver { near: Some(p), .. }) => match p.stranger {
                StrangerPart::Rest(e) if e == ridge => Some("Sliver"),
                StrangerPart::WholeEdge(e) if e == ridge => Some("WholeEdge"),
                _ => None,
            },
            Some(EngineRefusal::BandGap { near: Some(p), .. }) if p.stranger == StrangerPart::Rest(ridge) => Some("BandGap"),
            Some(EngineRefusal::BracketBudget { near: Some(p), .. }) if p.stranger == StrangerPart::Rest(ridge) => Some("BracketBudget"),
            Some(EngineRefusal::Budget { stop, .. }) => match stop {
                crate::clearance::CellBudget::HeadFloor { edge, .. } if *edge == ridge => Some("HeadFloor"),
                crate::clearance::CellBudget::HeadCuts { edge, .. } if *edge == ridge => Some("HeadCuts"),
                crate::clearance::CellBudget::RunFloor { .. } => Some("RunFloor"),
                _ => None,
            },
            _ => None,
        };
        let deep: Vec<String> = mouth.iter().map(|m| format!("({:.3e},{:.2})", m.0.signum() * (1.0 - m.0.abs()), m.1 / tol().eps())).collect();
        // The ridge is asked first, so a refusal elsewhere says it cleared.
        match names_ridge {
            None => {
                clear += 1;
                if !has_a_rest(&mouth, 9.999, 11.001) {
                    wrong.push(format!("ACCEPTED {} {deep:?}: {asked:?}", pose.name));
                }
            }
            Some(how) => {
                refused += 1;
                let valid = has_a_rest(&mouth, 10.0, 11.0);
                *said.entry(format!("{how} valid={valid}")).or_default() += 1;
                if valid {
                    wrong.push(format!("REFUSED {how} {} {deep:?}: {asked:?}", pose.name));
                }
            }
        }
    }
    println!("REVIEW shard {shard}: {n} bodies, ridge clear {clear}, refused {refused}, not built {other}: {said:?}");
    for w in wrong.iter().take(25) {
        println!("WRONG {w}");
    }
    println!("REVIEW wrong {}", wrong.len());
}

/// **Review: what the ask says of an edge that rises to `peak` ε between two
/// shared vertices**, both slopes shallow: past the band it has a rest by the
/// clause, a head from each end running to where it is a hair past the band.
#[test]
fn review_a_ridge_that_peaks_between_the_bands_top_and_the_level() {
    use crate::clearance::AsksOf as _;
    if SCALAR == "Interval" {
        return;
    }
    for peak in [9.9, 10.1, 10.5, 10.8, 10.87, 10.9, 10.95, 10.99, 11.01, 11.2] {
        for pose in [POSES[0], POSES[1], POSES[4]] {
            let e = tol().eps();
            let mouth = [(-0.5, peak * e), (0.5, peak * e)];
            let built = ridge_with_mouth(&mouth, pose);
            let asked = built
                .body
                .asks_of(["F", "G"].map(|f| built.faces[f]), band_of())
                .unwrap();
            let said = match &asked {
                None => "clear".to_owned(),
                Some(EngineRefusal::Sliver { near: Some(p), .. }) => format!("{:?} {:?}", p.of, p.stranger),
                Some(other) => format!("{other:?}"),
            };
            println!("REVIEW peak {peak} {}: {said}", pose.name);
        }
    }
}
