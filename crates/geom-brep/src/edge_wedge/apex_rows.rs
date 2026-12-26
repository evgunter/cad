//! **A wall's rim that runs into an apex** ([`crate::contact`]): a side of
//! the wall collapsed to a point, about which its normal turns with the
//! approach, so no arm is bounded there and none over the whole rim. The
//! rim's class is read off the pieces clear of the point, each at its own
//! arm, and the piece at the point is asked its lean alone.

#![allow(clippy::unwrap_used)]

use super::*;
use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Interval, Lever, NonzeroSign, Point3, Sym, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall along `x` from 0 to 1, a Bézier patch of `rows` across the edge
/// (`v`) for each of its columns along it (`u`), its first row the edge.
#[derive(Clone)]
struct Wall(Vec<Vec<[f64; 3]>>);

impl Wall {
    /// **The apex**: every row a segment from the origin, the edge's far end
    /// swung through `across` in the tangent plane of a cone about it. Ruled
    /// along the edge, as a polygon's wall is.
    fn pinned(across: &[[f64; 3]]) -> Self {
        let far = core::iter::once([1.0, 0.0, 0.0]).chain(across.iter().copied());
        let far: Vec<_> = far.collect();
        Self(vec![vec![[0.0; 3]; far.len()], far])
    }

    /// Three sections' wall: the far corner swung about a diagonal.
    fn three_sections() -> Self {
        Self::pinned(&[[1.0, -0.1, 0.4], [0.8, -0.3, 0.9]])
    }

    /// Quadratic along the edge and across it, collapsed at the origin: at
    /// `x` it leaves the edge, by `x`, with slope `near + (far − near)·x`.
    fn turning(near: f64, far: f64) -> Self {
        let column = |x: f64, y: f64, z: f64| vec![[x, 0.0, 0.0], [x, y, z], [x, 2.0 * y, 0.3 * x]];
        Self(vec![
            vec![[0.0; 3]; 3],
            column(0.5, 0.5, 0.5 * near),
            column(1.0, 1.0, far),
        ])
    }

    /// The wall run the other way, its apex at the edge's end.
    fn reversed(mut self) -> Self {
        self.0.reverse();
        for [x, ..] in self.0.iter_mut().flatten() {
            *x = 1.0 - *x;
        }
        self
    }

    fn chart(&self) -> NurbsSurface<f64> {
        let bezier = |n: usize| {
            let ends = |x: f64| core::iter::repeat_n(x, n);
            KnotVector::clamped(ends(0.0).chain(ends(1.0)).collect(), n - 1).unwrap()
        };
        let net: Vec<_> = self.0.iter().flatten().copied().collect();
        let points = net.iter().map(|&[x, y, z]| Point3::new(x, y, z)).collect();
        NurbsSurface::new(
            bezier(self.0.len()),
            bezier(self.0[0].len()),
            points,
            vec![1.0; net.len()],
        )
        .unwrap()
    }
}

/// `with` on the walk of the wall's edge against the plane `z = 0`.
fn walked<T: Decide + geom_core::Certifies, R>(
    wall: &Wall,
    lane: crate::NurbsLane<T>,
    with: impl FnOnce(&WedgeWalk<'_, T>) -> R,
) -> R {
    let t = T::from_f64;
    let wall = Surface::Nurbs(std::sync::Arc::new(wall.chart().fixture_at(t)));
    let floor = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(t(0.0), t(0.0), t(0.0)),
            Vec3::new(t(0.0), t(0.0), t(1.0)),
            Vec3::new(t(1.0), t(0.0), t(0.0)),
        ),
    };
    let edge = Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Embed);
    let image = crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    };
    let walk = WedgeWalk::along_edge(side(&wall), side(&floor), &edge, t(0.0), t(1.0))
        .on_rows(Some(image), None)
        .bounded_by(Some(lane));
    with(&walk)
}

fn reach<T: Decide>() -> crate::ReachBounds<'static, T> {
    crate::ReachBounds::exact(Lever::curvature_radius(T::from_f64(3.0)))
}

/// The crossing's sign the rim reads, where it reads one, and its record.
type Said = (
    Option<NonzeroSign>,
    Vec<(geom_core::Predicate, geom_core::Sign)>,
);

fn read<T: Decide + geom_core::Certifies>(wall: &Wall, lane: crate::NurbsLane<T>) -> Said {
    walked(wall, lane, |walk| {
        let bracket = geom_core::k_stats::Bracket::open();
        let got = walk.contact_read(reach(), band());
        let log = bracket.finish();
        let sign = match got {
            Some(Ok(Contact::Crossing(crossed))) => Some(crossed.sign),
            _ => None,
        };
        let record = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        (sign, record.collect())
    })
}

/// **A rim into an apex is one crease**, the apex at either end of it, a
/// crossing alike at a point, in a box and symbolically, though the whole
/// rim has no arm. Its folded faces open from the apex, so a body at rest
/// takes it. Red where every piece is levered at the arm of the whole rim.
#[test]
fn a_rim_into_an_apex_is_a_crease() {
    for wall in [Wall::three_sections(), Wall::three_sections().reversed()] {
        let whole = walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
            let cut = crate::CellResolution::Sixteenths;
            walk.contact().crossing_arm(reach(), cut, walk.span).arm
        });
        assert!(whole.is_none(), "the apex bounds no arm: {whole:?}");
        let at_point = read(&wall, crate::NurbsLane::<f64>::certified());
        assert!(at_point.0.is_some(), "{at_point:?}");
        assert_eq!(at_point.1.len(), 1, "one decision: {at_point:?}");
        assert_eq!(
            at_point,
            read(&wall, crate::NurbsLane::<Interval>::certified())
        );
        assert_eq!(
            at_point,
            read(&wall, crate::NurbsLane::<Sym<f64>>::certified())
        );
        walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
            let verdict = edge_wedge_over(walk, reach(), band());
            let WedgeVerdict::Crease { convexity, .. } = verdict else {
                panic!("{verdict:?}");
            };
            walk.opens_where_folded(convexity, reach(), band()).unwrap();
        });
    }
}

/// **A crease that turns beside its apex is none**, whichever of the two
/// signs it has there and however near the apex it turns: past the band by
/// ten times ε over the last `2e-8` of the rim, as by half a unit over half
/// of it. The wall's normal vanishes at the apex, so the piece there bounds
/// no sine from above, and its lean is conceded only where no coefficient of
/// it leans. Red where the lean is read over the normal's length anywhere
/// but at its least.
#[test]
fn a_rim_that_turns_beside_its_apex_is_no_crease() {
    let eps = band().zero();
    for near in [0.5, 1e-3, 10.0 * eps] {
        for (near, far) in [(-near, 0.5), (near, -0.5)] {
            for wall in [
                Wall::turning(near, far),
                Wall::turning(near, far).reversed(),
            ] {
                let what = format!("{near} at the apex, {far} at the other end");
                let point = read(&wall, crate::NurbsLane::<f64>::certified());
                let boxed = read(&wall, crate::NurbsLane::<Interval>::certified());
                assert_eq!((point.0, boxed.0), (None, None), "{what}");
            }
        }
    }
    for far in [0.5, -0.5] {
        let one_way = read(
            &Wall::turning(far, far),
            crate::NurbsLane::<f64>::certified(),
        );
        assert!(one_way.0.is_some(), "the same wall leaning one way: {far}");
    }
}

/// **A piece's own arm bounds the wall's radius of curvature at each of its
/// points from below**, beside an apex about which that radius goes to zero.
/// Red where the arm is read at the piece's middle with no slack to its ends.
#[test]
fn a_pieces_own_arm_is_no_longer_than_the_walls_beside_it() {
    for wall in [Wall::three_sections(), Wall::turning(0.5, 0.5)] {
        let chart = wall.chart();
        let mut read = 0;
        for depth in 1..6_u32 {
            let n = 1_u32 << depth;
            for k in 0..n {
                let at = |i: u32| f64::from(i) / f64::from(n);
                let ends = (at(k), at(k + 1));
                let arm = walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
                    let cut = crate::CellResolution::Sixteenths;
                    walk.contact().crossing_arm(reach(), cut, ends).arm
                });
                let Some(arm) = arm.and_then(|arm| arm.length().ends()) else {
                    continue;
                };
                read += 1;
                for i in 0..=16 {
                    let u = ends.0 + (ends.1 - ends.0) * f64::from(i) / 16.0;
                    let bend = crate::shape_operator::max_principal_curvature(&chart.ders(u, 0.0));
                    let least = 1.0 / bend.abs();
                    assert!(
                        arm.lo() <= least,
                        "over {ends:?}: {arm:?} past {least} at {u}"
                    );
                }
            }
        }
        assert!(read > 0, "some piece has an arm");
    }
}
