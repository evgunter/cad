//! The merge door and a glued pair on a CYLINDER carrier.
//!
//! A glued pair whose faces both survive a boolean is handed to the
//! merge whatever its carrier, and the public door
//! (`merge_coplanar_faces`) reads every meeting edge on the carrier
//! ladder, planar and curved alike: faces their margins decide one carrier facing the same way
//! glue. A curved run whose glue would close its
//! carrier's full period stays in its cut form and is recorded as a
//! `SkippedMerge` carrying `PeriodClosure` — visible in
//! `BooleanNaming::merge_skipped`, never a refusal blaming the caller.
//! A boolean's glued pair is read through the glue's record; the public
//! door reads every pair, on keys of their own, by its margins. Scenes A, B, C, D and
//! F ship honest bodies whose only records are their wall runs' period
//! closures; scenes C and D build through the chord join, which
//! consumes the bore side of the pair before the door.
//!
//! Scenes A–D are `mate2_common`'s; scene D's plate/peg builders are
//! copied from `r1_probes_m9_3` (private there).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::{plate6, plate6_cyl};
use crate::mate2_common;
use geom::SurfaceKind;
use geom_core::Point3;
use geom_core::{Point2, Tol, Vec2, Vec3};
use mate2_common::{assert_additive, boolean_body, collar, collar_at, peg_at, volume, walls_at};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::test_support::finished;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::construction::Construct;
use topo::construction::{FaceSurface, Rechart};
use topo::{
    AtRestBody, Body, BooleanBody, MergeCoplanarError, SkippedMerge, validate_closed,
    validate_geometric, validate_pseudomanifold,
};

const BORE_R: f64 = 0.5;

/// Scene A: the peg floats in the bore (z ∈ [1.5, 2.5] against a bore
/// z ∈ [1, 2]); nine wall `Rest`s.
fn scene_a() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let c = collar();
    let p = peg_at(0.0, 1.5, 1.0);
    let tol = Tol::witness();
    (finished("the collar", c, tol), finished("the peg", p, tol))
}

/// Scene B: the peg ends mid-bore (z ∈ [0.5, 1.5]).
fn scene_b() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let c = collar_at(0.0);
    let p = peg_at(0.0, 0.5, 1.0);
    let tol = Tol::witness();
    (finished("the collar", c, tol), finished("the peg", p, tol))
}

/// Scene C: flush at the bottom, proud at the top (z ∈ [1, 2.5]).
fn scene_c() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let c = collar_at(0.0);
    let p = peg_at(0.0, 1.0, 1.5);
    let tol = Tol::witness();
    (finished("the collar", c, tol), finished("the peg", p, tol))
}

/// Scene D: partial engagement — a plate with a peg reaching halfway up
/// the through-bore of a plate above it; one planar `Rest` (the plates'
/// mating faces) plus nine wall `Rest`s.
fn scene_d() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let tol = Tol::witness();
    let p = boolean_body(
        topo::union(
            &finished("the lower plate", plate6::<f64>(0.0), tol),
            &finished("the peg", plate6_cyl(2.0, 0.4, 1.1, BORE_R), tol),
            tol,
        )
        .unwrap(),
    )
    .body;
    let q = boolean_body(
        topo::subtract(
            &finished("the upper plate", plate6::<f64>(1.0), tol),
            &finished("the bore", plate6_cyl(2.0, 0.8, 1.4, BORE_R), tol),
            tol,
        )
        .unwrap(),
    )
    .body;
    (p, q)
}

/// The union must run, be exactly additive, and be tier-3 and
/// 3′-clean — the skip has exposed the zip's body, and that body has
/// to be right on its own.
fn union_honest(label: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    let bb = boolean_body(
        topo::union(a, b, Tol::witness())
            .unwrap_or_else(|e| panic!("{label}: the door must not refuse: {e:?}")),
    );
    assert_additive(volume(&bb.body), volume(a), volume(b));
    assert_eq!(validate_closed(&bb.body), Ok(()), "{label}: tier 2");
    assert_eq!(
        validate_geometric(&bb.body, Tol::witness()),
        Ok(()),
        "{label}: tier 3"
    );
    assert_eq!(
        validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness()),
        Ok(()),
        "{label}: tier 3′"
    );
    sweep::test_support::assert_legal_operand(label, &bb.body, Tol::witness());
    bb
}

fn is_cylinder(body: &Body<f64>, face: topo::FaceKey) -> bool {
    body.face_surface(face)
        .is_ok_and(|s| matches!(s, geom::Surface::Cylinder { .. }))
}

/// The merge records of a boolean result: each is a curved run's
/// `PeriodClosure`, its faces live and on a cylinder. Returns them.
fn assert_period_closures<'a>(label: &str, bb: &'a BooleanBody<f64>) -> Vec<&'a SkippedMerge> {
    for skip in &bb.naming.merge_skipped {
        assert!(
            matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. }),
            "{label}: unexpected skip reason {:?}",
            skip.reason
        );
        assert!(!skip.faces.is_empty(), "{label}: a record names its faces");
        for &f in &skip.faces {
            assert!(
                bb.body.get_face(f).is_some(),
                "{label}: recorded face {f:?} is live"
            );
            assert!(
                is_cylinder(&bb.body, f),
                "{label}: recorded face {f:?} is on a cylinder"
            );
        }
    }
    bb.naming.merge_skipped.iter().collect()
}

/// The surviving r = 0.5 faces: `(face, sense)` in face-arena order.
fn bore_radius_faces(body: &Body<f64>) -> Vec<(topo::FaceKey, bool)> {
    walls_at(body, BORE_R)
        .into_iter()
        .map(|f| (f, body.get_face(f).unwrap().sense.same_sense()))
        .collect()
}

fn face_of(body: &Body<f64>, he: topo::HalfEdgeKey) -> topo::FaceKey {
    body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
        .unwrap()
        .face
}

/// Edges shared by two DISTINCT faces of `set`, as `(edge, f1, f2)`.
fn shared_edges(
    body: &Body<f64>,
    set: &[topo::FaceKey],
) -> Vec<(topo::EdgeKey, topo::FaceKey, topo::FaceKey)> {
    body.edges()
        .filter_map(|(ek, e)| {
            let (f1, f2) = (face_of(body, e.he_plus), face_of(body, e.he_minus));
            (f1 != f2 && set.contains(&f1) && set.contains(&f2)).then_some((ek, f1, f2))
        })
        .collect()
}

/// `body`'s faces carried by a surface of `kind`.
fn faces_of_kind(body: &Body<f64>, kind: SurfaceKind) -> Vec<topo::FaceKey> {
    body.faces()
        .filter(|(f, _)| body.face_surface(*f).is_ok_and(|s| s.kind() == kind))
        .map(|(k, _)| k)
        .collect()
}

/// Every live face on either key, sorted.
fn faces_on(body: &Body<f64>, k1: topo::SurfaceKey, k2: topo::SurfaceKey) -> Vec<topo::FaceKey> {
    let mut faces: Vec<_> = body
        .faces()
        .filter(|(_, f)| f.surface == k1 || f.surface == k2)
        .map(|(k, _)| k)
        .collect();
    faces.sort();
    faces
}

fn sorted(mut faces: Vec<topo::FaceKey>) -> Vec<topo::FaceKey> {
    faces.sort();
    faces
}

/// Scene C: the proud peg flush at the bottom ships an honest body
/// whose only records are period closures. The peg's bottom rim lies on
/// the bore's bottom rim, so the section segments there are edges of
/// both solids; the chord join builds the union itself (JOIN-1), and
/// the bore wall it discards takes its surface with it. What the door
/// records is the two surviving wall runs (the peg's and the collar's
/// outer wall), each of whose glue would close its full period.
#[test]
fn proud_peg_walls_union_builds_through_the_join() {
    let (c, p) = scene_c();
    let bb = union_honest("C", &c, &p);
    assert_eq!(
        assert_period_closures("C", &bb).len(),
        2,
        "C: two wall runs"
    );
}

/// `face` alone onto a fresh key holding `surface`, outward-facing,
/// through the describing door with the stored description of every
/// edge the move strands restated on it. Returns the new key.
fn on_a_key_of_its_own(
    body: &mut Body<f64>,
    face: topo::FaceKey,
    surface: geom::Surface<f64>,
) -> topo::SurfaceKey {
    let charts = vec![Rechart::new(surface, face, geom_brep::FaceSense::ALONG)];
    let specs = topo::construction::Redescription::keeping_curves(
        body.carried_redescriptions(&charts).unwrap(),
    );
    // Lifts RechartUnvouched: the generators between sectors name the key the neighbours keep, on a curved chart whose residuals no door reads; the sectors on keys of their own are the row.
    let [key] = body
        .lifting_rechart_refusals_for_tests(|body| {
            body.set_face_surfaces_describing(charts, &specs, Tol::witness())
        })
        .unwrap()[..]
    else {
        panic!("one chart, one key")
    };
    key
}

/// A peg whose three wall sectors each sit on their OWN surface key
/// (same description): no one-key rung fires anywhere, so the door
/// glues them on their margins alone.
fn peg_with_split_wall_keys() -> (Body<f64>, Vec<topo::SurfaceKey>) {
    let mut body = peg_at(0.0, 0.0, 1.0);
    let mut keys = Vec::new();
    for f in walls_at(&body, BORE_R) {
        let described = body.face_surface(f).unwrap().clone();
        keys.push(on_a_key_of_its_own(&mut body, f, described));
    }
    assert_eq!(keys.len(), 3);
    assert_eq!(validate_closed(&body), Ok(()));
    (body, keys)
}

/// **The public door on a peg whose three wall sectors sit on keys of
/// their own** reads them on the carrier ladder, and the three sectors are
/// one run whose glue would close the full period: the door records
/// that `PeriodClosure`, naming every sector, and the run's verdicts
/// leave its sectors on one record unmerged (`[topo.one-record.merge]`),
/// no face gained or lost.
#[test]
fn a_full_period_run_on_keys_of_its_own_is_recorded_as_its_period_closure() {
    let (mut body, _) = peg_with_split_wall_keys();
    let faces_before = body.faces().count();
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .expect("a full-period run is recorded, never refused");
    assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
    let [skip] = &outcome.skipped[..] else {
        panic!("one record: {:?}", outcome.skipped);
    };
    assert!(
        matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. }),
        "{:?}",
        skip.reason
    );
    assert_eq!(
        sorted(skip.faces.clone()),
        sorted(walls_at(&body, BORE_R)),
        "the record names every sector of the run"
    );
    assert_one_record_unmerged(&body, faces_before);
}

/// `body` keeps its `faces` faces, and its wall sectors wear one record.
fn assert_one_record_unmerged(body: &Body<f64>, faces: usize) {
    assert_eq!(body.faces().count(), faces, "no face merged");
    let walls = walls_at(body, BORE_R);
    let records: std::collections::BTreeSet<_> = walls
        .iter()
        .map(|&f| body.get_face(f).unwrap().surface)
        .collect();
    assert_eq!(records.len(), 1, "the run's sectors wear one record");
    assert_eq!(validate_closed(body), Ok(()));
}

/// **The public door reads the planar pairs and the cylinder pairs of
/// one body** are each read by their own carriers — the two cap planes,
/// which never meet, glue nothing, and the cylinder sectors' run is
/// recorded as its period closure, left on one record unmerged.
#[test]
fn mixed_list_classifies_each_pair_by_its_own_kind() {
    let (mut body, _) = peg_with_split_wall_keys();
    let faces_before = body.faces().count();
    {
        let outcome = body
            .merge_coplanar_faces(Tol::witness())
            .unwrap_or_else(|e| panic!("each pair is its own kind: {e:?}"));
        assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
        assert!(
            matches!(
                outcome.skipped[..],
                [SkippedMerge {
                    reason: MergeCoplanarError::PeriodClosure { .. },
                    ..
                }]
            ),
            "the run's period closure: {:?}",
            outcome.skipped
        );
        assert_one_record_unmerged(&body, faces_before);
    }
}

/// A prism whose y = 0 wall is split in two coplanar faces at a
/// straight-angle vertex, and whose right end is two arcs of one
/// circle (centre (2.25, 0.5), meeting the straight walls at 26.6°, so
/// no joint is tangent), split in two cylinder faces at their shared
/// vertex. The extrude builds each run as ONE wall with one rim edge
/// on each cap; the station is cut into both rims and a chord `mef`
/// between the two copies splits the wall. Returns the two wall keys
/// (made distinct) and two keys of the one cylinder (made distinct).
fn d_prism_with_split_keys() -> (
    Body<f64>,
    (topo::SurfaceKey, topo::SurfaceKey),
    (topo::SurfaceKey, topo::SurfaceKey),
) {
    // The arc's centre is (2.25, 0.5); its far point (2.25 + r, 0.5)
    // splits the 233° sweep into two equal arcs, bulge = tan(θ/4).
    let r = (0.25f64 * 0.25 + 0.5 * 0.5).sqrt();
    let sweep = 2.0 * core::f64::consts::PI - 2.0 * 0.5f64.atan2(0.25);
    let bulge = (sweep / 2.0 / 4.0).tan();
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(2.0, 0.0), bulge),
        (Point2::new(2.25 + r, 0.5), bulge),
        (Point2::new(2.0, 1.0), 0.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0));
    let profile = Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let built = extrude(
        &profile,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap();
    let mut body = built.body.into_body();
    // Each run wall split at its station by a chord `mef` between the
    // station's two copies (the straight ruling, on the plane or the
    // cylinder alike). The sweep carries each rim as one edge over the
    // run, so the station is cut into both rims first: it is each run's
    // midpoint (the line run's two sides are equal, as are its arcs).
    let mut split_at_station = |run: &sweep::SideWall| {
        let mut station = |rim: topo::EdgeKey| {
            let curve = body.get_edge(rim).unwrap().curve;
            let (t0, t1) = body
                .get_curve_geom(curve)
                .unwrap()
                .certified()
                .unwrap()
                .params();
            body.split_edge(rim, (t0 + t1) * 0.5, Tol::witness())
                .unwrap()
                .vertex
        };
        let (bottom, top) = (station(run.bottom_rim), station(run.top_rim));
        let leaving = |v: topo::VertexKey| {
            body.half_edges()
                .find(|(h, he)| he.start == v && body.face_of_half_edge(*h) == Some(run.face))
                .unwrap()
                .0
        };
        let (he1, he2) = (leaving(bottom), leaving(top));
        body.mef_chord(
            topo::construction::MefSite::Chords { he1, he2 },
            Tol::witness(),
        )
        .unwrap();
    };
    let (line_run, arc_run) = (&built.walls[0][0], &built.walls[0][1]);
    assert_eq!(line_run.segments, vec![0, 1], "the y = 0 side is one run");
    assert_eq!(arc_run.segments, vec![2, 3], "the two arcs are one run");
    split_at_station(line_run);
    split_at_station(arc_run);
    let y0_walls: Vec<_> = body
        .faces()
        .filter(|(fk, _)| match body.face_surface(*fk) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let (origin, normal) = (frame.origin(), frame.axis());
                origin.y.abs() < 1e-12 && normal.y < -0.5
            }
            _ => false,
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(
        y0_walls.len(),
        2,
        "the straight-angle vertex splits the y = 0 wall"
    );
    let walls = distinct_keys(&mut body, y0_walls[0], y0_walls[1]);
    let arcs = walls_at(&body, r);
    assert_eq!(arcs.len(), 2, "two arcs of one circle");
    let cyls = distinct_keys(&mut body, arcs[0], arcs[1]);
    assert_eq!(validate_closed(&body), Ok(()));
    (body, walls, cyls)
}

/// The two faces' keys, re-homing `b` onto a fresh copy of its
/// description when the constructor put both on one key.
fn distinct_keys(
    body: &mut Body<f64>,
    a: topo::FaceKey,
    b: topo::FaceKey,
) -> (topo::SurfaceKey, topo::SurfaceKey) {
    let ka = body.get_face(a).unwrap().surface;
    let kb = body.get_face(b).unwrap().surface;
    if ka != kb {
        return (ka, kb);
    }
    let described = body.get_surface(kb).unwrap().clone();
    // Lifts RechartStrandsDescriptions: the row's premise is the key the face left, which its descriptions still name.
    let fresh = body
        .set_face_surface_unvouched_for_tests(
            b,
            FaceSurface::New {
                surface: described,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    (ka, fresh)
}

/// **The public door glues** a `(Plane, Plane)` pair and a
/// `(Cylinder, Cylinder)` pair on keys of their own that each genuinely
/// meet at an edge BOTH glue on their margins — the D-prism's split
/// `y = 0` wall and its arc run, short of a full period — in one call,
/// nothing recorded.
#[test]
fn planar_and_cylinder_pairs_glue_in_one_call() {
    let (mut body, _, _) = d_prism_with_split_keys();
    let faces_before = body.faces().count();
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(outcome.groups.len(), 2, "{:?}", outcome.groups);
    for group in &outcome.groups {
        assert_eq!(group.absorbed.len(), 1, "{group:?}");
        assert!(
            body.get_face(group.kept).is_some() && body.get_face(group.absorbed[0]).is_none(),
            "the pair glued: {group:?}"
        );
    }
    assert!(outcome.skipped.is_empty(), "{:?}", outcome.skipped);
    assert_eq!(body.faces().count(), faces_before - 2);
    assert_eq!(validate_closed(&body), Ok(()));
}

/// **The public door on two keys of one peg wall** — two sectors on
/// `k`, the third on `k2` — are one run, and the three close the full period: no group
/// commits, and the one record names the three live sectors.
/// (Construction after the R1 review probe and R2's MAJOR 1.)
#[test]
fn a_run_across_keys_is_recorded_whole() {
    let mut body = peg_at(0.0, 0.0, 1.0);
    let walls = walls_at(&body, BORE_R);
    let k = body.get_face(walls[0]).unwrap().surface;
    let described = body.get_surface(k).unwrap().clone();
    let k2 = on_a_key_of_its_own(&mut body, walls[2], described);
    let faces_before = body.faces().count();
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
    assert_eq!(body.faces().count(), faces_before);
    let [skip] = &outcome.skipped[..] else {
        panic!("one record: {:?}", outcome.skipped);
    };
    assert!(
        matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. }),
        "{:?}",
        skip.reason
    );
    for &f in &skip.faces {
        assert!(body.get_face(f).is_some(), "recorded face {f:?} is live");
    }
    assert_eq!(
        sorted(skip.faces.clone()),
        faces_on(&body, k, k2),
        "the record names every live face on either key"
    );
}

/// **The public door on a surface with NO live face** — kept alive only
/// by an edge description after every face left it — glues nothing:
/// the door's only records are the body's own wall runs' period
/// closures. (Construction after the R1/R2 review probes: scene C's
/// shipped body with every peg-wall face re-keyed.)
#[test]
fn a_surface_with_no_live_face_glues_nothing() {
    let (c, p) = scene_c();
    let mut body = union_honest("C", &c, &p).body.into_body();
    let walls = walls_at(&body, BORE_R);
    let pk = body.get_face(walls[0]).unwrap().surface;
    assert!(
        walls
            .iter()
            .all(|&f| body.get_face(f).unwrap().surface == pk)
    );
    for &f in &walls {
        let described = body.get_surface(pk).unwrap().clone();
        // Lifts RechartStrandsDescriptions: the row's premise is the key the face left, which its descriptions still name.
        body.set_face_surface_unvouched_for_tests(
            f,
            FaceSurface::New {
                surface: described,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    }
    assert!(
        body.get_surface(pk).is_ok(),
        "{pk:?} stays live with zero faces (held by an edge description) — if the \
         orphan rule changed, re-pin this row on another construction"
    );
    assert!(faces_on(&body, pk, pk).is_empty());
    assert_eq!(validate_closed(&body), Ok(()));
    // At rest: the re-charted walls store their rows again, minted
    // here so the door reads a body whose rows are current.
    topo::mint_pcurves(&mut body, Tol::witness()).unwrap();
    let want = body.merge_coplanar_faces(Tol::witness()).unwrap();
    assert!(
        want.groups.is_empty()
            && want
                .skipped
                .iter()
                .all(|r| matches!(r.reason, MergeCoplanarError::PeriodClosure { .. })),
        "the door records only period closures: {want:?}"
    );
}

/// A cone frustum (a revolved trapezoid whose slant meets the axis).
fn frustum() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(0.5, 1.0), 0.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    revolve(&profile, axis_y(), Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

/// **A plane meeting a cone and a plane meeting a cylinder glue
/// alike**: never, inside and outside the ladder. Two kinds are no one
/// carrier at any margin.
#[test]
fn a_pair_of_two_kinds_never_glues_inside_or_outside_the_ladder() {
    for (label, mut body) in [
        ("plane, cone", frustum()),
        ("plane, cylinder", peg_at(0.0, 0.0, 1.0)),
    ] {
        let outcome = body
            .merge_coplanar_faces(Tol::witness())
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert!(
            outcome.groups.is_empty(),
            "{label}: two kinds never glue: {:?}",
            outcome.groups
        );
    }
}

fn axis_y() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// Two distinct keys of one kind on `body`: the first two faces of that
/// kind, one re-homed onto a fresh copy of its description when the
/// constructor put them all on one key.
fn two_keys_of(body: &mut Body<f64>, kind: SurfaceKind) -> (topo::SurfaceKey, topo::SurfaceKey) {
    let faces: Vec<_> = body
        .faces()
        .filter(|(fk, _)| body.face_surface(*fk).map(geom::Surface::kind) == Ok(kind))
        .map(|(k, _)| k)
        .collect();
    assert!(faces.len() >= 2, "{kind:?}: need two faces, got {faces:?}");
    let keys: std::collections::BTreeSet<_> = faces
        .iter()
        .map(|&f| body.get_face(f).unwrap().surface)
        .collect();
    if keys.len() >= 2 {
        let mut it = keys.into_iter();
        return (it.next().unwrap(), it.next().unwrap());
    }
    distinct_keys(body, faces[0], faces[1])
}

/// A full revolve of `verts` about `y`.
fn revolved_profile(verts: Vec<(Point2<f64>, f64)>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(verts)])
        .validate(Tol::witness())
        .unwrap();
    revolve(&profile, axis_y(), Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

/// `body`'s one `kind` wall halved along the meridian opposite its seam:
/// each of its two rims split at its antipode, the opposite meridian
/// drawn between the splits (`meridian(a, b)`, the carrier and its
/// interval), and the seam, now between the halves, restated as a plain
/// chart edge. A full revolve sweeps each wall as one face; this is the
/// pair of faces on one key a half-turn pair of meridians bounds.
fn halved(
    mut body: Body<f64>,
    kind: SurfaceKind,
    meridian: impl Fn(Point3<f64>, Point3<f64>) -> (geom::Curve3<f64>, f64, f64),
) -> Body<f64> {
    use topo::construction::MefSite;
    let tol = Tol::witness();
    let [wall] = body
        .faces()
        .filter(|(fk, _)| body.face_surface(*fk).is_ok_and(|s| s.kind() == kind))
        .map(|(k, _)| k)
        .collect::<Vec<_>>()[..]
    else {
        panic!("{kind:?}: one wall");
    };
    let key = body.get_face(wall).unwrap().surface;
    let (_, hes) = topo::props::loop_edges(
        body.cycle_loop(body.get_face(wall).unwrap().outer)
            .expect("a cycle loop"),
    )
    .unwrap();
    let edge_of = |h| body.get_half_edge(h).unwrap().edge;
    let seam = hes
        .iter()
        .map(|&h| edge_of(h))
        .find(|&e| {
            let ed = body.get_edge(e).unwrap();
            body.face_of_half_edge(ed.he_plus) == body.face_of_half_edge(ed.he_minus)
        })
        .expect("the wall's seam");
    let rims: Vec<_> = hes
        .iter()
        .map(|&h| edge_of(h))
        .filter(|&e| e != seam && body.edge_vertices(e).is_some_and(|(a, b)| a == b))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(rims.len(), 2, "{kind:?}: two rims");
    let split: Vec<_> = rims
        .into_iter()
        .map(|rim| {
            let (t0, t1) = body
                .get_curve_geom(body.get_edge(rim).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap()
                .params();
            body.split_edge(rim, 0.5 * (t0 + t1), tol).unwrap().vertex
        })
        .collect();
    let (_, hes) = topo::props::loop_edges(
        body.cycle_loop(body.get_face(wall).unwrap().outer)
            .expect("a cycle loop"),
    )
    .unwrap();
    let from = |v| {
        *hes.iter()
            .find(|&&h| body.get_half_edge(h).unwrap().start == v)
            .unwrap()
    };
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let (carrier, t0, t1) = meridian(at(split[0]), at(split[1]));
    let mut spec = body
        .get_curve_geom(body.get_edge(seam).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .restated_spec();
    body.mef(
        MefSite::Chords {
            he1: from(split[0]),
            he2: from(split[1]),
        },
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(key),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        FaceSurface::Inherit,
        tol,
    )
    .expect("the opposite meridian halves the wall");
    spec.description = geom_brep::EdgeDescriptionSpec::chart(key);
    body.restate_stored_edge(seam, spec.description, tol)
        .expect("the seam restates as a chart edge between the halves");
    body
}

/// **The public door on a sphere pair, a torus pair and a cone pair whose
/// union closes its carrier's period.** A full revolve sweeps each wall as
/// one face, so each pair is that face halved along the meridian opposite
/// its seam: the ball's two lunes (`sweep::test_support::two_lunes`), a
/// D-section torus and a frustum, each halved ([`halved`]), one half
/// re-homed onto a key of its own. Each pair is one run closing its
/// carrier's full period. The torus's and the cone's record is that
/// `PeriodClosure`, and the ball's `ChartVertex`, each naming both faces. (After the R1 review probe.)
///
/// A sphere's carrier is simply connected, so a run on it bridges
/// (`a_sphere_zone_halved_by_two_meridians_bridge_merges`); the lunes
/// record all the same, and for a reason the carrier's kind does not
/// reach. Their union is the WHOLE sphere, so the last meridian the
/// absorption leaves is a strut with both ends free — the two poles — and
/// pruning it would leave a sphere face that holds its poles at no vertex
/// (`strut`'s `Singular` refusal), with no seam at all.
#[test]
fn sphere_torus_and_cone_pairs_record_their_period_closure() {
    let mut ball = revolved_profile(vec![
        (Point2::new(0.0, -0.7), 1.0),
        (Point2::new(0.0, 0.7), 0.0),
    ]);
    sweep::test_support::two_lunes(&mut ball, Tol::witness());
    // The torus: the outer half of a tube of radius 0.3 about the circle
    // of radius 1, closed by its chord.
    let tube = revolved_profile(vec![
        (Point2::new(1.0, -0.3), 1.0),
        (Point2::new(1.0, 0.3), 0.0),
    ]);
    let torus = halved(tube, SurfaceKind::Torus, |a, b| {
        // The tube circle at the azimuth of the two splits, a half turn
        // from `a` to `b` through its outermost point.
        let _ = b;
        let flat = Vec3::new(a.x, 0.0, a.z);
        let out = flat / flat.norm();
        let centre = Point3::origin() + out;
        let from = (a - centre) / (a - centre).norm();
        let normal = from.cross(out);
        (
            geom::Curve3::circle(centre, normal, geom_core::Size::fixture(0.3), from),
            0.0,
            core::f64::consts::PI,
        )
    });
    let cone = halved(
        revolved_profile(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(0.5, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ]),
        SurfaceKind::Cone,
        |a, b| {
            (
                geom::Curve3::line(a, geom_core::UnitVec3::along(b - a)),
                0.0,
                (b - a).norm(),
            )
        },
    );
    for (label, mut body, kind) in [
        ("ball", ball, SurfaceKind::Sphere),
        ("tube", torus, SurfaceKind::Torus),
        ("frustum", cone, SurfaceKind::Cone),
    ] {
        assert_eq!(validate_closed(&body), Ok(()), "{label}: tier 2");
        let (k1, k2) = two_keys_of(&mut body, kind);
        let pair = faces_on(&body, k1, k2);
        let outcome = body
            .merge_coplanar_faces(Tol::witness())
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert!(outcome.groups.is_empty(), "{label}: {:?}", outcome.groups);
        let [skip] = &outcome.skipped[..] else {
            panic!("{label}: one record: {:?}", outcome.skipped);
        };
        let as_read = match kind {
            SurfaceKind::Sphere => matches!(skip.reason, MergeCoplanarError::ChartVertex { .. }),
            _ => matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. }),
        };
        assert!(as_read, "{label}: {:?}", skip.reason);
        assert_eq!(sorted(skip.faces.clone()), pair);
    }
}

/// **Two faces on one sphere record whose union is a zone keep the
/// meridian between them.** A sphere zone, swept as one band
/// between its two rims, halved along the meridian opposite its seam
/// ([`halved`]), is the bridging run PR 7440 opened on a simply connected
/// carrier: the absorption kefs one meridian and `kemr` takes the other,
/// which is left twice in one loop with its ends on the rims rather than
/// free, so the pair would glue back to one face with two rings. The
/// role pass then asks which ring is the outline, and on a zone neither
/// closes in the chart: each rim winds a whole turn of azimuth, so each
/// slot reads `OuterOpen`, a decided refusal in either order. With no
/// slot placing the other rim, the run is left unmerged with a
/// `PeriodClosure` skip naming the pair, and the meridian stays.
#[test]
fn a_sphere_zone_halved_by_two_meridians_keeps_the_meridian_between_them() {
    // The unit sphere's zone |y| < 0.5, closed by the cylinder of radius
    // cos(30 deg) through its rims: the sphere wall is one band whose arc
    // sweeps 60 degrees, so the profile's bulge is tan(60 deg / 4).
    let rim = (0.75_f64).sqrt();
    let mut zone = halved(
        revolved_profile(vec![
            (Point2::new(rim, -0.5), (core::f64::consts::PI / 12.0).tan()),
            (Point2::new(rim, 0.5), 0.0),
        ]),
        SurfaceKind::Sphere,
        |a, b| {
            // The sphere's own meridian through `a`: a unit circle about
            // the centre in the plane of the axis and `a`'s azimuth,
            // turned from `a` toward `b`.
            let flat = Vec3::new(a.x, 0.0, a.z);
            let out = flat / flat.norm();
            let centre = Point3::origin();
            let from = (a - centre) / (a - centre).norm();
            let mut normal = out.cross(Vec3::new(0.0, 1.0, 0.0));
            if normal.cross(from).dot(b - a) < 0.0 {
                normal = normal * -1.0;
            }
            let angle = ((b - centre).dot(from) / (b - centre).norm()).acos();
            (
                geom::Curve3::circle(centre, normal, geom_core::Size::fixture(1.0), from),
                0.0,
                angle,
            )
        },
    );
    assert_eq!(validate_closed(&zone), Ok(()), "the halved zone: tier 2");
    let halves = faces_of_kind(&zone, SurfaceKind::Sphere);
    assert_eq!(halves.len(), 2, "the zone is two faces: {halves:?}");
    let outcome = zone
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|e| panic!("the zone: {e:?}"));
    assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
    let [skip] = &outcome.skipped[..] else {
        panic!("one record: {:?}", outcome.skipped);
    };
    assert!(
        matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. }),
        "{:?}",
        skip.reason
    );
    assert_eq!(sorted(skip.faces.clone()), sorted(halves));
    assert_eq!(
        faces_of_kind(&zone, SurfaceKind::Sphere).len(),
        2,
        "the pair is left as it arrived"
    );
    assert_eq!(validate_closed(&zone), Ok(()), "the zone: tier 2 after");
}

/// Scenes A and B: the floating and mid-bore pegs ship honest bodies —
/// additive volume, tiers 2, 3 and 3′ — whose only records are their
/// three wall runs' period closures. Each peg rim cuts the bore wall mid-height, and the
/// section loops' roles resolve on the rim arcs' own midpoints; the
/// result holds the peg exactly where it is, read at points, which an
/// additive volume alone does not pin.
#[test]
fn floating_and_mid_bore_pegs_ship_honest_with_their_period_closures() {
    use topo::SolidContainment::{In, Out};
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    for (label, (a, b), pts) in [
        (
            "A",
            scene_a(),
            [
                ((0.0, 0.0, 1.25), Out),
                ((0.0, 0.0, 1.75), In),
                ((0.0, 0.0, 2.25), In),
                ((1.0, 0.0, 1.5), In),
                ((1.0, 0.0, 2.25), Out),
            ],
        ),
        (
            "B",
            scene_b(),
            [
                ((0.0, 0.0, 0.75), In),
                ((0.0, 0.0, 1.25), In),
                ((0.0, 0.0, 1.75), Out),
                ((1.0, 0.0, 1.5), In),
                ((1.0, 0.0, 0.75), Out),
            ],
        ),
    ] {
        let bb = union_honest(label, &a, &b);
        assert_eq!(
            assert_period_closures(label, &bb).len(),
            3,
            "{label}: three wall runs"
        );
        assert_eq!(bb.body.solids().count(), 1, "{label}: one solid");
        for ((x, y, z), want) in pts {
            assert_eq!(
                topo::point_in_solid(
                    &bb.body,
                    geom_core::Point3::new(x, y, z),
                    band,
                    Tol::witness()
                )
                .ok(),
                Some(want),
                "{label} at ({x}, {y}, {z})"
            );
        }
    }
}

/// Scenes C and D: one side of the glued pair is CONSUMED by the
/// union before the door runs — scene C's bore wall, scene D's peg wall
/// — and its surface goes with it, so the door records only the
/// surviving wall runs' period closures. Both build through the chord
/// join (scene C's row above).
#[test]
fn consumed_side_of_the_pair_leaves_only_period_closures() {
    let (c, p) = scene_c();
    let bb = union_honest("C", &c, &p);
    assert_eq!(
        assert_period_closures("C", &bb).len(),
        2,
        "C: two wall runs"
    );

    let (p, q) = scene_d();
    let bb = union_honest("D", &p, &q);
    assert_eq!(assert_period_closures("D", &bb).len(), 1, "D: one wall run");
}

/// **A peg's planar caps and cylinder walls meet at edges and never
/// glue**: two kinds are no one carrier, and the door leaves both as
/// they are, its only records the walls' own period closure.
#[test]
fn a_pegs_caps_and_walls_never_glue() {
    let mut body = peg_at(0.0, 0.0, 1.0);
    let outcome = body
        .merge_coplanar_faces(Tol::witness())
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
    assert!(
        outcome
            .skipped
            .iter()
            .all(|r| matches!(r.reason, MergeCoplanarError::PeriodClosure { .. })),
        "{:?}",
        outcome.skipped
    );
}

/// Scenes E and F: two equal pegs stacked end to end, their walls one
/// cylinder carried on across the caps — continuations, one carrier by
/// margin. The union (F) is exact and honest, and its six wall faces are one run, all of one sense, each
/// lower sector meeting its upper across the z = 1 rim, whose glue
/// would close the full period: the one record is that
/// `PeriodClosure`.
#[test]
fn stacked_equal_pegs_same_sense_walls() {
    let lo = finished("the lower peg", peg_at(0.0, 0.0, 1.0), Tol::witness());
    let hi = finished("the upper peg", peg_at(0.0, 1.0, 1.0), Tol::witness());
    let bb = union_honest("F", &lo, &hi);
    let v = volume(&bb.body);
    assert!(
        (v - core::f64::consts::FRAC_PI_2).abs()
            <= 4.0 * f64::EPSILON * core::f64::consts::FRAC_PI_2,
        "F: two unit-height r = 1/2 pegs: {v}"
    );
    let [skip] = &assert_period_closures("F", &bb)[..] else {
        panic!("F: one record: {:?}", bb.naming.merge_skipped);
    };
    assert_eq!(
        skip.faces.len(),
        6,
        "F: the record names both walls: {skip:?}"
    );
    let faces = bore_radius_faces(&bb.body);
    assert_eq!(
        faces.len(),
        6,
        "F: both walls survive, split at z = 1: {faces:?}"
    );
    assert!(
        faces.iter().all(|&(_, s)| s == faces[0].1),
        "F: one sense throughout — a continuation, not a slit: {faces:?}"
    );
    let surfaces: std::collections::BTreeSet<_> = faces
        .iter()
        .map(|&(f, _)| bb.body.get_face(f).unwrap().surface)
        .collect();
    assert_eq!(
        surfaces.len(),
        1,
        "F: the glue leaves both walls on one record: {surfaces:?}"
    );
    let keys: Vec<_> = faces.iter().map(|&(f, _)| f).collect();
    // The rim's arcs at z = 1; the walls' rulings are lines.
    let cross: Vec<_> = shared_edges(&bb.body, &keys)
        .into_iter()
        .filter(|&(e, _, _)| {
            let edge = bb.body.get_edge(e).unwrap();
            bb.body
                .get_curve_geom(edge.curve)
                .and_then(topo::CurveGeom::certified)
                .is_some_and(|c| c.carrier().kind() == geom::CurveKind::Circle)
        })
        .collect();
    assert_eq!(
        cross.len(),
        3,
        "F: each lower sector meets its upper across the z = 1 rim: {cross:?}"
    );
}

/// **A curved glued pair merges through the glue's record.** Two
/// half-disc prisms stacked end to end: the union's glue door glues
/// their arc walls one cylinder, a continuation, and the merge reads
/// that pair through its record and glues the two walls into one wall
/// short of a full period, so nothing is recorded skipped.
#[test]
fn stacked_half_discs_merge_their_glued_arc_walls() {
    let half = |z0: f64| {
        let lp = bulge_loop(vec![
            (Point2::new(-BORE_R, 0.0), 0.0),
            (Point2::new(BORE_R, 0.0), 1.0),
        ]);
        finished(
            "a half disc",
            sweep::test_support::extruded(
                sweep::test_support::sketch_at(z0),
                vec![lp],
                1.0,
                Tol::witness(),
            ),
            Tol::witness(),
        )
    };
    let bb = union_honest("half discs", &half(0.0), &half(1.0));
    assert!(
        bb.naming.merge_skipped.is_empty(),
        "short of a full period, nothing is skipped: {:?}",
        bb.naming.merge_skipped
    );
    let walls = bore_radius_faces(&bb.body);
    assert_eq!(walls.len(), 1, "the two arc walls are one: {walls:?}");
}

/// The cycle halves of `f`'s loops, outer first.
fn face_halves(body: &Body<f64>, f: topo::FaceKey) -> Vec<topo::HalfEdgeKey> {
    body.face(f)
        .unwrap()
        .loops()
        .map(|(lk, _, _)| lk)
        .filter_map(|lk| match body.get_loop(lk).unwrap().boundary {
            topo::LoopBoundary::Cycle { first } => Some(body.loop_cycle(first).unwrap()),
            topo::LoopBoundary::Empty { .. } => None,
        })
        .flatten()
        .collect()
}

/// `f`'s `(rows stored, rows missing)`.
fn row_count(body: &Body<f64>, f: topo::FaceKey) -> (usize, usize) {
    let halves = face_halves(body, f);
    let stored = halves
        .iter()
        .filter(|&&he| body.pcurve(he).is_some())
        .count();
    (stored, halves.len() - stored)
}

/// The merge door on a curved sub-period run whose sectors arrive one
/// never minted, the other complete, through public doors alone: the
/// D-prism's two arc faces, one re-seated onto a new key and then onto
/// the other's key, which the setter's chart change leaves rowless.
/// The door holds a band and re-mints the staged result, so it merges
/// the run whichever sector was the rowless one — the survivor or the
/// absorbed sector — and leaves no face half-minted. (A full-period
/// run, such as a peg's three wall sectors, closes its period and is
/// recorded instead, so the run here is the prism's 233° arc.)
///
/// Adopted from the review of the loop-reparenting doors' re-mint
/// (its `reviewer_c2_merge_door_public_only` probe).
#[test]
fn a_curved_run_with_one_rowless_sector_merges_whichever_sector_it_is() {
    let tol = Tol::witness();
    let r = (0.25f64 * 0.25 + 0.5 * 0.5).sqrt();
    let mut rowless_kept = Vec::new();
    for i in 0..2usize {
        let (mut body, _, _) = d_prism_with_split_keys();
        topo::mint_pcurves(&mut body, tol).unwrap();
        let arcs = walls_at(&body, r);
        assert_eq!(arcs.len(), 2, "the prism's arc run is two sectors");
        let other = arcs[1 - i];
        let k = body.get_face(other).unwrap().surface;
        let described = body.get_surface(k).unwrap().clone();
        let sense = body.get_face(arcs[i]).unwrap().sense;
        // Lifts RechartStrandsDescriptions: the row's premise is the key the face left, which its descriptions still name.
        body.set_face_surface_unvouched_for_tests(
            arcs[i],
            FaceSurface::New {
                surface: described,
                sense,
            },
        )
        .unwrap();
        // Lifts RechartUnvouched: the row's premise is the rowless sector the chart change leaves.
        body.set_face_surface_unvouched_for_tests(arcs[i], FaceSurface::Shared { key: k, sense })
            .unwrap();
        assert_eq!(
            row_count(&body, arcs[i]).0,
            0,
            "case {i}: arc {i} arrives rowless"
        );
        assert_eq!(
            row_count(&body, other).1,
            0,
            "case {i}: the other sector arrives complete"
        );
        let outcome = body
            .merge_coplanar_faces(tol)
            .unwrap_or_else(|e| panic!("case {i}: the merge door refused: {e:?}"));
        assert!(
            outcome.skipped.is_empty(),
            "case {i}: the run is merged, not recorded as skipped: {:?}",
            outcome
                .skipped
                .iter()
                .map(|s| &s.reason)
                .collect::<Vec<_>>()
        );
        let run = [arcs[i], other];
        let groups: Vec<_> = outcome
            .groups
            .iter()
            .filter(|g| run.contains(&g.kept))
            .collect();
        let [group] = groups[..] else {
            panic!(
                "case {i}: the two-sector run is one group: {:?}",
                outcome.groups
            );
        };
        assert!(
            group.absorbed.len() == 1 && run.contains(&group.absorbed[0]),
            "case {i}: the group is the run: kept {:?}, absorbed {:?}",
            group.kept,
            group.absorbed
        );
        rowless_kept.push(group.kept == arcs[i]);
        let half_minted: Vec<_> = body
            .faces()
            .map(|(f, _)| (f, row_count(&body, f)))
            .filter(|&(_, (stored, missing))| stored > 0 && missing > 0)
            .collect();
        assert!(
            half_minted.is_empty(),
            "case {i}: half-minted faces after the merge: {half_minted:?}"
        );
    }
    assert!(
        rowless_kept.contains(&true) && rowless_kept.contains(&false),
        "the rowless sector is the survivor in one case and the absorbed sector in the other: \
         {rowless_kept:?}"
    );
}
