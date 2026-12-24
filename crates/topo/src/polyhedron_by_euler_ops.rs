//! **A polyhedron by Euler ops**, from named corners and faces: the
//! builder the tongue rows, the revolved notch rows, the near-run bodies
//! and the neck prism read, at either scalar.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use geom_core::{Decide, Point3, Real, Tol};
use std::collections::{BTreeMap, BTreeSet};

/// A corner's coordinates.
pub(crate) type P = [f64; 3];

/// A polyhedron's topology with its faces by name.
pub(crate) struct Built<T: Real> {
    pub(crate) body: Body<T>,
    pub(crate) faces: BTreeMap<&'static str, FaceKey>,
    /// Its corners by name.
    pub(crate) vertices: BTreeMap<&'static str, VertexKey>,
}

/// Faces by name, each a CCW cycle of corner names about its outward
/// normal.
pub(crate) type Faces = [(&'static str, &'static [&'static str])];

/// Each edge's curve, from its two corner names.
pub(crate) type Spec<'a, T> = dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<T> + 'a;

/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
pub(crate) fn topology<T: Decide + crate::AtRestPolicy>(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &Spec<'_, T>,
) -> (Built<T>, Vec<(EdgeKey, &'static str, &'static str)>) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = Tol::witness();
    let pt = |p: P| Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]));
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
    let mut body = Body::new();
    let f0 = faces[0].1;
    let seed = body
        .mvfs(pt(pos[f0[0]]), geom_brep::FaceSense::ALONG)
        .unwrap();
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
            vertices: verts,
        },
        made,
    )
}

/// Whether tier 3's `finding` is that two faces part from their edge by
/// no more than the band (`geom_brep::WedgeRead::Wedge`): a wall too thin to be one.
pub(crate) fn is_a_wedge_in_the_band(finding: &crate::ValidationError) -> bool {
    use crate::ValidationError::{EdgeCertification, SliverDihedral};
    use geom_brep::CertifyError::{Escalated, NotTransverse};
    match finding {
        EdgeCertification {
            error: NotTransverse { .. },
            ..
        } => true,
        SliverDihedral { cause, .. }
        | EdgeCertification {
            error: Escalated { cause, .. },
            ..
        } => cause.predicate == Some(geom_brep::WedgeRead::Wedge.erased()),
        _ => false,
    }
}
