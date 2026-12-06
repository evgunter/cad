//! **The tongue** (from the near-locus probe, `embed/near-locus-probe`
//! @ `1ea7905248`): a slab whose top `A` carries a thin wedge under `B`,
//! closed by the wall `F` and the triangle `G`, built by Euler ops, every
//! face a plane. Two of its pairs part within the band of each other
//! beside a cell they share: `B` and `G` past the vertex `Tb`, and `A`
//! and `B` beside their edge `S`. Read through the verdict door at the
//! scalar this file is compiled under (`at_f64`, `at_interval`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal, SharedCell};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::{BTreeMap, BTreeSet};

type P = [f64; 3];

use super::{SCALAR, Scalar as T};

fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
struct Built {
    body: Body<T>,
    faces: BTreeMap<&'static str, FaceKey>,
}

type Faces = [(&'static str, &'static [&'static str])];
type Spec<'a> = dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<T> + 'a;

/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
fn topology(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &Spec<'_>,
) -> (Built, Vec<(EdgeKey, &'static str, &'static str)>) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = tol();
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
    let mut body = Body::new();
    let f0 = faces[0].1;
    let seed = body.mvfs(pt(pos[f0[0]]), true).unwrap();
    let big = seed.face;
    let mut verts: BTreeMap<&'static str, VertexKey> = BTreeMap::new();
    verts.insert(f0[0], seed.vertex);
    let m = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            pt(pos[f0[1]]),
            spec(f0[0], f0[1]),
            t,
        )
        .unwrap();
    made.push((m.edge, f0[0], f0[1]));
    verts.insert(f0[1], m.vertex);
    let mut edges: BTreeSet<(&str, &str)> = BTreeSet::new();
    let ek = |a: &'static str, b: &'static str| if a < b { (a, b) } else { (b, a) };
    edges.insert(ek(f0[0], f0[1]));
    let mut closed: BTreeMap<&'static str, FaceKey> = BTreeMap::new();
    let mut guard = 0;
    while closed.len() < faces.len() - 1 {
        guard += 1;
        assert!(guard < 1000, "builder stuck: closed {:?}", closed.keys());
        // A face with one edge missing and a contiguous run is closed.
        let mut progressed = false;
        for &(name, cyc) in faces {
            if closed.contains_key(name) || !cyc.iter().all(|c| verts.contains_key(c)) {
                continue;
            }
            let k = cyc.len();
            let missing: Vec<usize> = (0..k)
                .filter(|&i| !edges.contains(&ek(cyc[i], cyc[(i + 1) % k])))
                .collect();
            if missing.len() != 1 {
                continue;
            }
            let r = (missing[0] + 1) % k;
            let rot: Vec<&'static str> = (0..k).map(|i| cyc[(r + i) % k]).collect();
            let Some(he1) = body.find_half_edge(big, verts[rot[0]], verts[rot[1]]) else {
                continue;
            };
            let mut he = he1;
            let mut ok = true;
            for corner in &rot[..k - 1] {
                if start(&body, he) != verts[corner] {
                    ok = false;
                    break;
                }
                he = nxt(&body, he);
            }
            if !ok || start(&body, he) != verts[rot[k - 1]] {
                continue;
            }
            let face = body
                .lifting_rechart_refusals_for_tests(|body| {
                    body.mef(
                        MefSite::Chords { he1, he2: he },
                        spec(rot[0], rot[k - 1]),
                        FaceSurface::Inherit,
                        t,
                    )
                })
                .unwrap();
            made.push((face.edge, rot[0], rot[k - 1]));
            edges.insert(ek(rot[0], rot[k - 1]));
            closed.insert(name, face.face);
            progressed = true;
            break;
        }
        if progressed {
            continue;
        }
        // Else a strut along some face: its last edge present, its next
        // corner new.
        'outer: for &(name, cyc) in faces {
            if closed.contains_key(name) {
                continue;
            }
            let k = cyc.len();
            for i in 0..k {
                let (a, b, c) = (cyc[(i + k - 1) % k], cyc[i], cyc[(i + 1) % k]);
                if verts.contains_key(c) || !edges.contains(&ek(a, b)) {
                    continue;
                }
                let Some(inb) = body.find_half_edge(big, verts[a], verts[b]) else {
                    continue;
                };
                let h = nxt(&body, inb);
                let s = body
                    .mev(MevSite::Fan { he1: h, he2: h }, pt(pos[c]), spec(b, c), t)
                    .unwrap();
                made.push((s.edge, b, c));
                verts.insert(c, s.vertex);
                edges.insert(ek(b, c));
                progressed = true;
                break 'outer;
            }
        }
        assert!(progressed, "no move: closed {:?}", closed.keys());
    }
    let last = faces
        .iter()
        .find(|(n, _)| !closed.contains_key(n))
        .unwrap()
        .0;
    closed.insert(last, big);
    (
        Built {
            body,
            faces: closed,
        },
        made,
    )
}

/// **Where a plane-faced body is built**: its corners are moved before
/// it is built.
#[derive(Clone, Copy)]
struct Pose {
    map: fn(P) -> P,
    /// A reflection: every face's cycle is then run the other way.
    mirrored: bool,
}

/// The body as built.
const AS_BUILT: Pose = Pose {
    map: |p| p,
    mirrored: false,
};

/// A plane-faced body in `pose`: straight edges, a Newell plane on
/// every face, every edge described as its two faces' intersection.
fn polyhedron(corners: &[(&'static str, P)], faces: &Faces, pose: Pose) -> Built {
    let corners: Vec<(&'static str, P)> =
        corners.iter().map(|&(n, p)| (n, (pose.map)(p))).collect();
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
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The band the run decides with, `K·ε`.
fn band() -> f64 {
    Band::linear(tol()).unwrap().escalate()
}

/// The sine at which `S` leaves `P`: `5e-5`, and more at an ε past
/// `1e-9`, by the root of the ratio, so that the control's narrow arm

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
        AS_BUILT,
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

/// **The control tongue is never told it crosses** (`T` five bands over
/// `A`, `y0 = 1e-2`, `w = 0.2`, `xt = 1.5`). `B` and `G` share the edge
/// `S1–Tb`; past `Tb` they part at about `6e-7` rad, so `B`'s inside
/// runs within the band of `G`'s edge `Tb–Ga` for 1.7 cm, and a station
/// pair there is about `1e-15` apart. Between faces that share an edge
/// distance only clears, so that pair is the angle reading's, which
/// refuses it at the edge they share; the body is refused, and never
/// told `Crosses`. Red if distance reads that pair again: the verifier
/// then names a station `8.9e-10` off `G`'s trim as a crossing of a valid
/// body. The body's own refusal is the pair `B`, `F` at their edge, the
/// same without the routing.
#[test]
fn the_control_tongue_is_never_told_it_crosses() {
    let built = the_tongue(5.0 * band(), 1e-2, 0.2, 1.5);
    let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the tongue");
    let band = Band::linear(tol()).unwrap();
    let ask = |faces: Vec<FaceKey>| {
        crate::clearance::embedded(&geometric, faces, band, budgets()).verdict
    };
    let whole = ask(built.body.faces().map(|(k, _)| k).collect());
    assert!(
        !matches!(whole, Embedding::Crosses(_) | Embedding::Embedded),
        "the control tongue at {SCALAR} is refused, never told it crosses: {whole:?}"
    );
    for (a, b) in [("B", "G"), ("B", "F")] {
        let (fa, fb) = (built.faces[a], built.faces[b]);
        let at = shared_edge(&built, a, b);
        let verdict = ask(vec![fa, fb]);
        assert!(
            matches!(
                verdict,
                Embedding::Refused(EngineRefusal::Uncertified {
                    a: x,
                    b: y,
                    shared: SharedCell::Edge(e),
                    arm: CertificateArm::Departure,
                }) if ((x, y) == (fa, fb) || (x, y) == (fb, fa)) && e == at
            ),
            "{a}, {b} at {SCALAR}: refused at Departure at their edge {at:?}: {verdict:?}"
        );
    }
}

/// **The clear tongue's pair `A`, `B` is certified once distance only
/// clears** (`T` five bands over `A`): `A` and `B` share `S` and part at
/// a sine of `5e-5`. With `T` starting past `S`'s end (`xt > 1`) the
/// pair is `Embedded` at `y0` of `1e-2`, `1e-3` and `1e-4`: the cells off
/// `S` that distance does not clear go to the angle reading, which signs
/// them on their own cells (the strip is not needed here). While
/// distance read them it refused the last two at the depth floor. With
/// `T` starting at `S`'s end (`xt = 1`) the pair is refused at their
/// edge, not pinned here.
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
