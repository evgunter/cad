//! **A wall resting on a curved partner's rim, tangent to it at an end**:
//! the rim is the wall's own row, and the surfaces' angle falls to zero at
//! first order at one end of it, where the pair has a node on the corner
//! of the wall's chart. Limb 3 reads that end as a node's from the part of
//! the wall there is (`crate::ssi::node::node_end`), and an angle that
//! falls to zero anywhere else on the rim refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, RigidMotion, Vec3};

use super::carry_rows::{band, pt};
use super::rest_rows::at_rest;
use crate::PlaneNurbsRefusal;
use crate::certify::{CertCheck, CertifyError};
use crate::ssi::residual::ImplicitForm;

/// The rim's radius, in metres.
const R: f64 = 0.225;

/// The wall's height, in metres.
const TALL: f64 = 0.3;

/// A partner holding the circle of radius [`R`] about `z` at `z = 0`, and
/// the angle its outward normal there makes above the horizontal.
struct Rim {
    what: &'static str,
    partner: Surface<f64>,
    rise: f64,
}

/// The partner's frame at height `z` on the rim's axis.
fn upright(z: f64) -> geom::Frame<f64> {
    geom::Frame::new(pt(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x())
}

fn cylinder() -> Rim {
    Rim {
        what: "the cylinder",
        partner: Surface::Cylinder {
            frame: upright(0.0),
            radius: geom::Radius::fixture(R, geom_core::Tol::witness()),
        },
        rise: 0.0,
    }
}

/// The plane of the rim.
fn plane() -> Rim {
    Rim {
        what: "the plane",
        partner: Surface::Plane {
            frame: upright(0.0),
        },
        rise: std::f64::consts::FRAC_PI_2,
    }
}

/// [`rims`] and a ring whose outer side the rim runs round.
fn every_rim() -> [Rim; 5] {
    let (rise, minor) = (0.5_f64, 0.1);
    let (sin, cos) = rise.sin_cos();
    let [plane, cylinder, sphere, cone] = rims();
    let ring = geom::RingTorus::fixture(R - minor * cos, minor, geom_core::Tol::witness());
    let torus = Rim {
        what: "the torus",
        partner: Surface::Torus {
            frame: upright(-minor * sin),
            ring,
        },
        rise,
    };
    [plane, cylinder, sphere, cone, torus]
}

/// The plane, the cylinder, a sphere whose circle of latitude the rim is, and a cone
/// about `z` narrowing upward.
fn rims() -> [Rim; 4] {
    let tol = geom_core::Tol::witness();
    let rise = 0.5_f64;
    let (sin, cos) = rise.sin_cos();
    [
        plane(),
        cylinder(),
        Rim {
            what: "the sphere",
            partner: Surface::Sphere {
                frame: upright(-R * sin / cos),
                radius: geom::Radius::fixture(R / cos, tol),
            },
            rise,
        },
        Rim {
            what: "the cone",
            partner: Surface::Cone {
                frame: upright(R * cos / sin),
                half_angle: geom::HalfAngle::fixture(rise),
            },
            rise,
        },
    ]
}

/// `partner` moved by `by`.
fn moved(partner: &Surface<f64>, by: &RigidMotion<f64>) -> Surface<f64> {
    let mut partner = partner.clone();
    match &mut partner {
        Surface::Plane { frame, .. }
        | Surface::Cylinder { frame, .. }
        | Surface::Sphere { frame, .. }
        | Surface::Cone { frame, .. }
        | Surface::Torus { frame, .. } => *frame = frame.moved(by),
        _ => unreachable!("no other partner here"),
    }
    partner
}

/// The wall [`TALL`] along the partner's meridian from the rim, its row
/// `v = 0`, its far row off that by `lean` metres along the partner's
/// normal, at the rim's start, at the middle of its control polygon and at
/// its end. The slope of the wall out of the partner along the rim is
/// `lean`'s over [`TALL`].
fn leaning(rim: &Rim, lean: [f64; 3]) -> NurbsSurface<f64> {
    standing_off(rim, lean, [0.0; 3])
}

/// [`leaning`], its row `v = 0` standing off the rim by `off` metres along
/// the partner's normal, at the same three places.
fn standing_off(rim: &Rim, lean: [f64; 3], off: [f64; 3]) -> NurbsSurface<f64> {
    let k2 = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let k1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let out = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let (sin, cos) = rim.rise.sin_cos();
    let control = out
        .into_iter()
        .zip(lean.into_iter().zip(off))
        .flat_map(|((x, y), (lean, off))| {
            let near = R + off * cos;
            let far = R - TALL * sin + lean * cos;
            let up = TALL * cos + lean * sin;
            [pt(near * x, near * y, off * sin), pt(far * x, far * y, up)]
        })
        .collect();
    let weights = [1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]
        .into_iter()
        .flat_map(|w| [w, w])
        .collect();
    NurbsSurface::new(k2, k1, control, weights).unwrap()
}

/// The certificate at rest of the quarter of the rim from `(R, 0)` to
/// `(0, R)` between `rim`'s partner and the wall leaning by `lean`, the
/// three moved by `by`; or its refusal.
fn read(rim: &Rim, lean: [f64; 3], by: &RigidMotion<f64>) -> Result<(), CertifyError> {
    read_wall(rim, &leaning(rim, lean), by)
}

/// [`read`] of the wall `wall`.
fn read_wall(
    rim: &Rim,
    wall: &NurbsSurface<f64>,
    by: &RigidMotion<f64>,
) -> Result<(), CertifyError> {
    let circle = Curve3::circle(
        by.transform_point(pt(0.0, 0.0, 0.0)),
        by.transform_vec(Vec3::unit_z()),
        geom_core::Size::fixture(R),
        by.transform_vec(Vec3::unit_x()),
    );
    let wall = wall.map_points(|p| by.transform_point(p));
    at_rest(
        &circle,
        (0.0, std::f64::consts::FRAC_PI_2),
        &moved(&rim.partner, by),
        &Surface::Nurbs(std::sync::Arc::new(wall)),
        1.0,
    )
    .map(|_| ())
}

/// Whether the certificate stopped at limb 3, the surfaces' angle not
/// decided off zero.
fn straddles(got: &Result<(), CertifyError>) -> bool {
    matches!(
        got,
        Err(CertifyError::Escalated {
            check: CertCheck::TransversalityTube,
            ..
        })
    )
}

/// The far lean at the rim's end, and the lean at its middle that makes
/// the slope at its start zero grow at first order.
const LEAN: f64 = 0.06;

/// The lean that puts the cylinder's node `off` metres back along the rim
/// from its start, off the wall, or inside it where `off` is negative: the
/// slope grows by `½·LEAN/(TALL·R)` a metre there.
fn off_the_start(off: f64) -> [f64; 3] {
    [off * 0.5 * LEAN / R, 0.5 * LEAN, LEAN]
}

/// The step from the rim's start to the node of the pair `rim` and the
/// wall leaning by `lean` make, both moved by `by`, and whether the start
/// is that node's end ([`crate::ssi::node::end_at_side`],
/// [`crate::ssi::node::node_end`]).
fn step(rim: &Rim, lean: [f64; 3], by: &RigidMotion<f64>) -> (Interval, bool) {
    step_at(rim, lean, (0.0, 0.0), by)
}

/// [`step`], from the wall's corner `end`.
fn step_at(rim: &Rim, lean: [f64; 3], end: (f64, f64), by: &RigidMotion<f64>) -> (Interval, bool) {
    let wall = leaning(rim, lean).map_points(|p| by.transform_point(p));
    let form = ImplicitForm::of(&moved(&rim.partner, by)).expect("the partner's form");
    let charted = crate::ssi::ChartedNurbs::mint(&wall).expect("the wall mints");
    let jets = charted.boxes();
    let read = crate::ssi::node::end_at_side(jets, &form, (end, jets.domain()), band())
        .expect("the end reads a node");
    let at = (end, charted.speeds().pad(1.0), jets.domain());
    let node = crate::ssi::node::node_end(jets, &form, at, band());
    (read.step, node.is_some())
}

/// **A rim its wall is tangent to at an end certifies**, at its start, at
/// its end and at both, beside each partner. The rim is one conic and its
/// image one span, so the chain is cut to the node's box
/// (`crate::ssi::certify`'s `chain_hulls`), and that box runs off the
/// wall. Red against a node end asked to lie strictly inside the wall's
/// knot rectangle, against the end span left whole, and against a node
/// linked to a side by a crossing alone, and at 1e-12 against a side read
/// by the locus's distance from it, which beside the node is `f64`'s
/// rounding over a vanishing sine.
#[test]
fn a_rim_tangent_to_its_wall_at_an_end_certifies() {
    let at_rest = RigidMotion::identity();
    for rim in rims() {
        for (end, lean) in [
            ("its start", [0.0, 0.5 * LEAN, LEAN]),
            ("its end", [LEAN, 0.5 * LEAN, 0.0]),
            ("both ends", [0.0, LEAN, 0.0]),
        ] {
            let got = read(&rim, lean, &at_rest);
            assert!(got.is_ok(), "{} tangent at {end}: {got:?}", rim.what);
        }
    }
}

/// **An end is the node's within ε of it alone**: with the node 0.9 ε
/// past the wall's corner or 0.9 ε along the rim the rim certifies, and
/// with it 1.1 ε off either way it refuses: along the rim the angle falls
/// to zero inside the edge, and past the corner it stands in band at the
/// end. The step read is the node's distance.
#[test]
fn a_rim_nearly_tangent_at_an_end_is_read_by_its_distance_from_the_node() {
    let (eps, at_rest) = (band().zero(), RigidMotion::identity());
    for k in [0.9, -0.9, 1.1, -1.1] {
        let lean = off_the_start(k * eps);
        let (step, node) = step(&cylinder(), lean, &at_rest);
        let off = k.abs() * eps;
        assert!(
            (step.lo() - off).abs() <= 1e-2 * off && (step.hi() - off).abs() <= 1e-2 * off,
            "the node {k} ε off reads {step:?}"
        );
        assert_eq!(node, k.abs() < 1.0, "the node {k} ε off");
        let got = read(&cylinder(), lean, &at_rest);
        assert_eq!(got.is_ok(), k.abs() < 1.0, "the node {k} ε off: {got:?}");
    }
}

/// **The same at the rim's far end beside a sphere**, the node 0.9 ε past
/// it, 0.9 ε inside it, and 0.9 ε inside it with the rim tangent at its
/// start too. Red at ε 1e-12 against a reading at a point taken in the
/// partner's seat
/// ([`ImplicitForm::seated_over`](crate::ssi::residual::ImplicitForm::seated_over)),
/// whose rounding takes the step past ε.
#[test]
fn a_spheres_rim_nearly_tangent_at_its_far_end_certifies() {
    let off = 0.9 * band().zero() * 0.5 * LEAN / R;
    let sphere = rims().into_iter().find(|rim| rim.what == "the sphere");
    let (sphere, at_rest) = (sphere.expect("a sphere"), RigidMotion::identity());
    for (what, lean) in [
        ("past the end", [LEAN, 0.5 * LEAN, off]),
        ("inside the end", [LEAN, 0.5 * LEAN, -off]),
        (
            "inside the end, tangent at the start",
            [0.0, 0.5 * LEAN, -off],
        ),
    ] {
        let got = read(&sphere, lean, &at_rest);
        assert!(got.is_ok(), "the node 0.9 ε {what}: {got:?}");
    }
}

/// **A turned rim that meets its wall at a slope falling to 4e-5
/// certifies**, its node 0.3 mm off its start, beside a sphere and a cone.
/// At ε 1e-12 its tube is not proved one arc
/// (`work/sectarms/a-turned-transversal-rim-certifies-at-1e-10-and-refuses-at-1e-12.md`).
/// Red at ε 1e-6 against the frames at a window's corners taken as readings at
/// a point (`crate::ssi::enclose`'s `along_at_corners`): the whole window
/// is read in them, so they are seats.
#[test]
fn a_turned_rim_whose_node_is_past_its_start_certifies() {
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, 2.0, 3.0),
        geom_core::test_support::StandIn::Reading,
        band(),
    );
    let by = RigidMotion::rotation(axis.unwrap(), 0.7).expect("a rotation");
    for rim in rims() {
        if !["the sphere", "the cone"].contains(&rim.what) {
            continue;
        }
        let got = read(&rim, off_the_start(3e-4), &by);
        if band().zero() <= 1e-12 {
            assert!(
                matches!(
                    got,
                    Err(CertifyError::PlaneNurbs(
                        PlaneNurbsRefusal::TubeNotOneArc { .. }
                    ))
                ),
                "{}: {got:?}",
                rim.what
            );
            continue;
        }
        assert!(got.is_ok(), "{}: {got:?}", rim.what);
    }
}

/// **A rim tangent to its wall between its ends refuses**: where a sample
/// stands on the tangency, as its angle; between the samples, as a tube
/// that straddles; and beside a tangent end, the same, as near as 0.02 of
/// the wall from it.
#[test]
fn a_rim_tangent_to_its_wall_between_its_ends_refuses() {
    let at_rest = RigidMotion::identity();
    let c = cylinder();
    let got = read(&c, [-LEAN, 0.0, LEAN], &at_rest);
    assert!(
        matches!(got, Err(CertifyError::NotTransverse { .. })),
        "tangent at the middle sample: {got:?}"
    );
    // `lean`'s numerator along the rim is `u·(b·u − √2·a·(1 − u))` with
    // `a` below the middle and `b` at the end, zero again at `u = 0.02`.
    let near = 0.02 * LEAN / (0.98 * std::f64::consts::SQRT_2);
    for (what, lean) in [
        ("between the samples", [-0.5 * LEAN, 0.0, LEAN]),
        ("beside a tangent end", [0.0, -0.5 * LEAN, LEAN]),
        ("just inside a tangent end", [0.0, -near, LEAN]),
    ] {
        let got = read(&c, lean, &at_rest);
        assert!(straddles(&got), "tangent {what}: {got:?}");
    }
}

/// How much of `∇φ` at a rim's end, a unit normal on a unit tangent, the
/// interval operations it is read by can widen each way, in units of
/// `2⁻⁵²`, one a rounded endpoint (`geom_core::interval`), with every
/// vector at the length one it is read at.
/// - The normal and the tangent read in the world's frame and multiplied, 24: the
///   partner's centre 4 and its gradient 5, the wall's slope off its
///   control points 12, and their dot product 3.
/// - The turned pair's own storage, 6: the turn rounds the wall's points
///   and the partner's frame, 3 each.
const END_ROUNDINGS: f64 = 24.0 + 6.0;

/// The most a rigid map of the pair moves the step off the rim's end, in
/// metres: [`END_ROUNDINGS`] through the inverse of `φ`'s Hessian there,
/// in metres per metre² along the rim and up the wall. The rim lies on
/// both surfaces, so the entry along it is zero; the mixed one is the
/// slope the wall gains a metre along it ([`off_the_start`]), `h`; and up
/// the wall, which is straight, stands the partner's own curvature along
/// its meridian, `k`. So the step's two parts are off by at most
/// `(h + k)/h²` and `1/h` times what `∇φ` is.
fn turned_pad(rim: &Rim) -> f64 {
    let h = 0.5 * LEAN / (TALL * R);
    let k = match &rim.partner {
        Surface::Sphere { radius, .. } => 1.0 / radius.get(),
        _ => 0.0,
    };
    END_ROUNDINGS * f64::EPSILON * (2.0 * h + k) / (h * h)
}

/// **An end's step on a shallow wall is its rounding in the world's frame**:
/// the pair tangent at the rim's end with a tenth of [`LEAN`], about the
/// slope of klein's neck, as built and turned a quarter. The node is the
/// end, so all that is read is rounding, 1.4e-12 m beside the sphere. Read
/// in the partner's seat it is 1.4e-11 m, and an end is a node's only
/// where the step is within ε.
#[test]
fn a_shallow_end_reads_its_step_without_a_seats_rounding() {
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::test_support::StandIn::Reading,
        band(),
    );
    let quarter = RigidMotion::rotation(axis.unwrap(), std::f64::consts::FRAC_PI_2);
    let lean = [0.1 * LEAN, 0.05 * LEAN, 0.0];
    for by in [RigidMotion::identity(), quarter.expect("a rotation")] {
        for rim in rims() {
            let (step, _) = step_at(&rim, lean, (1.0, 0.0), &by);
            assert!(step.hi() <= 5e-12, "{}: {step:?}", rim.what);
        }
    }
}

/// **A rigid map of the pair moves the end's reading by its rounding
/// alone**: the node 0.5 ε off the rim's start, beside each partner, the
/// pair turned about three axes: the step reads within [`turned_pad`] of
/// the unturned pair's, 1.7e-13 m beside the sphere, which curves up
/// the wall, and 3e-14 m beside the others.
#[test]
fn a_turned_pairs_end_reads_the_same_step() {
    let at_rest = RigidMotion::identity();
    let lean = off_the_start(0.5 * band().zero());
    for rim in rims() {
        let (still, _) = step(&rim, lean, &at_rest);
        let pad = turned_pad(&rim);
        for (axis, angle) in [
            ([1.0, 2.0, 3.0], 0.7),
            ([-2.0, 1.0, 0.5], 1.9),
            ([0.3, -1.0, -2.0], 2.8),
        ] {
            let axis = Vec3::new(axis[0], axis[1], axis[2]);
            let axis =
                geom_core::UnitVec3::new(axis, geom_core::test_support::StandIn::Reading, band())
                    .unwrap();
            let by = RigidMotion::rotation(axis, angle).expect("a rotation");
            let (turned, _) = step(&rim, lean, &by);
            assert!(
                (turned.lo() - still.lo()).abs() <= pad && (turned.hi() - still.hi()).abs() <= pad,
                "{} turned {angle}: {turned:?}, unturned {still:?}",
                rim.what
            );
        }
    }
}

/// **A second tangency inside the node's box refuses**: the wall tangent
/// to the plane of the rim at its start and again 45 µm along it. Red
/// against a node box taken without the reading that it holds no other
/// critical point ([`crate::ssi::node::node_box`]), which claims both.
#[test]
fn a_second_tangency_in_the_nodes_box_refuses() {
    let lean = [0.0, -1e-4 * LEAN, LEAN];
    let got = read(&plane(), lean, &RigidMotion::identity());
    assert!(got.is_err(), "a second tangency beside the end: {got:?}");
}

/// **A shallow tangent end certifies at 1e-6**: the wall leaves the plane
/// of the rim at a hundredth of [`LEAN`]'s slope, so the node's box is
/// long and the span past it reads the angle over itself. Red against an
/// end span left whole past the box
/// (`crate::ssi::certify`'s `NODE_SPAN_SHARE`).
#[test]
fn a_shallow_tangent_end_is_cut_past_its_box() {
    let lean = [0.0, 0.005 * LEAN, 0.01 * LEAN];
    let got = read(&plane(), lean, &RigidMotion::identity());
    assert!(got.is_ok(), "a shallow tangent end: {got:?}");
}

/// **An angle the kernel cannot bound is not the faces' fault**: a wall
/// crossing at 0.23° all along the rim, a fiftieth of [`LEAN`]'s slope,
/// refuses at 1e-6 beside the sphere and the cone on the tube's bound, the
/// enclosure there being loose, and the refusal of an edge the kernel built
/// ends in the kernel's limit. Under a finer band, whose tubes are
/// narrower, the same walls certify. Turning the pair changes neither
/// answer, and a wall crossing at 11° certifies turned or not.
#[test]
fn a_turned_walls_loose_bound_ends_in_the_kernels_limit() {
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, 2.0, 3.0),
        geom_core::test_support::StandIn::Reading,
        band(),
    );
    let turn = RigidMotion::rotation(axis.unwrap(), 0.7).expect("a rotation");
    for rim in rims() {
        if !matches!(rim.what, "the sphere" | "the cone") {
            continue;
        }
        for by in [RigidMotion::identity(), turn] {
            let steep = read(&rim, [LEAN; 3], &by);
            assert!(steep.is_ok(), "{} at 11°: {steep:?}", rim.what);
            let got = read(&rim, [0.02 * LEAN; 3], &by);
            if band().zero() < 1e-7 {
                assert!(got.is_ok(), "{}: {got:?}", rim.what);
                continue;
            }
            assert!(straddles(&got), "{}: {got:?}", rim.what);
            let ending = got.unwrap_err().built_ending(false);
            assert_eq!(ending, geom_core::KERNEL_LIMIT_RECOURSE, "{}", rim.what);
        }
    }
}

/// The far lean of a wall as shallow as a bottle's neck: a slope of 0.02.
const SHALLOW: f64 = 0.1 * LEAN;

/// The lean of a wall tangent at the rim's start, `far` at its end.
fn from_the_start(far: f64) -> [f64; 3] {
    [0.0, 0.5 * far, far]
}

/// **A rim tangent to a shallow wall certifies at every band**, at either
/// end, and wherever the pair stands: a slope of 0.02 out of the cylinder,
/// at rest and carried metres off the origin. The rim is the wall's own
/// row, on the partner to rounding, and is the edge; nothing divides by the
/// sine that vanishes at its end. Red at 1e-12 against a side read by the
/// locus's distance from it.
#[test]
fn a_rim_tangent_to_a_shallow_wall_certifies() {
    let shift = RigidMotion::translation(Vec3::new(1.3, -0.7, 1.1)).expect("a shift");
    let c = cylinder();
    for (end, lean) in [
        ("its start", from_the_start(SHALLOW)),
        ("its end", [SHALLOW, 0.5 * SHALLOW, 0.0]),
    ] {
        for (at, by) in [("at rest", RigidMotion::identity()), ("shifted", shift)] {
            let got = read(&c, lean, &by);
            assert!(got.is_ok(), "tangent at {end}, {at}: {got:?}");
        }
    }
}

/// **Which side of its partner a rim stands off, under ε, does not turn
/// its verdict** (C2), on every kind of partner: 0.3, 0.6 and 0.9 ε, along
/// the whole rim or toward its far end alone, on a wall tangent at the
/// rim's start and rising to 45°, and on one crossing all along. Each
/// certifies, as with no offset; only the ring's tube, at 1e-6, is refused
/// with none, and then at every offset. Red on the cone
/// against a side's distance read over the whole row at once, whose
/// control box reaches the partner's axis.
#[test]
fn neither_side_of_a_partner_splits_from_the_other() {
    let (eps, at_rest) = (band().zero(), RigidMotion::identity());
    for rim in every_rim() {
        let bounded = rim.what != "the torus" || eps < 1e-7;
        for lean in [from_the_start(5.0 * LEAN), [LEAN; 3]] {
            for k in [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9] {
                for o in [[k * eps; 3], [0.0, 0.0, k * eps]] {
                    let wall = standing_off(&rim, [0, 1, 2].map(|i| lean[i] + o[i]), o);
                    let got = read_wall(&rim, &wall, &at_rest);
                    let what = rim.what;
                    assert_eq!(
                        got.is_ok(),
                        bounded,
                        "{what}, lean {lean:?}, {o:?} off: {got:?}"
                    );
                }
            }
        }
    }
}

/// **A rim within ε of its partner certifies on either side of it, up to
/// the end it is tangent at** (C2): the wall stands off the partner by up
/// to 0.9 ε, along the whole rim or toward its far end alone, and the
/// partner is moved half of ε across it. Standing off one way the wall
/// misses the partner; the other way the two meet in a curve that starts
/// off the node, beside the rim by far more than ε, and at 1e-6 leaves the
/// tube's windows beside a shallow node. The rim is within ε of both either
/// way. 1.5 ε off refuses, at limb 2. Red against a side read by the
/// locus's distance from it, against one read by its sign, and at 1e-6
/// against a window that refuses for its own depth.
#[test]
fn a_rim_within_eps_of_its_partner_certifies_on_either_side() {
    let (eps, at_rest) = (band().zero(), RigidMotion::identity());
    let c = cylinder();
    let off = |lean: [f64; 3], o: [f64; 3]| {
        let far = [lean[0] + o[0], lean[1] + o[1], lean[2] + o[2]];
        standing_off(&c, far, o)
    };
    for far in [LEAN, SHALLOW] {
        let lean = from_the_start(far);
        for k in [0.5, -0.5, 0.9, -0.9] {
            for o in [[k * eps; 3], [0.0, 0.0, k * eps]] {
                let got = read_wall(&c, &off(lean, o), &at_rest);
                assert!(got.is_ok(), "lean {far}, {k} ε off, {o:?}: {got:?}");
            }
        }
        for k in [0.5, -0.5] {
            let across = RigidMotion::translation(Vec3::new(k * eps, 0.0, 0.0)).expect("a shift");
            let rim = Rim {
                partner: moved(&c.partner, &across),
                ..cylinder()
            };
            let got = read_wall(&rim, &leaning(&c, lean), &at_rest);
            assert!(got.is_ok(), "lean {far}, the partner {k} ε across: {got:?}");
        }
        for k in [1.5, -1.5] {
            let got = read_wall(&c, &off(lean, [k * eps; 3]), &at_rest);
            assert!(
                matches!(
                    got,
                    Err(CertifyError::Escalated {
                        check: CertCheck::PlaneNurbsOnLocus,
                        ..
                    })
                ),
                "lean {far}, {k} ε off: {got:?}"
            );
        }
    }
}
