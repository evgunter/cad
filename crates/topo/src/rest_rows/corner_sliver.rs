//! **The rests of a sliver beside a closed spline with a corner at its
//! seam**, against their closed-form distances ([`super::oracle`]).
//!
//! One vertex, two edges, three faces: a flat teardrop cap in `z = 0`; the
//! section below it in the plane through the tangent of the cap's rim
//! where it ends, leaning `LEAN` down from there; the wall ruled between
//! their two rims, each a closed cubic from the vertex round to it. Along
//! its end branch the cap's rim leaves the section tangent to the
//! section's own rim, its feet on that plane outside it, so that rim is the
//! only stratum near it, and it is near on two branches at once.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};

use super::oracle::{ROUNDING, V, band, oracle};
use crate::clearance::RestsOf as _;
use crate::euler::{FaceSurface, MefSite};
use crate::{Body, FaceKey};

/// How steeply the section falls from the rim's end tangent. Along its
/// start branch the cap's rim has its feet inside the section by less than
/// the placement decides, so the head there is read to the section's rim,
/// farther than its plane by this slope's secant: half a percent, inside
/// the hundredth the oracle allows a head.
const LEAN: f64 = 0.1;

/// The sliver whose corner is `corner` radians, and its two flat faces.
struct Teardrop {
    body: Body<f64>,
    cap: FaceKey,
    section: FaceKey,
    /// The half angle's cosine and sine: the end tangent is
    /// `(cos, −sin, 0)`.
    half: [f64; 2],
    /// The cap's rim, over `[0, 1]`; the section's is `under` it.
    rim: Curve3<f64>,
}

/// The section's height at `(x, y)`.
fn under([cos, sin]: [f64; 2], x: f64, y: f64) -> f64 {
    -LEAN * (x * sin + y * cos)
}

fn teardrop(corner: f64) -> Teardrop {
    let tol = Tol::witness();
    let (sin, cos) = (corner / 2.0).sin_cos();
    let half = [cos, sin];
    let net = [
        [0.0, 0.0],
        [cos, sin],
        [2.0 * cos, 0.0],
        [cos, -sin],
        [0.0, 0.0],
    ];
    let round = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3);
    let top = net.map(|[x, y]| Point3::new(x, y, 0.0));
    let low = net.map(|[x, y]| Point3::new(x, y, under(half, x, y)));
    let rim = |net: &[Point3<f64>]| {
        let net = NurbsCurve3::new(round().unwrap(), net.to_vec(), vec![1.0; 5]).unwrap();
        Curve3::Nurbs(Arc::new(net))
    };
    let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ruled = low.iter().zip(&top).flat_map(|(a, b)| [*a, *b]).collect();
    let wall = NurbsSurface::new(round().unwrap(), across, ruled, vec![1.0; 10]).unwrap();

    let mut body = Body::<f64>::new();
    let seed = body.mvfs(top[0], FaceSense::ALONG).unwrap();
    let wall = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(wall)),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let edge = |net: &[Point3<f64>], v: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            wall,
            geom_brep::Pcurve::iso_line_for_tests([0.0, v], [1.0, 0.0]).unwrap(),
        ),
        carrier: geom_brep::StatedCurve::new(rim(net)),
        param_start: 0.0,
        param_end: 1.0,
    };
    let on_wall = || FaceSurface::Shared {
        key: wall,
        sense: FaceSense::ALONG,
    };
    let cap = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            edge(&top, 1.0),
            on_wall(),
            tol,
        )
        .unwrap();
    let section = body
        .mef(
            MefSite::Chords {
                he1: cap.he_plus,
                he2: cap.he_plus,
            },
            edge(&low, 0.0),
            on_wall(),
            tol,
        )
        .unwrap();
    let falls = Vec3::new(LEAN * sin, LEAN * cos, 1.0);
    for (face, normal) in [(cap.face, Vec3::unit_z()), (section.face, falls)] {
        let frame = geom::Frame::new(top[0], normal / normal.norm(), Vec3::new(cos, -sin, 0.0));
        // Lifts RechartUnvouched: each rim is described on the wall it was
        // ruled from, and lies on its flat face as its net does.
        body.set_face_surface_unvouched_for_tests(
            face,
            FaceSurface::New {
                surface: Surface::Plane { frame },
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    }
    Teardrop {
        cap: cap.face,
        section: section.face,
        rim: rim(&top),
        half,
        body,
    }
}

impl Teardrop {
    /// The distance from `p` to the cap or the section, as trimmed: to its
    /// plane where the foot is inside the rim, and to the rim elsewhere,
    /// found by Gauss–Newton on each branch.
    fn far(&self, face: FaceKey, [x, y, z]: V) -> f64 {
        let ([cos, sin], section) = (self.half, face == self.section);
        let normal = Vec3::new(LEAN * sin, LEAN * cos, 1.0) * if section { 1.0 } else { 0.0 }
            + Vec3::unit_z() * if section { 0.0 } else { 1.0 };
        let normal = normal / normal.norm();
        let p = Point3::new(x, y, z);
        let high = (p - Point3::origin()).dot(normal);
        let foot = p - normal * high;
        // Each branch runs one way in `x`, from the corner to the far side.
        let (mut near, mut past) = (0.0, 0.5);
        for _ in 0..60 {
            let t = 0.5 * (near + past);
            if self.rim.eval(t).x < foot.x {
                near = t;
            } else {
                past = t;
            }
        }
        if foot.x >= 0.0 && foot.y.abs() <= self.rim.eval(near).y {
            return high.abs();
        }
        // Each branch searched from the foot's own `x` on it, at `t` and,
        // the net being its own mirror image, `1 − t`.
        [(near, (0.0, 0.5)), (1.0 - near, (0.5, 1.0))]
            .map(|(mut t, (lo, hi))| {
                let at = |t: f64| {
                    let (q, d) = self.rim.ders1(t);
                    let on = |x: f64, y: f64| if section { under(self.half, x, y) } else { 0.0 };
                    (
                        p - Point3::new(q.x, q.y, on(q.x, q.y)),
                        Vec3::new(d.x, d.y, on(d.x, d.y)),
                    )
                };
                for _ in 0..12 {
                    let (off, along) = at(t);
                    t = (t + off.dot(along) / along.dot(along)).clamp(lo, hi);
                }
                at(t).0.norm()
            })
            .into_iter()
            .fold(f64::INFINITY, f64::min)
    }
}

/// **The cap's and the section's rests hold against the closed forms and
/// clear, at corners of `0.5` and `1.5` radians**: by the oracle no head's
/// point is past the level, and each head reaches `0.99` of its leave.
///
/// Red where a rim is read on the first foot its search finds and not the
/// nearest: the head along the end branch is read against the start
/// branch, and stops at about the vertex's reach.
#[test]
fn the_rests_beside_a_splines_corner_hold_on_both_its_branches() {
    for corner in [0.5, 1.5] {
        let teardrop = teardrop(corner);
        let faces = [teardrop.cap, teardrop.section];
        let lines = teardrop.body.rests_of(faces, band()).unwrap();
        let far = |f: FaceKey, p: V| teardrop.far(f, p);
        let got = oracle(
            &format!("a corner of {corner}"),
            lines.into_iter().flatten().collect(),
            &far,
            4.0 * ROUNDING,
        );
        assert_eq!(got, BTreeMap::from([("Clear", 2)]), "a corner of {corner}");
    }
}
