//! **A spline wall standing on a plane at one point inside it, in every
//! operation and order.** The barrel is a loft through three circles, of
//! radius 1, 1.4 and 1 at z = 0, 1 and 2, whose four walls are quarter
//! arcs bulged both ways. The slab's near face is upright and stands off
//! the axis by the barrel's greatest radius, turned `30°` or `45°` round
//! it, so the touch is inside a wall, clear of the smooth seams between
//! walls (those are at the quarter turns).
//!
//! The two solids meet at that point and nowhere else: the union is both
//! of them with the touch's one record, a difference is its first operand
//! and the intersection is empty
//! (`topo`'s `boolean/point_touch.rs`; the certificate is `geom-brep`'s
//! `wall_touch`). Before the door read a spline wall every one of them
//! refused, `FallbackExtentUnsupported`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::StandIn;
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::{brick, finished, prism_on, stacked_at};
use topo::{
    AtRestBody, Body, BooleanError, BooleanResult, BooleanResultKind, Cell, ContactRecords,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through circles of the given radii, a unit apart up z.
fn round(radii: [f64; 3]) -> AtRestBody<f64> {
    let circle = |r: f64| {
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])]
    };
    let sections: Vec<sweep::Section> = radii.into_iter().map(circle).collect();
    let loft = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    finished("the loft", loft.expect("the loft").body.into_body(), tol())
}

fn barrel() -> AtRestBody<f64> {
    round([1.0, 1.4, 1.0])
}

/// The slab `2` thick and `6` high whose near face stands `off` the z
/// axis, facing it, turned `turn` degrees round it, and runs `along` that
/// face from the point nearest the axis.
fn slab(turn: f64, off: f64, along: (f64, f64)) -> AtRestBody<f64> {
    let band = Band::linear(tol()).unwrap();
    let unit = |v| UnitVec3::new(v, StandIn::Reading, band).unwrap();
    let (s, c) = turn.to_radians().sin_cos();
    let at = |p: f64, q: f64| (Point2::new(c * p - s * q, s * p + c * q), 0.0);
    let corners = vec![
        at(off, along.0),
        at(off + 2.0, along.0),
        at(off + 2.0, along.1),
        at(off, along.1),
    ];
    let floor = RigidMotion::from_aim_and_reference(
        Point3::new(0.0, 0.0, -1.0),
        unit(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(1.0, 0.0, 0.0),
        StandIn::Reading,
        band,
    );
    let plane = profile::SketchPlane::from_frame(floor.unwrap());
    finished("the slab", prism_on(plane, corners, 6.0, tol()), tol())
}

const WIDE: (f64, f64) = (-3.0, 3.0);
const SLAB: f64 = 72.0;

/// A body's volume, and how far the reading may stand from it.
fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("the body does not measure: {e:?}"))
        .enclosure;
    (m.volume, m.volume_pad)
}

/// `body` measures the volume `want`, to both readings' pads.
fn measures(what: &str, body: &AtRestBody<f64>, want: (f64, f64)) {
    let (v, pad) = volume(body);
    assert!(
        (v - want.0).abs() <= pad + want.1 + 1e-12 * want.0,
        "{what}: volume {v} ± {pad:e}, wanted {want:?}"
    );
}

/// `x` and `y` met at one point, of volumes `vx` and `vy`, in each
/// operation: two solids and one face–face record, `x` itself, nothing.
fn meet_at_a_point(
    what: &str,
    (x, vx): (&AtRestBody<f64>, (f64, f64)),
    (y, vy): (&AtRestBody<f64>, (f64, f64)),
) {
    let united = match topo::union(x, y, tol()) {
        Ok(BooleanResult::Body(body)) => body,
        other => panic!("{what} ∪: wanted a body, got {:?}", other.map(|_| "empty")),
    };
    assert_eq!(united.kind, BooleanResultKind::Assembly, "{what} ∪");
    assert_eq!(united.body.solids().count(), 2, "{what} ∪: its solids");
    let cells: Vec<[Cell; 2]> = united
        .contacts()
        .rows()
        .iter()
        .map(|c| c.record.cells())
        .collect();
    assert!(
        matches!(cells[..], [[Cell::Face(_), Cell::Face(_)]]),
        "{what} ∪: the touch's one record, {cells:?}"
    );
    assert_eq!(
        united
            .body
            .validate_pseudomanifold(united.contacts(), tol()),
        Ok(()),
        "{what} ∪: the census over its record"
    );
    measures(
        &format!("{what} ∪"),
        &united.body,
        (vx.0 + vy.0, vx.1 + vy.1),
    );

    let cut = match topo::subtract(x, y, tol()) {
        Ok(BooleanResult::Body(body)) => body,
        other => panic!("{what} ∖: wanted a body, got {:?}", other.map(|_| "empty")),
    };
    assert_eq!(cut.kind, BooleanResultKind::OperandA, "{what} ∖: its kind");
    assert!(cut.contacts().is_empty(), "{what} ∖: no record");
    measures(&format!("{what} ∖"), &cut.body, vx);

    assert!(
        matches!(topo::intersect(x, y, tol()), Ok(BooleanResult::Empty)),
        "{what} ∩: empty"
    );
}

/// The kinds of the refusals `x` and `y` answer, one for each operation
/// and order; a result that is built panics.
fn refusals(what: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> Vec<BooleanError> {
    [(x, y), (y, x)]
        .into_iter()
        .flat_map(|(x, y)| {
            [
                topo::union(x, y, tol()).map(|_| ()),
                topo::subtract(x, y, tol()).map(|_| ()),
                topo::intersect(x, y, tol()).map(|_| ()),
            ]
        })
        .map(|run| run.err().unwrap_or_else(|| panic!("{what}: built")))
        .collect()
}

#[test]
fn a_barrel_standing_on_a_slanted_plane_builds() {
    let barrel = barrel();
    let whole = volume(&barrel);
    for turn in [30.0, 45.0] {
        let slab = slab(turn, 1.4, WIDE);
        let (a, b) = ((&barrel, whole), (&slab, (SLAB, 0.0)));
        meet_at_a_point(&format!("{turn}°, barrel first"), a, b);
        meet_at_a_point(&format!("{turn}°, slab first"), b, a);
    }
}

/// **Either side of the touch, a pose builds what is there or refuses by
/// name.** `d` is how far off the slab stands, in ε. Within the band it
/// is the touch; past it, clear or crossing, the pair refuses at its
/// section's certificate
/// (`work/sectarms/a-plane-standing-just-clear-of-a-spline-wall-refuses-the-operation.md`),
/// or builds two solids that do not meet, or the lens the slab cuts.
/// Never a sliver: the pieces fill the barrel.
fn builds_what_is_there_or_refuses_by_name(off: &[f64]) {
    let barrel = barrel();
    let whole = volume(&barrel);
    let eps = tol().eps();
    for &d in off {
        let slab = slab(30.0, 1.4 + d * eps, WIDE);
        let what = format!("{d} ε off");
        if d.abs() < 1.0 {
            meet_at_a_point(&what, (&barrel, whole), (&slab, (SLAB, 0.0)));
            continue;
        }
        let meet = topo::intersect(&barrel, &slab, tol());
        let less = topo::subtract(&barrel, &slab, tol());
        // The far poses cost minutes an operation, and the union reads the
        // pair as the other two do.
        if d.abs() < 10.0 {
            let union = topo::union(&barrel, &slab, tol());
            assert_eq!(union.is_ok(), meet.is_ok(), "{what}: ∪ {:?}", union.err());
        }
        let (meet, less) = match (meet, less) {
            (Ok(meet), Ok(BooleanResult::Body(less))) => (meet, less),
            (Err(a), Err(b)) => {
                for e in [a, b] {
                    // Either no crossing layer saw an event, or the
                    // section's search ran out of the cells it may read.
                    assert!(
                        matches!(
                            e,
                            BooleanError::FallbackExtentUnsupported { .. }
                                | BooleanError::GermSectionUnbuilt {
                                    why: topo::SectionUnbuilt::Refused(
                                        geom_brep::SectionError::Spent(_)
                                    ),
                                    ..
                                }
                        ),
                        "{what}: {e:?}"
                    );
                }
                continue;
            }
            (meet, less) => panic!(
                "{what}: one of the two builds alone, ∩ {:?} ∖ {:?}",
                meet.map(|_| "built"),
                less.map(|_| "built or empty")
            ),
        };
        match meet {
            BooleanResult::Empty => {
                // At one ε the pose is on the band's edge, and either
                // side of it is rounding.
                assert!(d >= -1.0, "{what}: a crossing missed");
                measures(&what, &less.body, whole);
            }
            BooleanResult::Body(lens) => {
                assert!(d < 0.0, "{what}: a lens of a slab standing clear");
                let (l, lp) = volume(&lens.body);
                assert!(l > lp, "{what}: a sliver, {l} ± {lp:e}");
                let (r, rp) = volume(&less.body);
                assert!(
                    (l + r - whole.0).abs() <= lp + rp + whole.1,
                    "{what}: {l} and {r} do not fill {whole:?}"
                );
            }
        }
    }
}

#[test]
fn a_few_eps_either_side_of_the_touch_builds_what_is_there_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(&[0.3, -0.3, 1.0, -1.0, 3.0, -3.0]);
}

#[test]
fn thirty_eps_either_side_of_the_touch_builds_what_is_there_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(&[30.0, -30.0]);
}

#[test]
fn a_thousand_eps_either_side_of_the_touch_builds_what_is_there_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(&[1e3, -1e3]);
}

#[test]
fn a_million_eps_either_side_of_the_touch_builds_what_is_there_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(&[1e6, -1e6]);
}

/// **A slab that ends inside the near arc is not a point touch**, and the
/// pair refuses by name, at the slab's own upright edge: it stands off the
/// wall by `rise`, a third of the band's far edge or one and a half times
/// it, and the reading of a line on a spline face has no answer that near
/// a touch
/// (`work/splice/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`).
#[test]
fn a_face_that_ends_inside_the_near_arc_is_not_glued() {
    let far = Band::linear(tol()).unwrap().escalate();
    let barrel = barrel();
    for rise in [far / 3.0, 1.5 * far] {
        // The wall's height a way `y` round it is `y²/2r`.
        let end = (2.0 * 1.4 * rise).sqrt();
        let slab = slab(30.0, 1.4, (-3.0, end));
        for e in refusals("an end inside the arc", &barrel, &slab) {
            assert!(
                matches!(e, BooleanError::SplineCrossingUnsettled { .. }),
                "{rise:e}: {e:?}"
            );
        }
    }
}

/// **A waist at its neck is no point touch.** The slab's face is tangent
/// to the wall there, and the wall crosses it either side of the neck:
/// the bend's sign refuses it, and the operation refuses at the node's
/// ends (`work/sectarms/a-saddle-cut-by-its-tangent-plane-leaves-its-nodes-four-chord-ends-unpaired.md`).
#[test]
fn a_waist_at_its_neck_is_not_glued() {
    let waist = round([1.4, 1.0, 1.4]);
    for e in refusals("the neck", &waist, &slab(30.0, 1.0, WIDE)) {
        assert!(matches!(e, BooleanError::Join(_)), "{e:?}");
    }
}

/// A fold step is given the touch its judgement decided, and places it
/// against its own faces.
#[test]
fn a_third_member_folds_in_beside_a_barrels_touch() {
    let far = finished(
        "the far brick",
        brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let (barrel, slab) = (barrel(), slab(30.0, 1.4, WIDE));
    let members: Vec<topo::NaryMember<'_, f64>> = [&slab, &barrel, &far]
        .into_iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(matches!(run.end, topo::NaryEnd::Built), "{:?}", run.end);
    let built = run.result().expect("a built run holds its result");
    assert_eq!(built.body.solids().count(), 3);
    assert_eq!(built.contacts().len(), 1, "{:?}", built.contacts());
    let (v, pad) = volume(&barrel);
    measures("the fold", &built.body, (v + SLAB + 1.0, pad));
}

/// What the at-rest census says of a record of the barrel's wall and the
/// slab's near face, the two solids side by side in one body.
fn at_rest(
    what: &str,
    wall_of: &AtRestBody<f64>,
    slab: &AtRestBody<f64>,
    turn: f64,
) -> Vec<&'static str> {
    let (s, c) = turn.to_radians().sin_cos();
    let toward = Vec3::new(c, s, 0.0);
    let mut body: Body<f64> = (**wall_of).clone();
    // The wall that holds the direction of the touch.
    let wall = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            let Ok(geom::Surface::Nurbs(net)) = body.face_surface(k) else {
                return false;
            };
            let p = net.eval(0.5, 0.5);
            Vec3::new(p.x, p.y, 0.0).normalize().dot(toward) > 0.9
        })
        .expect("a wall faces the touch");
    let keys = topo::graft_disjoint_all_keyed(&mut body, slab).unwrap();
    let near = slab
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            matches!(slab.face_surface(k), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().dot(toward).abs() > 0.9
                    && (frame.origin() - Point3::origin()).dot(toward) < 2.0)
        })
        .expect("the slab's near face");
    let mut records = ContactRecords::default();
    let record = topo::Contact::new(
        &body,
        Cell::Face(wall),
        Cell::Face(keys.face(near).unwrap()),
    );
    records.extend([topo::Cited::new(record.unwrap(), topo::Cites::decided(0))]);
    let errors = topo::validate_pseudomanifold(&body, &records, tol())
        .err()
        .unwrap_or_default();
    errors
        .iter()
        .filter_map(|e| match e {
            // Two solids' curved faces in reach, whatever the record.
            ValidationError::CensusUndecidable { .. } => None,
            // A corner of one inside the other: the waist's flared rims.
            ValidationError::InstanceInterference { .. } => Some("interferes"),
            ValidationError::StaleContactDeclaration { .. } => Some("stale"),
            ValidationError::CensusEscalated { .. } => Some("in band"),
            ValidationError::CensusUnsupported { .. } => Some("refused"),
            other => panic!("{what}: a finding beside the record's: {other:?}"),
        })
        .collect()
}

/// **The at-rest census reads a wall's record on the door's own
/// certificate**: confirmed at the touch, in band `3 ε` off, and refused
/// where the certificate reads no touch: five centimetres clear or sunk,
/// at a waist's neck, and where the face ends inside the near arc. A face
/// that ends short of the point does not hold it, and the record is stale.
#[test]
fn the_census_reads_a_walls_record_on_the_same_certificate() {
    let (barrel, eps) = (barrel(), tol().eps());
    let end = Band::linear(tol()).unwrap().escalate().sqrt();
    for (what, off, along, want) in [
        ("touching", 1.4, WIDE, vec![]),
        ("3 ε off", 1.4 + 3.0 * eps, WIDE, vec!["in band"]),
        ("clear", 1.45, WIDE, vec!["refused"]),
        ("sunk", 1.35, WIDE, vec!["refused"]),
        (
            "the face ends in the arc",
            1.4,
            (-3.0, end),
            vec!["refused"],
        ),
        ("the face ends short", 1.4, (-3.0, -0.1), vec!["stale"]),
    ] {
        assert_eq!(
            at_rest(what, &barrel, &slab(30.0, off, along), 30.0),
            want,
            "{what}"
        );
    }
    let waist = round([1.4, 1.0, 1.4]);
    assert_eq!(
        at_rest("the neck", &waist, &slab(30.0, 1.0, WIDE), 30.0),
        ["interferes", "refused"],
        "the neck"
    );
}
