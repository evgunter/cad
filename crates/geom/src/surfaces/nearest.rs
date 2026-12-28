//! **Whether a surface comes nearer to a point than a place already
//! found on it** ([`NurbsSurface::nearest_from`]): the reading by which
//! [`NurbsSurface::project`]'s foot is the nearest, to a share of its
//! distance.
//!
//! A branch and bound over the chart. A piece of the surface lies in the hull
//! of its control points, so along any direction `n` it is no nearer to the
//! point than the least of `n·(q − p)` over them. Any direction gives a
//! bound that holds, and three are read: the way to the piece's middle, which
//! tells a piece that stands to one side; the way to the foot found, which
//! tells what lies behind a corner or a tip; and the piece's own normal,
//! which tells one that lies flat under the point, and owes nothing to where
//! the foot was rounded to. A piece that one of them reads no nearer than
//! [`NEARER_SHARE`] of the distance found is dropped, and any other is cut
//! across the way it runs farther in space. Where a corner of one is nearer
//! than that share, Newton is run from there and what is found kept, so the
//! distance asked for only falls.
//!
//! With every piece dropped, no point of the surface is nearer than that
//! share of the distance, less [`RESOLVED`] of the coordinates; of a point
//! held as a box, no point of the surface is nearer than that to any point
//! of the box, the distance being the middle of what it reads. A piece's
//! bound is read downward on enclosures, so it holds whatever it rounds; the
//! distance found is an `f64` some rounding steps out, far inside
//! [`RESOLVED`]. A foot within [`RESOLVED`] of the point asks for a place
//! nearer than zero, which no distance is, so the whole net is dropped in one
//! piece: a point on the surface has its foot at itself to that, and no
//! better is said.
//!
//! What it costs: a flat surface is dropped whole, and a curved one in pieces
//! about as large as the geometric mean of the distance and the radius of
//! curvature. Where the point is about as far from much of the surface, or
//! held as a box that is wide beside its distance, they are smaller.
//!
//! Which pieces are cut and where Newton starts is `f64` structure (C6). What
//! is dropped is decided on enclosures.

use geom_core::interval::{dot, norm_sq};
use geom_core::{Bounds, CertifiedBounds, Ends, Interval, Point3, Real, SpanLocate};

use crate::projection_policy::{mid, mutant};
use crate::surfaces::inversion::{Hom, knot_cells, restricted};
use crate::surfaces::{NurbsSurface, SurfaceProjectionRun};

/// The share of its distance to which a foot is the nearest (module docs,
/// D9): a point about as far from much of the surface, as on a sphere's
/// centre, is read in pieces whose number goes as the inverse of what is
/// left of one.
const NEARER_SHARE: f64 = 0.99;

/// What a distance is read to: this share of the largest coordinate of the
/// point and the net (D9), some rounding steps of it. A foot may be farther
/// than the nearest by that much more.
const RESOLVED: f64 = 1.0 / (1u64 << 46) as f64;

/// The most pieces read (D9), past which the nearest run reached is
/// answered, not shown to be the nearest.
// work-bound: construction — the nearest run reached is the answer
pub(super) const NEAREST_MAX_PIECES: usize = 1 << 16;

/// What is still to be read: a block of knot cells (index ranges into each
/// direction's), or part of one cell, its Bernstein net from the point (`u`
/// by rows) and its chart rectangle.
enum Piece {
    Block(core::ops::Range<usize>, core::ops::Range<usize>),
    Part(Vec<Hom>, [(f64, f64); 2]),
}

/// The Bernstein nets of the two halves of a piece, cut across `u` (`0`) or
/// `v` (`1`), by de Casteljau's averages in enclosures.
fn halved(net: &[Hom], degrees: [usize; 2], across: usize) -> [Vec<Hom>; 2] {
    let columns = degrees[1] + 1;
    let (lines, step) = if across == 0 {
        ((0..columns).collect::<Vec<_>>(), columns)
    } else {
        ((0..=degrees[0]).map(|k| k * columns).collect(), 1)
    };
    let half = Interval::from_bounds(0.5, 0.5);
    let (mut low, mut high) = (net.to_vec(), net.to_vec());
    let degree = degrees[across];
    for line in lines {
        // `high` holds the averages in place: its first is the low half's
        // next point, and what is left at the end is the high half.
        for round in 0..=degree {
            low[line + round * step] = high[line];
            for i in 0..degree - round {
                let (a, b) = (high[line + i * step], high[line + (i + 1) * step]);
                high[line + i * step] = core::array::from_fn(|c| (a[c] + b[c]) * half);
            }
        }
    }
    [low, high]
}

/// Whether the hull of `points`, a net of `columns` to a row, stands `wanted`
/// or more from the origin (module docs), as everything stands no distance
/// from it, along one of the three ways: `square` is the way to the foot
/// found. A way that is no direction says
/// nothing. `None` where a point is no number.
fn apart(points: &[[Interval; 3]], columns: usize, square: [f64; 3], wanted: f64) -> Option<bool> {
    let middles: Vec<[f64; 3]> = (points.iter())
        .map(|q| q.map(|x| x.middle().unwrap_or(f64::NAN)))
        .collect();
    let middle = (middles.iter()).fold([0.0; 3], |s, q| core::array::from_fn(|c| s[c] + q[c]));
    if !middle.iter().all(|s| s.is_finite()) {
        return None;
    }
    if wanted <= 0.0 {
        return Some(true);
    }
    let last = middles.len() - 1;
    let diagonal = |a: usize, b: usize| -> [f64; 3] {
        core::array::from_fn(|c| middles[b][c] - middles[a][c])
    };
    let (d, e) = (diagonal(0, last), diagonal(columns - 1, last + 1 - columns));
    let normal: [f64; 3] =
        core::array::from_fn(|c| d[(c + 1) % 3] * e[(c + 2) % 3] - d[(c + 2) % 3] * e[(c + 1) % 3]);
    let toward: f64 = normal.iter().zip(&middle).map(|(n, m)| n * m).sum();
    let normal = normal.map(|n| if toward < 0.0 { -n } else { n });
    for way in [middle, square, normal] {
        let way = way.map(|s| Interval::from_bounds(s, s));
        let reached = points
            .iter()
            .map(|q| dot(&way, q).ends().map(Ends::lo))
            .try_fold(f64::INFINITY, |least, at| Some(least.min(at?)))?;
        let bound = Interval::from_bounds(reached, reached) / norm_sq(&way).sqrt();
        if bound.ends().is_some_and(|ends| ends.lo() >= wanted) {
            return Some(true);
        }
    }
    Some(false)
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// **`run`, or a nearer run where the surface has one**, and whether the
    /// one returned was proved the nearest to [`NEARER_SHARE`]
    /// ([`SurfaceProjectionRun::nearest`]; module docs), reading `most`
    /// pieces at most. Returned with the count of pieces read.
    pub(super) fn nearest_from(
        &self,
        p: Point3<T>,
        mut run: SurfaceProjectionRun<T>,
        most: usize,
    ) -> (SurfaceProjectionRun<T>, usize) {
        let mut read = 0usize;
        let Some(mut off) = run.best.map(|b| mid(b.distance)) else {
            return (run, read);
        };
        let lift = |x: T| Interval::from_certified(x);
        let way = |run: &SurfaceProjectionRun<T>| {
            run.best.map_or([0.0; 3], |b| {
                [b.foot.x - p.x, b.foot.y - p.y, b.foot.z - p.z].map(mid)
            })
        };
        let from = [lift(p.x), lift(p.y), lift(p.z)];
        // The net from the point.
        let points: Vec<[Interval; 3]> = (self.control().iter())
            .map(|q| {
                [
                    lift(q.x) - from[0],
                    lift(q.y) - from[1],
                    lift(q.z) - from[2],
                ]
            })
            .collect();
        let lifted: Vec<Hom> = (points.iter().zip(self.held_weights()))
            .map(|(q, w)| {
                let w = lift(*w);
                [q[0] * w, q[1] * w, q[2] * w, w]
            })
            .collect();
        let largest = |q: &Point3<T>| mid(q.x).abs().max(mid(q.y).abs()).max(mid(q.z).abs());
        let size = (self.control().iter().map(largest)).fold(largest(&p), f64::max);
        let wanted = |off: f64| off * NEARER_SHARE - RESOLVED * size;
        let degrees = [self.knot_values_u().degree(), self.knot_values_v().degree()];
        let (_, nv) = self.control_counts();
        let cells = [
            knot_cells(self.knot_values_u()),
            knot_cells(self.knot_values_v()),
        ];
        let mut stack = vec![Piece::Block(0..cells[0].len(), 0..cells[1].len())];
        let search = geom_core::work::Search::open();
        while let Some(piece) = stack.pop() {
            search.round();
            read += 1;
            let square = way(&run);
            if read > most {
                return (run, read);
            }
            match piece {
                Piece::Block(iu, iv) => {
                    let rows = cells[0][iu.start].span - degrees[0]..=cells[0][iu.end - 1].span;
                    let columns = cells[1][iv.start].span - degrees[1]..=cells[1][iv.end - 1].span;
                    let hull: Vec<_> = rows
                        .flat_map(|i| columns.clone().map(move |j| i * nv + j))
                        .map(|at| points[at])
                        .collect();
                    let across =
                        cells[1][iv.end - 1].span - cells[1][iv.start].span + degrees[1] + 1;
                    let Some(apart) = apart(&hull, across, square, wanted(off)) else {
                        return (run, read);
                    };
                    if apart {
                        continue;
                    }
                    if iu.len() == 1 && iv.len() == 1 {
                        let (cu, cv) = (cells[0][iu.start], cells[1][iv.start]);
                        let at = [(cu.a, cu.b), (cv.a, cv.b)];
                        let Some(net) = self
                            .window(cu.span, cv.span)
                            .and_then(|win| restricted(win, &lifted, at[0], at[1]))
                        else {
                            return (run, read);
                        };
                        stack.push(Piece::Part(net.concat(), at));
                    } else if iu.len() >= iv.len() {
                        let half = iu.start + iu.len() / 2;
                        stack.push(Piece::Block(half..iu.end, iv.clone()));
                        stack.push(Piece::Block(iu.start..half, iv));
                    } else {
                        let half = iv.start + iv.len() / 2;
                        stack.push(Piece::Block(iu.clone(), half..iv.end));
                        stack.push(Piece::Block(iu, iv.start..half));
                    }
                }
                Piece::Part(net, at) => {
                    let hull: Vec<[Interval; 3]> = (net.iter())
                        .map(|h| [h[0] / h[3], h[1] / h[3], h[2] / h[3]])
                        .collect();
                    let Some(apart) = apart(&hull, degrees[1] + 1, square, wanted(off)) else {
                        return (run, read);
                    };
                    if apart {
                        continue;
                    }
                    let place = |k: usize, l: usize| {
                        hull[k * (degrees[1] + 1) + l].map(|x| x.middle().unwrap_or(f64::NAN))
                    };
                    for (k, u) in [(0, at[0].0), (degrees[0], at[0].1)] {
                        for (l, v) in [(0, at[1].0), (degrees[1], at[1].1)] {
                            let far = place(k, l).map(|x| x.powi(2)).iter().sum::<f64>().sqrt();
                            if far < wanted(off) && !mutant("nearer-unread") {
                                let there = self.run_from(p, (u, v));
                                if let Some(b) = there.best.filter(|b| mid(b.distance) < off) {
                                    (off, run) = (mid(b.distance), there);
                                }
                            }
                        }
                    }
                    // How far the piece runs each way: its longest control
                    // polygon, no shorter than any of its iso-curves.
                    let step = |a: [f64; 3], b: [f64; 3]| {
                        (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt()
                    };
                    let along_u = |l| (0..degrees[0]).map(move |k| ((k, l), (k + 1, l)));
                    let along_v = |k| (0..degrees[1]).map(move |l| ((k, l), (k, l + 1)));
                    let length =
                        |legs: &mut dyn Iterator<Item = ((usize, usize), (usize, usize))>| {
                            legs.map(|(a, b)| step(place(a.0, a.1), place(b.0, b.1)))
                                .sum::<f64>()
                        };
                    let runs = [
                        (0..=degrees[1])
                            .map(|l| length(&mut along_u(l)))
                            .fold(0.0, f64::max),
                        (0..=degrees[0])
                            .map(|k| length(&mut along_v(k)))
                            .fold(0.0, f64::max),
                    ];
                    let half = at.map(|(a, b)| crate::mid_param(a, b));
                    let cuts = |k: usize| at[k].0 < half[k] && half[k] < at[k].1;
                    let across = match (cuts(0), cuts(1)) {
                        (true, true) => usize::from(runs[1] > runs[0]),
                        (true, false) => 0,
                        (false, true) => 1,
                        // The chart tells nothing finer apart.
                        (false, false) => return (run, read),
                    };
                    let [low, high] = halved(&net, degrees, across);
                    for (net, part) in [
                        (high, (half[across], at[across].1)),
                        (low, (at[across].0, half[across])),
                    ] {
                        let mut at = at;
                        at[across] = part;
                        stack.push(Piece::Part(net, at));
                    }
                }
            }
        }
        run.nearest = true;
        (run, read)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::KnotVector;
    use geom_core::scalar_map::Included as _;

    /// `n` quarters of a circle, or a straight leg.
    fn knots(quarters: usize) -> KnotVector {
        if quarters == 0 {
            return KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        }
        let n = f64::from(u8::try_from(quarters).unwrap());
        let inner = (1..quarters).flat_map(|k| [f64::from(u8::try_from(k).unwrap()) / n; 2]);
        let all = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
        KnotVector::clamped(all, 2).unwrap()
    }

    /// The `(r, z)` profile turned round the `z` axis, its corners between
    /// quarters weighted as a circle's.
    fn turned(profile: &[(f64, f64)], quarters: usize) -> NurbsSurface<f64> {
        let at = |i: usize| {
            let (y, x) = f64::sin_cos(core::f64::consts::FRAC_PI_4 * i as f64);
            let r = if i % 2 == 1 { 2f64.sqrt() } else { 1.0 };
            ((r * x).round(), (r * y).round())
        };
        let weight = |i: usize| if i % 2 == 1 { 0.5f64.sqrt() } else { 1.0 };
        let up = |j: usize| if quarters == 0 { 1.0 } else { weight(j) };
        let round = |i: usize| profile.iter().map(move |&(r, z)| (at(i), r, z));
        NurbsSurface::new(
            knots(4),
            knots(quarters),
            (0..9)
                .flat_map(round)
                .map(|((x, y), r, z)| Point3::new(r * x, r * y, z))
                .collect(),
            (0..9)
                .flat_map(|i| (0..profile.len()).map(move |j| weight(i) * up(j)))
                .collect(),
        )
        .unwrap()
    }

    /// The unit sphere, both its poles collapsed sides.
    fn sphere() -> NurbsSurface<f64> {
        turned(
            &[(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            2,
        )
    }

    /// The cone `r + z = 1`, `0 ≤ z ≤ 1`, its apex a collapsed side.
    fn cone() -> NurbsSurface<f64> {
        turned(&[(1.0, 0.0), (0.0, 1.0)], 0)
    }

    /// The projection of `p`, by the pieces it reads, twice the most a pose
    /// here needs at most.
    fn read(wall: &NurbsSurface<f64>, p: Point3<f64>) -> (SurfaceProjectionRun<f64>, usize) {
        let first = wall.project_across(p, wall.project_seed(p), [true; 2]).0;
        wall.nearest_from(p, first, 2000)
    }

    /// That `p`'s foot is read for the nearest and stands at `least`, to a
    /// hundredth.
    fn nearest(wall: &NurbsSurface<f64>, p: Point3<f64>, least: f64) -> usize {
        let (run, pieces) = read(wall, p);
        let off = run.best.unwrap().distance;
        assert!(run.nearest, "{p:?}: not read for the nearest");
        assert!(off <= least / 0.99 + 1e-13, "{p:?}: {off:e}, not {least:e}");
        pieces
    }

    /// **A point beside a collapsed side costs what one beside a regular
    /// point does**: a sphere's pole and a cone's apex, from ten picometres
    /// to a millimetre, off the wall, inside it and on it, against the
    /// sphere's equator. The number of pieces is held, and no time.
    ///
    /// *Breaks if* pieces round the side are cut finer than the distance
    /// asks, or across the way they run shorter.
    #[test]
    fn a_collapsed_side_costs_what_a_regular_point_does() {
        let (sphere, cone) = (sphere(), cone());
        let (mut regular, mut beside) = (0, 0);
        for k in [13, 11, 9, 7, 5, 3] {
            let d = 10f64.powi(-k);
            for lift in [d, -d] {
                let out = 1.0 + lift;
                let p = Point3::new(0.6 * out, 0.0, 0.8 * out);
                regular = regular.max(nearest(&sphere, p, d));
            }
            for turn in [0.0, 0.3, 1.0, 3.0] {
                let (s, c) = f64::sin_cos(turn);
                let (rho, up) = (d * s, d * c);
                let p = Point3::new(0.6 * rho, 0.8 * rho, 1.0 + up);
                let off = (rho.hypot(1.0 + up) - 1.0).abs();
                beside = beside.max(nearest(&sphere, p, off));
                // Past the apex's normals the nearest is the apex.
                let off = if rho > up {
                    (rho + up).abs() / 2f64.sqrt()
                } else {
                    d
                };
                beside = beside.max(nearest(&cone, p, off));
            }
            beside = beside.max(nearest(&sphere, sphere.eval(0.3, 1.0 - d), 0.0));
            beside = beside.max(nearest(&cone, cone.eval(0.3, 1.0 - d), 0.0));
        }
        assert!(
            beside <= 2 * regular && regular < 250,
            "{beside} pieces, and {regular} at a regular point"
        );
    }

    /// **A point off the wall beside a smooth seam is answered**, however
    /// near the seam's own plane: round a torus, a cylinder and a sphere, on
    /// the seam and from a rounding step to a hundredth past either side of
    /// it. The feet on the two sides are one place there, and either is the
    /// nearest.
    ///
    /// *Breaks if* two feet as near leave the reading unanswered.
    #[test]
    fn a_point_off_a_seam_is_answered() {
        let (s, r) = (1.0, 0.3);
        let ring = [
            (s + r, 0.0),
            (s + r, r),
            (s, r),
            (s - r, r),
            (s - r, 0.0),
            (s - r, -r),
            (s, -r),
            (s + r, -r),
            (s + r, 0.0),
        ];
        let walls = [
            ("torus", turned(&ring, 4), 1.3),
            ("cylinder", turned(&[(1.0, -1.0), (1.0, 1.0)], 0), 1.0),
            ("sphere", sphere(), 1.0),
        ];
        for (what, wall, out) in &walls {
            let mut most = 0;
            for past in [0.0, 1e-16, 1e-12, 1e-9, 1e-5, 1e-2] {
                for (y, x) in [f64::sin_cos(past), f64::sin_cos(-past)] {
                    for lift in [1e-10, 1e-6, 1e-3, 2e-2] {
                        let p = Point3::new((out + lift) * x, (out + lift) * y, 0.0);
                        most = most.max(nearest(wall, p, lift));
                    }
                }
            }
            assert!(most < 250, "{what}: {most} pieces");
        }
    }

    /// **A point on the wall is answered at its foot**, at once where it is no
    /// farther off than its distance is resolved: up to `3e-15` off, one
    /// piece, and at `1e-13` as any point is, on the sphere's equator and
    /// beside its pole, its foot as near as the point.
    ///
    /// *Breaks if* a piece holding the point is cut though nothing nearer is
    /// asked for, or the resolution is coarser than the wall is told apart.
    #[test]
    fn a_point_on_the_wall_is_answered_at_its_foot() {
        let sphere = sphere();
        for (u, v) in [(0.3, 0.5), (0.3, 0.7), (0.3, 1.0 - 1e-5)] {
            let on = sphere.eval(u, v);
            for off in [0.0, 1e-16, 3e-15, 1e-13] {
                let p = on + (on - Point3::origin()) * off;
                let first = sphere.project_from_seed(p, u, v);
                let (run, pieces) = sphere.nearest_from(p, first, NEAREST_MAX_PIECES);
                let least = off + 4e-16;
                assert!(
                    run.nearest && run.best.unwrap().distance <= least,
                    "{run:?}"
                );
                assert_eq!(pieces == 1, off < 1e-14, "{off:e}: {pieces} pieces");
                nearest(&sphere, p, least);
            }
        }
    }

    /// A plate ten metres by a millimetre, its weights by turns 1 and
    /// `heavy`, so that no row of them is a multiple of another.
    fn plate(degree: usize, heavy: f64) -> NurbsSurface<f64> {
        let inner = (1..5 - degree).map(|k| k as f64 / (5 - degree) as f64);
        let ends = |x: f64| core::iter::repeat_n(x, degree + 1);
        let all: Vec<f64> = ends(0.0).chain(inner).chain(ends(1.0)).collect();
        let knots = || KnotVector::clamped(all.clone(), degree).unwrap();
        let at = |k: usize| k as f64 / 4.0;
        NurbsSurface::new(
            knots(),
            knots(),
            (0..25)
                .map(|k| Point3::new(10.0 * at(k / 5), 1e-3 * at(k % 5), 0.0))
                .collect(),
            (0..25)
                .map(|k| if (k / 5 + k % 5) % 2 == 0 { 1.0 } else { heavy })
                .collect(),
        )
        .unwrap()
    }

    /// **A flat wall is dropped whole**, however long, however thin and
    /// however uneven its weights, from a picometre to a millimetre off it.
    ///
    /// *Breaks if* the piece's own normal is not read: the way to a foot a
    /// rounding step out of place leans, and over ten metres the lean is
    /// more than a picometre.
    #[test]
    fn a_flat_wall_is_dropped_whole() {
        for (degree, heavy) in [(2, 3.0), (3, 10.0)] {
            let plate = plate(degree, heavy);
            for off in [1e-12, 1e-9, 1e-6, 1e-3] {
                for side in [off, -off] {
                    let on = plate.eval(0.37, 0.41);
                    let pieces = nearest(&plate, Point3::new(on.x, on.y, side), off);
                    assert_eq!(pieces, 1, "degree {degree}, {side:e} off");
                }
            }
        }
    }

    /// **A point held as a box is answered for each point in it**: a box a
    /// thousandth of its distance across is, and one whose near face is a
    /// twentieth of it nearer is not, nor one that reaches the wall.
    ///
    /// *Breaks if* the box is read at its middle.
    #[test]
    fn a_point_held_as_a_box_is_answered_for_all_of_it() {
        let sphere = sphere().included::<Interval>();
        for (half, answered) in [(1e-6, true), (5e-5, false), (1e-3, false)] {
            let wide = Interval::from_bounds(1.0 + 1e-3 - half, 1.0 + 1e-3 + half);
            let zero = Interval::zero();
            let p = Point3::new(zero, wide, zero);
            let first = sphere
                .project_across(p, sphere.project_seed(p), [true; 2])
                .0;
            let (run, pieces) = sphere.nearest_from(p, first, 2000);
            assert_eq!(run.nearest, answered, "{half:e}");
            assert!(pieces < 400, "{half:e}: {pieces} pieces");
        }
    }

    /// **What is left unread is not answered**: a reading stopped short of
    /// the pieces it needs, with the foot it had.
    #[test]
    fn a_reading_stopped_short_answers_nothing() {
        let (sphere, p) = (sphere(), Point3::new(0.0, 0.3, 0.2));
        let first = sphere
            .project_across(p, sphere.project_seed(p), [true; 2])
            .0;
        let (whole, pieces) = sphere.nearest_from(p, first, NEAREST_MAX_PIECES);
        let (short, _) = sphere.nearest_from(p, first, pieces - 1);
        assert!(whole.nearest && !short.nearest);
        assert!(short.best.is_some());
    }
}
