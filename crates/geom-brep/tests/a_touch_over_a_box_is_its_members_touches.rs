//! **A section over a box of a parameter answers for every member of it**
//! where the ruling sweep found the angle: a cone and a rod that touch from
//! outside, at a point that moves with the parameter.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_brep::{
    ClassCarrier, Components, ExtentBall, NoCarrier, PairSection, SectionError, SectionRead,
    pair_section,
};
use geom_core::sym::{ParamSymbol, with_session};
use geom_core::{Band, Bounds as _, Decide, Interval, Point3, Sym, SymBudget, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `read` with its parameter a symbol over `[-w, w]`.
fn over<R>(w: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let p = Sym::param_over(ParamSymbol::new(0xe1), Interval::from_bounds(-w, w), -w, w);
        read(p)
    })
    .0
}

/// The cone's half-angle, and how far along its ruling the rod touches it.
const ALPHA: f64 = 0.7;
const ALONG: f64 = 1.3;

/// The points a rod touches a cone at from outside, the pair turned about
/// the cone's axis by `turn`, over a ball whose boundary stands `past`
/// short of the touch at no turn.
fn touches<T: Decide>(turn: T, past: f64) -> Result<Vec<Point3<T::Value>>, SectionError> {
    let (k, z, one) = (T::from_f64, T::zero(), T::one());
    let ((sa, ca), (st, ct)) = (ALPHA.sin_cos(), 0.9_f64.sin_cos());
    let (s, c) = turn.sin_cos();
    let radial = Vec3::new(c, s, z);
    let round = Vec3::new(z - s, c, z);
    let up = Vec3::new(z, z, one);
    let ruling = radial * k(sa) + up * k(ca);
    let normal = radial * k(ca) - up * k(sa);
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), up, Vec3::new(one, z, z)),
        geom::ConeSlope::fixture_half_angle(k(ALPHA)),
    ));
    let rod = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin() + ruling * k(ALONG) + normal * k(0.6),
            ruling * k(ct) + round * k(st),
            normal,
        ),
        radius: geom::Radius::fixture(k(0.6), Tol::witness()),
    };
    let ball = ExtentBall::fixture(
        Point3::new(k(ALONG * sa), k(-2.0), k(ALONG * ca)),
        k(2.0 - past),
    );
    let section = built(&cone, &rod, ball)?;
    Ok(listed(&section)
        .iter()
        .filter(|c| matches!(c.carrier, ClassCarrier::Unminted(NoCarrier::Tangent)))
        .map(|c| c.witness.expect("a touch has its point"))
        .collect())
}

/// **A touch that some member of the box has is never answered as none**,
/// and the touch listed over the box holds each member's: the ball's
/// boundary cuts the arc that the touch moves along, so some members touch
/// inside it and some past it. Red where the touch is read at the angle the
/// search picked, which stands past the ball for the whole box, and red
/// where the ends of the sweep's cells are unknowns, over which no ceiling
/// is decided and the pair refuses.
///
/// At the widest band the box is as wide as the ball's edge tells, and the
/// touch at the picked angle is read inside it too, so the first half is
/// green either way there; the enclosure is not.
#[test]
fn a_touch_over_a_box_holds_every_members_touch() {
    for scale in [3e-3, 1e-2, 3e-2] {
        let w = scale * band().zero().sqrt();
        let past = 0.5 * w * ALONG * ALPHA.sin();
        let one = |at: Vec<Point3<f64>>| match at.as_slice() {
            [at] => Some(*at),
            [] => None,
            more => panic!("one touch at most: {more:?}"),
        };
        let member = |p: f64| one(touches(p, past).unwrap());
        assert!(member(-w).is_some(), "w {w:e}: the first member touches");
        let boxed = over(w, |p| {
            touches(p, past).map(|at| {
                at.iter()
                    .map(|q| [q.x, q.y, q.z].map(|c| c.ends().expect("an enclosure")))
                    .collect::<Vec<_>>()
            })
        });
        let [at] = boxed.as_deref().expect("listed over the box") else {
            panic!("w {w:e}: one touch over the box, got {boxed:?}");
        };
        for k in -4..=4 {
            let p = w * f64::from(k) / 4.0;
            let Some(q) = member(p) else { continue };
            for (c, over) in [q.x, q.y, q.z].iter().zip(at) {
                let (lo, hi) = (over.lo(), over.hi());
                // The member's own rounding.
                let slack = 1e-14;
                assert!(
                    lo - slack <= *c && *c <= hi + slack,
                    "w {w:e}, member {p:e}: {c} outside [{lo}, {hi}]"
                );
            }
        }
    }
}

fn built<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    region: ExtentBall<T>,
) -> Result<PairSection<T>, SectionError> {
    match pair_section(a, b, Some(region), None::<geom_core::NoLane>, band())? {
        SectionRead::Built(section) => Ok(section),
        SectionRead::Elsewhere(_) => panic!("read on the section value"),
    }
}

fn listed<T: Decide>(section: &PairSection<T>) -> &[geom_brep::SectionComponent<T>] {
    match section.components() {
        Components::Counted(listed) => listed,
        other => panic!("a counted section, got {other:?}"),
    }
}
