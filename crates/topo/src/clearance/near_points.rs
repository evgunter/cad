//! **Two near points answer the search for a direction**
//! ([`super::searched_separation`]) before it is made: a "no", and never a
//! "yes".
//!
//! A pair at the depth budget that no direction parts costs the search every
//! direction it may read, and such pairs are nearly all it is asked of: cells
//! that overlap, or stand apart by less than the band clears.
//!
//! **The lemma.** Along any `n ≠ 0`, in either of its orientations,
//! [`super::support_gap`] reads at most the distance between any point that the
//! first hull's support holds and any the second's does. Say `S_a(n)` and
//! `S_b(n)` are the two supports, `p` a point with `⟨p, n⟩ ∈ S_a(n)` and `q`
//! one with `⟨q, n⟩ ∈ S_b(n)`. The gap one way is
//! `(lo S_b(n) − hi S_a(n)) / |n| ≤ ⟨q − p, n⟩ / |n| ≤ |q − p|`, and the other
//! way alike. It is taken over an enclosure of `|n|` with its low end read, so
//! that low end is no more than this, whatever length `n` has. Where a gap as
//! long as `|q − p|` is not clear, then, no gap the search can read is.
//!
//! **Which points a support holds** ([`Hull::support`]), by the hull's kind:
//!
//! - [`Hull::Chart`], a cover over a chart rectangle: every point of the
//!   carrier over **that rectangle**, which the hull carries. It is the cell's
//!   own but for a sphere's sliver at a pole, where it is less
//!   ([`super::cell_hulls`]). An edge's cover has no rectangle and takes no
//!   witness.
//! - [`Hull::Part`], a plane face's part. Its reading has two halves, which
//!   pull opposite ways:
//!   - **over its pieces it is the widest**, the hull of their readings, so
//!     **one piece is enough**: what its reading holds the part's does;
//!   - **over a piece's quadrilaterals it is the narrowest**, the meet of their
//!     ranges, so a point of one is not enough. A side is **a point in each**,
//!     `p_k`: the meet's high end is the least of theirs, so at least the least
//!     `⟨p_k, n⟩`, and its low end at most the greatest. The lemma then holds of
//!     **the greatest distance** between any of one side's points and any of
//!     the other's.
//!
//!   Where a meet is not read the reading is wider, and holds them all.
//! - A net takes none for now. Spline cells are searched in vain too, 14,000
//!   times over the fast sets of topo, mesh and sweep on the at-rest gate
//!   against 317,000 answered here, and a point of the restricted patch would
//!   do; it is not built
//!   (`work/embedwalk/some-pairs-no-direction-parts-are-still-searched-to-the-end.md`).
//! - A segment and a box take none. A segment is no cell's hull, and a box is
//!   one whose cell is capped or whose carrier refused it.

use geom_core::{Bounds as _, Interval, Point3, Real as _};

use super::part_distance::{NEAR_STEPS, settle};
use super::{Hull, Rect, centre, injective, mid_of, separation};
use crate::nearest_points::nearest_of_simplex;

/// **How many times the points are taken to and fro**, each to its side's
/// place nearest the other's. A cost, and no answer turns on it: a pair with
/// no witness is searched.
// work-bound: construction — a pair whose near points are not found by then is searched for a direction instead, to the same answer
const ROUNDS: usize = 8;

/// **Whether two near points show that no direction puts the hulls apart**
/// (the module docs): `false` says nothing.
///
/// `may_be` says whether a gap that long would part the hulls, and has to be
/// monotone in it: where it holds of one
/// gap it holds of every gap whose low end is no lower. Without that a longer
/// gap refused says nothing of a shorter.
///
/// Each side is a hull and the surface it was made of, where it is one of a
/// chart. The points are chosen in plain `f64` and are then enclosures of points the
/// supports hold, whichever were chosen. Their distance is read at its high
/// end, outward; one that does not certify is no witness.
pub(super) fn show_no_gap(
    a: (&geom::Surface<Interval>, &Hull),
    b: (&geom::Surface<Interval>, &Hull),
    may_be: impl Fn(Interval) -> bool,
) -> bool {
    let (Some(mut a), Some(mut b)) = (OneSide::of(a), OneSide::of(b)) else {
        return false;
    };
    let Some(mut toward) = b.start() else {
        return false;
    };
    for _ in 0..ROUNDS {
        let Some(p) = a.near(toward) else {
            return false;
        };
        let Some(q) = p.first().and_then(|&p| b.near(p)) else {
            return false;
        };
        let far = p
            .iter()
            .flat_map(|p| q.iter().map(move |q| separation(p, q)))
            .map(|d| d.ends().map(|d| d.hi()))
            .reduce(|x, y| Some(x?.max(y?)))
            .flatten();
        // from_f64: concrete — a distance's outer end, an exact f64 endpoint
        if far.is_some_and(|far| far.is_finite() && !may_be(Interval::from_f64(far))) {
            return true;
        }
        let Some(&next) = q.first() else {
            return false;
        };
        toward = next;
    }
    false
}

/// One side's points a support holds (the module docs).
enum OneSide<'h> {
    /// A carrier over a chart rectangle, and the place of it last taken.
    Chart(&'h geom::Surface<Interval>, Rect, (f64, f64)),
    /// A plane face's part.
    Part(&'h injective::PlanePart),
}

impl<'h> OneSide<'h> {
    /// The side's, its hull made of `surface`.
    fn of((surface, hull): (&'h geom::Surface<Interval>, &'h Hull)) -> Option<Self> {
        match *hull {
            Hull::Chart { over, .. } => {
                let over = over?;
                Some(Self::Chart(surface, over, centre(over.0, over.1)))
            }
            Hull::Part(ref pieces) => Some(Self::Part(pieces)),
            Hull::Net(_) | Hull::Segment(_) | Hull::Box(_) => None,
        }
    }

    /// A place to look toward first.
    fn start(&self) -> Option<Point3<Interval>> {
        match *self {
            Self::Chart(surface, _, (u, v)) => Some(surface.eval_at(u, v)),
            Self::Part(pieces) => pieces.first()?.first().map(|q| q[0]),
        }
    }

    /// The side's points near `toward`: one of a chart, one in each
    /// quadrilateral of a part's nearest piece.
    fn near(&mut self, toward: Point3<Interval>) -> Option<Vec<Point3<Interval>>> {
        match *self {
            Self::Chart(surface, over, ref mut at) => {
                *at = settle(surface, over, *at, &toward, NEAR_STEPS);
                Some(vec![surface.eval_at(at.0, at.1)])
            }
            Self::Part(pieces) => pieces
                .iter()
                .filter_map(|quads| in_each(quads, toward))
                .min_by(|(x, _), (y, _)| x.total_cmp(y))
                .map(|(_, points)| points),
        }
    }
}

/// A point in each of a piece's quadrilaterals: in the first, the nearest to
/// `toward`, and in each other the nearest to that; with the first's distance.
fn in_each(
    quads: &[[Point3<Interval>; 4]],
    toward: Point3<Interval>,
) -> Option<(f64, Vec<Point3<Interval>>)> {
    let (first, rest) = quads.split_first()?;
    let (off, p) = in_quadrilateral(first, toward)?;
    let mut points = vec![p];
    for quad in rest {
        points.push(in_quadrilateral(quad, p)?.1);
    }
    Some((off, points))
}

/// The point of a quadrilateral's hull nearest `toward`, with its distance
/// ([`nearest_of_simplex`], whose triangles cover the hull in whatever order the
/// corners stand). It is built corner by corner, each time a share of the way
/// from the point so far to the next, so it lies in the hull whatever the shares.
fn in_quadrilateral(
    corners: &[Point3<Interval>; 4],
    toward: Point3<Interval>,
) -> Option<(f64, Point3<Interval>)> {
    let toward = toward.map(mid_of);
    let (to, shares) = nearest_of_simplex(&corners.map(|c| c.map(mid_of) - toward), None)?;
    let mut shares = shares.into_iter();
    let (first, mut sum) = shares.next()?;
    let point = shares.fold(corners[first], |p, (k, share)| {
        sum += share;
        // from_f64: concrete — a share of a segment, in [0, 1], as the f64 it is
        p + (corners[k] - p) * Interval::from_f64((share / sum).clamp(0.0, 1.0))
    });
    let off = to.norm();
    off.is_finite().then_some((off, point))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use std::rc::Rc;

    use geom::Surface;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};

    use super::super::{
        Cell, Extent, Hull, LocalMemo, PartGap, Which, part_gap, searched_separation, support_gap,
        support_separation, window_of,
    };
    use super::show_no_gap;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Whether a gap is past the band, as the strict question reads it.
    fn past(d: Interval) -> bool {
        d.lo() >= band().escalate()
    }

    fn frame(origin: Point3<f64>) -> geom::Frame<f64> {
        geom::Frame::new(origin, Vec3::unit_z(), Vec3::unit_x())
    }

    fn plane(z: f64) -> Surface<Interval> {
        Surface::Plane {
            frame: frame(Point3::new(0.0, 0.0, z)),
        }
        .fixture_at(geom_core::lift::Embed)
    }

    fn sphere(centre: Point3<f64>, r: f64) -> Surface<Interval> {
        Surface::Sphere {
            frame: frame(centre),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
        .fixture_at(geom_core::lift::Embed)
    }

    /// A square of the plane at height `z`, by its four corners.
    fn square((x0, x1): (f64, f64), (y0, y1): (f64, f64), z: f64) -> [Point3<Interval>; 4] {
        [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            .map(|(x, y)| Point3::new(x, y, z).map(Interval::from_f64))
    }

    /// **No pair the search parts has a witness, and a pair within the band
    /// has one.** Cells of a sphere, a cylinder and a torus over the plane
    /// `z = 0`, each `t` of the band's far end off it, or past it where `t` is
    /// negative, its foot at the middle of the plane's cell, at its side or off
    /// it. Only a foot at the middle has to be found: the points move across a
    /// pair that is all but tangent slower than the rounds allow, and a pair
    /// left without a witness is searched.
    /// Red if the distance is taken from a point off its hull, or a witness is
    /// never found.
    #[test]
    fn a_pair_the_search_parts_has_no_witness() {
        let far = band().escalate();
        let (r, half) = (1.0, 1e-3);
        let floor = plane(0.0);
        let mut parted = 0;
        for t in [-1.0, -0.95, 0.0, 0.5, 0.95, 1.05, 2.0, 100.0] {
            for beside in [0.0, half, 1.5 * half] {
                let z = r + t * far;
                let tol = Tol::witness();
                let lying =
                    geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_y(), -Vec3::unit_z());
                let ring = geom::RingTorus::fixture(3.0, r, tol);
                let down = -core::f64::consts::FRAC_PI_2;
                let carriers = [
                    (
                        Surface::Cylinder {
                            frame: lying,
                            radius: geom::Radius::fixture(r, tol),
                        },
                        (0.0, 0.0),
                    ),
                    (
                        Surface::Sphere {
                            frame: lying,
                            radius: geom::Radius::fixture(r, tol),
                        },
                        (0.0, 0.0),
                    ),
                    (
                        Surface::Torus {
                            frame: frame(Point3::new(-3.0, 0.0, z)),
                            ring,
                        },
                        (0.0, down),
                    ),
                ];
                for (carrier, (u, v)) in carriers {
                    let carrier = carrier.fixture_at(geom_core::lift::Embed);
                    let a = Cell::bare(&carrier, (u - half, u + half), (v - half, v + half));
                    let b = Cell::bare(&floor, (beside - half, beside + half), (-half, half));
                    let (ha, hb) = (Hull::of(&carrier, a), Hull::of(&floor, b));
                    let shown = show_no_gap((&carrier, &ha), (&floor, &hb), past);
                    let five = support_separation((&carrier, a, &ha), (&floor, b, &hb)).unwrap();
                    let parts = past(five.1) || past(searched_separation(&ha, &hb, five, past));
                    let what = format!("{:?}, {t}, {beside}", carrier.kind());
                    assert!(!(shown && parts), "{what}: shown and parted");
                    if f64::abs(t) < 1.0 && beside == 0.0 {
                        assert!(shown, "{what}: no witness");
                    }
                    parted += usize::from(parts);
                }
            }
        }
        assert!(parted >= 12, "{parted} pairs parted");
    }

    /// **The distance is read at its high end.** Two unit squares far from the
    /// origin, where a distance is wide, and a question whose bound falls inside
    /// that distance's enclosure: a gap at its high end is clear, so nothing is
    /// shown. Red if the low end is read, or the middle's.
    #[test]
    fn the_distance_is_read_at_its_far_end() {
        let at = 1e5;
        let (low, high) = (plane(at), plane(at + 0.1));
        let whole = |s: &Surface<Interval>| Hull::over(s, ((0.0, 1.0), (0.0, 1.0))).unwrap();
        let (ha, hb) = (whole(&low), whole(&high));
        let d = super::separation(&low.eval_at(0.5, 0.5), &high.eval_at(0.5, 0.5));
        assert!(d.hi() - d.lo() > 0.0, "a wide distance: {d:?}");
        let clear = |bound: f64| move |gap: Interval| gap.lo() >= bound;
        let (a, b) = ((&low, &ha), (&high, &hb));
        assert!(!show_no_gap(a, b, clear(d.hi())), "clear at the high end");
        assert!(show_no_gap(a, b, clear(d.hi().next_up())), "the control");
    }

    /// **A part's point is one in each of its quadrilaterals, and the farthest
    /// counts.** A piece held by two squares that meet in `x ≤ 1`, beside a
    /// square from `x = 2`: the second square alone reaches past it. The part
    /// is parted along `x` by the meet, so it has no witness; the second square
    /// by itself has. Red if a point of one quadrilateral stands for the piece.
    #[test]
    fn a_parts_point_is_one_in_each_quadrilateral() {
        let y = (0.0, 1.0);
        let (near, long) = (square((0.0, 1.0), y, 0.0), square((0.0, 3.0), y, 0.0));
        let part = |quads: Vec<_>| Hull::part(Rc::new(vec![quads])).unwrap();
        let other = part(vec![square((2.0, 3.0), y, 0.0)]);
        // A part's surface is not read.
        let s = plane(0.0);
        for quads in [vec![near, long], vec![long, near]] {
            let met = part(quads);
            let gap = support_gap(&met, &other, Vec3::unit_x()).unwrap();
            assert!(gap.lo() > 0.9, "parted along x: {gap:?}");
            assert!(!show_no_gap((&s, &met), (&s, &other), past));
        }
        assert!(show_no_gap((&s, &part(vec![long])), (&s, &other), past));
    }

    /// **Every piece of a part is looked at.** A part of two pieces, only the
    /// second over the other side's square. Red if one piece stands for the
    /// part.
    #[test]
    fn a_parts_nearest_piece_is_found() {
        let y = (0.0, 1.0);
        let far = vec![square((0.0, 1.0), y, 0.0)];
        let near = vec![square((5.0, 6.0), y, 0.0)];
        let other = Hull::part(Rc::new(vec![vec![square((5.5, 7.0), y, 0.0)]])).unwrap();
        let s = plane(0.0);
        for pieces in [vec![far.clone(), near.clone()], vec![near, far]] {
            let part = Hull::part(Rc::new(pieces)).unwrap();
            assert!(show_no_gap((&s, &part), (&s, &other), past));
            assert!(show_no_gap((&s, &other), (&s, &part), past));
        }
    }

    /// **A chart's point is over the rectangle its hull was made of.** A
    /// sphere's sliver at its north pole, against a plane through its equator:
    /// the sliver stands a radius off it, though the sphere's own cell down to
    /// the equator meets it. Red if the point is taken from a wider rectangle.
    #[test]
    fn a_chart_point_is_over_the_hulls_own_rectangle() {
        let (ball, floor) = (sphere(Point3::origin(), 1.0), plane(0.0));
        let pole = core::f64::consts::FRAC_PI_2;
        let under = Hull::over(&floor, ((-2.0, 2.0), (-2.0, 2.0))).unwrap();
        let over = |v0: f64| Hull::over(&ball, ((0.0, 0.1), (v0, pole))).unwrap();
        let sliver = over(pole - 1e-6);
        assert!(!show_no_gap((&ball, &sliver), (&floor, &under), past));
        assert!(show_no_gap((&ball, &over(0.0)), (&floor, &under), past));
    }

    /// **A part's low end is the search's own, parted or not**
    /// ([`part_gap`]): it hands on the number, so nothing may end its search
    /// early. A straight piece in the plane of a brick's face, two bands off its
    /// edge beside a small cell of it: neither the face's normal nor the line
    /// between the middles reads a gap, no direction reads one past the band,
    /// and the search still reads most of the two bands. Red if `part_gap` ends
    /// with the better of its first two directions. (A witness could not end it
    /// today: the piece is a segment or a box, which take none. This is what
    /// would go wrong if they did.)
    #[test]
    fn an_unparted_parts_low_end_is_the_searchs() {
        let tol = Tol::witness();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let (face, _) = body.faces().next().unwrap();
        let w = window_of(&body, face, Which::First, None).unwrap();
        let Surface::Plane { frame } = &w.surface else {
            unreachable!("a brick's face")
        };
        // The brick's faces are its extents, so its farthest corner along the
        // face's `u` is on the face's edge there.
        let edge = body
            .vertices()
            .map(|(k, v)| body.point_of(k, v).map(Interval::from_f64))
            .map(|p| (p - frame.origin()).dot(frame.u_ref()))
            .map(|u| u.hi())
            .fold(f64::NEG_INFINITY, f64::max);
        let eps = tol.eps();
        let (side, off) = (5e3 * eps, 2.0 * eps);
        let mid = 0.5 * (w.v.0 + w.v.1);
        let cell = Cell::bare(
            &w.surface,
            (edge - side, edge),
            (mid - 0.5 * side, mid + 0.5 * side),
        );
        let piece = Extent::Straight(
            [mid - 1.2 * side, mid + 0.6 * side].map(|v| w.surface.eval_at(edge + off, v)),
        );
        let read = part_gap(
            &mut LocalMemo::default(),
            (false, 0),
            &w,
            cell,
            piece,
            band(),
        );
        let PartGap::Low(low) = read else {
            unreachable!("a part is read")
        };
        assert!(
            low > 0.5 * off && low <= off * (1.0 + 1e-6),
            "{low:e} of {off:e}"
        );
    }

    /// Every kind of carrier with a cover, off the axes, each with a chart
    /// rectangle a fraction of it wide.
    fn carriers() -> Vec<(Surface<f64>, super::Rect)> {
        let tol = Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(0.2, -0.1, 0.3),
            Vec3::new(0.0, 0.6, 0.8),
            Vec3::unit_x(),
        );
        let radius = geom::Radius::fixture(0.7, tol);
        let cone = geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture_half_angle(30f64.to_radians()),
        );
        let ring = geom::RingTorus::fixture(1.6, 0.8, tol);
        let sheet = geom::SpindleSheet::fixture(3.0, 5.0, tol);
        let radii = geom::SpheroidRadii::fixture(1.3, 0.5, tol);
        let section = geom::SectionAxes::fixture(1.3, 0.5, tol);
        let angles = ((0.3, 0.9), (0.4, 0.8));
        vec![
            (Surface::Plane { frame }, ((-0.2, 0.5), (0.1, 0.4))),
            (Surface::Cylinder { frame, radius }, angles),
            (Surface::EllipticCylinder { frame, section }, angles),
            (Surface::Cone(cone), ((0.3, 0.9), (-0.5, 1.0))),
            (Surface::Sphere { frame, radius }, angles),
            (Surface::Spheroid { frame, radii }, angles),
            (Surface::Torus { frame, ring }, angles),
            (Surface::Spindle { frame, sheet }, angles),
        ]
    }

    /// Directions all round, of several lengths.
    fn directions() -> impl Iterator<Item = Vec3<f64>> {
        (0..200_u32).map(|k| {
            let (k, turn) = (f64::from(k), 2.399_963);
            let z = 1.0 - (2.0 * k + 1.0) / 200.0;
            let r = (1.0 - z * z).sqrt();
            Vec3::new(r * (turn * k).cos(), r * (turn * k).sin(), z) * (0.1 + 0.03 * k)
        })
    }

    /// **The points a witness is made of are ones the hulls' supports hold**,
    /// which is all the lemma asks: for a hull of each kind that takes one, the
    /// point nearest each of a ring of places about it, along 200 directions. A
    /// carrier's is one point; a part's, per piece, has its least reading under
    /// the support's high end and its greatest over the low one. Read on
    /// carriers stated by points, and by boxes `1e-6` wide, whose support holds
    /// the middle carrier's own point there. Red if a support is
    /// made tighter than its points, or a point is taken off its rectangle.
    #[test]
    fn a_witness_point_is_one_the_support_holds() {
        let held = |what: &str,
                    hull: &Hull,
                    points: &[Point3<Interval>],
                    member: Option<Point3<Interval>>| {
            for n in directions() {
                let n = n.map(Interval::from_f64);
                let support = hull.support(n);
                let at = |p: &Point3<Interval>| p.x * n.x + p.y * n.y + p.z * n.z;
                let least = points
                    .iter()
                    .map(|p| at(p).lo())
                    .fold(f64::INFINITY, f64::min);
                let most = points
                    .iter()
                    .map(|p| at(p).hi())
                    .fold(f64::NEG_INFINITY, f64::max);
                // Each reading rounds by itself.
                let slack = 1e-13;
                assert!(
                    support.lo() <= most + slack && least <= support.hi() + slack,
                    "{what} along {n:?}: {support:?} and {least}..{most}"
                );
                if let Some(member) = member {
                    let p = at(&member);
                    assert!(
                        support.lo() <= p.lo() + slack && p.hi() <= support.hi() + slack,
                        "{what} along {n:?}: {support:?} holds {p:?}"
                    );
                }
            }
        };
        let about = |p: Point3<Interval>| {
            let far = Vec3::new(0.7, -0.4, 0.5).map(Interval::from_f64);
            [p, p + far, p - far]
        };
        for (carrier, over) in carriers() {
            let point = carrier.fixture_at(geom_core::lift::Embed);
            let wide = carrier.fixture_at(geom_core::lift::Stated(|x: f64| {
                Interval::from_bounds(x - 5e-7, x + 5e-7)
            }));
            for (width, s) in [("points", &point), ("boxes", &wide)] {
                let hull = Hull::over(s, over).unwrap();
                let mut side = super::OneSide::of((s, &hull)).unwrap();
                for toward in about(side.start().unwrap()) {
                    let points = side.near(toward).unwrap();
                    let super::OneSide::Chart(_, _, (u, v)) = side else {
                        unreachable!("a carrier's side")
                    };
                    let what = format!("{:?}, {width}", carrier.kind());
                    held(&what, &hull, &points, Some(point.eval_at(u, v)));
                }
            }
        }
        let y = (0.0, 1.0);
        let quads = vec![square((0.0, 1.0), y, 0.0), square((0.2, 3.0), y, 0.0)];
        let pieces = vec![quads, vec![square((4.0, 5.0), y, 0.0)]];
        let hull = Hull::part(Rc::new(pieces)).unwrap();
        let s = plane(0.0);
        let mut side = super::OneSide::of((&s, &hull)).unwrap();
        for toward in [(-3.0, 0.5, 1.0), (0.6, 0.5, 0.0), (9.0, -2.0, 0.3)] {
            let toward = Point3::new(toward.0, toward.1, toward.2).map(Interval::from_f64);
            held("a part", &hull, &side.near(toward).unwrap(), None);
        }
    }
}
