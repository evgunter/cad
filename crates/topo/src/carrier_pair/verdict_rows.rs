//! **A one-carrier verdict is used only on the faces it was read over
//! and the records they wear, and an actor acts on a use only on the
//! pair it names.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

use crate::Seat;
use crate::body::Body;
use crate::carrier_pair::{PairVerdict, SameCarrier, carrier_pair_decided};
use crate::entity::FaceKey;
use crate::test_support_fixtures::{brick, face_facing};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A brick `[0, 2]²×[0, 1]` and one on its top, `[0, 1]²×[1, 2]`, with
/// the lower's top and the upper's bottom: one carrier, opposed.
fn stacked() -> (Body<f64>, FaceKey, Body<f64>, FaceKey) {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol());
    let (top, bottom) = (face_facing(&lower, 1.0), face_facing(&upper, -1.0));
    (lower, top, upper, bottom)
}

fn verdict_of(a: &Body<f64>, fa: FaceKey, b: &Body<f64>, fb: FaceKey) -> SameCarrier<f64> {
    match carrier_pair_decided(a, fa, b, fb, band()) {
        Ok(Ok(PairVerdict::One(verdict))) => verdict,
        other => panic!("the two faces read one carrier: {other:?}"),
    }
}

/// **The key check.** The door's verdict on the lower's top and the
/// upper's bottom holds the two records and the two faces it was read
/// over, and the region read is the ball of the two faces; it is a use
/// on those two faces, in the order read, and on nothing else: not on
/// another face of the first seat's body, nor of the second's alone, not
/// with its seats swapped, and not on the same face once it wears another
/// record, even one whose description is the same plane. Red where the
/// check ignores the record or the second seat, or the verdict holds
/// another region than the one read.
#[test]
fn a_verdict_is_a_use_only_on_the_faces_it_read_and_the_records_they_wear() {
    let (mut lower, top, upper, bottom) = stacked();
    let verdict = verdict_of(&lower, top, &upper, bottom);
    assert_eq!(
        verdict.records(),
        [
            lower.get_face(top).unwrap().surface,
            upper.get_face(bottom).unwrap().surface
        ],
        "the verdict holds the two records read"
    );
    assert_eq!(
        verdict
            .read_over()
            .map(|faces| faces.iter().copied().collect::<Vec<_>>()),
        [vec![top], vec![bottom]],
        "the verdict holds the two faces read over"
    );
    let ball = crate::carrier_pair::pair_extent(&lower, top, &upper, bottom, band())
        .unwrap()
        .reach;
    let region = verdict.region();
    assert!(
        region.center().equals_exactly(ball.center())
            && region.radius().to_bits() == ball.radius().to_bits(),
        "the region held is the ball of the two faces read over: {region:?} against {ball:?}"
    );
    assert!(!verdict.aligned(), "the two faces rest on each other");
    let used = verdict.used_on((&lower, top), (&upper, bottom));
    assert!(
        matches!(used, Some(u) if u.faces == [top, bottom] && !u.aligned()),
        "a use on the two faces read: {used:?}"
    );
    let side = |body: &Body<f64>, read: FaceKey| {
        body.faces()
            .map(|(f, _)| f)
            .find(|&f| {
                f != read
                    && body.get_face(f).unwrap().surface != body.get_face(read).unwrap().surface
            })
            .unwrap()
    };
    assert_eq!(
        verdict.used_on((&lower, side(&lower, top)), (&upper, bottom)),
        None,
        "no use on another face of the first seat's body"
    );
    assert_eq!(
        verdict.used_on((&lower, top), (&upper, side(&upper, bottom))),
        None,
        "no use on another face of the second seat's body alone"
    );
    assert_eq!(
        verdict.used_on((&upper, bottom), (&lower, top)),
        None,
        "no use with its seats swapped"
    );
    let plane = lower.face(top).unwrap().surface().unwrap().clone();
    let sense = lower.get_face(top).unwrap().sense;
    lower
        .set_face_surface_unvouched_for_tests(
            top,
            crate::euler::FaceSurface::New {
                surface: plane,
                sense,
            },
        )
        .unwrap();
    assert_eq!(
        verdict.used_on((&lower, top), (&upper, bottom)),
        None,
        "no use on a face that wears another record, an identical plane though it is"
    );
}

/// **A verdict is no use on a face it was not read over, though the face
/// wears the very record read, on either seat.** A brick's face `y = 0`
/// against the first of a prism's two wall faces, the two wall faces on
/// one record (a body below tier 3): the door's verdict over the brick's
/// face and the first wall face alone is a use on those two and none on
/// the second wall face, read with the prism on the second seat and
/// again with it on the first. Red where the key check drops "a face read
/// over" and keeps "wears the record read", on either seat.
#[test]
fn a_verdict_is_no_use_on_an_unread_face_that_wears_the_record_read() {
    use crate::test_support_fixtures::prism_z;
    let brick = brick::<f64>((0.0, 1.0), (-1.0, 0.0), (0.0, 1.0), tol());
    let mut prism = prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
        0.0,
        1.0,
        tol(),
    );
    let [w1, w2] = [prism.side_faces[0], prism.side_faces[1]];
    let (key, sense) = prism
        .body
        .get_face(w1)
        .map(|wall| (wall.surface, wall.sense))
        .unwrap();
    prism
        .body
        .set_face_surface_unvouched_for_tests(w2, crate::euler::FaceSurface::Shared { key, sense })
        .unwrap();
    let b = &prism.body;
    let (face, verdict) = brick
        .faces()
        .find_map(
            |(f, _)| match carrier_pair_decided(&brick, f, b, w1, band()) {
                Ok(Ok(PairVerdict::One(verdict))) => Some((f, verdict)),
                _ => None,
            },
        )
        .expect("a face of the brick lies on the wall's plane");
    assert!(verdict.used_on((&brick, face), (b, w1)).is_some());
    assert_eq!(
        b.get_face(w2).unwrap().surface,
        verdict.records()[1],
        "the neighbour wears the record read"
    );
    assert_eq!(
        verdict.used_on((&brick, face), (b, w2)),
        None,
        "and the verdict, read over the first wall face alone, is no use on it"
    );
    let first = verdict_of(b, w1, &brick, face);
    assert!(first.used_on((b, w1), (&brick, face)).is_some());
    assert_eq!(
        first.used_on((b, w2), (&brick, face)),
        None,
        "read with the prism on the first seat, the verdict is no use on its unread wall face"
    );
}

/// **A given glue's use is minted only on faces that resolve.** A fold
/// step's given orientation, read in no step here, restates itself on
/// the stacked pair's two faces, and is no use where either seat's face
/// is a key its body does not hold; a read glue mints no unread use at
/// all. Red where the given glue's use skips the check that both faces
/// resolve.
#[test]
fn a_given_glues_use_is_none_on_a_face_that_does_not_resolve() {
    let (lower, top, upper, bottom) = stacked();
    let given = crate::carrier_pair::OneCarrierGlue::<f64>::given(false);
    let used = given.unread_use_on((&lower, top), (&upper, bottom));
    assert!(
        matches!(used, Some(u) if u.faces == [top, bottom] && !u.aligned()),
        "a restated use on two faces that resolve: {used:?}"
    );
    let gone = FaceKey::default();
    assert_eq!(
        lower.get_face(gone).or(upper.get_face(gone)).map(|_| ()),
        None,
        "the null key resolves in neither body"
    );
    assert_eq!(
        given.unread_use_on((&lower, gone), (&upper, bottom)),
        None,
        "no use where the first seat's face does not resolve"
    );
    assert_eq!(
        given.unread_use_on((&lower, top), (&upper, gone)),
        None,
        "no use where the second seat's face does not resolve"
    );
    let read = crate::carrier_pair::OneCarrierGlue::read(verdict_of(&lower, top, &upper, bottom));
    assert_eq!(
        read.unread_use_on((&lower, top), (&upper, bottom)),
        None,
        "a read glue's uses are its verdict's, never an unread one"
    );
}

/// **A use is acted on only on the pair it was minted on.** The use the
/// stacked pair's verdict gives is no use on another pair of faces:
/// `on` panics on it. Red where `on` checks nothing (the actors' own
/// rows are `fan`'s and `recl`'s).
#[test]
#[should_panic(expected = "a one-carrier use checked on")]
fn a_use_minted_on_one_pair_is_no_use_on_another() {
    let (lower, top, upper, bottom) = stacked();
    let used = verdict_of(&lower, top, &upper, bottom)
        .used_on((&lower, top), (&upper, bottom))
        .unwrap();
    let other = face_facing(&lower, -1.0);
    let _ = used.on(other, bottom);
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn inside(poly: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[(i + n - 1) % n];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
    }
    c
}

/// Points of the polygon at height z: its corners and a grid inside it.
fn samples(poly: &[(f64, f64)], z: f64) -> Vec<Point3<f64>> {
    let mut out: Vec<_> = poly.iter().map(|&(x, y)| Point3::new(x, y, z)).collect();
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(x, y) in poly {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let k = 40;
    for i in 0..=k {
        for j in 0..=k {
            let p = (
                x0 + (x1 - x0) * f64::from(i) / f64::from(k),
                y0 + (y1 - y0) * f64::from(j) / f64::from(k),
            );
            if inside(poly, p) {
                out.push(Point3::new(p.0, p.1, z));
            }
        }
    }
    out
}

/// An L-shaped (non-convex) profile, scaled.
fn ell(s: f64, cx: f64, cy: f64) -> Vec<(f64, f64)> {
    [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 0.6),
        (0.6, 0.6),
        (0.6, 2.0),
        (0.0, 2.0),
    ]
    .iter()
    .map(|&(x, y)| (cx + s * x, cy + s * y))
    .collect()
}

/// **Every One the door reads on two planar faces holds every sampled
/// point of each face within the band of the other's plane**, aligned and
/// opposed, the second face seated through a turn and a tilt (so the gap
/// is pulled back through the motion's transpose), over 400 random
/// L-shaped pairs. Some Ones read a sampled sup in `(0.9ε, ε]`, the
/// class the faces' reading admits that the ball's did not. Mutant: the
/// gap pushed through the motion rather than its transpose reads One
/// with a face point past the band (trial 13).
#[test]
fn every_one_the_door_reads_holds_every_sampled_face_point_in_band() {
    use crate::test_support_fixtures::prism_z;
    let band = band();
    let e = band.zero();
    let mut rng = Lcg(0x8935);
    let (mut ones, mut near, mut undecided, mut apart, mut worst) = (0, 0, 0, 0, 0.0f64);
    let mut apart_in_band = 0;
    for trial in 0..400 {
        let opposed = trial % 2 == 1;
        let pa = ell(
            rng.range(0.5, 3.0),
            rng.range(-1.0, 0.0),
            rng.range(-1.0, 0.0),
        );
        let pb = ell(
            rng.range(0.5, 3.0),
            rng.range(-1.0, 0.0),
            rng.range(-1.0, 0.0),
        );
        let a = prism_z::<f64>(&pa, 0.0, 1.0, Tol::witness());
        let b = prism_z::<f64>(&pb, 0.0, 1.0, Tol::witness());
        let reach = 6.0;
        let theta = rng.range(-2.5, 2.5) * e / reach;
        let phi = rng.range(0.0, std::f64::consts::TAU);
        let axis = UnitVec3::new(
            Vec3::new(phi.cos(), phi.sin(), 0.0),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let d = rng.range(-1.5, 1.5) * e;
        let pivot = Vec3::new(rng.range(-2.0, 2.0), rng.range(-2.0, 2.0), 0.0);
        // b's face plane at z = zb in its own frame; moved to z = 1 + d.
        let (fb, zb) = if opposed {
            (b.bottom_face, 0.0)
        } else {
            (b.top_face, 1.0)
        };
        let spin = rng.range(0.0, std::f64::consts::TAU);
        let up = UnitVec3::new(
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        // A turn about z (in the face's plane, a pure relabelling of the
        // face) then a tilt about `axis` through `pivot`, then the lift.
        let m = RigidMotion::translation(Vec3::new(0.0, 0.0, 1.0 + d - zb) + pivot)
            .unwrap()
            .compose(RigidMotion::rotation(axis, theta).unwrap())
            .unwrap()
            .compose(RigidMotion::translation(-pivot).unwrap())
            .unwrap()
            .compose(RigidMotion::rotation(up, spin).unwrap())
            .unwrap();
        let read = crate::carrier_pair::seated_pair_decided(
            (Seat::own(&a.body), a.top_face),
            (Seat::at(&b.body, m), fb),
            band,
        );
        // The second plane in the reading frame.
        let o2 = m.transform_point(Point3::new(0.0, 0.0, zb));
        let n2 = m.transform_vec(Vec3::new(0.0, 0.0, 1.0));
        let mut sup = 0.0f64;
        for p in samples(&pa, 1.0) {
            sup = sup.max(n2.dot(p - o2).abs() / n2.norm());
        }
        for p in samples(&pb, zb) {
            let q = m.transform_point(p);
            sup = sup.max((q.z - 1.0).abs());
        }
        match read {
            Ok(Ok(PairVerdict::One(v))) => {
                ones += 1;
                assert_eq!(
                    v.aligned(),
                    !opposed,
                    "trial {trial}: the verdict's orientation"
                );
                assert!(
                    sup <= e * (1.0 + 1e-9),
                    "trial {trial}: One with a face point {:.4}ε off the other plane \
                     (θ={theta:e}, d={d:e}, opposed={opposed})",
                    sup / e
                );
                worst = worst.max(sup / e);
                if sup > 0.9 * e {
                    near += 1;
                }
            }
            Ok(Ok(PairVerdict::Apart(_))) => {
                apart += 1;
                if sup <= e {
                    apart_in_band += 1;
                }
            }
            Ok(Ok(other)) => panic!("two planes read {other:?}"),
            Ok(Err(_)) => undecided += 1,
            Err(unread) => panic!("trial {trial}: unread {unread:?}"),
        }
    }
    eprintln!(
        "ones={ones} near(0.9..1]={near} undecided={undecided} apart={apart} \
         apart_in_band={apart_in_band} worst_one={worst:.4}ε"
    );
    assert!(near > 0, "the probe reached the loosened class");
}

/// **A disc's rim is read on its whole arc at the door.** A unit disc
/// planted in a brick's top (one vertex, at angle 0), against a small
/// square seated `0.4ε` above it and tilted `0.7ε` per unit about `x`:
/// each plane datum is within the band, and the rim at angle 90° stands
/// `1.1ε` off the square's plane, while the disc's one vertex stands
/// `0.4ε` off it and the square's corners within `0.6ε` of the disc's.
/// The door must not read the pair One. Mutant: the boundary reader
/// skipping the cover of every edge that is not a line reads it One.
#[test]
fn a_disc_rim_off_the_other_plane_is_not_one_at_the_door() {
    use crate::test_support_fixtures::{plant_disc_face, prism_z};
    let band = band();
    let e = band.zero();
    let p = prism_z::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
        0.0,
        1.0,
        Tol::witness(),
    );
    let mut a = p.body;
    let outer = a.get_face(p.top_face).unwrap().outer;
    let crate::LoopBoundary::Cycle { first } = a.get_loop(outer).unwrap().boundary else {
        panic!("a cycle");
    };
    let disc = plant_disc_face(
        &mut a,
        first,
        Point3::new(2.0, 2.0, 1.0),
        1.0,
        Tol::witness(),
    )
    .face;
    let sq = prism_z::<f64>(
        &[(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)],
        0.0,
        1.0,
        Tol::witness(),
    );
    let (d, theta) = (0.4 * e, 0.7 * e);
    let xaxis = UnitVec3::new(
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .unwrap();
    let m = RigidMotion::translation(Vec3::new(2.0, 2.0, d + 1.0))
        .unwrap()
        .compose(RigidMotion::rotation(xaxis, theta).unwrap())
        .unwrap()
        .compose(RigidMotion::translation(Vec3::new(0.0, 0.0, -1.0)).unwrap())
        .unwrap();
    let o2 = m.transform_point(Point3::new(0.0, 0.0, 1.0));
    let n2 = m.transform_vec(Vec3::new(0.0, 0.0, 1.0));
    let rim = (0..360)
        .map(|k| {
            let t = f64::from(k).to_radians();
            let x = Point3::new(2.0 + t.cos(), 2.0 + t.sin(), 1.0);
            n2.dot(x - o2).abs()
        })
        .fold(0.0, f64::max);
    let read = crate::carrier_pair::seated_pair_decided(
        (Seat::own(&a), disc),
        (Seat::at(&sq.body, m), sq.top_face),
        band,
    );
    eprintln!("disc: rim {:.4}ε, read {read:?}", rim / e);
    assert!(rim > e, "the rim stands past the band");
    assert!(
        !matches!(read, Ok(Ok(PairVerdict::One(_)))),
        "the door read One with the rim {:.4}ε off: {read:?}",
        rim / e
    );
}

/// **The glue's moved faces, off the decided pair, as the door reads
/// them**: a small cube's bottom (`fb`, at `z = c`, `c = −0.65ε`) on a
/// small cube's top (`fa`, tilted `θ` about an axis through the pair, so
/// the two carriers part by `θ·w`, `w` the distance along `u` from the
/// pair), and, moved with `fb`, a face of a drum about the origin, where
/// `w ≈ 5.66`, so the carriers part by `1.3ε` there. Opposed, so the
/// gap's sign `s` is `−1`.
fn glued_beside_a_drum() -> (Body<f64>, FaceKey, Body<f64>, FaceKey, FaceKey, FaceKey) {
    use crate::test_support_fixtures::{FaceGeometry, cube_into, prism_ops, seamless_drum};
    let e = band().zero();
    let c = -0.65 * e;
    let (px, py) = (4.0, 4.0);
    let theta = 1.3 * e / (px * core::f64::consts::SQRT_2);
    let w = |x: f64, y: f64| -((x - px) + (y - py)) / core::f64::consts::SQRT_2;
    let mut b = seamless_drum::<f64>(0.3, 1.0, tol());
    let drum: Vec<FaceKey> = b.faces().map(|(k, _)| k).collect();
    let desc = |body: &Body<f64>, f| crate::face_normal::face_carrier_desc(body, f);
    let facing = |body: &Body<f64>, f, z: f64| matches!(desc(body, f), Some(geom_brep::CarrierDesc::Plane(p)) if p.normal.z * z > 0.99);
    let cap = drum.iter().copied().find(|&f| facing(&b, f, -1.0)).unwrap();
    let wall = drum
        .iter()
        .copied()
        .find(|&f| !matches!(desc(&b, f), Some(geom_brep::CarrierDesc::Plane(_))))
        .unwrap();
    // The cube is not described: describing the whole body would read
    // the drum's circles too, which this row does not need.
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let fb = prism_ops(
        &mut b,
        &square,
        (0.0, 1.0),
        |x, y, z| Point3::new(px - 0.1 + 0.2 * x, py - 0.1 + 0.2 * y, c + 0.2 * z),
        FaceGeometry::Certified,
        tol(),
    )
    .bottom
    .face;
    assert!(facing(&b, fb, -1.0), "the cube's bottom faces down");
    let mut a = Body::<f64>::new();
    cube_into(
        &mut a,
        |x, y, z| {
            let (x, y) = (px - 0.1 + 0.2 * x, py - 0.1 + 0.2 * y);
            Point3::new(x, y, c - 1.0 + z + theta * w(x, y))
        },
        tol(),
    );
    let fa = face_facing(&a, 1.0);
    (a, fa, b, fb, cap, wall)
}

/// The glue's reading of `fa` and `fb`, `moved` moving with `fb`.
fn glue_read(
    (a, fa): (&Body<f64>, FaceKey),
    (b, fb): (&Body<f64>, FaceKey),
    moved: FaceKey,
) -> Result<Result<PairVerdict<f64>, geom_brep::CarrierEqError>, crate::carrier_pair::PairUnread> {
    let moved = std::collections::BTreeSet::from([moved]);
    super::read(
        (Seat::own(a), fa),
        (Seat::own(b), fb),
        super::Over::Moved(geom_brep::PairSide::Second, &moved),
        band(),
    )
}

/// **A face the glue moves is read where it lies.** The drum's planar
/// bottom cap moves with `fb`: the carriers part by `1.3ε` under it, so
/// the door does not read the pair One, though over `fa` and `fb` alone
/// they part by `0.03ε`. The cap stands `0.65ε` above `fb`'s plane, so a
/// gap whose second normal is left unturned (`s = +1` on the opposed
/// pair) reads `2c + 1.3ε ≈ 0` there. Mutants: the moved faces left
/// unread, and the opposed pair's normal left unturned, each read One.
#[test]
fn a_moved_planar_face_off_the_pair_is_read_with_its_gap() {
    let (a, fa, b, fb, cap, _) = glued_beside_a_drum();
    match glue_read((&a, fa), (&b, fb), cap) {
        Ok(Err(geom_brep::CarrierEqError::Undecided { .. })) => {}
        other => panic!("the cap moves where the carriers part by 1.3ε: {other:?}"),
    }
    assert!(
        matches!(
            carrier_pair_decided(&a, fa, &b, fb, band()),
            Ok(Ok(PairVerdict::One(_)))
        ),
        "the pair alone is one carrier, so the moved face is what refuses"
    );
}

/// **A curved face the glue moves is read over its cover.** The drum's
/// wall moves with `fb`: the carriers part by `1.3ε` across it, so the
/// door does not read the pair One. Mutants: the moved faces left
/// unread, and a curved moved face read as no gap, each read One.
#[test]
fn a_moved_curved_face_off_the_pair_is_read_over_its_cover() {
    let (a, fa, b, fb, _, wall) = glued_beside_a_drum();
    match glue_read((&a, fa), (&b, fb), wall) {
        Ok(Err(geom_brep::CarrierEqError::Undecided { .. })) => {}
        other => panic!("the wall moves where the carriers part by 1.3ε: {other:?}"),
    }
}

/// A Bézier patch over the unit square of degree `p` each way, its heights
/// `z(i, j)`.
fn over_the_square(p: usize, z: impl Fn(usize, usize) -> f64) -> geom::NurbsSurface<f64> {
    let kv = || {
        let k = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
        geom_core::spline::KnotVector::clamped(k, p).unwrap()
    };
    let at = |i: usize| i as f64 / p as f64;
    let control: Vec<_> = (0..=p)
        .flat_map(|i| (0..=p).map(move |j| (i, j)))
        .map(|(i, j)| Point3::new(at(i), at(j), z(i, j)))
        .collect();
    let weights = vec![1.0; control.len()];
    geom::NurbsSurface::new(kv(), kv(), control, weights).unwrap()
}

/// `z = c·x(1−x)·y(1−y)`: zero on the square's whole boundary.
fn cap(c: f64) -> geom::NurbsSurface<f64> {
    over_the_square(2, |i, j| if (i, j) == (1, 1) { c / 4.0 } else { 0.0 })
}

/// `z = c·x(1−x)·y(1−y)·(x−y)`: zero on the square's whole boundary and on
/// its diagonal, its middle with it.
fn saddle(c: f64) -> geom::NurbsSurface<f64> {
    over_the_square(3, |i, j| match (i, j) {
        (2, 1) => c / 9.0,
        (1, 2) => -c / 9.0,
        _ => 0.0,
    })
}

/// The closed body of two faces that share their whole boundary, the
/// chart rectangle `uv` of both patches: `top` facing up, and `bottom`
/// facing down.
fn two_patches(
    top: &geom::NurbsSurface<f64>,
    bottom: &geom::NurbsSurface<f64>,
    uv: [(f64, f64); 2],
) -> (Body<f64>, [FaceKey; 2]) {
    use crate::spline_region::rows::{rect, sheet};
    let (mut body, up) = sheet(top, &rect(uv[0], uv[1]));
    let down = body.faces().map(|(f, _)| f).find(|&f| f != up).unwrap();
    let surface = geom::Surface::Nurbs(std::sync::Arc::new(bottom.clone()));
    let sense = geom_brep::FaceSense::AGAINST;
    body.set_face_surface_unvouched_for_tests(
        down,
        crate::euler::FaceSurface::New { surface, sense },
    )
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    (body, [up, down])
}

/// **Two spline faces that share their whole boundary are two where their
/// insides part**, at the face-pair door: a patch against one that leaves
/// it only inside, and not at its middle; a dimple; and a lens of two caps,
/// each a closed shell of two patches. The smaller lifts stand a few bands
/// off. Red where the door asks only the boundary's points, or only a
/// cell's middle.
#[test]
fn two_spline_faces_on_one_boundary_are_parted_inside() {
    let b = band();
    for c in [0.1, 1e4 * b.zero()] {
        for (name, top, bottom) in [
            ("a saddle on a flat patch", saddle(c), cap(0.0)),
            ("a dimple", cap(c), cap(0.0)),
            ("a lens", cap(c), cap(-c)),
        ] {
            let (body, [f, g]) = two_patches(&top, &bottom, [(0.0, 1.0); 2]);
            let read = carrier_pair_decided(&body, f, &body, g, b);
            assert!(
                matches!(read, Ok(Ok(PairVerdict::NoOneRecord(_)))),
                "{name} at {c:e}: {read:?}"
            );
        }
    }
}

/// **A spline cap closed by a flat spline stands**: tier 3, the boolean's gate
/// and the merge each pass it as two faces. Red where any refuses the pair whose
/// boundary lies on both patches.
#[test]
fn a_spline_cap_on_a_flat_spline_is_no_merge() {
    let b = band();
    let (mut body, _) = two_patches(&cap(0.1), &over_the_square(1, |_, _| 0.0), [(0.0, 1.0); 2]);
    let found = crate::validate::mergeable_at_rest_errors(&body, b, tol());
    assert_eq!(found, [], "tier 3");
    let operand = crate::boolean::Operand::A;
    let gate = crate::boolean::reduce::gate_maximal_faces(&body, operand, b, tol());
    assert!(gate.is_ok(), "the gate: {gate:?}");
    let merged = body.merge_coplanar_faces(tol());
    assert!(
        matches!(&merged, Ok(out) if out.groups.is_empty()),
        "the merge: {merged:?}"
    );
}

/// **Only a face's own points part it.** Two patches of two spans agree
/// over the first and part in the second. Two faces inside the first span
/// have no point off the other's patch, and stay undecided. Red where a point of the patch outside the face is asked.
#[test]
fn a_point_of_the_patch_outside_the_face_parts_nothing() {
    use geom_core::spline::KnotVector;
    let patch = |lift: f64| {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.5, 0.0), (1.0, lift)]
            .iter()
            .flat_map(|&(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect();
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
    };
    let (body, [f, g]) = two_patches(&patch(0.1), &patch(0.0), [(0.1, 0.4), (0.1, 0.9)]);
    let read = carrier_pair_decided(&body, f, &body, g, band());
    assert!(
        matches!(read, Ok(Ok(PairVerdict::NetsUndecided(_)))),
        "{read:?}"
    );
}

/// **A hole hides what its face's patch does in it.** A holed face on a
/// flat patch raised a thousand bands inside the hole alone, a whole flat
/// face under it on another net, and a dome in the hole. The first two
/// agree over both faces and share their outer boundary, on nets with no
/// common basis: undecided at the door, and refused so by tier 3, the
/// boolean's gate and the merge. Red where a point of the patch inside the
/// hole is asked, since the raised part stands off the whole face, which
/// covers it, and that face off the raised part.
#[test]
fn a_patch_raised_in_its_faces_hole_parts_nothing() {
    use crate::merge_faces::MergeCoplanarError as Merge;
    use crate::spline_region::rows::{holed_sheet, rect};
    use geom_core::spline::KnotVector;
    let b = band();
    let raise = 1e3 * b.zero();
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap();
    let control = (0..25)
        .map(|k| {
            let z = if k == 12 { raise } else { 0.0 };
            Point3::new(f64::from(k / 5) * 0.25, f64::from(k % 5) * 0.25, z)
        })
        .collect();
    let raised = geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 25]).unwrap();
    // From the corner beside the outer one its strut leaves, so that the
    // strut runs on the flat part.
    let hole = [(0.8, 0.8), (0.2, 0.8), (0.2, 0.2), (0.8, 0.2)];
    let (mut body, up) = holed_sheet(&raised, &rect((0.0, 1.0), (0.0, 1.0)), &[&hole]);
    assert_eq!(
        body.faces().count(),
        3,
        "the holed face, its back, its plug"
    );
    assert_eq!(body.get_face(up).unwrap().rings.len(), 1, "one hole");

    // The back meets the holed face at its outer corners, the plug at the
    // hole's.
    let corner = Point3::new(0.0, 0.0, 0.0);
    let at_corner = |f: FaceKey| {
        let mut ends = super::super::face_witnesses(&body, f).into_iter().flatten();
        ends.any(|p| (p - corner).norm() < 1e-3)
    };
    let others: Vec<_> = body.faces().map(|(f, _)| f).filter(|&f| f != up).collect();
    let (backs, plugs): (Vec<_>, Vec<_>) = others.into_iter().partition(|&f| at_corner(f));
    let ([down], [plug]) = (&backs[..], &plugs[..]) else {
        panic!("one of each: {backs:?}, {plugs:?}");
    };
    let (down, plug) = (*down, *plug);
    let dome = {
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|k| {
                let z = if k == 4 { 0.1 } else { 0.0 };
                Point3::new(
                    0.2 + 0.3 * f64::from(k / 3),
                    0.2 + 0.3 * f64::from(k % 3),
                    z,
                )
            })
            .collect();
        geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap()
    };
    for (face, net, sense) in [
        (
            down,
            over_the_square(1, |_, _| 0.0),
            geom_brep::FaceSense::AGAINST,
        ),
        (plug, dome, geom_brep::FaceSense::ALONG),
    ] {
        let surface = geom::Surface::Nurbs(std::sync::Arc::new(net));
        let new = crate::euler::FaceSurface::New { surface, sense };
        body.set_face_surface_unvouched_for_tests(face, new)
            .unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();

    let read = carrier_pair_decided(&body, up, &body, down, b);
    assert!(
        matches!(
            read,
            Ok(Ok(PairVerdict::NetsUndecided(
                geom_brep::one_net::NetsUndecided::NoBasis
            )))
        ),
        "the door: {read:?}"
    );
    let undecided = |refusal: &Merge| {
        matches!(refusal, Merge::NeighbourNetsUndecided { faces, .. }
            if *faces == [up, down] || *faces == [down, up])
    };
    let found = crate::validate::mergeable_at_rest_errors(&body, b, tol());
    assert!(
        found.len() == 4
            && found.iter().all(|e| matches!(e,
                crate::ValidationError::MergeUndecidedAtRest { refusal, .. } if undecided(refusal))),
        "tier 3, at each outer edge: {found:?}"
    );
    let operand = crate::boolean::Operand::A;
    let gate = crate::boolean::reduce::gate_maximal_faces(&body, operand, b, tol());
    assert!(
        matches!(&gate, Err(crate::boolean::BooleanError::Merge(r)) if undecided(r.error())),
        "the gate: {gate:?}"
    );
    let merged = body.merge_coplanar_faces(tol());
    assert!(
        matches!(&merged, Err(refusal) if undecided(refusal)),
        "the merge: {merged:?}"
    );
}

/// **A spline pair's answer that changes turns a verdict.**
#[test]
fn a_spline_pairs_answer_that_changes_is_a_turn() {
    use super::SplinePair::{NoOneRecord, One};
    let all = [One { aligned: true }, One { aligned: false }, NoOneRecord];
    assert_eq!(geom_core::test_support::first_parting(&all), None);
}
