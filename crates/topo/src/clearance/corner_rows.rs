//! **Rows on the direction taken from two hulls' corners** ([`corner_gap`]):
//! what it parts, what it must leave, and that a question on a body ends in few
//! splits by it.

use std::rc::Rc;

use geom::Surface;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Bounds as _, Interval, Point3, Real as _, Tol, Vec3};

use super::{
    Ask, Budgets, Cell, Embedding, Hull, apart_by_support, corner_gap, embedded,
    searched_separation, support_separation,
};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, FaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The embedding question's own ask: a separation above zero.
fn strict() -> Ask {
    Ask::Below {
        bound: Interval::zero(),
        strict: true,
    }
}

/// Two axes in a plane that is no coordinate plane, or in `z = 0`.
fn axes(turned: bool) -> [Vec3<f64>; 2] {
    if !turned {
        return [Vec3::unit_x(), Vec3::unit_y()];
    }
    let n = Vec3::new(0.3, -0.5, 0.8).normalize();
    let along = n.cross(Vec3::new(0.7, 0.2, 0.1)).normalize();
    [along, n.cross(along)]
}

/// The part of a plane face held by one quadrilateral, `[s, t]` its corners
/// along `axes`, each coordinate widened by `wide`.
fn part(axes: [Vec3<f64>; 2], corners: [[f64; 2]; 4], wide: f64) -> Hull {
    let at = |[s, t]: [f64; 2]| {
        let p = Point3::new(0.4, -0.2, 0.1) + axes[0] * s + axes[1] * t;
        p.map(|x| Interval::from_bounds(x - wide, x + wide))
    };
    Hull::part(Rc::new(vec![vec![corners.map(at)]])).unwrap()
}

/// A slab `long` by `thick` whose near side is the line `t = off`, from `s =
/// from` on, on the side of `t` that `thick` names.
fn slab(from: f64, long: f64, off: f64, thick: f64) -> [[f64; 2]; 4] {
    let (near, far) = (off, off + thick);
    [
        [from, near],
        [from + long, near],
        [from + 1.2 * long, far],
        [from + 0.2 * long, far],
    ]
}

/// The plane of `axes`, and a cell of it about both sides of a pair: what the
/// other directions are chosen by.
fn seat(axes: [Vec3<f64>; 2], long: f64) -> (Surface<Interval>, [Cell; 2]) {
    let frame = geom::Frame::new(Point3::new(0.4, -0.2, 0.1), axes[0].cross(axes[1]), axes[0]);
    let s = Surface::Plane { frame }.fixture_at(geom_core::lift::Embed);
    let cells = [
        Cell::bare(&s, (0.0, 1.2 * long), (0.0, 0.01 * long)),
        Cell::bare(&s, (0.5 * long, 1.7 * long), (-0.01 * long, 0.0)),
    ];
    (s, cells)
}

/// How a pair of parts reads: by its corners' direction, by the search, and by
/// the walk's own reading at the depth budget and before it.
struct Read {
    corners: Option<Interval>,
    searched: Interval,
    at_budget: bool,
    before: bool,
}

fn read(axes: [Vec3<f64>; 2], long: f64, a: [[f64; 2]; 4], b: [[f64; 2]; 4], wide: f64) -> Read {
    let (s, [ca, cb]) = seat(axes, long);
    let (ha, hb) = (part(axes, a, wide), part(axes, b, wide));
    let five = support_separation((&s, ca, &ha), (&s, cb, &hb)).unwrap();
    let clear = |gap: Interval| gap.lo() >= band().escalate();
    let walk = |search| {
        let ask = strict();
        apart_by_support((&s, ca, &ha), (&s, cb, &hb), ask, band(), search)
    };
    Read {
        corners: corner_gap((&s, &ha), (&s, &hb)),
        searched: searched_separation(&ha, &hb, five, clear),
        at_budget: walk(true),
        before: walk(false),
    }
}

/// The length at which a gap `g` is too narrow for the search's last step.
fn too_long(g: f64) -> f64 {
    g / 2e-6
}

/// **Two long pieces beside each other in one plane are parted along the
/// direction between their nearest corners**, five of the band's far ends
/// apart, on the axes and off them, with point corners and with corners a
/// hundredth of the gap wide. The gap read is no more than the one there is. Off
/// the axes the search misses it, and before the depth budget it is not asked
/// for. Red if the
/// corners are not read, or are read at every depth.
#[test]
fn two_long_pieces_side_by_side_are_parted_by_their_corners() {
    let g = 5.0 * band().escalate();
    let long = too_long(g);
    for turned in [false, true] {
        for wide in [0.0, 1e-2 * g] {
            let a = slab(0.0, long, 0.5 * g, 0.01 * long);
            let b = slab(0.5 * long, long, -0.5 * g, -0.01 * long);
            let r = read(axes(turned), long, a, b, wide);
            let what = format!("turned {turned}, {wide:e} wide");
            let gap = r.corners.expect("a direction");
            assert!(
                gap.lo() > 0.9 * g && gap.lo() <= g * (1.0 + 1e-6),
                "{what}: {gap:?}"
            );
            assert!(r.at_budget && !r.before, "{what}: at the budget alone");
            // On the axes a step of the search lies along the gap itself.
            assert_eq!(
                r.searched.lo() < band().escalate(),
                turned,
                "{what}: searched"
            );
            assert!(r.at_budget && !r.before, "{what}: at the budget alone");
        }
    }
}

/// **What the corners must leave unparted**: two pieces that cross, by a tenth
/// of their length or by five of the band's far ends; two half the band's far end
/// apart; and two five apart whose corners are wider than that. Red if a gap is
/// taken off the corners and not off the hulls' supports.
#[test]
fn a_pair_that_crosses_or_stands_in_the_band_is_not_parted_by_its_corners() {
    let far = band().escalate();
    let long = too_long(5.0 * far);
    let across = [
        [0.5 * long, -0.1 * long],
        [0.6 * long, -0.1 * long],
        [0.6 * long, 0.1 * long],
        [0.5 * long, 0.1 * long],
    ];
    let beside = |g: f64| slab(0.5 * long, long, -g, -0.01 * long);
    for turned in [false, true] {
        for (what, b, wide) in [
            ("across", across, 0.0),
            ("over by a little", beside(-5.0 * far), 0.0),
            ("in the band", beside(0.5 * far), 0.0),
            ("wide corners", beside(5.0 * far), 10.0 * far),
        ] {
            let r = read(
                axes(turned),
                long,
                slab(0.0, long, 0.0, 0.01 * long),
                b,
                wide,
            );
            assert!(!r.at_budget, "{what}, turned {turned}: {:?}", r.corners);
        }
    }
}

/// **Two hulls whose nearest corners are one point give no direction**, and the
/// pair goes on to the search. Two pieces that share a corner are not parted. And
/// a piece held by two squares, the first of which reaches the other side while
/// their meet stands clear of it, is still parted. Red if no direction is read as
/// one of no length, or ends the reading.
#[test]
fn corners_that_meet_give_no_direction_and_the_search_goes_on() {
    let axes = axes(true);
    let (s, [ca, cb]) = seat(axes, 1.0);
    let square = |x0: f64, x1: f64| [[x0, 0.0], [x1, 0.0], [x1, 1.0], [x0, 1.0]];
    let walk = |ha: &Hull, hb: &Hull| {
        let ask = strict();
        apart_by_support((&s, ca, ha), (&s, cb, hb), ask, band(), true)
    };
    let quad = |c| match part(axes, c, 0.0) {
        Hull::Part(p) => p[0][0],
        _ => unreachable!("a part"),
    };
    let other = part(axes, square(2.0, 3.0), 0.0);
    let touching = part(axes, square(1.0, 2.0), 0.0);
    assert!(corner_gap((&s, &touching), (&s, &other)).is_none());
    assert!(!walk(&touching, &other));

    let quads = vec![quad(square(0.0, 2.0)), quad(square(0.0, 1.0))];
    let met = Hull::part(Rc::new(vec![quads])).unwrap();
    assert!(corner_gap((&s, &met), (&s, &other)).is_none());
    assert!(walk(&met, &other));
}

/// The two flat tops of a pair of prisms whose long sides run `g` apart, half a
/// length past each other, in the pose of `axes`; each top's own chart runs
/// oblique to those sides.
fn tops<T>(g: f64, turned: bool, at: impl Fn(f64) -> T) -> (Body<T>, Vec<FaceKey>)
where
    T: geom_core::Decide + crate::props::AtRestPolicy,
{
    let [s, t] = axes(turned);
    let up = s.cross(t);
    let place = |x: f64, y: f64, z: f64| (Point3::origin() + s * x + t * y + up * z).map(&at);
    let mut body = Body::<T>::new();
    let h = 0.5 * g;
    let faces = [
        [(0.6, 0.4), (0.0, h), (1.0, h)],
        [(0.9, -0.4), (1.5, -h), (0.5, -h)],
    ]
    .map(|profile| {
        let tol = Tol::witness();
        let ops = prism_ops(
            &mut body,
            &profile,
            (0.0, 0.3),
            place,
            FaceGeometry::Certified,
            tol,
        );
        ops.bottom.face
    });
    describe_as_intersections(&mut body, Tol::witness());
    (body, faces.to_vec())
}

fn ask<T>(body: &Body<T>, faces: Vec<FaceKey>) -> (Embedding, usize)
where
    T: geom_core::Certifies
        + geom_core::CertifiedBounds
        + crate::props::AtRestPolicy
        + geom_brep::ScalarLanes,
{
    let of = crate::geometric(body, Tol::witness()).unwrap_or_else(|e| panic!("tier 3: {e:?}"));
    let budgets = Budgets {
        max_cell_depth: 8,
        max_cell_pairs: 4_096,
    };
    let report = embedded(&of, faces, band(), budgets);
    (report.verdict, report.receipt.splits)
}

/// **Two coplanar faces whose metre-long sides run close by are embedded in few
/// splits**, at `f64`, at `Interval`, and on a body whose every coordinate is a
/// box a hundredth of ε wide, on the axes and off them, asked at a depth budget
/// of 8. Red if the corners are not read: off the axes the pair is then refused
/// there.
#[test]
fn two_coplanar_faces_beside_each_other_are_embedded_in_few_splits() {
    // Nearer than this over a metre, a direction between two points is lost to
    // their rounding ([`corner_gap`]).
    let g = (5.0 * band().escalate()).max(5e-8);
    let wide = 1e-2 * Tol::witness().eps();
    for turned in [false, true] {
        let (plain, faces) = tops::<f64>(g, turned, |x| x);
        let (points, same) = tops::<Interval>(g, turned, Interval::from_f64);
        let (boxed, too) =
            tops::<Interval>(g, turned, |x| Interval::from_bounds(x - wide, x + wide));
        for (what, (verdict, splits)) in [
            ("f64", ask(&plain, faces)),
            ("Interval", ask(&points, same)),
            ("boxed", ask(&boxed, too)),
        ] {
            assert_eq!(verdict, Embedding::Embedded, "{what}, turned {turned}");
            assert!(splits <= 100, "{what}, turned {turned}: {splits} splits");
        }
    }
}
