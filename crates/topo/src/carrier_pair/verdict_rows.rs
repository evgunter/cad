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

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

pub(crate) fn band() -> Band {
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
/// over, and each face's claim over its own region; it is a use
/// on those two faces, in the order read, and on nothing else: not on
/// another face of the first seat's body, nor of the second's alone, not
/// with its seats swapped, and not on the same face once it wears another
/// record, even one whose description is the same plane. Red where the
/// check ignores the record or the second seat, or a claim held is over
/// another region than its own face's.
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
    let held = verdict.claims();
    for (claims, body, face) in [(held[0], &lower, top), (held[1], &upper, bottom)] {
        assert_eq!(claims.len(), 1, "{face:?}: one claim, its own face's");
        let known = claims[0].reach().known();
        for vertex in crate::face_reach::face_witnesses(body, face).unwrap() {
            assert!(
                known.iter().any(|k| k.point().equals_exactly(vertex)),
                "{face:?}: the claim is over the face's own region, which knows {vertex:?}"
            );
        }
    }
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
            Ok(Ok(PairVerdict::Two(_))) => {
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
/// them**: a small cube's bottom (`fb`, at `z = 0`) on a small cube's
/// top (`fa`, tilted `θ` about an axis through the pair, so the two
/// carriers part by `θ·w`, `w` the distance along `u` from the pair),
/// and, moved with `fb`, a face of a drum about the origin, where
/// `w ≈ 5.66`, so the carriers part by `1.3ε` there. The drum's bottom
/// cap lies on `fb`'s plane, as a face the glue moves with `fb` does
/// (it wears `fb`'s record); its wall does not, and stands for a moved
/// face off the decided face's carrier. Opposed.
fn glued_beside_a_drum() -> (Body<f64>, FaceKey, Body<f64>, FaceKey, FaceKey, FaceKey) {
    use crate::test_support_fixtures::{FaceGeometry, cube_into, prism_ops, seamless_drum};
    let e = band().zero();
    let c = 0.0;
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
/// bottom cap moves with `fb`, on `fb`'s plane: `fa`'s carrier stands
/// `1.3ε` off it, so no claim of every point of the cap on `fa`'s
/// carrier is proved, none of its points stands past the band, and the
/// door reads the pair in band, though over `fa` and `fb` alone they
/// part by `0.03ε`. Mutant: the moved faces left unread reads One.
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

/// **A curved face the glue moves is read where it lies.** The drum's
/// wall moves with `fb`, off `fa`'s plane by up to the drum's height:
/// a known point of the wall stands past the band, so the door reads
/// two carriers, holding that point. Mutant: the moved faces left
/// unread reads One.
#[test]
fn a_moved_curved_face_off_the_pair_is_read_over_its_cover() {
    let (a, fa, b, fb, _, wall) = glued_beside_a_drum();
    match glue_read((&a, fa), (&b, fb), wall) {
        Ok(Ok(PairVerdict::Two(parted))) => assert!(
            parted.point().point().z > 0.5,
            "the point is the wall's, up its height: {parted:?}"
        ),
        other => panic!("the wall stands off fa's plane: {other:?}"),
    }
}

/// **A plane face with area knows a point inside it, and only there.**
/// The brick's top `[0, 2]²` at `z = 1` has points the placement door
/// decides in among its candidates, each on its plane and inside its
/// boundary, minted as [`geom_brep::Placed::PlaneTrim`]. The mint
/// ([`crate::face_reach::mints_inside`]) refuses a point on the plane
/// outside the boundary, one on the boundary, and one off the plane.
#[test]
fn a_plane_face_with_area_knows_a_point_inside_it_and_only_there() {
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let top = face_facing(&lower, 1.0);
    let inside = crate::face_reach::inside_points_of(&lower, top, band());
    assert!(!inside.is_empty(), "the top's middle is inside it");
    for &(q, how) in &inside {
        assert_eq!(how, geom_brep::Placed::PlaneTrim);
        assert!(
            (q.z - 1.0).abs() < 1e-12 && (0.0..2.0).contains(&q.x) && (0.0..2.0).contains(&q.y),
            "{q:?}"
        );
    }
    let mint = |q| crate::face_reach::mints_inside(&lower, top, q, band());
    assert!(mint(Point3::new(1.0, 1.0, 1.0)).is_some(), "the middle");
    assert!(
        mint(Point3::new(3.0, 1.0, 1.0)).is_none(),
        "on the plane, outside"
    );
    assert!(
        mint(Point3::new(2.0, 1.0, 1.0)).is_none(),
        "on the boundary"
    );
    assert!(mint(Point3::new(1.0, 1.0, 1.5)).is_none(), "off the plane");
}

/// **Faces at the band's edges are answered or refused, never a panic**:
/// a guard, not a pin. Where a face is decided past the band at every
/// point and no point of it is read past the band, the door refuses in
/// band quoting a point's own reading, since the bound over the cover and
/// the readings at points are two computations whose roundings may fall
/// on different sides of the edge. No known pair reaches that refusal,
/// so no row pins it; this one holds that nothing near the edges panics.
/// - Planes: the lower brick's top `[0, 2]²` at `z = 1` and an upper
///   brick's bottom `K·ε` above it, the gap stepped a few ulps either
///   side, at both scalars. For planes the range over the cover and the
///   readings at the corners are one computation, so they cannot part.
/// - Cylinders: a half-turn wall of radius 1 and a wall of radius
///   `1 + dr`, its axis moved `dx` and tilted `th`, each of `dr`, `dx`,
///   `th` over `0`, `±ε`, `±K·ε` and one ulp either side of each, at two
///   lengths, both orders.
#[test]
fn two_parallel_faces_at_the_escalation_edge_are_answered_or_refused_never_a_panic() {
    fn at<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(gap: f64) -> String {
        let lower = brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
        let upper = brick::<T>((0.0, 2.0), (0.0, 2.0), (1.0 + gap, 2.0), tol());
        // The keys as an f64 twin built the same way finds them.
        let (top, bottom) = (
            face_facing(
                &brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol()),
                1.0,
            ),
            face_facing(
                &brick::<f64>((0.0, 2.0), (0.0, 2.0), (1.0 + gap, 2.0), tol()),
                -1.0,
            ),
        );
        match carrier_pair_decided(&lower, top, &upper, bottom, band()) {
            Ok(Ok(PairVerdict::Two(_))) => "Two".into(),
            Ok(Ok(other)) => format!("{other:?}").chars().take(12).collect(),
            Ok(Err(geom_brep::CarrierEqError::Undecided { .. })) => "in band".into(),
            other => panic!("parallel faces {gap:e} apart: {other:?}"),
        }
    }
    let edge = band().escalate();
    let mut seen = Vec::new();
    for step in -6_i32..=6 {
        // The gap as the bodies store it: 1 + gap rounds, so step the
        // stored top, not the gap.
        let mut z = 1.0 + edge;
        for _ in 0..step.unsigned_abs() {
            z = if step > 0 { z.next_up() } else { z.next_down() };
        }
        let gap = z - 1.0;
        seen.push((
            step,
            at::<f64>(gap),
            at::<geom_core::interval::Interval>(gap),
        ));
    }
    assert!(
        seen.iter().any(|(_, f, i)| f == "Two" || i == "Two"),
        "past the edge the faces are two carriers: {seen:?}"
    );
    // Cylinders at every edge of the band, in each of the three
    // displacements at once.
    let (e, k) = (band().zero(), band().escalate());
    let ulp = |x: f64, n: i32| {
        let mut y = x;
        for _ in 0..n.unsigned_abs() {
            y = if n > 0 { y.next_up() } else { y.next_down() };
        }
        y
    };
    let mut steps = vec![0.0];
    for edge in [e, k] {
        for n in [0, 1, -1] {
            steps.push(ulp(edge, n));
            steps.push(-ulp(edge, n));
        }
    }
    let mut outcomes = std::collections::BTreeMap::<&str, usize>::new();
    for (half, len) in [(core::f64::consts::FRAC_PI_2, 0.5), (1.0, 5.0)] {
        let mut a = Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (-half, half),
            (-len, len),
            tol(),
        );
        crate::test_support_fixtures::set_sheet_sense(
            &mut a,
            fa,
            geom_brep::FaceSense::ALONG,
            tol(),
        );
        for &dr in &steps {
            for &dx in &steps {
                for &th in &steps {
                    let mut frame = crate::test_support_fixtures::CylFrame::tilted(1.0 + dr, th);
                    frame.origin = Point3::new(dx, 0.0, 0.0);
                    let mut b = Body::<f64>::new();
                    let fb = crate::test_support_fixtures::cyl_wall_sheet(
                        &mut b,
                        frame,
                        (-half, half),
                        (-len, len),
                        tol(),
                    );
                    crate::test_support_fixtures::set_sheet_sense(
                        &mut b,
                        fb,
                        !geom_brep::FaceSense::ALONG,
                        tol(),
                    );
                    for (x, fx, y, fy) in [(&a, fa, &b, fb), (&b, fb, &a, fa)] {
                        let outcome = match carrier_pair_decided(x, fx, y, fy, band()) {
                            Ok(Ok(PairVerdict::One(_))) => "one",
                            Ok(Ok(PairVerdict::Two(_))) => "two",
                            Ok(Ok(PairVerdict::TwoKinds)) => "two kinds",
                            Ok(Ok(PairVerdict::NoOneRecord(_) | PairVerdict::NetsUndecided(_))) => {
                                unreachable!("two cylinders are read on no net")
                            }
                            Ok(Err(_)) => "in band",
                            Err(_) => "unread",
                        };
                        *outcomes.entry(outcome).or_default() += 1;
                    }
                }
            }
        }
    }
    eprintln!("the cylinders at the band's edges, ε = {e:e}: {outcomes:?}");
    assert!(
        outcomes.contains_key("one") && outcomes.contains_key("two"),
        "the cylinders reach both ends of the band: {outcomes:?}"
    );
}

/// Two coaxial walls of radius 1 over `|u| ≤ span/2`, `|z| ≤ 0.5`, each
/// sided by its loop, the first wall's carrier then swapped to radius
/// `1 − delta`, so its boundary stands `delta` off its own carrier.
fn off_carrier_walls<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    delta: f64,
    span: f64,
) -> (Body<T>, FaceKey, Body<T>, FaceKey) {
    use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed, set_sheet_sense};
    let us = (-span / 2.0, span / 2.0);
    let mut a = Body::<T>::new();
    let (fa, _) = cyl_wall_sheet_keyed(
        &mut a,
        CylFrame::canonical(1.0),
        CylKey::Bare,
        us,
        (-0.5, 0.5),
        tol(),
    );
    let sense = a.get_face(fa).unwrap().sense;
    if delta != 0.0 {
        a.set_face_surface_unvouched_for_tests(
            fa,
            crate::construction::FaceSurface::New {
                surface: CylFrame::canonical(1.0 - delta).surface(tol()),
                sense,
            },
        )
        .unwrap();
    }
    let _ = crate::pcurves::mint_pcurves(&mut a, tol());
    set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol());
    let mut b = Body::<T>::new();
    let (fb, _) = cyl_wall_sheet_keyed(
        &mut b,
        CylFrame::canonical(1.0),
        CylKey::Bare,
        us,
        (-0.5, 0.5),
        tol(),
    );
    let _ = crate::pcurves::mint_pcurves(&mut b, tol());
    set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol());
    (a, fa, b, fb)
}

/// **A wall whose boundary stands off its own carrier reads one carrier
/// within the band, is refused as disagreeing between the band and its
/// escalation, and reads two carriers past that**, at both scalars and
/// at every span from `1e-4` to 1. Two coaxial walls, the first's
/// carrier moved `δ` in from its boundary: up to `0.99ε` the face is on
/// its carrier as far as the band can tell, and its carrier is the
/// other's; from `1.01ε` to `9.99ε` the placement door decides a point
/// inside the face that its cover does not hold, which is the second
/// cause [`crate::boolean::PairUnread::InsideDisagrees`] names; from
/// `10.01ε` the boundary itself stands off the other's carrier past the
/// escalation.
#[test]
fn a_wall_standing_off_its_carrier_is_one_then_disagrees_then_two() {
    fn word<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        delta: f64,
        span: f64,
    ) -> &'static str {
        let (a, fa, b, fb) = off_carrier_walls::<T>(delta, span);
        match carrier_pair_decided(&a, fa, &b, fb, band()) {
            Ok(Ok(PairVerdict::One(_))) => "one",
            Ok(Ok(PairVerdict::Two(_))) => "two",
            Err(crate::boolean::PairUnread::InsideDisagrees { gap, .. })
                if matches!(*gap, crate::boolean::InsideGap::Past { .. }) =>
            {
                "disagrees"
            }
            other => panic!("δ = {delta:e}, span {span:e}: {other:?}"),
        }
    }
    let eps = band().zero();
    for span in [1e-4, 1e-3, 0.1, 1.0] {
        for k in [0.0, 0.5, 0.99, 1.01, 1.5, 3.0, 9.0, 9.99, 10.01, 11.0, 20.0] {
            let want = if k < 1.0 {
                "one"
            } else if k < 10.0 {
                "disagrees"
            } else {
                "two"
            };
            let (f, i) = (
                word::<f64>(k * eps, span),
                word::<geom_core::interval::Interval>(k * eps, span),
            );
            assert_eq!(
                (f, i),
                (want, want),
                "δ = {k}ε, span {span:e}: f64 {f}, Interval {i}"
            );
        }
    }
}

/// **"Unread" is said of the face whose reading is quoted, not of the
/// pair**: a face that holds a point inside it, against a strip too thin
/// to hold any, tilted in band. The lower brick's top `[0, 2]²` at
/// `z = 1`, and the bottom of a strip `[0, 2] × [1, 1 + 15ε]` whose far
/// end stands `3ε` above it (its short edges build only past `K·ε`, and
/// the placement door places a point inside it from about `30ε` wide). Read strip first, the quoted reading is the
/// strip's, which holds no point inside, so the pair is unread; read the
/// other way, the quoted reading is the square's, which holds one, so
/// the pair is undecided in band. Red where a point inside either face
/// counts for the quoted one.
#[test]
fn unread_is_said_of_the_quoted_face_not_of_the_pair() {
    let e = band().zero();
    let lower = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol());
    let top = face_facing(&lower, 1.0);
    let width = 15.0 * e;
    let strip = crate::test_support_fixtures::mapped_cube::<f64>(
        |x, y, z| Point3::new(2.0 * x, 1.0 + width * y, 1.0 + 1.5 * e * 2.0 * x + z),
        tol(),
    );
    let bottom = face_facing(&strip, -1.0);
    let word = |read| match read {
        Ok(Err(geom_brep::CarrierEqError::Undecided {
            coincidence: geom_brep::CoincidenceMeasure::Unread(_),
            ..
        })) => "unread",
        Ok(Err(geom_brep::CarrierEqError::Undecided {
            coincidence: geom_brep::CoincidenceMeasure::Undecided(_),
            ..
        })) => "undecided",
        other => panic!("the square and the strip: {other:?}"),
    };
    assert_eq!(
        (
            word(carrier_pair_decided(&strip, bottom, &lower, top, band())),
            word(carrier_pair_decided(&lower, top, &strip, bottom, band())),
        ),
        ("unread", "undecided"),
        "the strip quoted, then the square"
    );
}

/// A Bézier patch over the unit square of degree `p` each way, its heights
/// `z(i, j)`.
pub(crate) fn over_the_square(
    p: usize,
    z: impl Fn(usize, usize) -> f64,
) -> geom::NurbsSurface<f64> {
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
pub(crate) fn cap(c: f64) -> geom::NurbsSurface<f64> {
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
pub(crate) fn two_patches(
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

/// **A spline pair's answer that changes turns a verdict.**
#[test]
fn a_spline_pairs_answer_that_changes_is_a_turn() {
    use super::SplinePair::{NoOneRecord, One};
    let all = [One { aligned: true }, One { aligned: false }, NoOneRecord];
    assert_eq!(geom_core::test_support::first_parting(&all), None);
}
