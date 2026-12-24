//! **The tongue** (from the near-locus probe, `embed/near-locus-probe`
//! @ `1ea7905248`): a slab whose top `A` carries a thin wedge under `B`,
//! closed by the wall `F` and the triangle `G`, built by Euler ops, every
//! face a plane. Two of its pairs part within the band of each other
//! beside a cell they share: `B` and `G` past the vertex `Tb`, and `A`
//! and `B` beside their edge `S`. Read through the verdict door at the
//! scalar this file is compiled under (`at_f64`, `at_interval`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::EdgeKey;
use crate::FaceKey;
use crate::clearance::{Budgets, Crossing, Embedding, EngineRefusal};
use crate::polyhedron_by_euler_ops::P;
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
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
use crate::polyhedron_by_euler_ops::{Faces, is_a_wedge_in_the_band, topology};

/// **Where a plane-faced body is built**: a rigid motion its corners
/// are moved by before it is built, so each pose is a body stated at its
/// own coordinates.
type Pose = fn(P) -> P;

/// The body as built.
const AS_BUILT: Pose = |p| p;

/// `p` turned by `th` about the axis `ax` through the origin.
fn turned(ax: [f64; 3], th: f64, p: P) -> P {
    let n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
    let k = [ax[0] / n, ax[1] / n, ax[2] / n];
    let (c, s) = (th.cos(), th.sin());
    let kxp = [
        k[1] * p[2] - k[2] * p[1],
        k[2] * p[0] - k[0] * p[2],
        k[0] * p[1] - k[1] * p[0],
    ];
    let kdp = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
    core::array::from_fn(|i| p[i] * c + kxp[i] * s + k[i] * kdp * (1.0 - c))
}

/// The poses the crossing rows read: as built and turned two ways.
const POSES: [(&str, Pose); 3] = [
    ("as built", AS_BUILT),
    ("turned about (1, 2, 3) by 0.9", |p| {
        turned([1.0, 2.0, 3.0], 0.9, p)
    }),
    ("turned about (3, -1, 2) by -1.3", |p| {
        turned([3.0, -1.0, 2.0], -1.3, p)
    }),
];

/// A plane-faced body in `pose`: straight edges, a Newell plane on
/// every face, every edge described as its two faces' intersection.
fn polyhedron(corners: &[(&'static str, P)], faces: &Faces, pose: Pose) -> Built {
    let corners: Vec<(&'static str, P)> = corners.iter().map(|&(n, p)| (n, pose(p))).collect();
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let spec = |a: &str, b: &str| line(pt(pos[a]), pt(pos[b]));
    let (mut built, _) = topology(&corners, faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The band the run decides with, `K·ε`.
pub(crate) fn band() -> f64 {
    Band::linear(tol()).unwrap().escalate()
}

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// **The tongue.** A slab
/// `[0,4]×[−1,1]×[−1,0]` whose top `A` (`z = 0`) carries a thin wedge
/// under `B` (`z = t·y`, `t = h/y0`) over `[0,1]×[0,1] ∪ [1,4]×[y0,1]`.
/// `A` and `B` share `S`, `(0,0,0)–(1,0,0)`; past `S`'s end the line
/// `y = z = 0` runs on inside `A`. `B`'s edge `T`, `y = y0, z = h` over
/// `x ∈ [1,4]`, meets nothing `A` and `B` share and stands `h` over `A`,
/// `y0` from the carrier and about `y0` from `S`'s span, closed beneath
/// by the wall `F` (`h` high, its foot on `A` at `y = y0·(1 + w)`:
/// vertical at `w = 0`, an undercut sloping back under `B` past it) and
/// the vertical triangle `G` (`S`'s end, `T`'s start and `F`'s foot
/// there, on the line through the first two). `T` starts at `x = xt`:
/// at `1` it meets the end of `S`'s span.
pub(crate) fn the_tongue(h: f64, y0: f64, w: f64, xt: f64) -> Built {
    the_tongue_in(h, y0, w, xt, AS_BUILT, false)
}

/// [`the_tongue`] in `pose`, each face's loop reversed where `mirrored`
/// (a pose that reflects).
fn the_tongue_in(h: f64, y0: f64, w: f64, xt: f64, pose: Pose, mirrored: bool) -> Built {
    let t = h / y0;
    let faces: &Faces = &[
        ("bottom", &["L0", "L3", "L2", "L1"]),
        ("front", &["L0", "L1", "U1", "U0"]),
        ("back", &["L2", "L3", "K0", "K1"]),
        ("left", &["L0", "U0", "S0", "K0", "L3"]),
        ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
        ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]),
        ("F", &["Ga", "Fa", "Te", "Tb"]),
        ("G", &["S1", "Ga", "Tb"]),
        ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
    ];
    let reversed: Vec<(&'static str, &'static [&'static str])> = faces
        .iter()
        .map(|&(name, cycle)| {
            let back: Vec<&'static str> = cycle.iter().rev().copied().collect();
            (name, &*back.leak())
        })
        .collect();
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
        if mirrored { &reversed } else { faces },
        pose,
    )
}

/// The edge the faces `a` and `b` share.
fn shared_edge(built: &Built, a: &str, b: &str) -> EdgeKey {
    let (fa, fb) = (built.faces[a], built.faces[b]);
    built
        .body
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let [f, g] = crate::edge_faces(&built.body, k);
            (f, g) == (fa, fb) || (f, g) == (fb, fa)
        })
        .unwrap_or_else(|| panic!("{a} and {b} share an edge"))
}

/// **The needle's tip**: the edge `Tb–Ga` that `F` and `G` share, and its
/// two ends, `Tb` (on `B`) first.
fn the_tip(built: &Built) -> (EdgeKey, crate::VertexKey, crate::VertexKey) {
    let tip = shared_edge(built, "F", "G");
    let (p, q) = crate::query::edge_ends(&built.body, tip);
    let (s, t) = crate::query::edge_ends(&built.body, shared_edge(built, "B", "G"));
    if [s, t].contains(&p) {
        (tip, p, q)
    } else {
        (tip, q, p)
    }
}

/// Whether `verdict` refuses the pair `x`, `y` with the needle's tip
/// opening within the band at `vertex`.
fn opens_at(
    verdict: &Embedding,
    (x, y): (FaceKey, FaceKey),
    vertex: crate::VertexKey,
    tip: EdgeKey,
) -> bool {
    matches!(
        *verdict,
        Embedding::Refused(EngineRefusal::OpensWithinBand { a, b, vertex: v, edge })
            if ((a, b) == (x, y) || (a, b) == (y, x)) && v == vertex && edge == tip
    )
}

/// Whether `verdict` refuses the pair `x`, `y` with the needle's tip
/// opening within the band at `vertex`, or with the walk's pair budget
/// spent on it: `A`, `F` at `Ga`, where a cell of `F` holding `Ga` may
/// hold `Fa` too and so be read there, is refused at the corner only
/// once its cells clear `Fa`'s edges, and at `f64` at the default ε the
/// walk spends its budget before they do.
fn opens_at_or_spends(
    verdict: &Embedding,
    (x, y): (FaceKey, FaceKey),
    vertex: crate::VertexKey,
    tip: EdgeKey,
) -> bool {
    opens_at(verdict, (x, y), vertex, tip)
        || matches!(
            *verdict,
            Embedding::Refused(EngineRefusal::Budget { a, b, .. })
                if (a, b) == (x, y) || (a, b) == (y, x)
        )
}

/// **The control tongue is never told it crosses** (`T` five bands over
/// `A`, `y0 = 1e-2`, `w = 0.2`, `xt = 1.5`). `B` and `G` share the edge
/// `S1–Tb`. At `Tb`, `B`'s other edge `Tb–Te` and `G`'s `Tb–Ga` run on
/// a chord of `0.02` apart (`1.15°`, `B` reflex there), which the
/// departure levers at `G`'s run across `S1–Tb`, `6e-8`: `1.2e-9`,
/// inside the band. Read at `S1`, `E`'s other end, `G`'s edge `S1–Ga`
/// lies within `1e-7` of the line `S1–Tb`, so no reading there parts the
/// pair either: refused at once, the needle's tip opening within the
/// band at `Tb` ([`EngineRefusal::OpensWithinBand`]); before, it split to
/// the depth floor or the pair budget at 55 thousand splits. `A` and `F`
/// meet at `Ga` the same way: `F`'s `Ga–Tb` and `A`'s `Ga–S1` run on a
/// chord of `5e-7`, levered at `F`'s run across `Ga–Fa`, `2e-3`. But a
/// cell holding both ends of `Ga–Fa` may still read the pair at `Fa`,
/// where `A`'s and `F`'s other edges run on a chord up to `0.98`, so the
/// pair is refused at `Ga` only once its cells there lie clear of the
/// two faces' edges at `Fa`. At `Interval` that is a few splits down. At
/// `f64` at the default ε the walk splits `A`'s cells at `Ga` and keeps
/// `F`'s whole length, `2.4`, in one cell, whose edges at `Fa` are never
/// cleared, and spends its pair budget (65536) first: the refusal it
/// gave before the corner was named. The row asks the corner at
/// `Interval` and takes either at `f64`, never `Crosses` or `Embedded`.
/// The body is refused, never told `Crosses`. Red if distance reads
/// that pair again: the verifier then names a station `8.9e-10` off
/// `G`'s trim as a crossing of a valid body.
///
/// **This refusal is a known wrong one**: the tongue is a valid body,
/// its two pairs robustly apart, and is owed `Embedded`, which a second
/// order reading of the corner past its chord would give
/// (`work/embedcorner/the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge.md`).
/// What this row holds is that it is never told it crosses, and that the
/// refusal names the corner.
///
/// `B` against the wall `F` is `Embedded`: the cells distance does not
/// clear by their boxes are cleared on the distance path by `F`'s part
/// of its cell, before any is routed. `A` against `G` is `Embedded`:
/// `G`'s corner at `S1` is acute, read on the edge they share.
#[test]
fn the_control_tongue_is_never_told_it_crosses() {
    let built = the_tongue(5.0 * band(), 1e-2, 0.2, 1.5);
    let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the tongue");
    let band = Band::linear(tol()).unwrap();
    let ask = |faces: Vec<FaceKey>| {
        crate::clearance::embedded(&geometric, faces, band, budgets()).verdict
    };
    let whole = ask(built.body.faces().map(|(k, _)| k).collect());
    println!(
        "the control tongue at {SCALAR}, whole: {whole:?}, faces {:?}",
        built.faces
    );
    assert!(
        !matches!(whole, Embedding::Crosses(_) | Embedding::Embedded),
        "the control tongue at {SCALAR} is refused, never told it crosses: {whole:?}"
    );
    let face = |n: &str| built.faces[n];
    for (x, y) in [("B", "F"), ("A", "G")] {
        let verdict = ask(vec![face(x), face(y)]);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{x}, {y} at {SCALAR}: {verdict:?}"
        );
    }
    let (tip, tb, ga) = the_tip(&built);
    let verdict = ask(vec![face("B"), face("G")]);
    assert!(
        opens_at(&verdict, (face("B"), face("G")), tb, tip),
        "B, G at {SCALAR}: refused, the tip {tip:?} opening within the band at {tb:?}: \
         {verdict:?}"
    );
    let verdict = ask(vec![face("A"), face("F")]);
    println!("A, F at {SCALAR}: {verdict:?}");
    let pair = (face("A"), face("F"));
    assert!(
        if SCALAR == "Interval" {
            opens_at(&verdict, pair, ga, tip)
        } else {
            opens_at_or_spends(&verdict, pair, ga, tip)
        },
        "A, F at {SCALAR}: refused, the tip {tip:?} opening within the band at {ga:?} (or, at \
         f64, the budget spent): {verdict:?}"
    );
}

/// The poses the needle's rows read beside [`POSES`]' turn: as built, a
/// hundred units out, at non-dyadic coordinates, and mirrored across a
/// generic plane (its loops reversed).
const NEEDLE_POSES: [(&str, Pose, bool); 5] = [
    ("as built", AS_BUILT, false),
    (
        "turned about (1, 2, 3) by 0.9",
        |p| turned([1.0, 2.0, 3.0], 0.9, p),
        false,
    ),
    (
        "a hundred units out",
        |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        false,
    ),
    (
        "at non-dyadic coordinates",
        |p| [p[0] + 0.1, p[1] + 1.0 / 3.0, p[2] + 0.7],
        false,
    ),
    (
        "mirrored across a generic plane",
        |p| {
            let (q, n) = ([0.3, -0.2, 0.5], [2.0, -1.0, 3.0]);
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let n = [n[0] / l, n[1] / l, n[2] / l];
            let d = (p[0] - q[0]) * n[0] + (p[1] - q[1]) * n[1] + (p[2] - q[2]) * n[2];
            core::array::from_fn(|i| p[i] - 2.0 * d * n[i])
        },
        true,
    ),
];

/// **The control tongue's needle is refused at its tip in each pose
/// that builds**: `B`, `G` at `Tb`, the tip `Tb–Ga` opening within the
/// band ([`EngineRefusal::OpensWithinBand`]), `A`, `F` refused at `Ga`
/// or at the pair budget at either scalar (looser than
/// [`the_control_tongue_is_never_told_it_crosses`], which holds the body
/// as built to `Ga` at `Interval`), and the whole body at one of the two corners, in each of as built, turned, a
/// hundred units out, at non-dyadic coordinates and mirrored that the
/// builder builds. The body as built builds at every scalar and every ε,
/// and the row asks that it does. A posed body whose rounded corners
/// leave a face's Newell plane undecided at the run's band is refused by
/// the builder at that plane (`geom_brep::NewellRead::PlaneResidual` at `Interval`,
/// `NotPlanar` at `f64`), and the row holds such a pose to that refusal
/// and reads no verdict of it. Which poses build moves with ε and the
/// scalar: at the default ε all five build at `f64` and two at
/// `Interval`, and at `ε = 1e-12` three at `f64` and only the body as
/// built at `Interval`
/// (`work/embedcorner/the-control-tongue-posed-off-its-axes-does-not-build-at-some-eps-its-newell-planes-undecided.md`).
/// So this row reads every pose only where every pose builds; it prints
/// the poses it read.
#[test]
pub(crate) fn the_control_tongues_needle_is_refused_at_its_tip_in_each_pose_that_builds() {
    let mut unbuilt = Vec::new();
    for (name, pose, mirrored) in NEEDLE_POSES {
        let mut built = None;
        if let Some(message) = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            built = Some(the_tongue_in(5.0 * band(), 1e-2, 0.2, 1.5, pose, mirrored));
        })) {
            assert!(
                message.contains(geom_brep::NewellRead::PlaneResidual.key())
                    || message.contains("NotPlanar"),
                "the tongue {name} at {SCALAR} builds or fails at the Newell plane: {message}"
            );
            unbuilt.push(name);
            continue;
        }
        let built = built.expect("a build that does not panic returns its body");
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the tongue");
        let band = Band::linear(tol()).unwrap();
        let ask = |faces: Vec<FaceKey>| {
            crate::clearance::embedded(&geometric, faces, band, budgets()).verdict
        };
        let face = |n: &str| built.faces[n];
        let (tip, tb, ga) = the_tip(&built);
        let at = [(("B", "G"), tb), (("A", "F"), ga)];
        let verdict = ask(vec![face("B"), face("G")]);
        assert!(
            opens_at(&verdict, (face("B"), face("G")), tb, tip),
            "B, G {name} at {SCALAR}: refused at {tb:?}: {verdict:?}"
        );
        let verdict = ask(vec![face("A"), face("F")]);
        println!("A, F {name} at {SCALAR}: {verdict:?}");
        assert!(
            opens_at_or_spends(&verdict, (face("A"), face("F")), ga, tip),
            "A, F {name} at {SCALAR}: refused at {ga:?} or the budget spent: {verdict:?}"
        );
        let whole = ask(built.body.faces().map(|(k, _)| k).collect());
        assert!(
            at.iter()
                .any(|&((x, y), v)| opens_at(&whole, (face(x), face(y)), v, tip)),
            "the control tongue {name} at {SCALAR}: refused at its tip: {whole:?}"
        );
    }
    println!(
        "the control tongue at {SCALAR}: read {} of {} poses, unbuilt {unbuilt:?}",
        NEEDLE_POSES.len() - unbuilt.len(),
        NEEDLE_POSES.len()
    );
    assert!(
        !unbuilt.contains(&NEEDLE_POSES[0].0),
        "the control tongue as built builds at {SCALAR}"
    );
}

/// **The clear tongue's pair `A`, `B` is certified once distance only
/// clears** (`T` five bands over `A`): `A` and `B` share `S` and part at
/// a sine of five bands over `y0` (`5e-6` to `5e-4` at the settings read).
/// With `T` starting past `S`'s end (`xt > 1`) the
/// pair is `Embedded` at `y0` of `1e-2`, `1e-3` and `1e-4`: the cells off
/// `S` that distance does not clear go to the angle reading, on the
/// strip or on their own cells. While distance read them it refused the
/// last two at the depth floor. With
/// `T` starting at `S`'s end (`xt = 1`) at `y0 = 1e-3` the pair is
/// refused at their edge, not pinned here.
#[test]
fn the_clear_tongues_pair_is_certified_once_distance_only_clears() {
    for (y0, xt) in [(1e-2, 1.5), (1e-3, 1.05), (1e-3, 1.2), (1e-4, 1.01)] {
        let built = the_tongue(5.0 * band(), y0, 0.2, xt);
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the tongue");
        let pair = vec![built.faces["A"], built.faces["B"]];
        let got =
            crate::clearance::embedded(&geometric, pair, Band::linear(tol()).unwrap(), budgets());
        assert!(
            matches!(got.verdict, Embedding::Embedded),
            "the clear tongue's A, B at y0 = {y0}, xt = {xt}, {SCALAR}: {:?} {:?}",
            got.verdict,
            got.receipt
        );
    }
}

/// **The tongue with its wall in two triangles**, so `B`'s edge `T` and
/// the wall's foot on `A` need not be parallel: `Tb = (xt, yb, t·yb)`
/// and `Te = (4, ye, t·ye)` on `B`'s plane `z = t·y`, `Ga = (xt, ya, 0)`
/// and `Fa = (4, yf, 0)` on `A`'s. With `ye < 0 < yb` and `yf < 0 < ya`,
/// `T` reaches `y = 0` before the foot does, and `B` passes down through
/// `A` along `y = z = 0` between the two crossings, away from `S`. With
/// `0 < ye` and `0 < yf`, `B`'s far corner `Te` stands `t·ye` over `A`.
#[allow(clippy::too_many_arguments)]
fn the_split_wall_tongue(t: f64, yb: f64, ye: f64, ya: f64, yf: f64, xt: f64, pose: Pose) -> Built {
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
            ("Ga", [xt, ya, 0.0]),
            ("Tb", [xt, yb, t * yb]),
            ("Fa", [4.0, yf, 0.0]),
            ("Te", [4.0, ye, t * ye]),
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
            ("F1", &["Ga", "Fa", "Tb"]),
            ("F2", &["Fa", "Te", "Tb"]),
            ("G", &["S1", "Ga", "Tb"]),
            ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
        ],
        pose,
    )
}

/// **The dipped tongue.** `A` (`z = 0`) and `B` (`z = t·y`) share `S`,
/// `(0,0,0)–(1,0,0)`. `B`'s outline runs `S1 → Tb (1.5, y0) → Tb2 (1.8,
/// −d) → Tc (2.5, −d) → Td (2.5, y0) → Te (4, y0)`, so it dips to
/// `y < 0`, below `A`'s plane, between `x ≈ 1.5` and `2.5`, where `A`
/// runs on to `y = g > 0`: the two faces cross along `y = z = 0` over a
/// segment that holds no point of `S` (it starts half a metre past
/// `S1`).
fn the_dipped_tongue(t: f64, y0: f64, d: f64, g: f64, pose: Pose) -> Built {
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
            ("Ga", [1.5, g, 0.0]),
            ("Gb", [1.8, g, 0.0]),
            ("Gc", [2.5, g, 0.0]),
            ("Fa", [4.0, g, 0.0]),
            ("Tb", [1.5, y0, t * y0]),
            ("Tb2", [1.8, -d, -t * d]),
            ("Tc", [2.5, -d, -t * d]),
            ("Td", [2.5, y0, t * y0]),
            ("Te", [4.0, y0, t * y0]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Gc", "Gb", "Ga", "S1", "S0"]),
            ("G", &["S1", "Ga", "Tb"]),
            ("F0a", &["Ga", "Gb", "Tb"]),
            ("F0b", &["Tb", "Gb", "Tb2"]),
            ("F1", &["Gb", "Gc", "Tc", "Tb2"]),
            ("H", &["Tc", "Gc", "Td"]),
            ("F2", &["Gc", "Fa", "Te", "Td"]),
            (
                "B",
                &["S0", "S1", "Tb", "Tb2", "Tc", "Td", "Te", "K1", "K0"],
            ),
        ],
        pose,
    )
}

/// [`the_dipped_tongue`] as built, its wall under the dip (`F1`) opened
/// to a trough `0.3` deep along `M1–M2`: a dip no deeper than the band
/// leaves the flat wall no farther than that off `A`, which tier 3
/// refuses. `A` and `B` are the dipped tongue's own.
fn the_dipped_tongue_over_a_hollow(t: f64, y0: f64, d: f64, g: f64) -> Built {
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
            ("Ga", [1.5, g, 0.0]),
            ("Gb", [1.8, g, 0.0]),
            ("Gc", [2.5, g, 0.0]),
            ("Fa", [4.0, g, 0.0]),
            ("Tb", [1.5, y0, t * y0]),
            ("Tb2", [1.8, -d, -t * d]),
            ("Tc", [2.5, -d, -t * d]),
            ("Td", [2.5, y0, t * y0]),
            ("Te", [4.0, y0, t * y0]),
            ("M1", [1.8, y0, -0.3]),
            ("M2", [2.5, y0, -0.3]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Gc", "Gb", "Ga", "S1", "S0"]),
            ("G", &["S1", "Ga", "Tb"]),
            ("F0a", &["Ga", "Gb", "Tb"]),
            ("F0b", &["Tb", "Gb", "Tb2"]),
            ("F1a", &["Gb", "Gc", "M2", "M1"]),
            ("F1b", &["M1", "M2", "Tc", "Tb2"]),
            ("F1l", &["Tb2", "Gb", "M1"]),
            ("H", &["Tc", "M2", "Gc", "Td"]),
            ("F2", &["Gc", "Fa", "Te", "Td"]),
            (
                "B",
                &["S0", "S1", "Tb", "Tb2", "Tc", "Td", "Te", "K1", "K0"],
            ),
        ],
        AS_BUILT,
    )
}

/// Why a setting's fixture does not build: the failures the crossing
/// rows name. Any other failure fails the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unbuilt {
    /// A wedge of the outline in the band (`geom_brep::WedgeRead::Wedge`):
    /// a slope or a dip under the band at a coarse ε, refused where the
    /// body is built or where tier 3 reads it.
    DihedralWedge,
    /// Tier 3 finds an edge left a scaffold: the fixture did not describe
    /// it as its faces' intersection, the two lying in one plane.
    ScaffoldAtRest,
    /// A turned face's corners not decided on one plane
    /// (`geom_brep::NewellRead::PlaneResidual`), at `Interval` at a fine ε.
    NewellPlaneResidual,
    /// An edge's description not certified on its surface
    /// (`DescriptionUncertified { SurfaceResidual }`), the same.
    SurfaceResidual,
}

/// How a crossing row's settings fared, over every pose: read, or not
/// built by each named failure, in [`Unbuilt`]'s order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Census {
    read: usize,
    unbuilt: [usize; 4],
}

impl Census {
    fn count(&mut self, read: &Result<crate::clearance::EmbeddingReport, Unbuilt>) {
        match read {
            Ok(_) => self.read += 1,
            Err(why) => self.unbuilt[*why as usize] += 1,
        }
    }

    /// Prints the census and holds it to the one measured for this
    /// scalar and ε, where `measured` has one (`(scalar, ε, census)`).
    fn pinned(self, row: &str, measured: &[(&str, f64, Census)]) {
        let eps = tol().eps();
        eprintln!("{row}, {SCALAR}, ε {eps:e}: {self:?}");
        if let Some((_, _, want)) = measured
            .iter()
            .find(|(scalar, at, _)| *scalar == SCALAR && (at / eps - 1.0).abs() < 1e-9)
        {
            assert_eq!(
                self, *want,
                "{row}, {SCALAR}, ε {eps:e}: the settings read and not built"
            );
        }
    }
}

/// A census of `read` settings and, in [`Unbuilt`]'s order, those not
/// built.
const fn census(read: usize, unbuilt: [usize; 4]) -> Census {
    Census { read, unbuilt }
}

/// What the verdict door tells the pair `A`, `B` of the body `build`
/// makes; the named failure where the body does not build.
/// A skip is named by a substring of its panic's message, so a reworded
/// message turns the skip red, never a red into a skip.
fn the_pair_read(
    build: impl FnOnce() -> Built,
) -> Result<crate::clearance::EmbeddingReport, Unbuilt> {
    let mut built = None;
    if let Some(message) =
        crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| built = Some(build())))
    {
        let named = [
            (geom_brep::WedgeRead::Wedge.key(), Unbuilt::DihedralWedge),
            (
                geom_brep::NewellRead::PlaneResidual.key(),
                Unbuilt::NewellPlaneResidual,
            ),
            ("SurfaceResidual", Unbuilt::SurfaceResidual),
        ];
        return match named.iter().find(|(name, _)| message.contains(name)) {
            Some(&(_, why)) => Err(why),
            None => panic!("the fixture builds or fails by a named failure: {message}"),
        };
    }
    let built = built.expect("a build that does not panic returns its body");
    let (geometric, near) = match geometric_but_self_near(&built.body) {
        Ok(read) => read,
        Err(errors)
            if errors.iter().all(|e| {
                matches!(
                    e,
                    crate::ValidationError::ScaffoldAtRest { .. }
                        | crate::ValidationError::MergeableFacesAtRest { .. }
                )
            }) =>
        {
            return Err(Unbuilt::ScaffoldAtRest);
        }
        Err(errors) if errors.iter().any(is_a_wedge_in_the_band) => {
            return Err(Unbuilt::DihedralWedge);
        }
        Err(errors) => panic!("tier 3 passes the body or finds a scaffold: {errors:?}"),
    };
    let pair = vec![built.faces["A"], built.faces["B"]];
    let report =
        crate::clearance::embedded(&geometric, pair, Band::linear(tol()).unwrap(), budgets());
    assert!(
        near.is_empty() || !matches!(report.verdict, Embedding::Embedded),
        "{SCALAR}: embedded, and tier 3 refuses it: {near:?}"
    );
    Ok(report)
}

/// Tier 3's facts on `body`, with what its self-meeting arm finds: a
/// far corner within the band of `A` stands so over an edge of an end
/// wall it is a corner of, and that arm refuses it before the door is
/// asked ([`crate::validate::ConstructionFacts::geometric_but_self_near`]).
fn geometric_but_self_near(
    body: &crate::Body<T>,
) -> Result<(crate::Geometric<'_, T>, Vec<crate::ValidationError>), Vec<crate::ValidationError>> {
    crate::validate::ConstructionFacts::geometric_but_self_near(body, tol())
}

/// What the verdict door tells the pair `A`, `B` of `built`, which builds.
fn the_pair_asked(built: &Built) -> crate::clearance::EmbeddingReport {
    let (geometric, _) = geometric_but_self_near(&built.body).expect("tier 3 passes the body");
    let pair = vec![built.faces["A"], built.faces["B"]];
    crate::clearance::embedded(&geometric, pair, Band::linear(tol()).unwrap(), budgets())
}

/// The face-through row's settings: `(t, y0)`, then `xt`.
const THROUGH: [(f64, f64); 3] = [(1e-3, 1e-2), (0.1, 0.1), (0.5, 0.2)];
const THROUGH_XT: [f64; 3] = [1.05, 1.5, 2.5];

/// The split-wall tongue with `T` crossing `y = 0` (`ye = −2·y0`,
/// `yf = −0.6·y0`): `B` runs down through `A` along `y = z = 0` from
/// about `x = xt` to `x = 4`.
fn the_tongue_through(t: f64, y0: f64, xt: f64, pose: Pose) -> Built {
    the_split_wall_tongue(t, y0, -2.0 * y0, 1.2 * y0, -0.6 * y0, xt, pose)
}

/// **A face passing through its neighbour along the line of their edge,
/// past its end, is told it crosses** (the split-wall tongue with `T`
/// crossing `y = 0`). `A` and `B` share `S`; `B` runs on down through `A`
/// along `y = z = 0` from about `x = xt` to `x = 4`, metres from `S`'s
/// end. Both faces are planes and `S` a line, so the strip is live on
/// every routed pair. Red if a routed pair is certified without being
/// asked, or if a grown rectangle drops the cell it was grown from: the
/// crossing then reads `Embedded`; red too if the crossing is not shown by
/// a change of side ([`Crossing::SideChange`]). Every setting that builds is read;
/// the census of those that do not is pinned at each ε measured.
#[test]
fn a_face_through_its_neighbour_past_their_edge_is_told_it_crosses() {
    let mut seen = Census::default();
    for (t, y0) in THROUGH {
        for xt in THROUGH_XT {
            for &(name, pose) in &POSES {
                let read = the_pair_read(|| the_tongue_through(t, y0, xt, pose));
                seen.count(&read);
                if let Ok(got) = read {
                    assert!(
                        matches!(got.verdict, Embedding::Crosses(Crossing::SideChange(_))),
                        "{SCALAR}: B through A at t = {t}, y0 = {y0}, xt = {xt}, {name}, is told it crosses: {:?} {:?}",
                        got.verdict,
                        got.receipt
                    );
                }
            }
        }
    }
    seen.pinned(
        "B through A",
        &[
            ("f64", 1e-6, census(18, [9, 0, 0, 0])),
            ("Interval", 1e-6, census(18, [9, 0, 0, 0])),
            ("f64", 1e-9, census(27, [0; 4])),
            ("Interval", 1e-9, census(27, [0; 4])),
            ("f64", test_utils::least_eps(), census(27, [0; 4])),
            (
                "Interval",
                test_utils::least_eps(),
                census(21, [0, 0, 3, 3]),
            ),
        ],
    );
}

/// The far-corner row's settings: `(t, y0)`, then the gap in ε, then
/// `xt`.
const CORNER: [(f64, f64); 3] = [(1e-3, 1e-2), (0.1, 0.1), (1e-5, 0.2)];
const CORNER_GAP: [f64; 4] = [0.5, 9.0, 11.0, 50.0];
const CORNER_XT: [f64; 2] = [1.05, 1.5];

/// The split-wall tongue with `B`'s far corner `Te` standing `gap·ε`
/// over `A`'s inside, three metres from `S`.
fn the_far_corner(t: f64, y0: f64, gap: f64, xt: f64, pose: Pose) -> Built {
    let ye = gap * tol().eps() / t;
    let ya = 1.2 * y0.max(ye);
    the_split_wall_tongue(t, y0, ye, ya, 1.2 * ya, xt, pose)
}

/// Whether a height over `A` is past the band; one within a rounding of
/// the band is read as in it.
fn past_the_band(height: f64) -> bool {
    height > band() * (1.0 + 1e-9)
}

/// Whether the far-corner body is valid at this ε, so `A`, `B` is to
/// read `Embedded`: both corners of `B` over `A`'s inside, `Tb` at
/// `t·y0` and `Te` at `gap·ε`, stand past the band.
fn the_far_corner_clears(t: f64, y0: f64, gap: f64) -> bool {
    past_the_band(t * y0) && past_the_band(gap * tol().eps())
}

/// What the far-corner row asserts of one setting read.
fn assert_the_far_corner(
    t: f64,
    y0: f64,
    gap: f64,
    xt: f64,
    name: &str,
    got: &crate::clearance::EmbeddingReport,
) {
    assert_eq!(
        matches!(got.verdict, Embedding::Embedded),
        the_far_corner_clears(t, y0, gap),
        "{SCALAR}: the far corner {gap}ε over A at t = {t}, y0 = {y0}, xt = {xt}, {name}: {:?} {:?}",
        got.verdict,
        got.receipt
    );
}

/// **A far corner back within the band of its neighbour is refused, and
/// one past the band is `Embedded`** (the split-wall tongue with `B`'s
/// far corner `Te` standing `gap` over `A`'s inside, three metres from
/// `S`): a face that curls back toward the neighbour it shares an edge
/// with, touching it within the band, or standing clear. The body is
/// valid, and `Embedded` is asserted, where both of `B`'s corners over
/// `A`'s inside stand past the band at the row's ε (`Te` at `gap·ε`, `Tb`
/// at `t·y0`); else it is refused. Red when the reading degrades either
/// way: a routed pair certified without being asked, or a grown
/// rectangle that drops its cell, reads the near corner `Embedded`; a
/// strip or a routing that certifies less refuses the far one. Every
/// setting that builds is read; the census of those that do not is
/// pinned at each ε measured.
#[test]
fn a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded() {
    let mut seen = Census::default();
    for (t, y0) in CORNER {
        for gap in CORNER_GAP {
            for xt in CORNER_XT {
                for &(name, pose) in &POSES {
                    let read = the_pair_read(|| the_far_corner(t, y0, gap, xt, pose));
                    seen.count(&read);
                    if let Ok(got) = read {
                        assert_the_far_corner(t, y0, gap, xt, name, &got);
                    }
                }
            }
        }
    }
    seen.pinned(
        "the far corner",
        &[
            ("f64", 1e-6, census(26, [46, 0, 0, 0])),
            ("Interval", 1e-6, census(24, [48, 0, 0, 0])),
            ("f64", 1e-9, census(72, [0; 4])),
            ("Interval", 1e-9, census(72, [0; 4])),
            ("f64", test_utils::least_eps(), census(72, [0; 4])),
            (
                "Interval",
                test_utils::least_eps(),
                census(56, [0, 0, 8, 8]),
            ),
        ],
    );
}

/// **The fast gate's guard on the routing and the strip at a corner**:
/// the far-corner row's setting `t = 0.1`, `y0 = 0.1`, `xt = 1.5`, as
/// built, the far corner a band short (9ε) and a band past (11ε). Red if
/// a routed pair is certified without being asked, or if a grown
/// rectangle drops the cell it was grown from.
#[test]
fn the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded() {
    let ((t, y0), xt) = (CORNER[1], CORNER_XT[1]);
    for gap in [CORNER_GAP[1], CORNER_GAP[2]] {
        let got = the_pair_asked(&the_far_corner(t, y0, gap, xt, AS_BUILT));
        assert_the_far_corner(t, y0, gap, xt, "as built", &got);
    }
}

/// The dip row's settings: `(t, y0, d, g)`.
const DIPS: [(f64, f64, f64, f64); 8] = [
    (5e-5, 1e-2, 5e-2, 5e-2),
    (5e-5, 1e-2, 1e-3, 2e-2),
    (1e-2, 1e-2, 5e-2, 5e-2),
    (1e-2, 1e-2, 1e-3, 2e-2),
    (1e-2, 1e-3, 1e-3, 2e-3),
    (0.5, 1e-2, 5e-2, 5e-2),
    (0.5, 1e-2, 1e-3, 2e-2),
    (0.5, 1e-3, 1e-3, 2e-3),
];

/// What the dip rows assert of one setting read: told it crosses, by a
/// change of side.
fn assert_the_dip_crosses(
    (t, y0, d, g): (f64, f64, f64, f64),
    name: &str,
    got: &crate::clearance::EmbeddingReport,
) {
    assert!(
        matches!(got.verdict, Embedding::Crosses(Crossing::SideChange(_))),
        "{SCALAR}: the dip at t = {t}, y0 = {y0}, d = {d}, g = {g}, {name}, is told it crosses: {:?} {:?}",
        got.verdict,
        got.receipt
    );
}

/// **A dip through a neighbour past their edge is told it crosses**
/// (the dipped tongue): `B` dips below `A` between `x ≈ 1.5` and `2.5`,
/// half a metre past the end of the edge `S` they share, and crosses it
/// there. Both faces are planes and `S` a line, so the strip is live.
/// Red if a routed pair is certified without being asked, or if a grown
/// rectangle drops the cell it was grown from; red too if the crossing is
/// not shown by a change of side ([`Crossing::SideChange`]). Every setting
/// that builds is read; the census of those that do not is pinned at
/// each ε measured.
#[test]
fn a_dip_through_a_neighbour_past_their_edge_is_told_it_crosses() {
    let mut seen = Census::default();
    for (t, y0, d, g) in DIPS {
        for &(name, pose) in &POSES {
            let read = the_pair_read(|| the_dipped_tongue(t, y0, d, g, pose));
            seen.count(&read);
            if let Ok(got) = read {
                assert_the_dip_crosses((t, y0, d, g), name, &got);
            }
        }
    }
    seen.pinned(
        "the dip",
        &[
            ("f64", 1e-6, census(6, [17, 1, 0, 0])),
            ("Interval", 1e-6, census(6, [18, 0, 0, 0])),
            ("f64", 1e-9, census(24, [0; 4])),
            ("Interval", 1e-9, census(24, [0; 4])),
            ("f64", test_utils::least_eps(), census(24, [0; 4])),
            (
                "Interval",
                test_utils::least_eps(),
                census(18, [0, 0, 6, 0]),
            ),
        ],
    );
}

/// **A dip no deeper than the band is never told it crosses** (the
/// dipped tongue over a trough ([`the_dipped_tongue_over_a_hollow`]) at
/// `y0 = 1e-2`, `g = 2e-2`, as built, at slopes `t` of
/// `1e-3` and `1e-4`, its dip `d = band/(2t)` deep in `y`): `B` passes
/// down through `A` along `y = z = 0` at the shallow slope `t`, half a
/// band deep at most, in a strip `d` wide along the dip. A crossing no
/// deeper than the band does not resolve (`[topology.tiers]`, "A pair of
/// cells shown to cross"): no point of `B` stands past the band under
/// `A`, and a path of `A`'s across `y = 0` whose ends stand past the
/// band on either side of `B`'s plane meets it within the band out to
/// `y = −band/t`, past `B`'s edge at `y = −d`, so that meeting is not
/// placed inside `B`. Red if a side is read inside the band on both
/// sides, or if the meeting is placed at one point; it is the only row
/// either is red on. It is not red if one side only is read inside the
/// band (`work/embed/the-band-on-the-sides-of-a-change-of-side-is-unguarded.md`).
/// Every setting that builds is read; the census of those that do not is
/// pinned at each ε measured. Each setting walks the whole pair budget to
/// say "not `Crosses`", and at ε 1e-6 no setting builds, so there it
/// guards nothing.
#[test]
fn a_dip_no_deeper_than_the_band_is_never_told_it_crosses() {
    let (y0, g) = (1e-2, 2e-2);
    let mut seen = Census::default();
    for t in [1e-3, 1e-4] {
        let d = band() / (2.0 * t);
        let read = the_pair_read(|| the_dipped_tongue_over_a_hollow(t, y0, d, g));
        seen.count(&read);
        if let Ok(got) = read {
            println!(
                "the dip half a band deep at t = {t}, {SCALAR}: {:?} {:?}",
                got.verdict, got.receipt
            );
            assert!(
                !matches!(got.verdict, Embedding::Crosses(_)),
                "{SCALAR}: the dip {d} deep at t = {t} is never told it crosses: {:?} {:?}",
                got.verdict,
                got.receipt
            );
        }
    }
    seen.pinned(
        "the dip no deeper than the band",
        &[
            ("f64", 1e-6, census(0, [1, 1, 0, 0])),
            ("Interval", 1e-6, census(0, [2, 0, 0, 0])),
            ("f64", 1e-9, census(2, [0; 4])),
            ("Interval", 1e-9, census(2, [0; 4])),
            ("f64", test_utils::least_eps(), census(2, [0; 4])),
            ("Interval", test_utils::least_eps(), census(2, [0; 4])),
        ],
    );
}

/// **The fast gate's guard on a crossing through a face's inside**: the
/// face-through row's setting `t = 0.5`, `y0 = 0.2`, `xt = 2.5`, as
/// built, where `B` runs down through `A`'s inside from about `x = 2.5`
/// to `x = 4`, is told it crosses, with the side change of one face's
/// cell through the other. Red if a routed pair is certified without being
/// asked where either cell holds no boundary of its face (the crossing
/// then reads `Embedded`), or if a crossing between faces that share an
/// edge is not shown by a change of side.
#[test]
fn a_face_through_its_neighbours_inside_is_told_it_crosses() {
    let ((t, y0), xt) = (THROUGH[2], THROUGH_XT[2]);
    let got = the_pair_asked(&the_tongue_through(t, y0, xt, AS_BUILT));
    assert!(
        matches!(got.verdict, Embedding::Crosses(Crossing::SideChange(_))),
        "{SCALAR}: B through A at t = {t}, y0 = {y0}, xt = {xt}, as built, is told it crosses: {:?} {:?}",
        got.verdict,
        got.receipt
    );
}

/// **Two congruent pentagons hinged on an edge**, `E = c0–c1` (`c0` the
/// origin, `c1 = (len, 0, 0)`), the top `B` turned `phi` about `E` over
/// the bottom `A` and closed by four walls. `c` are the other three
/// corners, counter-clockwise seen from above.
fn the_hinge(phi: f64, len: f64, c: [[f64; 2]; 3]) -> Built {
    let up = |p: [f64; 2]| [p[0], p[1] * phi.cos(), p[1] * phi.sin()];
    let flat = |p: [f64; 2]| [p[0], p[1], 0.0];
    polyhedron(
        &[
            ("c0", [0.0, 0.0, 0.0]),
            ("c1", [len, 0.0, 0.0]),
            ("c2", flat(c[0])),
            ("c3", flat(c[1])),
            ("c4", flat(c[2])),
            ("d2", up(c[0])),
            ("d3", up(c[1])),
            ("d4", up(c[2])),
        ],
        &[
            ("A", &["c0", "c4", "c3", "c2", "c1"]),
            ("B", &["c0", "c1", "d2", "d3", "d4"]),
            ("w1", &["c1", "c2", "d2"]),
            ("w2", &["c2", "c3", "d3", "d2"]),
            ("w3", &["c3", "c4", "d4", "d3"]),
            ("w4", &["c4", "c0", "d4"]),
        ],
        AS_BUILT,
    )
}

/// Where a hinge's pose is measured not to build: at `(scalar, ε)`, each
/// pose's name with the substrings its builder's panic is named by one of.
type HingeUnbuilt = (
    &'static str,
    f64,
    &'static [(&'static str, &'static [&'static str])],
);

/// [`the_hinge`]'s pair `A`, `B` alone and, with `every_face`, every
/// face, as built and with its corners mirrored across the hinge's
/// middle (`x → len − x`, the corners' order reversed so they stay
/// counter-clockwise), each held `Embedded`. At `Interval` a hinge
/// whose wall's Newell plane, or an edge's carrier on its faces, is left
/// undecided at the run's band is refused by the builder, as the control
/// tongue's poses
/// (`work/embedcorner/the-control-tongue-posed-off-its-axes-does-not-build-at-some-eps-its-newell-planes-undecided.md`),
/// and the row reads no verdict of that pose. Which poses do not build is
/// pinned at each leg measured (`unbuilt`, by pose and by the builder's
/// message), and at a leg measured ([`measured_eps`]) a pose not pinned
/// there must build: a pose unbuilt where none is pinned, or built where
/// one is, is red. At an ε not measured a pose may fail at `Interval` at
/// either message, but at least one pose is read. Where a pin says no pose builds, the row reads no
/// body at that leg, and says so by that pin.
fn the_hinge_is_embedded(
    what: &str,
    phi: f64,
    c: [[f64; 2]; 3],
    every_face: bool,
    unbuilt: &[HingeUnbuilt],
) {
    let eps = tol().eps();
    let at = |e: f64| (e / eps - 1.0).abs() < 1e-9;
    let measured = measured_eps().iter().any(|&e| at(e));
    let pinned: &[(&str, &[&str])] = unbuilt
        .iter()
        .find(|&&(scalar, e, _)| scalar == SCALAR && at(e))
        .map_or(&[], |&(_, _, poses)| poses);
    let flip = |p: [f64; 2]| [1.0 - p[0], p[1]];
    let mut read = 0;
    for (name, c) in [
        ("as built", c),
        ("mirrored", [flip(c[2]), flip(c[1]), flip(c[0])]),
    ] {
        let mut built = None;
        let pin = pinned.iter().find(|&&(pose, _)| pose == name);
        if let Some(message) = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            built = Some(the_hinge(phi, 1.0, c));
        })) {
            assert!(
                match pin {
                    Some(&(_, why)) => why.iter().any(|why| message.contains(why)),
                    None => {
                        !measured
                            && SCALAR == "Interval"
                            && (message.contains(geom_brep::NewellRead::PlaneResidual.key())
                                || [
                                    geom_brep::CertifyRead::OnSurface1,
                                    geom_brep::CertifyRead::OnSurface2,
                                ]
                                .iter()
                                .any(|read| message.contains(read.key())))
                    }
                },
                "{what}, {name} at {SCALAR}, ε {eps:e}: builds, or fails as pinned \
                 ({pin:?}): {message}"
            );
            println!("{what}, {name} at {SCALAR}, ε {eps:e}: unbuilt, {message}");
            continue;
        }
        assert!(
            pin.is_none(),
            "{what}, {name} at {SCALAR}, ε {eps:e}: pinned unbuilt ({pin:?}) but builds; \
             re-measure the pin"
        );
        let built = built.expect("a build that does not panic returns its body");
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the hinge");
        let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
        let pair = ("A, B", vec![built.faces["A"], built.faces["B"]]);
        for (faces_read, faces) in [pair]
            .into_iter()
            .chain(every_face.then_some(("every face", all)))
        {
            let got = crate::clearance::embedded(
                &geometric,
                faces,
                Band::linear(tol()).unwrap(),
                budgets(),
            );
            assert!(
                matches!(got.verdict, Embedding::Embedded),
                "{what}, {name}, {faces_read} at {SCALAR}: {:?} {:?}",
                got.verdict,
                got.receipt
            );
        }
        read += 1;
    }
    println!("{what} at {SCALAR}, ε {eps:e}: read {read} of 2 poses");
    assert!(
        read > 0 || pinned.len() == 2,
        "{what} at {SCALAR}, ε {eps:e}: read no pose, and no pin says none builds here"
    );
}

/// The ε legs the hinge rows were measured at: the default and CI's two
/// ε legs, the tighter of them the least ε (`.config/least-eps`).
fn measured_eps() -> [f64; 3] {
    [1e-6, 1e-9, test_utils::least_eps()]
}

/// **A thin wedge whose hinge ends at an obtuse corner is `Embedded`**.
/// `A` and `B` open five bands of angle about a hinge one long and run
/// two across it, so the wedge reads ten bands at its run; their far
/// corners stand 2.2, 9.5 and 10 bands apart. At `c1` both faces turn
/// 175° onto edges five long, which part at a chord of `0.087·phi`:
/// levered at the run across the hinge, 0.87 of a band, within it. At
/// `c0` both turn a right angle. A cell pair holding both of the hinge's
/// ends is certified by a reading at `c0` (the parallelogram on the
/// hinge and `c0–c4`, its sine `sin phi`), so the corner at `c1` is
/// refused at no cell the walk reaches. Red if `OpensWithinBand` fires
/// on a pair whose cells can still be read at the shared edge's other
/// end: it was refused there at depth 0 when the refusal read the chord
/// at `c1` alone. At `Interval` at the least ε neither pose builds
/// (each refused at `geom_brep::NewellRead::PlaneResidual`), so on that leg the row
/// reads no body: it holds both poses to that refusal and is no guard
/// there. Every other leg measured reads both poses.
#[test]
fn a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded() {
    let lean = 5.0_f64.to_radians();
    let c2 = [1.0 + 5.0 * lean.cos(), 5.0 * lean.sin()];
    let c3 = [c2[0] - 1.46 * lean.sin(), c2[1] + 1.46 * lean.cos()];
    const OFF_PLANE: &str = geom_brep::NewellRead::PlaneResidual.key();
    const UNPLANED: &[(&str, &[&str])] = &[("as built", &[OFF_PLANE]), ("mirrored", &[OFF_PLANE])];
    the_hinge_is_embedded(
        "the hinge with an obtuse corner",
        5.0 * band(),
        [c2, c3, [0.0, 2.0]],
        true,
        &[("Interval", test_utils::least_eps(), UNPLANED)],
    );
}

/// **A thin wedge whose hinge ends at an acute corner is `Embedded`**.
/// `A` and `B` open 120 bands (`1.2e-6` at the default ε) about a hinge
/// one long. At `c1` both turn 4° onto edges `0.9` long, at `c0` 80°,
/// and their far corners stand `0.03` to `0.063` off the hinge, the
/// walls between them turning 17° to 42°. At `c1` the faces' other edges
/// part at a chord of `phi·sin 4°`, levered at the run across the hinge,
/// `0.063`: `0.53` of a band, within it. Both corners there are acute, each read as
/// a quadrant on the hinge whose sine is the wedge's whole `phi`, and a
/// cell pair holding both of the hinge's ends is read at `c0` too: the
/// pair is certified while its cells hold both ends. Red if
/// `OpensWithinBand` reads the corner at `c1` by its chord alone, its
/// terms at `c0` and both of its opening tests dropped: it is then
/// refused there. With the terms at `c0` kept, dropping the opening
/// tests reddens nothing here, because no pair the walk reaches at `c1`
/// clears `c0`'s edges
/// (`work/embedcorner/the-opens-within-band-refusals-line-and-single-opening-guards-have-no-red-row.md`).
/// The row reads `A`, `B` alone: the wall `c4–c0–d4` is a needle
/// `0.03·phi` across, which `B` against it leaves `Uncertified` at the
/// depth floor at `Interval` at a tight ε, a reading this row is not
/// about. At 1e-12 the hinge mirrored did not build (refused at
/// `carrier_on_surface`); at every leg measured, the least ε included,
/// both poses build and are read.
#[test]
fn a_thin_wedge_whose_hinge_ends_at_an_acute_corner_is_embedded() {
    the_hinge_is_embedded(
        "the hinge with an acute corner",
        120.0 * band(),
        [[0.1022, 0.0628], [0.0242, 0.0451], [0.0054, 0.0303]],
        false,
        &[],
    );
}
