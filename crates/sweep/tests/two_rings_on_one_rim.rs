//! **Two rings of one solid on one rim, tied by its record.** Each body is
//! two rings of revolution about `y` whose profiles share the corner
//! `(2, 1)`, one solid (the second grafted into the first's), so each keeps
//! its own copy of the circle of radius 2 at height 1. The record of the two
//! circles, and of their two vertices, ties them: the gate reads their
//! wedges, and the embedding question reads them as one edge and asks every
//! two of the four faces round it. The lower ring's top is flat, `y = 1`
//! from the rim out; the upper ring's underside is what varies. A solid of
//! two outer shells is no finished body, so each row reads the gate's tie
//! and its question on the body as it stands
//! ([`topo::test_support::asked_on_records`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::clearance::{CertificateArm, Crossing, Embedding, EngineRefusal, SharedCell};
use topo::{Body, Cell, CurvedUnread, EdgeKey, FaceKey, TouchUnread, ValidationError};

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
    let body = topo::test_support::grafted_as_one_solid(&lower, solid, &upper);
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

/// What the gate reads of `r` on the rims' record: what the sides refuse,
/// and the question's verdict on `faces`.
fn asked(r: &Rings, faces: Vec<FaceKey>) -> (Vec<ValidationError>, Embedding) {
    let [a, b] = r.rims;
    let [v, w] = [a, b].map(|e| r.body.edge_vertices(e).unwrap().0);
    let cells = [
        (Cell::Edge(a), Cell::Edge(b)),
        (Cell::Vertex(v), Cell::Vertex(w)),
    ];
    asked_on(&r.body, cells, faces)
}

/// Every face of `body`.
fn every_face(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces().map(|(f, _)| f).collect()
}

/// What the gate reads of `body` with `cells` recorded, the question asked
/// of `faces`.
fn asked_on(
    body: &Body<f64>,
    cells: impl IntoIterator<Item = (Cell, Cell)>,
    faces: Vec<FaceKey>,
) -> (Vec<ValidationError>, Embedding) {
    let records = topo::test_support::records(body, cells);
    topo::test_support::asked_on_records(body, &records, faces, tol())
        .expect("every record is read")
}

/// **A ring resting on another's rim, a gap between their lips, is
/// embedded on its record.** *Breaks if* two rings tied on one vertex are
/// read by no tie.
#[test]
fn two_rings_with_a_gap_between_their_lips_are_embedded_on_their_record() {
    let r = rings("a gap", (1.4, 0.0));
    let (sides, verdict) = asked(&r, every_face(&r.body));
    assert!(sides.is_empty(), "{sides:?}");
    assert!(matches!(verdict, Embedding::Embedded), "{verdict:?}");
}

/// **A lip that leaves the rim clear of the other and comes back through it
/// is refused at that pair of faces.** The underside leaves 30° above the
/// flat top and arches down through it near radius 2.7, so the wedges read
/// apart at every point of the rim and the sides say nothing. The question
/// is asked of the two lips alone, which share the tied rim and nothing
/// else (the whole body crosses elsewhere too), and finds a path of one
/// through the other. *Breaks if* a pair of faces is not asked because a tie
/// names an edge of both, or if tier 3′'s sides are taken for the whole of
/// the tie.
#[test]
fn a_lip_that_comes_back_through_the_other_is_refused_at_that_pair() {
    let r = rings("back through", (0.9, -0.3356));
    let (sides, verdict) = asked(&r, r.lips.to_vec());
    assert!(sides.is_empty(), "{sides:?}");
    assert!(
        matches!(&verdict, Embedding::Crosses(Crossing::SideChange(at))
            if one_of_each(at.faces, &r.lips[..1], &r.lips[1..])),
        "the lips {:?}: {verdict:?}",
        r.lips
    );
}

/// Whether `x` and `y` are a face of `a` and one of `b`, either way round.
fn one_of_each((x, y): (FaceKey, FaceKey), a: &[FaceKey], b: &[FaceKey]) -> bool {
    (a.contains(&x) && b.contains(&y)) || (a.contains(&y) && b.contains(&x))
}

/// The bulge whose arc from the rim to `(2.8, 1.24)` leaves along the flat
/// top: the tangent of half the chord's angle, a rise of 0.24 over 0.8.
fn tangent_bulge() -> f64 {
    (1.09_f64.sqrt() - 1.0) / 0.3
}

/// Whether the question refuses the two lips of `r` at second order.
fn refused_at_second_order(verdict: &Embedding, r: &Rings) -> bool {
    matches!(
        verdict,
        Embedding::Refused(EngineRefusal::Uncertified {
            a,
            b,
            arm: CertificateArm::SecondOrder,
            ..
        }) if one_of_each((*a, *b), &r.lips[..1], &r.lips[1..])
    )
}

/// **Two lips that leave the rim along one tangent are refused by the sides
/// and by the question.** The underside leaves the rim along the flat top
/// and curves up off it, so the solid is embedded, but the order of the two
/// round the rim is read at first order nowhere. Tier 3′ refuses it at the
/// rim's vertex, whose link does not read; the reading of the two rims'
/// wedges says nothing, since it reads a sheet along the other's bound as
/// not inside it. The question refuses the pair by its second-order arm,
/// which parts no two faces across a tie. *Breaks if* either stops refusing.
#[test]
fn two_lips_tangent_along_the_rim_are_refused_by_the_sides_and_the_question() {
    let r = rings("tangent", (1.24, tangent_bulge()));
    let (sides, verdict) = asked(&r, r.lips.to_vec());
    assert!(
        matches!(
            sides[..],
            [ValidationError::BoundaryCrossesItselfUndecided {
                why: TouchUnread::Curved(CurvedUnread::Unreadable),
                ..
            }]
        ),
        "{sides:?}"
    );
    assert!(
        refused_at_second_order(&verdict, &r),
        "the lips {:?}: {verdict:?}",
        r.lips
    );
}

/// **Two lips a hair off one tangent pass the sides, and the question is
/// what refuses them.** The underside leaves the rim 100 ε below the flat
/// top, an angle past the band, and curves up through it at once: it is
/// never more than about `3 (100 ε)²` through the other lip, far within
/// the band. The wedges
/// read apart, so tier 3′ lets the solid through, and nothing but the
/// question's refusal keeps it from being certified. *Breaks if* that
/// refusal is dropped as one the sides already make.
#[test]
fn two_lips_a_hair_off_one_tangent_are_refused_by_the_question_alone() {
    let hair = 100.0 * tol().eps();
    let r = rings("a hair off", (1.24, tangent_bulge() + hair));
    let (sides, verdict) = asked(&r, r.lips.to_vec());
    assert!(sides.is_empty(), "{sides:?}");
    assert!(
        refused_at_second_order(&verdict, &r),
        "the lips {:?}: {verdict:?}",
        r.lips
    );
}

/// **A quarter of a torus tube and a collar round half its open end**, one
/// solid, their half circle recorded: the tube of radius 1 about the circle
/// of radius 3 (axis `y`), cut square at `z = 0`, and round the upper or
/// lower half of that cut a collar whose bore is the cone about the cut's
/// own axis, of radius 1 at `z = 0` and opening by `flare` a unit. What the
/// gate reads of it, the question asked of every face or of the tube's walls
/// and the bore alone, and which faces those are.
fn collared(
    flare: f64,
    lips_alone: bool,
) -> (Vec<ValidationError>, Embedding, Vec<FaceKey>, Vec<FaceKey>) {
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
    let body = topo::test_support::grafted_as_one_solid(&tube, solid, &collar);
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
    let (walls, bore): (Vec<_>, Vec<_>) = (
        of_kind(geom::SurfaceKind::Torus),
        of_kind(geom::SurfaceKind::Cone),
    );
    let faces = if lips_alone {
        [&walls[..], &bore[..]].concat()
    } else {
        every_face(&body)
    };
    let (sides, verdict) = asked_on(&body, cells, faces);
    (sides, verdict, walls, bore)
}

/// **A lip that crosses the other part of the way round is refused.** A
/// torus is its own mirror image across a meridian's plane, so its wall
/// leaves that circle along the circle's axis all the way round, inside the
/// flared bore by one angle everywhere: the wedges read apart at every
/// point, and the order of the sheets at the rim never changes. The tube
/// then bends toward its own axis, and on that side alone comes out through
/// the bore, at `z` about four times the flare. The question, asked of the
/// tube's walls and the bore alone, refuses one of them against the bore: an
/// edge that ends the bore is within the band of that wall, where the
/// crossing leaves the collar. Flared past what the tube bends over the collar's
/// height, the solid is embedded.
///
/// Why an in-band gap and not a crossing (read from the code, not run): a
/// crossing the walk proves outranks the gap, which is held while the pair
/// is walked, but nothing proves one here. A change of side is shown only
/// through a plane or a cylinder (`injective::passes`), and neither parts
/// from a torus at an angle along a meridian. The other proof is two
/// stations of the two faces within ε, which the walk's cells do not meet.
///
/// *Breaks if* the sides read at the rim are taken for the whole of the
/// tie, or the two lips are not asked.
#[test]
fn a_lip_that_crosses_the_other_part_of_the_way_round_is_refused() {
    let (sides, verdict, ..) = collared(1.0, false);
    assert!(sides.is_empty(), "the bore clear of the tube: {sides:?}");
    assert!(
        matches!(verdict, Embedding::Embedded),
        "the bore clear of the tube: {verdict:?}"
    );
    let (sides, verdict, walls, bore) = collared(0.05, true);
    assert!(sides.is_empty(), "the bore it crosses: {sides:?}");
    assert!(
        matches!(&verdict, Embedding::Refused(EngineRefusal::Sliver { a, b, near: Some(near), .. })
            if one_of_each((*a, *b), &walls, &bore) && matches!(near.shared, SharedCell::Edge(_))),
        "a wall of {walls:?} and the bore {bore:?}: {verdict:?}"
    );
}
