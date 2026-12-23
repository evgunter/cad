//! **Two rings of one solid on one rim, tied by its record.** Each body is
//! two rings of revolution about `y` whose profiles share the corner
//! `(2, 1)`, one solid (the second grafted into the first's), so each keeps
//! its own copy of the circle of radius 2 at height 1. The record of the two
//! circles, and of their two vertices, ties them: the gate reads their
//! wedges, and the embedding question reads them as one edge and asks every
//! two of the four faces round it. The lower ring's top is flat, `y = 1`
//! from the rim out; the upper ring's underside is what varies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{Body, Cell, EdgeKey, FaceKey, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// The full ring whose profile runs through `pts`, each with the bulge of
/// the side it starts.
fn ring(what: &str, pts: &[(f64, f64, f64)]) -> Body<f64> {
    let loop_ = pts
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    finished(
        what,
        revolved_about_y(loop_, Revolution::Full, tol()),
        tol(),
    )
    .into_body()
}

/// Two rings, one solid: the body, its two copies of the rim, and its faces
/// at the rim, the lower ring's flat top and the upper ring's underside.
struct Rings {
    body: Body<f64>,
    rims: [EdgeKey; 2],
    lips: [FaceKey; 2],
}

/// The lower ring, its top flat, and the upper one whose underside runs from
/// the rim to `(2.8, end)` with `bulge`.
fn rings(what: &str, (end, bulge): (f64, f64)) -> Rings {
    let lower = ring(what, &[(2.0, 1.0, 0.0), (3.0, 0.0, 0.0), (3.0, 1.0, 0.0)]);
    let upper = ring(what, &[(2.0, 1.0, bulge), (2.8, end, 0.0), (2.8, 2.0, 0.0)]);
    let solid = lower.solids().next().unwrap().0;
    // Reversed twice over: grafted with its own sides.
    let body = topo::test_support::grafted_reverted_unrefused(&lower, solid, &upper.reverted());
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let rims: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (v, w) = body.edge_vertices(k).unwrap();
            let p = point(v);
            v == w && ((p.x * p.x + p.z * p.z).sqrt() - 2.0).abs() < 1e-12
        })
        .collect();
    let [a, b] = rims[..] else {
        panic!("{what}: the rim twice: {rims:?}");
    };
    // The lip of each ring: its face at the rim that reaches the other rim
    // of its flat top, or of its underside.
    let lip = |e: EdgeKey, (r, y): (f64, f64)| {
        let d = body.get_edge(e).unwrap();
        [d.he_plus, d.he_minus]
            .map(|he| body.face_of_half_edge(he).unwrap())
            .into_iter()
            .find(|&f| {
                body.edges().any(|(k, d)| {
                    k != e
                        && [d.he_plus, d.he_minus]
                            .iter()
                            .any(|&he| body.face_of_half_edge(he) == Some(f))
                        && {
                            let p = point(body.edge_vertices(k).unwrap().0);
                            ((p.x * p.x + p.z * p.z).sqrt() - r).abs() < 1e-12
                                && (p.y - y).abs() < 1e-12
                        }
                })
            })
    };
    let find = |at| {
        [a, b]
            .into_iter()
            .find_map(|e| lip(e, at))
            .unwrap_or_else(|| panic!("{what}: a lip that reaches {at:?}"))
    };
    let lips = [find((3.0, 1.0)), find((2.8, end))];
    Rings {
        body,
        rims: [a, b],
        lips,
    }
}

/// The findings of `r`'s finish, with the rims' record or without.
fn findings(r: &Rings, recorded: bool) -> Vec<ValidationError> {
    let [a, b] = r.rims;
    let [v, w] = [a, b].map(|e| r.body.edge_vertices(e).unwrap().0);
    let built = topo::Built::of(r.body.clone());
    let built = if recorded {
        built.recording(topo::test_support::records(
            &r.body,
            [
                (Cell::Edge(a), Cell::Edge(b)),
                (Cell::Vertex(v), Cell::Vertex(w)),
            ],
        ))
    } else {
        built
    };
    match topo::finish(built, tol()) {
        Ok(_) => Vec::new(),
        Err(e) => e.as_slice().to_vec(),
    }
}

/// **A ring resting on another's rim, a gap between their lips, finishes
/// on its record** and refuses the overlap without it. *Breaks if* two
/// rings tied on one vertex are read by no tie.
#[test]
fn two_rings_with_a_gap_between_their_lips_finish_on_their_record() {
    let r = rings("a gap", (1.4, 0.0));
    let got = findings(&r, true);
    assert!(got.is_empty(), "recorded: {got:?}");
    let got = findings(&r, false);
    assert!(
        got.iter()
            .any(|f| matches!(f, ValidationError::UnrecordedContact { .. })),
        "unrecorded: {got:?}"
    );
}

/// **A lip that leaves the rim clear of the other and comes back through it
/// is refused at that pair of faces.** The underside leaves 30° above the
/// flat top and arches down through it near radius 2.7, so the wedges read
/// apart at every point of the rim and the sides say nothing. The question
/// names the two lips, which share the tied rim and nothing else. *Breaks
/// if* a pair of faces is not asked because a tie names an edge of both, or
/// if tier 3′'s sides are taken for the whole of the tie.
#[test]
fn a_lip_that_comes_back_through_the_other_is_refused_at_that_pair() {
    let r = rings("back through", (0.9, -0.3356));
    let got = findings(&r, true);
    let lips = |x: &[FaceKey; 2]| *x == r.lips || [x[1], x[0]] == r.lips;
    assert!(
        matches!(&got[..], [ValidationError::BoundaryMeetsItself { faces, .. }] if lips(faces)),
        "the lips {:?}: {got:?}",
        r.lips
    );
}

/// **Two lips that leave the rim along one tangent are not certified.** The
/// underside leaves the rim along the flat top and curves up off it, so the
/// solid is embedded, but their order round the rim is read at first order
/// nowhere: the wedges' sides read a sheet along the other's bound as not
/// inside it, and the question refuses the pair, no second-order reading
/// parting two faces across a tie. *Breaks if* the sides' reading of two
/// sheets along one direction certifies the pair.
#[test]
fn two_lips_tangent_along_the_rim_are_refused() {
    let r = rings("tangent", (1.16, 0.099_02));
    let got = findings(&r, true);
    assert!(
        matches!(&got[..], [ValidationError::EmbeddingUncertified { .. }]),
        "{got:?}"
    );
}

/// **A quarter of a torus tube and a collar round half its open end**, one
/// solid, their half circle recorded: the tube of radius 1 about the circle
/// of radius 3 (axis `y`), cut square at `z = 0`, and round the upper or
/// lower half of that cut a collar whose bore is the cone about the cut's
/// own axis, of radius 1 at `z = 0` and opening by `flare` a unit. The
/// findings of its finish, and which of the solid's faces are the tube's
/// walls and the bore.
fn collared(flare: f64) -> (Vec<ValidationError>, Vec<FaceKey>, Vec<FaceKey>) {
    let what = format!("the collar flared {flare}");
    let round = |pts: &[(f64, f64, f64)], turn| {
        let loop_ = pts
            .iter()
            .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
            .collect();
        let body = revolved_about_y(loop_, Revolution::Partial(turn), tol());
        finished(&what, body, tol()).into_body()
    };
    let tube = round(&[(2.0, 0.0, 1.0), (4.0, 0.0, 1.0)], FRAC_PI_2);
    let up = tube.vertex_points().map(|(_, p)| p.z).sum::<f64>().signum();
    let collar = round(
        &[
            (1.0, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (2.0, 0.5, 0.0),
            (1.0 + 0.5 * flare, 0.5, 0.0),
        ],
        PI,
    );
    // The collar's axis, `y`, onto the cut's, `up·z` through (3, 0, 0).
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), up * FRAC_PI_2);
    let shift = Affine3::translation(Vec3::new(3.0, 0.0, 0.0));
    let place = |b: &Body<f64>, m| {
        topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap()
    };
    let collar = place(&place(&collar, &turn), &shift);
    let solid = tube.solids().next().unwrap().0;
    let body = topo::test_support::grafted_reverted_unrefused(&tube, solid, &collar.reverted());
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    // The half circles of the cut, each with its middle.
    let halves: Vec<_> = body
        .edges()
        .filter_map(|(k, _)| {
            let curve = body.edge(k)?.certified()?;
            let (t0, t1) = curve.params();
            let on = |p: Point3<f64>| {
                p.z.abs() < 1e-9 && (p.distance(Point3::new(3.0, 0.0, 0.0)) - 1.0).abs() < 1e-9
            };
            let quarter = |s: f64| curve.carrier().eval(t0 + s * (t1 - t0));
            [0.0, 0.25, 0.5, 1.0]
                .iter()
                .all(|&s| on(quarter(s)))
                .then(|| (k, quarter(0.5)))
        })
        .collect();
    let pairs: Vec<_> = halves
        .iter()
        .enumerate()
        .flat_map(|(i, &(a, p))| {
            halves[i + 1..]
                .iter()
                .filter(move |(_, q)| p.distance(*q) < 1e-9)
                .map(move |&(b, _)| (a, b))
        })
        .collect();
    let [(a, b)] = pairs[..] else {
        panic!("{what}: one half circle twice: {halves:?}");
    };
    let mut cells = vec![(Cell::Edge(a), Cell::Edge(b))];
    let ends = |e| <[_; 2]>::from(body.edge_vertices(e).unwrap());
    for v in ends(a) {
        for w in ends(b) {
            if point(v).distance(point(w)) < 1e-9 {
                cells.push((Cell::Vertex(v), Cell::Vertex(w)));
            }
        }
    }
    assert_eq!(cells.len(), 3, "{what}: the half circle and its two ends");
    let of_kind = |kind: geom::SurfaceKind| {
        body.faces()
            .map(|(f, _)| f)
            .filter(|&f| body.face(f).unwrap().surface().unwrap().kind() == kind)
            .collect()
    };
    let (walls, bore) = (
        of_kind(geom::SurfaceKind::Torus),
        of_kind(geom::SurfaceKind::Cone),
    );
    let records = topo::test_support::records(&body, cells);
    let got = match topo::finish(topo::Built::of(body).recording(records), tol()) {
        Ok(_) => Vec::new(),
        Err(e) => e.as_slice().to_vec(),
    };
    (got, walls, bore)
}

/// **A lip that crosses the other part of the way round is refused.** A
/// torus is its own mirror image across a meridian's plane, so its wall
/// leaves that circle along the circle's axis all the way round, inside the
/// flared bore by one angle everywhere: the wedges read apart at every
/// point, and the order of the sheets at the rim never changes. The tube
/// then bends toward its own axis, and on that side alone comes out through
/// the bore, at `z` about four times the flare. The finding names a wall of
/// the tube and the bore. Flared past what the tube bends over the collar's
/// height, the solid finishes. *Breaks if* the sides read at the rim are
/// taken for the whole of the tie, or the two lips are not asked.
#[test]
fn a_lip_that_crosses_the_other_part_of_the_way_round_is_refused() {
    let (got, ..) = collared(1.0);
    assert!(got.is_empty(), "the bore clear of the tube: {got:?}");
    let (got, walls, bore) = collared(0.05);
    let lips = |[a, b]: &[FaceKey; 2]| {
        (walls.contains(a) && bore.contains(b)) || (walls.contains(b) && bore.contains(a))
    };
    assert!(
        matches!(&got[..], [ValidationError::BoundaryMeetsItself { faces, .. }] if lips(faces)),
        "a wall of {walls:?} and the bore {bore:?}: {got:?}"
    );
}
