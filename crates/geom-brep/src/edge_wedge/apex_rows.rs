//! **A wall's rim that runs into an apex** ([`crate::contact`]): a side of
//! the wall collapsed to a point, about which its normal turns with the
//! approach, so no arm is bounded there and none over the whole rim. The
//! rim's class is read off the pieces clear of the point, each at its own
//! arm, and the piece at the point is asked its lean alone, with the factor
//! that vanishes there divided out of it.

#![allow(clippy::unwrap_used, clippy::panic)]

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

    /// Quadratic along the edge and across it, collapsed at the origin, the
    /// slope it leaves the edge with `near` there and `far` at the other end:
    /// at `x` it leaves by `x·(narrow + (1 − narrow)·x)`.
    fn turning(near: f64, far: f64, narrow: f64) -> Self {
        let column = |x: f64, y: f64, z: f64| vec![[x, 0.0, 0.0], [x, y, z], [x, 2.0 * x, 0.3 * x]];
        Self(vec![
            vec![[0.0; 3]; 3],
            column(0.5, 0.5 * narrow, 0.5 * narrow * near),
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

/// `with` on the walk of the wall's edge against the floor `z = 0`, a plane.
fn walked<T: Decide + geom_core::Certifies, R>(
    wall: &Wall,
    lane: crate::NurbsLane<T>,
    with: impl FnOnce(&WedgeWalk<'_, T>) -> R,
) -> R {
    walked_at([wall, &Wall(Vec::new())], T::from_f64, lane, with)
}

/// [`walked`], each coordinate `at` of the wall's height over the floor, and
/// beside another wall over the same edge where `beside` has rows.
fn walked_at<T: Decide + geom_core::Certifies, R>(
    [wall, beside]: [&Wall; 2],
    at: impl Fn(f64) -> T,
    lane: crate::NurbsLane<T>,
    with: impl FnOnce(&WedgeWalk<'_, T>) -> R,
) -> R {
    let t = T::from_f64;
    let nurbs = |wall: &Wall| {
        let chart = wall.chart();
        let still = chart.fixture_at(t);
        let control = chart.control().iter();
        let points = control.map(|p| Point3::new(t(p.x), t(p.y), at(p.z)));
        let wall = NurbsSurface::new(
            still.knot_values_u().clone(),
            still.knot_values_v().clone(),
            points.collect(),
            still.held_weights().to_vec(),
        );
        Surface::Nurbs(std::sync::Arc::new(wall.unwrap()))
    };
    let wall = nurbs(wall);
    let floor = if beside.0.is_empty() {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(t(0.0), t(0.0), t(0.0)),
                Vec3::new(t(0.0), t(0.0), t(1.0)),
                Vec3::new(t(1.0), t(0.0), t(0.0)),
            ),
        }
    } else {
        nurbs(beside)
    };
    let edge = Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    )
    .fixture_at(geom_core::lift::Embed);
    let image = || crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    };
    let walk = WedgeWalk::along_edge(side(&wall), side(&floor), &edge, t(0.0), t(1.0))
        .on_rows(Some(image()), (!beside.0.is_empty()).then(image))
        .bounded_by(Some(lane));
    with(&walk)
}

fn reach<T: Decide>() -> crate::ReachBounds<'static, T> {
    crate::ReachBounds::exact(Lever::curvature_radius(T::from_f64(3.0)))
}

/// What a rim reads, and its record.
type Said = (Class, Vec<(geom_core::Predicate, geom_core::Sign)>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Crease(NonzeroSign),
    Touch,
    Turns,
    Unread,
}

fn read<T: Decide + geom_core::Certifies>(wall: &Wall, lane: crate::NurbsLane<T>) -> Said {
    walked(wall, lane, said)
}

fn said<T: Decide>(walk: &WedgeWalk<'_, T>) -> Said {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = walk.contact_read(reach(), band());
    let log = bracket.finish();
    let class = match got {
        Some(Ok(Contact::Crossing(crossed))) => Class::Crease(crossed.sign),
        Some(Ok(Contact::Touching)) => Class::Touch,
        Some(Ok(Contact::Mixed { .. } | Contact::Crossings)) => Class::Turns,
        Some(Err(_)) | None => Class::Unread,
    };
    let record = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    (class, record.collect())
}

/// The class of `wall`'s rim, one at a point, in a box and symbolically, over
/// one record.
fn class(wall: &Wall) -> Class {
    let at_point = read(wall, crate::NurbsLane::<f64>::certified());
    let boxed = read(wall, crate::NurbsLane::<Interval>::certified());
    let symbolic = read(wall, crate::NurbsLane::<Sym<f64>>::certified());
    assert_eq!(at_point, boxed);
    assert_eq!(at_point, symbolic);
    at_point.0
}

/// **A rim into an apex is one crease**, the apex at either end of it,
/// though the whole rim has no arm, beside a plane and beside another wall
/// that runs into the same one. Its folded faces open from the apex, so a body at rest
/// takes it. Red where every piece is levered at the arm of the whole rim.
#[test]
fn a_rim_into_an_apex_is_a_crease() {
    for wall in [Wall::three_sections(), Wall::three_sections().reversed()] {
        let whole = walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
            let cut = crate::CellResolution::Sixteenths;
            walk.contact()
                .crossing_arm(reach(), &walk.contact().arm_cells(cut), walk.span)
                .arm
        });
        assert!(whole.is_none(), "the apex bounds no arm: {whole:?}");
        assert!(matches!(class(&wall), Class::Crease(_)));
        let mut below = wall.clone();
        for [_, y, z] in below.0.iter_mut().flatten() {
            (*y, *z) = (-*y, -0.7 * *z);
        }
        let both = walked_at([&wall, &below], |x| x, crate::NurbsLane::certified(), said);
        assert!(matches!(both.0, Class::Crease(_)), "two walls: {both:?}");
        let boxed = walked_at(
            [&wall, &below],
            Interval::from_f64,
            crate::NurbsLane::certified(),
            said,
        );
        assert_eq!(both, boxed, "two walls");
        walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
            let verdict = edge_wedge_over(walk, reach(), band());
            let WedgeVerdict::Crease { convexity, .. } = verdict else {
                panic!("{verdict:?}");
            };
            walk.opens_where_folded(convexity, reach(), band()).unwrap();
        });
    }
}

/// **A rim's lean at its apex is measured there**: past the band it is no
/// crease, however short the stretch, the last `2e-8` of the rim where it is
/// ten times ε at the apex (unread, since the wall's arm there is too short to
/// decide it a turn); within ε it is a crease, though the wall's normal
/// vanishes at the apex. Red where the lean is read over the normal's greatest
/// length and not its least (a wall a hundredth as wide at its apex leans past
/// the band by a coefficient within it), and where the factor that vanishes is left in both (no lean is bounded).
#[test]
fn a_rims_lean_at_its_apex_is_measured_there() {
    let eps = band().zero();
    for side in [1.0, -1.0] {
        let narrowed = |near: f64, far: f64, narrow: f64| {
            let wall = Wall::turning(side * near, side * far, narrow);
            let class = [class(&wall), class(&wall.clone().reversed())];
            assert_eq!(
                class[0], class[1],
                "{near} at the apex, {far} past it, reversed"
            );
            class[0]
        };
        let read = |near: f64, far: f64| narrowed(near, far, 1.0);
        assert_eq!(read(-0.5, 0.5), Class::Turns);
        for near in [1e-3, 1e3 * eps, 10.0 * eps] {
            for narrow in [1.0, 0.01] {
                let class = narrowed(-near, 0.5, narrow);
                assert_eq!(class, Class::Unread, "{near}, {narrow} as wide");
            }
        }
        let sign = match read(0.5, 0.5) {
            Class::Crease(sign) => sign,
            other => panic!("one way all along: {other:?}"),
        };
        for near in [0.0, 1e-17, -1e-17, 0.1 * eps, -0.1 * eps] {
            assert_eq!(read(near, 0.5), Class::Crease(sign), "{near}");
        }
        for near in [0.0, 1e-17, 0.1 * eps] {
            assert_eq!(read(-near, near), Class::Touch, "{near}");
        }
    }
}

/// **A seam whose two walls each run to a point, at opposite ends of it, and
/// lie in one plane along it touches**, as a wrapped loft's does where a flat
/// triangle meets a corner's cone: a digit of rounding in either wall's
/// direction is over a normal that vanishes at its point, and turned past the
/// band the two are a crease. Red where the factor that vanishes is left in
/// either.
#[test]
fn a_seam_between_two_points_reads_its_touch() {
    let eps = band().zero();
    let flat = Wall(vec![
        vec![[0.0; 3], [0.0, 1.0, 0.0]],
        vec![[1.0, 0.0, 0.0]; 2],
    ]);
    let cone = |tilt: f64| Wall::pinned(&[[1.0, -0.5, tilt], [0.7, -1.0, -0.5]]);
    for (tilt, touches) in [
        (0.0, true),
        (1e-17, true),
        (-1e-17, true),
        (0.01 * eps, true),
        (-0.01 * eps, true),
        (0.2, false),
        (-0.2, false),
    ] {
        let both = [&flat, &cone(tilt)];
        let at_point = walked_at(both, |x| x, crate::NurbsLane::certified(), said);
        let boxed = walked_at(
            both,
            Interval::from_f64,
            crate::NurbsLane::certified(),
            said,
        );
        assert_eq!(at_point, boxed, "{tilt}");
        match at_point.0 {
            Class::Touch => assert!(touches, "{tilt} touches"),
            Class::Crease(_) => assert!(!touches, "{tilt} is a crease"),
            other => panic!("{tilt}: {other:?}"),
        }
    }
}

/// **Two equal boxes are no one point**: a member of the box may hold the
/// corner's two control points apart, where the wall leaves the edge straight
/// down over a stretch as short as the box is wide. The box proves no crease,
/// and nothing is divided out of it. Red where a corner is one point by its
/// stored boxes alone.
#[test]
fn a_boxed_corner_is_no_apex() {
    let wide = 0.5 * band().zero();
    let at = |x: f64| {
        if x == 0.0 {
            Interval::from_bounds(-wide, wide)
        } else {
            Interval::from_f64(x)
        }
    };
    let wall = Wall::three_sections();
    let said = walked_at(
        [&wall, &Wall(Vec::new())],
        at,
        crate::NurbsLane::certified(),
        said,
    );
    assert_eq!(said.0, Class::Unread);
}

/// **A piece's own arm bounds the wall's radius of curvature at each of its
/// points from below**, beside an apex about which that radius goes to zero.
/// Red where the arm is read at the piece's middle with no slack to its ends,
/// over a piece that starts a hundredth of the edge from the apex.
#[test]
fn a_pieces_own_arm_is_no_longer_than_the_walls_beside_it() {
    let halves = (1..6_u32).flat_map(|depth| {
        let n = 1_u32 << depth;
        let at = move |i: u32| f64::from(i) / f64::from(n);
        (0..n).map(move |k| (at(k), at(k + 1)))
    });
    let stretches: Vec<_> = halves
        .chain([(0.1, 1.0), (0.01, 1.0), (0.05, 0.6)])
        .collect();
    for wall in [Wall::three_sections(), Wall::turning(0.5, 0.5, 1.0)] {
        let chart = wall.chart();
        let mut read = 0;
        for &ends in &stretches {
            let arm = walked(&wall, crate::NurbsLane::<f64>::certified(), |walk| {
                let cut = crate::CellResolution::Sixteenths;
                walk.contact()
                    .crossing_arm(reach(), &walk.contact().arm_cells(cut), ends)
                    .arm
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
        assert!(read > 0, "some piece has an arm");
    }
}
