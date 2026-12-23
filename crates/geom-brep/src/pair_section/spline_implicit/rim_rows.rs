//! **A wall resting on a curved partner's rim, tangent to it at an end**:
//! the rim is the wall's own row, and the surfaces' angle falls to zero at
//! first order at one end of it, where the pair has a node on the corner
//! of the wall's chart. Limb 3 reads that end as a node's from the part of
//! the wall there is (`crate::ssi::node::node_end`), and an angle that
//! falls to zero anywhere else on the rim refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Interval, RigidMotion, Vec3};

use super::carry_rows::{band, pt};
use super::rest_rows::at_rest;
use crate::certify::{CertCheck, CertifyError};
use crate::ssi::enclose::NurbsBoxes;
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

/// The cylinder, a sphere whose circle of latitude the rim is, and a cone
/// about `z` narrowing upward.
fn rims() -> [Rim; 3] {
    let tol = geom_core::Tol::witness();
    let rise = 0.5_f64;
    let (sin, cos) = rise.sin_cos();
    [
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
        Surface::Cylinder { frame, .. }
        | Surface::Sphere { frame, .. }
        | Surface::Cone { frame, .. } => *frame = frame.moved(by),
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
/// wall leaning by `lean` make, both moved by `by`
/// ([`crate::ssi::node::step_at`]).
fn step(rim: &Rim, lean: [f64; 3], by: &RigidMotion<f64>) -> Interval {
    let wall = leaning(rim, lean).map_points(|p| by.transform_point(p));
    let form = ImplicitForm::of(&moved(&rim.partner, by)).expect("the partner's form");
    crate::ssi::node::step_at(&NurbsBoxes::new(&wall), &form, (0.0, 0.0), band())
        .expect("the start reads a node")
}

/// **A rim its wall is tangent to at an end certifies**, at its start, at
/// its end and at both, beside each partner. The rim is one conic and its
/// image one span, so the chain is cut to the node's box
/// (`crate::ssi::certify`'s `chain_hulls`), and that box runs off the
/// wall. Red against a node end asked to lie strictly inside the wall's
/// knot rectangle, against the end span left whole, and against a node
/// linked to a side by a crossing alone.
///
/// The cone is not read under a band finer than 1e-10: past its node's box
/// the sine is so small that `f64`'s rounding of the form over it is more
/// than ε, and it refuses, in up to a minute.
#[test]
fn a_rim_tangent_to_its_wall_at_an_end_certifies() {
    let at_rest = RigidMotion::identity();
    for rim in rims() {
        if rim.what == "the cone" && band().zero() < 1e-10 {
            continue;
        }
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
/// with it 1.1 ε along the rim it refuses, the angle falling to zero
/// inside the edge. The step read is the node's distance.
#[test]
fn a_rim_nearly_tangent_at_an_end_is_read_by_its_distance_from_the_node() {
    let (eps, at_rest) = (band().zero(), RigidMotion::identity());
    for k in [0.9, -0.9, 1.1, -1.1] {
        let lean = off_the_start(k * eps);
        let step = step(&cylinder(), lean, &at_rest);
        let off = k.abs() * eps;
        assert!(
            (step.lo() - off).abs() <= 1e-2 * off && (step.hi() - off).abs() <= 1e-2 * off,
            "the node {k} ε off reads {step:?}"
        );
        // Past the corner and beyond ε the angle at the end is in band,
        // which limb 3 takes the longest to refuse.
        if k == 1.1 {
            continue;
        }
        let got = read(&cylinder(), lean, &at_rest);
        if k == -1.1 {
            assert!(got.is_err(), "the node {k} ε off: {got:?}");
        } else {
            assert!(got.is_ok(), "the node {k} ε off: {got:?}");
        }
    }
}

/// **A rim tangent to its wall between its ends refuses**: where a sample
/// stands on the tangency, as its angle; between the samples, as a tube
/// that straddles; beside a tangent end, the same; and with the inner
/// tangency within the reach the node's box may have (0.02 of the wall
/// from the end), the box is not the node's alone and is not claimed. Red
/// there, at 1e-9 and coarser, against a node box taken without the
/// reading that it holds no other critical point.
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

/// **A rigid map of the pair moves the end's reading by its rounding
/// alone**: the node 0.5 ε off the rim's start, beside each partner, the
/// pair turned about three axes: the step reads within `2⁻⁴⁴` m of the
/// unturned pair's.
#[test]
fn a_turned_pairs_end_reads_the_same_step() {
    let at_rest = RigidMotion::identity();
    let lean = off_the_start(0.5 * band().zero());
    for rim in rims() {
        let still = step(&rim, lean, &at_rest);
        for (axis, angle) in [
            ([1.0, 2.0, 3.0], 0.7),
            ([-2.0, 1.0, 0.5], 1.9),
            ([0.3, -1.0, -2.0], 2.8),
        ] {
            let axis = Vec3::new(axis[0], axis[1], axis[2]);
            let axis = geom_core::UnitVec3::new(axis, "the turn's axis", band()).unwrap();
            let by = RigidMotion::rotation(axis, angle).expect("a rotation");
            let turned = step(&rim, lean, &by);
            assert!(
                (turned.lo() - still.lo()).abs() <= 2f64.powi(-44)
                    && (turned.hi() - still.hi()).abs() <= 2f64.powi(-44),
                "{} turned {angle}: {turned:?}, unturned {still:?}",
                rim.what
            );
        }
    }
}

/// The wall [`leaning`] by a tenth of [`LEAN`], tangent at the rim's
/// start, the whole of it `off` metres out of the partner.
fn shallow(rim: &Rim, off: f64) -> NurbsSurface<f64> {
    let lean = [0.0, 0.05 * LEAN, 0.1 * LEAN].map(|l| l + off);
    standing_off(rim, lean, [off; 3])
}

/// **A rim whose ladder refuses reads few of its rungs whole.** At 1e-12
/// a shallow wall's rim refuses beside the node, the same window refusing
/// at rung after rung; each later rung is asked that window first
/// ([`crate::ssi::certify`]'s chart ladder). Red there against reading
/// every rung whole. Coarser, the rim certifies within the count.
#[test]
fn a_shallow_rim_reads_few_rungs_whole() {
    let c = cylinder();
    let read = || {
        let _verdict = read_wall(&c, &shallow(&c, 0.0), &RigidMotion::identity());
    };
    let probes = crate::ssi::certify::chart_probes(read);
    assert!((1..=PROBES).contains(&probes), "{probes} rungs read whole");
}

/// The most rungs a shallow rim reads whole.
const PROBES: usize = 10;

#[test]
fn zz_rule() {
    let e = band().zero();
    let only = std::env::var("ZZ").unwrap_or_default();
    let axis =
        geom_core::UnitVec3::new(Vec3::new(1.0, 2.0, 3.0), "the turn's axis", band()).unwrap();
    let mut jobs: Vec<(String, Rim, NurbsSurface<f64>, RigidMotion<f64>)> = vec![];
    let id = RigidMotion::identity;
    let sh = RigidMotion::translation(Vec3::new(1.3, -0.7, 1.1)).unwrap();
    let turn = RigidMotion::rotation(axis, 0.7).unwrap();
    for slope in [2e-2, 0.2] {
        let l = slope * TALL;
        for (end, lean) in [("start", [0.0, 0.5 * l, l]), ("end", [l, 0.5 * l, 0.0])] {
            for rim in rims() {
                let w = leaning(&rim, lean);
                jobs.push((format!("rest {} {slope} {end}", rim.what), rim, w, id()));
            }
        }
        let lean = [0.0, 0.5 * l, l];
        for rim in rims() {
            let w = leaning(&rim, lean);
            jobs.push((format!("shifted {} {slope}", rim.what), rim, w, sh.clone()));
        }
        for rim in rims() {
            let w = leaning(&rim, lean);
            jobs.push((format!("turned {} {slope}", rim.what), rim, w, turn.clone()));
        }
        for off in [0.5, -0.5, 0.9, -0.9, 1.1, -1.1, 1.5, -1.5] {
            for rim in rims() {
                let d = off * e;
                let w = standing_off(&rim, lean.map(|x| x + d), [d; 3]);
                jobs.push((format!("off {off} {} {slope}", rim.what), rim, w, id()));
            }
        }
        for (a, b) in [(0.5, -0.5), (0.0, 0.5), (0.0, -0.5)] {
            let rim = cylinder();
            let o = [a * e, 0.5 * (a + b) * e, b * e];
            let ln = [0.0, l, 0.0];
            let w = standing_off(&rim, [ln[0] + o[0], ln[1] + o[1], ln[2] + o[2]], o);
            jobs.push((format!("both-ends {a} {b} {slope}"), rim, w, id()));
        }
        for (n, d) in [
            ("-x0.5", Vec3::new(-0.5, 0.0, 0.0)),
            ("+x0.5", Vec3::new(0.5, 0.0, 0.0)),
            ("+y0.05", Vec3::new(0.0, 0.05, 0.0)),
            ("-y0.05", Vec3::new(0.0, -0.05, 0.0)),
            ("+y0.5", Vec3::new(0.0, 0.5, 0.0)),
        ] {
            let mut rim = cylinder();
            let w = leaning(&rim, lean);
            rim.partner = moved(&rim.partner, &RigidMotion::translation(d * e).unwrap());
            jobs.push((format!("partner {n} {slope}"), rim, w, id()));
        }
    }
    let jobs = std::sync::Mutex::new(
        jobs.into_iter()
            .filter(|j| j.0.contains(&only))
            .collect::<Vec<_>>(),
    );
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                loop {
                    let Some((n, rim, w, by)) = jobs.lock().unwrap().pop() else {
                        break;
                    };
                    let t = std::time::Instant::now();
                    let g = format!("{:?}", read_wall(&rim, &w, &by));
                    println!(
                        "RULE {e:e} {n}: {:.1}s {}",
                        t.elapsed().as_secs_f64(),
                        &g[..g.len().min(330)]
                    );
                }
            });
        }
    });
}
