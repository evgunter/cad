//! **Tier 3 keeps a tied vertex as a fact** (`docs/DESIGN.md`
//! `[topology.tiers]`): where two edges leave a vertex along one ray,
//! tier 3 decides them apart one order down and keeps the pair in its
//! verdict, read here through the finished bundle
//! (`topo::geometric(..).facts().ties(v)`), on bodies the doors build:
//! a plane tangent to a hole's wall at a vertex it shares alone with
//! the wall, and the lens a plane touching a bore's rim cuts. Each is
//! asked as built, turned about a generic axis, a hundred units out on
//! non-dyadic coordinates, and mirrored across a generic plane.
//!
//! The embedding question reads the tie from the verdict, at second
//! order.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::bores::halves_at_rest;
use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell,
};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// A full circle as two semicircular arcs, vertices at `(cx ± r, cy)`.
fn circle(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), 1.0),
        (Point2::new(cx - r, cy), 1.0),
    ])
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(x0, y0), 0.0),
        (Point2::new(x1, y0), 0.0),
        (Point2::new(x1, y1), 0.0),
        (Point2::new(x0, y1), 0.0),
    ])
}

/// The 6 × 6 × 1 plate with a unit round hole on the z axis, its arcs
/// meeting at `(±1, 0)`.
fn plate_with_hole() -> AtRestBody<f64> {
    let profile = Profile::new(
        sketch_at(0.0),
        vec![rect(-3.0, -3.0, 3.0, 3.0), circle(0.0, 0.0, 1.0)],
    )
    .validate(tol())
    .unwrap();
    let plate = extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    finished("the holed plate", plate.into_body(), tol())
}

/// Where a pose takes a point.
type Pose = Box<dyn Fn(Point3<f64>) -> Point3<f64>>;

/// The poses every row asks: as built, a generic turn, a hundred units
/// out off the grid, and a mirror across a generic plane.
fn posed(what: &str, body: &AtRestBody<f64>) -> Vec<(String, Body<f64>, Pose)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let out = Affine3::translation(Vec3::new(100.3, -99.7, 100.1));
    let moved = |m: &Affine3<f64>| {
        let rigid = geom_core::test_support::rigid(m, tol());
        finished("moved", topo::transform_rigid(body, &rigid).unwrap(), tol()).into_body()
    };
    let (at, normal) = (Point3::new(0.1, -0.2, 0.4), Vec3::new(1.0, 2.0, 3.0));
    let reflection = topo::Reflection::across(at, normal, tol()).unwrap();
    let mirrored = finished(
        "the mirror image",
        topo::mirror_body(body, &reflection).unwrap(),
        tol(),
    )
    .into_body();
    let nn = normal.normalize();
    vec![
        (
            format!("{what}, as built"),
            body.clone().into_body(),
            Box::new(|p| p),
        ),
        (
            format!("{what}, turned"),
            moved(&turn),
            Box::new(move |p| turn.transform_point(p)),
        ),
        (
            format!("{what}, a hundred units out"),
            moved(&out),
            Box::new(move |p| out.transform_point(p)),
        ),
        (
            format!("{what}, mirrored"),
            mirrored,
            Box::new(move |p: Point3<f64>| p - nn * (2.0 * (p - at).dot(nn))),
        ),
    ]
}

/// Every tie tier 3 keeps on `body`: its vertex's point, the horn's
/// face's existence and end, and κ_rel.
fn ties(what: &str, body: &Body<f64>) -> Vec<(Point3<f64>, Option<geom_brep::WedgeEnd>, f64)> {
    let geometric = topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3 {e:?}"));
    let mut ties = Vec::new();
    for (vertex, v) in body.vertices() {
        let p = *body.get_point(v.point).unwrap();
        for tie in geometric.facts().ties(vertex) {
            ties.push((p, tie.horn().map(|(_, end)| end), tie.kappa_rel()));
        }
    }
    ties
}

/// The holed plate union a cutter whose wall `x = 1` touches the hole's
/// wall along the ruling `x = 1, y = 0`.
fn plane_tangent_to_a_hole() -> AtRestBody<f64> {
    let plate = plate_with_hole();
    let cutter = finished(
        "the cutter",
        brick::<f64>((1.0, 4.0), (-4.0, 4.0), (-1.0, 2.0), tol()),
        tol(),
    );
    let union = match topo::union(&plate, &cutter, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("plate ∪ cutter: want a body, got {other:?}"),
    };
    finished("plate ∪ cutter", union, tol())
}

/// **A plane tangent to a hole's wall, at a vertex they share alone.**
/// The cutter's wall `x = 1` union the plate touches the hole's wall
/// along the ruling `x = 1, y = 0`; at its ends `(1, 0, 0)` and
/// `(1, 0, 1)` the cutter's wall and the hole's share the vertex alone,
/// and the cap's line edge and the hole's circle leave it along `±y`.
/// Tier 3 keeps four ties, two at each end: the cap's two horns between
/// the line and the circle, each `Cusp`, κ_rel the circle's curvature
/// 1, in every pose.
#[test]
fn a_plane_tangent_to_a_hole_keeps_its_tied_vertices() {
    for (label, body, pose) in posed("plate ∪ cutter", &plane_tangent_to_a_hole()) {
        let got = ties(&label, &body);
        assert_eq!(got.len(), 4, "{label}: two horns at each end: {got:?}");
        for z in [0.0, 1.0] {
            let at = pose(Point3::new(1.0, 0.0, z));
            let here: Vec<_> = got
                .iter()
                .filter(|(p, ..)| (*p - at).norm() < 1e-9)
                .collect();
            assert_eq!(here.len(), 2, "{label}: two ties at {at:?}: {got:?}");
            for (_, horn, kappa) in here {
                assert_eq!(*horn, Some(geom_brep::WedgeEnd::Cusp), "{label}: a horn");
                assert!((kappa - 1.0).abs() < 1e-9, "{label}: κ_rel {kappa}");
            }
        }
    }
}

/// **A plane touching a bore's rim cuts a lens whose ends are tied.**
/// The tube's bore wall, split by a plane through its rim point
/// `P = (0.5 cos a, 1, 0.5 sin a)` leaning 0.2 off `ŷ`: the plane's
/// trace on the cap is tangent to the bore at `P`, so at `P` the trace
/// and the rim leave along one tangent. Every tie on either half is
/// decided, each a horn `Cusp` with κ_rel positive, and at least one
/// lies at `P`; in every pose.
#[test]
fn a_plane_touching_a_bore_rim_keeps_the_lens_ties() {
    let (halves, p) = bore_rim_halves();
    let mut at_p = 0;
    for (i, half) in halves.into_iter().enumerate() {
        for (label, body, pose) in posed(&format!("half {i}"), &half) {
            let got = ties(&label, &body);
            for (q, horn, kappa) in &got {
                assert_eq!(*horn, Some(geom_brep::WedgeEnd::Cusp), "{label}: {q:?}");
                assert!(*kappa > 1e-3, "{label}: κ_rel {kappa} at {q:?}");
            }
            if label.ends_with("as built") {
                at_p += got
                    .iter()
                    .filter(|(q, ..)| (*q - pose(p)).norm() < 1e-9)
                    .count();
            }
        }
    }
    assert!(at_p > 0, "a tie at the touching point");
}

/// **A plane touching a bore's rim: its cap and the bore wall, asked
/// alone, are embedded at the touch, on and off the bore's seam, under
/// either normal, in every pose**: the cap's chord touches the wall's
/// section ellipse at the vertex the two share alone, both faces on one
/// side of the plane of the tie's ray and parting, the wall's side there
/// its ellipse read on through the vertex (an arc of the conic, or the
/// closed ellipse's own join at the seam). Asked of the whole solid, the
/// walk stops first at the cap against the section plane, which share
/// the chord, at the touch vertex; this asks the tied pair itself. Red
/// if the arm reads only faces on opposite sides of its plane, or no
/// curve through the vertex as a tied side.
#[test]
fn a_bore_rims_cap_and_wall_asked_alone_are_embedded_at_their_touch() {
    let mut asked = 0;
    for az in [0.3, 0.0] {
        for s in [1.0, -1.0] {
            let (halves, _) = bore_rim_halves_at(az, s);
            for half in &halves {
                for (label, body, _) in posed(&format!("azimuth {az}, s = {s}"), half) {
                    let geometric = topo::geometric(&body, tol())
                        .unwrap_or_else(|e| panic!("{label}: tier 3 {e:?}"));
                    for (solid, _) in body.solids() {
                        let faces = body.faces_of_solid(solid).unwrap();
                        let at = |f| {
                            body.vertices()
                                .filter(|(v, _)| {
                                    body.faces_of_vertex(*v).is_some_and(|a| a.contains(&f))
                                })
                                .map(|(v, _)| v)
                                .collect::<Vec<_>>()
                        };
                        for &p in &faces {
                            for &q in &faces {
                                if kinds(&body, [p, q]) != ["plane", "cylinder"]
                                    || shared(&body, p, q) != 0
                                {
                                    continue;
                                }
                                let (vp, vq) = (at(p), at(q));
                                if !vp.iter().any(|v| {
                                    vq.contains(v) && !geometric.facts().ties(*v).is_empty()
                                }) {
                                    continue;
                                }
                                let got = embedded_of(&label, &body, vec![p, q]);
                                assert!(
                                    matches!(got, Embedding::Embedded),
                                    "{label}: the cap {p:?} and the wall {q:?}, alone: {got:?}"
                                );
                                asked += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        asked, 16,
        "the cap and the wall at the touch, in every case and pose"
    );
}

/// The tube's two halves split by a plane touching its bore's rim at
/// the point it returns, the lens's tied vertex.
fn bore_rim_halves() -> (Vec<AtRestBody<f64>>, Point3<f64>) {
    bore_rim_halves_at(0.3, 1.0)
}

/// [`bore_rim_halves`] with the plane through the rim at azimuth `az`
/// (`0` the bore's seam), its normal turned by `s`.
fn bore_rim_halves_at(az: f64, s: f64) -> (Vec<AtRestBody<f64>>, Point3<f64>) {
    let lp = bulge_loop(
        [(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let tube = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol())
        .unwrap()
        .body
        .into_body();
    let t = 0.2_f64;
    let d = Vec3::new(az.cos(), 0.0, az.sin());
    let n = Vec3::new(0.0, 1.0, 0.0) * t.cos() - d * t.sin();
    let p = Point3::new(0.5 * d.x, 1.0, 0.5 * d.z);
    let plane = topo::test_support::split_plane(p, n * s, tol());
    let halves: [Body<f64>; 2] = halves_at_rest("the bore rim", &tube, &plane);
    (
        halves
            .into_iter()
            .map(|half| finished("a half", half, tol()))
            .collect(),
        p,
    )
}

/// The embedding question's verdict on each solid of `body` that holds a
/// tied vertex.
fn at_its_ties(label: &str, body: &Body<f64>) -> Vec<(topo::SolidKey, Embedding)> {
    let geometric =
        topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{label}: tier 3 {e:?}"));
    let band = geom_core::Band::linear(tol()).unwrap();
    let mut out = Vec::new();
    for (solid, _) in body.solids() {
        let faces = body.faces_of_solid(solid).unwrap();
        let tied = body.vertices().any(|(v, _)| {
            !geometric.facts().ties(v).is_empty()
                && body
                    .faces_of_vertex(v)
                    .is_some_and(|at| at.iter().any(|f| faces.contains(f)))
        });
        if !tied {
            continue;
        }
        let got = topo::clearance::embedded(
            &geometric,
            faces,
            band,
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            },
        );
        println!(
            "[tied] {label}, {solid:?}: {:?} {:?}",
            got.verdict, got.receipt
        );
        out.push((solid, got.verdict));
    }
    out
}

/// The kinds of the faces `k`, a plane's or a cylinder's.
fn kinds<const N: usize>(body: &Body<f64>, k: [topo::FaceKey; N]) -> [&'static str; N] {
    k.map(|k| match body.face_surface(k) {
        Ok(Surface::Plane { .. }) => "plane",
        Ok(Surface::Cylinder { .. }) => "cylinder",
        _ => "other",
    })
}

/// How many edges the faces `a` and `b` share.
fn shared(body: &Body<f64>, a: topo::FaceKey, b: topo::FaceKey) -> usize {
    let edges = |k| -> Vec<topo::EdgeKey> {
        body.half_edges()
            .filter(|&(h, _)| body.face_of_half_edge(h) == Some(k))
            .map(|(_, he)| he.edge)
            .collect()
    };
    let (ea, eb) = (edges(a), edges(b));
    ea.iter().filter(|e| eb.contains(e)).count()
}

/// The embedding question asked of `faces` of `body` alone.
fn embedded_of(label: &str, body: &Body<f64>, faces: Vec<topo::FaceKey>) -> Embedding {
    let geometric =
        topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{label}: tier 3 {e:?}"));
    let band = geom_core::Band::linear(tol()).unwrap();
    topo::clearance::embedded(
        &geometric,
        faces,
        band,
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        },
    )
    .verdict
}

/// **A solid holding a tied vertex is read at second order where the arm
/// reads its tie**: the plane tangent to a hole, its four horns at the two
/// ends of the ruling the walls touch along, is embedded in every pose.
/// The second-order arm reads the wall and the hole at the vertex they
/// share alone, and the first-order separators read the horns in smaller
/// cells, where those pairs split rather than refuse at once. The bore
/// rim's lens half (half 1) is embedded in every pose too: each face's
/// lens, its curve tangent to its straight side at both ends, both in
/// one cell, is read at both ends at second order. In half 0 the bore
/// wall and the section share both arcs of the section ellipse, read as
/// the one conic. The half refuses typed at the touch vertex, on the cap
/// and the section (`4v1` × `9v1` at `7v3`), since main's both-shared
/// reading (PR 8129). The cap and the wall there are read apart when
/// asked alone
/// (`a_bore_rims_cap_and_wall_asked_alone_are_embedded_at_their_touch`).
/// The refusal, and the plate's at its tied vertex (`11v1`), which reds
/// this row, are
/// `work/embedchart/a-plane-tangent-to-a-hole-refuses-at-its-tied-vertex-since-both-shared.md`.
/// The wall and the section, asked alone, are embedded. Red if a tie
/// refuses at once where the arm reads it, the lens half is not read, or
/// the shared arcs are not read as their one conic.
#[test]
fn a_solid_holding_a_tied_vertex_is_read_at_second_order() {
    for (label, body, _) in posed("plate ∪ cutter", &plane_tangent_to_a_hole()) {
        let got = at_its_ties(&label, &body);
        assert_eq!(got.len(), 1, "{label}: one solid");
        for (solid, verdict) in got {
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{label}, {solid:?}: {verdict:?}"
            );
        }
    }
    let (halves, _) = bore_rim_halves();
    for (i, half) in halves.iter().enumerate() {
        for (label, body, _) in posed(&format!("half {i}"), half) {
            for (solid, verdict) in at_its_ties(&label, &body) {
                if i == 1 {
                    assert!(
                        matches!(verdict, Embedding::Embedded),
                        "{label}, {solid:?}: the lens half is read: {verdict:?}"
                    );
                } else {
                    assert!(
                        matches!(
                            verdict,
                            Embedding::Refused(EngineRefusal::Uncertified {
                                shared: SharedCell::Vertex(_),
                                arm: CertificateArm::Departure,
                                ..
                            })
                        ),
                        "{label}, {solid:?}: refuses typed at the touch vertex: {verdict:?}"
                    );
                    // The two faces sharing both arcs of the section
                    // ellipse, asked alone, are read as its one conic.
                    let faces = body.faces_of_solid(solid).unwrap();
                    let (wall, section) = faces
                        .iter()
                        .flat_map(|&p| faces.iter().map(move |&q| (p, q)))
                        .find(|&(p, q)| {
                            kinds(&body, [p, q]) == ["cylinder", "plane"]
                                && shared(&body, p, q) == 2
                        })
                        .expect("the bore wall and the section, sharing both arcs");
                    let alone = embedded_of(&label, &body, vec![wall, section]);
                    assert!(
                        matches!(alone, Embedding::Embedded),
                        "{label}: the bore wall and the section sharing both arcs, alone: {alone:?}"
                    );
                }
            }
        }
    }
}
