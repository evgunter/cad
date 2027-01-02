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
    EntityId, FaceKey, ValidationError,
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

/// The barrel and the slab standing `d` ε further off than the barrel
/// reaches.
fn off_by(d: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    (barrel(), slab(30.0, 1.4 + d * tol().eps(), WIDE))
}

/// **Within the band either way the two touch, and just past it every
/// operation refuses by name**, clear or crossing: nothing is glued
/// across a gap, and no crossing is read as nothing there or as the whole
/// barrel.
#[test]
fn a_few_eps_either_side_of_the_touch_is_the_touch_or_refuses_by_name() {
    for d in [0.3, -0.3] {
        let (barrel, slab) = off_by(d);
        let whole = volume(&barrel);
        meet_at_a_point(
            &format!("{d} ε off"),
            (&barrel, whole),
            (&slab, (SLAB, 0.0)),
        );
    }
    for d in [1.1, -1.1, 3.0, -3.0] {
        let (barrel, slab) = off_by(d);
        for e in refusals(&format!("{d} ε off"), &barrel, &slab) {
            assert!(
                matches!(e, BooleanError::FallbackExtentUnsupported { .. }),
                "{d} ε off: {e:?}"
            );
        }
    }
}

/// **Further off, what is there is built or the pair refuses by name**,
/// and which of them it is turns on the offset in metres:
///
/// | the slab stands | the answer |
/// |---|---|
/// | under 0.02 mm clear, or 0.1 mm in | the section's search is spent (`work/sectarms/a-plane-standing-just-clear-of-a-spline-wall-refuses-the-operation.md`) |
/// | further clear | two solids that do not meet |
/// | in, by up to 1 cm | a closed loop inside both faces, refused |
/// | further in | the lens the slab cuts, and the rest of the barrel |
fn builds_what_is_there_or_refuses_by_name(d: f64) {
    let (barrel, slab) = off_by(d);
    let whole = volume(&barrel);
    let what = format!("{d} ε off");
    let run = (
        topo::intersect(&barrel, &slab, tol()),
        topo::subtract(&barrel, &slab, tol()),
    );
    let metres = d * tol().eps();
    if (-1e-4..2e-5).contains(&metres) {
        for e in [run.0.map(|_| ()), run.1.map(|_| ())] {
            assert!(
                matches!(
                    e,
                    Err(BooleanError::GermSectionUnbuilt {
                        why: topo::SectionUnbuilt::Refused(geom_brep::SectionError::Spent(_)),
                        ..
                    })
                ),
                "{what}: {e:?}"
            );
        }
        return;
    }
    if (-1e-2..0.0).contains(&metres) {
        for e in [run.0.map(|_| ()), run.1.map(|_| ())] {
            assert!(
                matches!(e, Err(BooleanError::FallbackExtentUnsupported { .. })),
                "{what}: {e:?}"
            );
        }
        return;
    }
    let (Ok(meet), Ok(BooleanResult::Body(less))) = run else {
        panic!("{what}: refused, or nothing left of the barrel");
    };
    if metres > 0.0 {
        assert!(matches!(meet, BooleanResult::Empty), "{what}: ∩");
        measures(&what, &less.body, whole);
        return;
    }
    let BooleanResult::Body(lens) = meet else {
        panic!("{what}: a crossing missed");
    };
    let ((l, lp), (r, rp)) = (volume(&lens.body), volume(&less.body));
    assert!(l > lp, "{what}: a sliver, {l} ± {lp:e}");
    assert!(
        (l + r - whole.0).abs() <= lp + rp + whole.1,
        "{what}: {l} and {r} do not fill {whole:?}"
    );
}

#[test]
fn thirty_eps_either_side_of_the_touch_builds_what_is_there_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(30.0);
    builds_what_is_there_or_refuses_by_name(-30.0);
}

#[test]
fn a_thousand_eps_clear_of_the_touch_builds_two_solids_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(1e3);
}

#[test]
fn a_thousand_eps_into_the_wall_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(-1e3);
}

#[test]
fn a_million_eps_clear_of_the_touch_builds_two_solids_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(1e6);
}

#[test]
fn a_million_eps_into_the_wall_builds_the_lens_or_refuses_by_name() {
    builds_what_is_there_or_refuses_by_name(-1e6);
}

/// **A slab that ends inside the near arc is not a point touch**, and the
/// pair refuses by name. The slab's own upright edge stands off the wall by
/// `rise`. At a third of the band's far edge the reading of a line on a
/// spline face has no answer that near a touch
/// (`work/sectarms/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`).
/// At one and a half times it the edge reads clear of the wall, and the
/// section refuses: the slab's face is nearly tangent to the wall, and
/// nothing crossed
/// (`work/sectarms/a-point-touch-close-to-the-end-of-the-face-refuses.md`).
#[test]
fn a_face_that_ends_inside_the_near_arc_is_not_glued() {
    let far = Band::linear(tol()).unwrap().escalate();
    let barrel = barrel();
    type Refusal = fn(&BooleanError) -> bool;
    let edge: Refusal = |e| matches!(e, BooleanError::SplineCrossingUnsettled { .. });
    let section: Refusal = |e| matches!(e, BooleanError::FallbackExtentUnsupported { .. });
    for (rise, refusal) in [(far / 3.0, edge), (1.5 * far, section)] {
        // The wall's height a way `y` round it is `y²/2r`.
        let end = (2.0 * 1.4 * rise).sqrt();
        let slab = slab(30.0, 1.4, (-3.0, end));
        for e in refusals("an end inside the arc", &barrel, &slab) {
            assert!(refusal(&e), "{rise:e}: {e:?}");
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

/// The at-rest census's findings on a record of the barrel's wall and the
/// slab's near face, the two solids side by side in one body, and each of
/// the slab's faces with its key there.
fn findings(
    wall_of: &AtRestBody<f64>,
    slab: &AtRestBody<f64>,
    turn: f64,
) -> (Vec<ValidationError>, Vec<(FaceKey, FaceKey)>) {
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
    let on_plane = |k: FaceKey| {
        matches!(slab.face_surface(k), Ok(geom::Surface::Plane { frame, .. })
            if frame.axis().dot(toward).abs() > 0.9
                && (frame.origin() - Point3::origin()).dot(toward) < 1.5)
    };
    // The near face runs from the slab's low side, before the touch.
    let from_the_low_side = |k: FaceKey| {
        slab.vertex_points().any(|(v, p)| {
            (p - Point3::origin()).dot(Vec3::new(-s, c, 0.0)) < 0.0
                && slab.faces_of_vertex(v).is_some_and(|of| of.contains(&k))
        })
    };
    let near = (slab.faces().map(|(k, _)| k))
        .find(|&k| on_plane(k) && from_the_low_side(k))
        .expect("the slab's near face");
    let faces = (slab.faces())
        .map(|(k, _)| (k, keys.face(k).unwrap()))
        .collect();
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
    (errors, faces)
}

/// [`findings`] by their names, less the pairs in reach that no record
/// names.
fn at_rest(
    what: &str,
    wall_of: &AtRestBody<f64>,
    slab: &AtRestBody<f64>,
    turn: f64,
) -> Vec<&'static str> {
    findings(wall_of, slab, turn)
        .0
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

/// The height of a block beside the touch, whose own is 1.
const BESIDE: (f64, f64) = (0.5, 1.5);

/// The slab touching the barrel at `30°`, and a block beside the touch,
/// `off` the axis, `along` the near face and from `up.0` to `up.1`.
fn slab_and_block(
    off: (f64, f64),
    along: (f64, f64),
    up: (f64, f64),
) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let (low, high) = up;
    let band = Band::linear(tol()).unwrap();
    let up = UnitVec3::new(Vec3::new(0.0, 0.0, 1.0), StandIn::Reading, band).unwrap();
    let floor = RigidMotion::from_aim_and_reference(
        Point3::new(0.0, 0.0, low),
        up,
        Vec3::new(1.0, 0.0, 0.0),
        StandIn::Reading,
        band,
    );
    let floor = profile::SketchPlane::from_frame(floor.unwrap());
    let (s, c) = 30f64.to_radians().sin_cos();
    let at = |p: f64, q: f64| (Point2::new(c * p - s * q, s * p + c * q), 0.0);
    let corners = vec![
        at(off.0, along.0),
        at(off.1, along.0),
        at(off.1, along.1),
        at(off.0, along.1),
    ];
    let block = finished(
        "the block",
        prism_on(floor, corners, high - low, tol()),
        tol(),
    );
    (slab(30.0, 1.4, WIDE), block)
}

/// The body an operation built.
fn body(what: &str, run: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match run {
        Ok(BooleanResult::Body(body)) => body.body,
        other => panic!("{what}: wanted a body, got {:?}", other.map(|_| "empty")),
    }
}

/// **A pocket in the slab's near face beside the touch**, `beside` from
/// it. The union is both solids, to the volume, the at-rest census reads
/// it clear, and so is what a later operation makes of it. At 3 cm the
/// barrel stands a third of a millimetre off the plane that the pocket's
/// walls run up to, which no cover of the barrel's wall parts from them:
/// the touch's own certificate does.
#[test]
fn a_pocket_beside_the_touch_unions_right_and_its_census_is_clear() {
    let barrel = barrel();
    let (v, pad) = volume(&barrel);
    let far = brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol());
    let far = finished("the far brick", far, tol());
    for beside in [0.03, 0.3] {
        let what = format!("a pocket {beside} from the touch");
        let (slab, tool) = slab_and_block((1.3, 1.6), (beside, beside + 0.2), BESIDE);
        let slab = body(&what, topo::subtract(&slab, &tool, tol()));
        // The pocket is 0.2 by 1, and 0.2 deep past the near face.
        let sum = v + SLAB - 0.04;
        let union = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
            let Ok(BooleanResult::Body(united)) = topo::union(a, b, tol()) else {
                panic!("{what}: no union");
            };
            assert_eq!(united.body.solids().count(), 2, "{what}: its solids");
            assert_eq!(united.contacts().rows().len(), 1, "{what}: its record");
            measures(&what, &united.body, (sum, pad));
            let census = (united.body).validate_pseudomanifold(united.contacts(), tol());
            assert_eq!(census, Ok(()), "{what}");
            united
        };
        union(&slab, &barrel);
        let united = union(&barrel, &slab);
        let more = body(&what, topo::union(&united.body, &far, tol()));
        measures(&what, &more, (sum + 1.0, pad));
        let less = body(&what, topo::subtract(&united.body, &far, tol()));
        measures(&what, &less, (sum, pad));
    }
}

/// **A touch's certificate clears no more than it holds**: a face that
/// stands out of the touched plane, and one that comes inside the touch's
/// near part, are left undecided. The bosses are 5 cm from the touch, where
/// the barrel stands 0.9 mm off: one stops short of it and one goes in. The
/// pockets start either side of the near part's end, which is between three
/// and four times `sqrt(Kε)` from the point: at three the barrel stands some
/// `3Kε` off the pocket's rim, which is inside the margins that the
/// certificate and the two faces' pads leave.
#[test]
fn a_face_out_of_the_plane_or_in_the_near_part_is_not_cleared_by_the_touch() {
    let barrel = barrel();
    let undecided = |slab: &AtRestBody<f64>| {
        findings(&barrel, slab, 30.0)
            .0
            .iter()
            .filter(|e| matches!(e, ValidationError::CensusUndecidable { .. }))
            .count()
    };
    for high in [4e-4, 1e-3] {
        let (slab, boss) = slab_and_block((1.4 - high, 1.6), (0.05, 0.25), BESIDE);
        let bossed = body("the boss", topo::union(&slab, &boss, tol()));
        assert!(undecided(&bossed) > 0, "a boss {high} high is cleared");
    }
    let root = Band::linear(tol()).unwrap().escalate().sqrt();
    for (from, clear) in [(3.0, false), (4.0, true)] {
        let near = from * root;
        let (slab, tool) = slab_and_block((1.3, 1.6), (near, near + 0.2), BESIDE);
        let cut = body("the pocket", topo::subtract(&slab, &tool, tol()));
        assert_eq!(undecided(&cut) == 0, clear, "a pocket from {from}");
    }
}

/// **A second face on the touched plane is cleared where it stands off the
/// touch's near part, and not where the near part reaches it.** A groove
/// through the slab's whole height parts its near face in two, both on the
/// one plane. The touch is inside the first. The second and the groove's
/// far wall start at the groove's far edge: past the near part's end both
/// are clear of the barrel, and inside it they are not both. (There a
/// direction may part one of them with no record, as the two are apart.)
#[test]
fn a_second_face_on_the_touched_plane_is_read_off_the_near_part() {
    let barrel = barrel();
    let root = Band::linear(tol()).unwrap().escalate().sqrt();
    let (s, c) = 30f64.to_radians().sin_cos();
    for (from, clear) in [(2.9, false), (4.0, true)] {
        let along = (2.8 * root, from * root);
        let (slab, tool) = slab_and_block((1.3, 1.5), along, (-2.0, 6.0));
        let cut = body("the groove", topo::subtract(&slab, &tool, tol()));
        let (errors, faces) = findings(&barrel, &cut, 30.0);
        let middle = 0.5 * (along.0 + along.1);
        let beyond: Vec<_> = (faces.iter())
            .filter(|(k, _)| {
                (cut.vertex_points())
                    .filter(|&(v, _)| cut.faces_of_vertex(v).is_some_and(|of| of.contains(k)))
                    .all(|(_, p)| (p - Point3::origin()).dot(Vec3::new(-s, c, 0.0)) > middle)
            })
            .map(|&(_, k)| EntityId::Face(k))
            .collect();
        assert_eq!(beyond.len(), 3, "the slab's far side is the third");
        let named = errors.iter().any(|e| {
            matches!(e, ValidationError::CensusUndecidable { a, b, .. }
                if beyond.contains(a) || beyond.contains(b))
        });
        assert_eq!(!named, clear, "the faces from {from}: {errors:?}");
    }
}
