//! **Whether a band runs into a far part of itself**: that it does not at
//! any size it grew through, by an argument over the supports' kinds, or by
//! a reading of the growth's cells two at a time.
//!
//! **The premise, that the band folds at no size on the way**, is read first,
//! at every size from nothing to the one asked for and for every pair of
//! supports ([`room`]). [`Growth::fold`](super::Growth::fold) says it of the
//! last size alone. All that follows rests on it.
//!
//! **Where it would begin.** The band of size `ρ` is the arcs of that
//! radius, one at each station of a closed edge. Small enough, it runs
//! beside the edge and crosses itself nowhere. As it folds at no size it is
//! a smooth sheet at each. Take the first size `ρ` at which two of its
//! stations share a point `p`. Off the supports the two sheets are tangent
//! there, or they had crossed at a smaller size. On a support `p` would be the contact of both balls, whose
//! centres would be one. Tangent, the two balls have one centre, which a
//! path that goes once round has at one station, or they stand on either
//! side of `p`. So the centres `c₁` and `c₂` are `2ρ` apart, and `u`, the way
//! from the one to the other, points between the contacts of the first ball
//! and `−u` between those of the second: with `m₁` and `m₂` the supports'
//! slopes at `c₁`,
//!
//! `−u = α·m₁ + β·m₂`, `α, β > 0`, so that `α + β > 1`,
//!
//! and the like with `u` at `c₂`. **Where no pair of centres of one size
//! stands so, the band meets itself at no size.**
//!
//! **Pairs of supports that have none** ([`never()`]):
//!
//! - *Both distances convex*: the ball outside a sphere, a cylinder or a
//!   cone, or on a plane. At a point `x` of the edge both are nought, and
//!   neither is under its tangent at `c₁`: `0 ≥ ρ + mᵢ·(x − c₁)`. Weighed by
//!   `α` and `β` that says `u·(x − c₁) ≥ (α + β)·ρ > ρ`. From `c₂` it says
//!   `u·(c₂ − x) > ρ`, and together `u·(c₂ − c₁) > 2ρ`.
//! - *Both concave*: the ball inside. A distance that is `ρ` at both centres
//!   is no less between them, so `u·mᵢ ≥ 0` at `c₁`, and
//!   `1 = u·u = −(α·u·m₁ + β·u·m₂) ≤ 0`.
//! - *A plane or a sphere, with anything*. The plane of the arc at `c₁`
//!   holds `u` and the slope there, and so does that at `c₂`. A plane has one
//!   slope, and a sphere's lies in the plane of its own centre, `c₁` and
//!   `c₂`. So the two arcs lie in one plane, as two circles that touch from
//!   outside. At size `ρ` the first arc is on its way toward `c₁`, at the
//!   rate `α + β − 1`, and the second toward `c₂`. A moment before, each was
//!   past the other at `p` and short of it to either side: they had crossed.
//!
//! The rest are a cylinder or a cone with the ball inside and one with the
//! ball outside, and a torus with any but a plane or a sphere. They are read
//! ([`far`]).
//!
//! *Not yet*: a flat, whose feet are not kept on the way
//! (`work/canal/a-grown-chamfers-region-is-not-kept.md`), and an open edge,
//! whose end arcs may be met by a point of the band's side
//! (`work/canal/an-open-bands-far-parts-are-not-read-against-each-other.md`).

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Bounds, CertifiedBounds, Interval};

use super::read::{bends_along, most_over_the_arc};
use super::region::Part;
use super::support::{Jet, one_enclosure, square};
use super::tube::{Cell, Pair, jets};
use super::{V3, Work, greatest, least};
use crate::SurfaceSide;

/// How many pieces of the growth, and pairs of them, may be cut.
// work-bound: cap — the growth is told undecided past the sizes that are shown clear
pub(super) const CUTS: u32 = 60_000;

/// Whether a support's distance is convex, and whether it is concave, over
/// all of space.
fn bows<T: CertifiedBounds>(s: &Surface<T>, side: SurfaceSide) -> (bool, bool) {
    match s {
        Surface::Plane { .. } => (true, true),
        Surface::Sphere { .. } | Surface::Cylinder { .. } | Surface::Cone(_) => {
            (side == SurfaceSide::Outer, side == SurfaceSide::Inner)
        }
        _ => (false, false),
    }
}

/// **Whether the supports' kinds alone say that no band between them runs
/// into a far part of itself**, by the argument on the module's page.
pub(super) fn never<T: CertifiedBounds>(
    supports: [&Surface<T>; 2],
    sides: [SurfaceSide; 2],
) -> bool {
    let [a, b] = [0, 1].map(|i| bows(supports[i], sides[i]));
    let in_one_plane = |s: &Surface<T>| matches!(s, Surface::Plane { .. } | Surface::Sphere { .. });
    (a.0 && b.0) || (a.1 && b.1) || supports.into_iter().any(in_one_plane)
}

/// Some stations of one cell at some sizes: the centres, and the supports'
/// slopes and bends there.
#[derive(Clone, Copy)]
struct Bit<'a> {
    cell: &'a Cell,
    /// Its cell's place round the edge.
    place: usize,
    stations: Interval,
    x: V3,
    jets: [Jet; 2],
    /// `∇φ₁ × ∇φ₂`, along the path.
    along: V3,
}

impl<'a> Bit<'a> {
    fn new(
        pair: &Pair,
        (place, cell): (usize, &'a Cell),
        stations: Interval,
        size: Interval,
    ) -> Self {
        let x = cell.over(pair, stations, cell.offsets(size));
        let jets = jets(pair, x);
        Self {
            cell,
            place,
            stations,
            x,
            jets,
            along: jets[0].m.cross(jets[1].m),
        }
    }

    fn at(&self, pair: &Pair, stations: Interval, size: Interval) -> Self {
        Self::new(pair, (self.place, self.cell), stations, size)
    }

    /// Whether it is the same stretch as `other`, both at the same sizes.
    fn is(&self, other: &Self) -> bool {
        self.place == other.place && one_enclosure(self.stations, other.stations)
    }
}

/// The two halves of `x`, `None` where no number lies between its ends.
fn halves(x: Interval) -> Option<[Interval; 2]> {
    let (e, mid) = (x.ends()?, middle_of(x));
    (e.lo() < mid && mid < e.hi()).then(|| {
        [
            Interval::from_bounds(e.lo(), mid),
            Interval::from_bounds(mid, e.hi()),
        ]
    })
}

/// **That the band asked for runs into no far part of itself**, by the parts
/// the growth went through, `known` where [`never()`] says so of the supports.
/// The error is a size up to which it is shown, and a centre beside which it
/// is not past that.
pub(super) fn of_itself(
    pair: &Pair,
    swept: &[Part],
    known: bool,
    work: &mut Work,
) -> Result<(), (f64, V3)> {
    for layer in swept.chunk_by(|a, b| a.cell.rho == b.cell.rho) {
        let Some(first) = layer.first() else { continue };
        let size = (Interval::point(first.cell.rho) + first.radii).clamped_to(0.0, f64::MAX);
        let bits: Vec<Bit> = layer
            .iter()
            .enumerate()
            .map(|(i, part)| Bit::new(pair, (i, &part.cell), part.stations, size))
            .collect();
        let read = room(pair, &bits, size, work).and_then(|()| match known {
            true => Ok(()),
            false => far(pair, (layer, &bits), size, work),
        });
        read.map_err(|at| (least(size), at))?;
    }
    Ok(())
}

/// The most over the arc of the path's bend toward it, times the size: the
/// band folds where that is one. No contact's share is more than its
/// support has at the size.
fn turned(pair: &Pair, jets: &[Jet; 2], size: Interval) -> Interval {
    let (bends, cos, sin) = bends_along(jets);
    let share = |i: usize| {
        let read = size * bends[i];
        match pair[i].bends_away_at_most(size) {
            Some(most) => read.clamped_to(f64::MIN, most),
            None => read,
        }
    };
    most_over_the_arc(([share(0), share(1)], cos, sin))
}

/// **That the band folds at no size of the layer** ([`turned`]). The error is a centre beside
/// which that is not shown.
fn room(pair: &Pair, bits: &[Bit], size: Interval, work: &mut Work) -> Result<(), V3> {
    let mut left: Vec<(Bit, Interval)> = bits.iter().map(|b| (*b, size)).collect();
    while let Some((bit, size)) = left.pop() {
        if least(Interval::one() - turned(pair, &bit.jets, size)) > 0.0 {
            continue;
        }
        if !work.spend() {
            return Err(bit.x);
        }
        if bit.stations.width() >= size.width() {
            let cut = halves(bit.stations).ok_or(bit.x)?;
            left.extend(cut.map(|s| (bit.at(pair, s, size), size)));
        } else {
            let cut = halves(size).ok_or(bit.x)?;
            left.extend(cut.map(|size| (bit.at(pair, bit.stations, size), size)));
        }
    }
    Ok(())
}

/// **That no two centres of one size in the layer stand as two balls that
/// touch between their contacts do**: every pair of its cells is halved
/// until it is shown. The error is a centre beside which it is not.
fn far(
    pair: &Pair,
    (layer, bits): (&[Part], &[Bit]),
    size: Interval,
    work: &mut Work,
) -> Result<(), V3> {
    let mut left: Vec<([Bit; 2], Interval)> = Vec::new();
    for (i, a) in bits.iter().enumerate() {
        for b in &bits[i..] {
            if !clear(layer, [a, b], size) {
                left.push(([*a, *b], size));
            }
        }
    }
    while let Some(([a, b], size)) = left.pop() {
        if !work.spend() {
            return Err(a.x);
        }
        let (long, other) = if a.stations.width() >= b.stations.width() {
            (a, b)
        } else {
            (b, a)
        };
        let cut: Vec<([Bit; 2], Interval)> = if size.width() > long.stations.width() {
            halves(size)
                .ok_or(a.x)?
                .map(|size| ([a, b].map(|x| x.at(pair, x.stations, size)), size))
                .into()
        } else {
            let two = halves(long.stations)
                .ok_or(long.x)?
                .map(|s| long.at(pair, s, size));
            if a.is(&b) {
                // One stretch against itself is its halves', and theirs
                // with each other.
                let [one, two] = two;
                [[one, one], [one, two], [two, two]]
                    .map(|x| (x, size))
                    .into()
            } else {
                two.map(|half| ([half, other], size)).into()
            }
        };
        left.extend(
            cut.into_iter()
                .filter(|([a, b], size)| !clear(layer, [a, b], *size)),
        );
    }
    Ok(())
}

/// Whether the path from the one stretch to the other lies in the two.
fn joined(layer: &[Part], a: &Bit, b: &Bit) -> bool {
    let ends = |x: Interval| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi()));
    let ((a0, a1), (b0, b1)) = (ends(a.stations), ends(b.stations));
    if a.place == b.place {
        return a0 <= b1 && b0 <= a1;
    }
    let runs_on = |a: &Bit, b: &Bit| {
        (a.place + 1) % layer.len() == b.place
            && ends(a.stations).1 == ends(layer[a.place].stations).1
            && ends(b.stations).0 == ends(layer[b.place].stations).0
    };
    runs_on(a, b) || runs_on(b, a)
}

/// **Whether no centre of the one and centre of the other, of one size among
/// `size`, stand as the module's page says**: they are not two radii apart,
/// or the line between them is not square to the path, or it does not run
/// between the contacts, at one of them.
fn clear(layer: &[Part], [a, b]: [&Bit; 2], size: Interval) -> bool {
    let way = b.x - a.x;
    let off = square(way) - (Interval::point(2.0) * size).sqr();
    if least(off) > 0.0 || greatest(off) < 0.0 {
        return true;
    }
    let misses = |at: &Bit, way: V3| {
        let across = way.dot(at.along);
        let [m, n] = [at.jets[0].m, at.jets[1].m];
        let (toward, cos) = ([-way.dot(m), -way.dot(n)], m.dot(n));
        least(across) > 0.0
            || greatest(across) < 0.0
            || greatest(toward[0] - cos * toward[1]) < 0.0
            || greatest(toward[1] - cos * toward[0]) < 0.0
    };
    if misses(a, way) || misses(b, -way) {
        return true;
    }
    // Along a path that turns by less than a right angle from any of its
    // places to any other, a chord is square to it at neither end.
    joined(layer, a, b) && {
        let [x, y, z] = [|v: V3| v.x, |v: V3| v.y, |v: V3| v.z]
            .map(|c: fn(V3) -> Interval| Interval::hull(c(a.along), c(b.along)));
        let all = V3::new(x, y, z);
        least(all.dot(all)) > 0.0
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::*;
    use crate::SurfaceSide::{Inner, Outer};
    use crate::growth::region::Along;
    use crate::growth::support::Support;
    use crate::growth::tube::{self, Track};
    use crate::growth::{GrowthRefusal, Run, lift};
    use geom_core::{Band, Point3, Tol, Vec3};

    fn frame(at: [f64; 3], axis: [f64; 3], u: [f64; 3]) -> geom::Frame<f64> {
        let v = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
        geom::Frame::new(Point3::new(at[0], at[1], at[2]), v(axis), v(u))
    }

    fn round(at: [f64; 3], axis: [f64; 3], u: [f64; 3], r: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: frame(at, axis, u),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
    }

    /// Cuts enough for what the rows show to be clear.
    const FEW: u32 = 60;

    const X: [f64; 3] = [1.0, 0.0, 0.0];
    const Z: [f64; 3] = [0.0, 0.0, 1.0];

    /// **A distance that the argument takes for convex is**, and one that it
    /// takes for concave: half way between two points it is no more, or no
    /// less, than the mean of theirs.
    #[test]
    fn a_distance_bows_as_the_argument_has_it() {
        let cone = geom::Cone::at_apex(frame([0.0; 3], Z, X), geom::ConeSlope::fixture(0.5));
        let of = [
            Surface::Plane {
                frame: frame([0.0; 3], Z, X),
            },
            Surface::Sphere {
                frame: frame([0.0; 3], Z, X),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
            round([0.0; 3], Z, X, 1.0),
            Surface::Cone(cone),
        ];
        let places: Vec<V3> = (0..27)
            .map(|i| {
                let c = |k: i32| f64::from(i / k % 3 - 1) * 2.0 + 0.3;
                lift(Vec3::new(c(1), c(3), c(9)))
            })
            .collect();
        let half = Interval::point(0.5);
        for (kind, s) in of.iter().enumerate() {
            for side in [Outer, Inner] {
                let it = Support::of(s, side, places[13]).unwrap();
                let (convex, concave) = bows(s, side);
                assert!(convex || concave, "{kind} {side:?}");
                for (a, b) in places
                    .iter()
                    .flat_map(|a| places.iter().map(move |b| (*a, *b)))
                {
                    let over = it.value((a + b) * half) - (it.value(a) + it.value(b)) * half;
                    assert!(!convex || least(over) <= 1e-12, "{kind} {side:?}: {over:?}");
                    assert!(
                        !concave || greatest(over) >= -1e-12,
                        "{kind} {side:?}: {over:?}"
                    );
                }
            }
        }
    }

    /// Two bars of radius 0.5 that lean by `lean` either way out of one
    /// direction, on either side of the origin and so far apart that the unit
    /// balls about `(0, 0, ±1)` rest on both. Those touch at the origin,
    /// between their contacts. The bars themselves do not cross.
    fn bars(lean: f64) -> Pair {
        let (sin, cos) = lean.sin_cos();
        let off = (1.5_f64 * 1.5 - cos * cos).sqrt();
        assert!(off > 0.5);
        [1.0, -1.0].map(|k: f64| {
            let s = round([k * off, 0.0, 0.0], [0.0, cos, k * sin], X, 0.5);
            Support::of(&s, Outer, lift(Vec3::new(0.0, 0.0, 1.0))).unwrap()
        })
    }

    fn part(pair: &Pair, c: Vec3<f64>, h: f64, (r, half): (f64, f64)) -> Part {
        Part {
            cell: Cell::new(pair, c, 1.0, h, (r, half)).unwrap(),
            stations: Interval::from_bounds(-h, h),
            radii: Interval::from_bounds(-half, half),
        }
    }

    /// The cells about the two balls of [`bars`], `h` long either way.
    fn ends(pair: &Pair, h: f64) -> Vec<Part> {
        [-1.0, 1.0]
            .map(|z| part(pair, Vec3::new(0.0, 0.0, z), h, (1.0, 0.02)))
            .into()
    }

    /// **Two balls that touch between their contacts are found**, at the
    /// size where they do and at no size clear of it.
    #[test]
    fn two_balls_that_touch_between_their_contacts_are_found() {
        let pair = bars(0.4);
        let layer = ends(&pair, 0.02);
        let read = |(from, to): (f64, f64)| {
            let size = Interval::from_bounds(from, to);
            let bits: Vec<Bit> = layer
                .iter()
                .enumerate()
                .map(|(i, part)| Bit::new(&pair, (i, &part.cell), part.stations, size))
                .collect();
            far(&pair, (&layer, &bits), size, &mut Work(FEW))
        };
        assert!(read((0.995, 1.005)).is_err());
        // The two centres part more slowly than the balls grow.
        assert!(read((0.985, 0.99)).is_ok());
        assert!(read((1.01, 1.015)).is_ok());
        // Where the supports' kinds are not taken to settle it.
        let (shown, _) = of_itself(&pair, &layer, false, &mut Work(FEW)).unwrap_err();
        assert!((shown - 0.98).abs() < 1e-9, "{shown}");
        assert!(of_itself(&pair, &layer, true, &mut Work(FEW)).is_ok());
    }

    /// **Two stretches are taken for one run of the path only where they
    /// are**: in one cell where they share a station, in two where the one
    /// cell follows the other, round the end too, and both reach the end
    /// between them.
    #[test]
    fn two_stretches_are_one_run_only_where_the_path_joins_them() {
        let pair = bars(0.4);
        let mut layer = ends(&pair, 0.02);
        layer.extend(ends(&pair, 0.02));
        let of = |place: usize, (from, to): (f64, f64)| {
            let stations = Interval::from_bounds(from, to);
            Bit::new(
                &pair,
                (place, &layer[place].cell),
                stations,
                Interval::one(),
            )
        };
        let one = |a, b| {
            let (a, b) = (of(a, (0.0, 0.02)), of(b, (-0.02, 0.0)));
            joined(&layer, &a, &b) && joined(&layer, &b, &a)
        };
        assert!(one(0, 1) && one(3, 0) && one(1, 1));
        assert!(!one(0, 2) && !one(1, 0));
        let apart = |a, b| !joined(&layer, &a, &b) && !joined(&layer, &b, &a);
        assert!(apart(of(0, (0.0, 0.01)), of(1, (-0.02, 0.0))));
        assert!(apart(of(0, (0.0, 0.02)), of(1, (-0.01, 0.0))));
        assert!(apart(of(0, (0.01, 0.02)), of(0, (-0.02, 0.0))));
    }

    /// **The kinds settle no pair that the argument leaves**: a cylinder or a
    /// cone inside with one outside, and a torus with any but a plane or a
    /// sphere.
    #[test]
    fn the_kinds_settle_the_pairs_of_the_argument_alone() {
        let at = || frame([0.0; 3], Z, X);
        let plane = Surface::Plane { frame: at() };
        let ball = Surface::Sphere {
            frame: at(),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let rod = round([0.0; 3], Z, X, 1.0);
        let cone = Surface::Cone(geom::Cone::at_apex(at(), geom::ConeSlope::fixture(0.5)));
        let ring = Surface::Torus {
            frame: at(),
            ring: geom::RingTorus::fixture(3.0, 1.0, Tol::witness()),
        };
        for s in [&plane, &ball, &rod, &cone, &ring] {
            for sides in [[Inner, Outer], [Outer, Inner], [Inner; 2], [Outer; 2]] {
                assert!(never([&plane, s], sides) && never([s, &ball], sides));
                assert!(!never([&ring, &rod], sides) && !never([&cone, &ring], sides));
                assert!(!never([&ring, &ring], sides));
                assert_eq!(never([&rod, &cone], sides), sides[0] == sides[1]);
                assert_eq!(never([&rod, &rod], sides), sides[0] == sides[1]);
            }
        }
    }

    /// **No support bends away from the ball by more than its kind allows**,
    /// at a ball beside each: a sphere, a wall and a ring from outside do by
    /// just that, along the tightest way round, and the ring from inside by
    /// it beside its hole.
    #[test]
    fn no_support_bends_away_by_more_than_its_kind_allows() {
        let at = || frame([0.0; 3], Z, X);
        let ball = Surface::Sphere {
            frame: at(),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let ring = Surface::Torus {
            frame: at(),
            ring: geom::RingTorus::fixture(3.0, 1.0, Tol::witness()),
        };
        let plane = Surface::Plane { frame: at() };
        let rod = round([0.0; 3], Z, X, 1.0);
        let cone = Surface::Cone(geom::Cone::at_apex(at(), geom::ConeSlope::fixture(0.5)));
        let r = 0.5;
        let ways: Vec<V3> = (0..64)
            .map(|i| {
                let (a, z) = (f64::from(i % 16) * 0.4, f64::from(i / 16) * 0.3);
                let w = (1.0 - z * z).sqrt();
                lift(Vec3::new(w * a.cos(), w * a.sin(), z))
            })
            .collect();
        for (s, side, near, exact) in [
            (&plane, Outer, [0.3, 0.2, r], true),
            (&ball, Outer, [1.0 + r, 0.0, 0.0], true),
            (&ball, Inner, [1.0 - r, 0.0, 0.0], false),
            (&rod, Outer, [1.0 + r, 0.0, 0.3], true),
            (&rod, Inner, [1.0 - r, 0.0, 0.3], true),
            (&cone, Inner, [0.0, 0.0, 2.0], false),
            (&ring, Outer, [4.0 + r, 0.0, 0.0], true),
            (&ring, Outer, [2.0 - r, 0.0, 0.0], true),
            (&ring, Inner, [4.0 - r, 0.0, 0.0], false),
            (&ring, Inner, [2.0 + r, 0.0, 0.0], true),
        ] {
            let x = lift(Vec3::new(near[0], near[1], near[2]));
            let it = Support::of(s, side, x).unwrap();
            // The ball that rests on it there.
            let size = it.value(x);
            let most = it.bends_away_at_most(size).unwrap();
            assert!(most < 1.0);
            let jet = it.jet(x + lift(Vec3::new(1e-9, 0.0, 0.0)));
            let seen = ways
                .iter()
                .map(|&t| greatest(size * jet.bend_along(t)))
                .fold(f64::MIN, f64::max);
            assert!(seen <= most + 1e-6, "{s:?} {side:?}: {seen} past {most}");
            assert!(
                !exact || seen > 0.95 * most - 1e-6,
                "{s:?} {side:?}: {seen}"
            );
        }
        let it = Support::of(&cone, Outer, lift(Vec3::new(2.0, 0.0, 0.0))).unwrap();
        assert!(it.bends_away_at_most(Interval::one()).is_none());
    }

    /// **A band about a rim far smaller than its ball is shown not to
    /// fold**, though it has little room: a hole of radius 0.1 into a plate,
    /// and a ball of 3 within it, over sizes that differ by more than the
    /// hole's.
    #[test]
    fn a_large_balls_band_about_a_small_hole_does_not_fold() {
        let plate = Surface::Plane {
            frame: frame([0.0; 3], Z, X),
        };
        let hole = round([0.0; 3], Z, X, 0.1);
        let c = Vec3::new(3.1, 0.0, -3.0);
        let pair = [(&plate, Inner), (&hole, Outer)]
            .map(|(s, side)| Support::of(s, side, lift(c)).unwrap());
        let swept = [part(&pair, c, 0.2, (3.0, 0.2))];
        assert!(of_itself(&pair, &swept, true, &mut Work(FEW)).is_ok());
    }

    /// **A band that folds on the way is not passed over**, though it does
    /// not at the last size: at the thin side of a hole of radius 3 through
    /// a shaft of 10, where a ball folds it from a little over 3. The growth
    /// asks, and tells the size it is shown to.
    #[test]
    fn a_band_that_folds_on_the_way_is_not_passed_over() {
        let center = |r: f64| {
            let y = 3.0 + r;
            Vec3::new(((10.0 - r).powi(2) - y * y).sqrt(), y, 0.0)
        };
        let pair = || {
            [(Z, X, 10.0, Inner), (X, Z, 3.0, Outer)].map(|(axis, u, of, side)| {
                Support::of(&round([0.0; 3], axis, u, of), side, lift(center(3.0))).unwrap()
            })
        };
        let swept = |sizes: &[f64]| -> Vec<Part> {
            sizes
                .iter()
                .map(|&r| part(&pair(), center(r), 0.01, (r, 0.001)))
                .collect()
        };
        let read = |sizes: &[f64]| {
            of_itself(&pair(), &swept(sizes), true, &mut Work(FEW)).map_err(|(shown, _)| shown)
        };
        assert_eq!(read(&[2.7, 2.8, 2.9]), Ok(()));
        let folded = [2.8, 3.2, 2.9];
        let shown = read(&folded).unwrap_err();
        assert!((shown - 3.199).abs() < 1e-9, "{shown}");

        let (from, band) = (lift(center(0.0)), Band::linear(Tol::witness()).unwrap());
        let along = tube::jets(&pair(), from);
        let turn = middle_of(along[0].m.cross(along[1].m).z).signum();
        let run = Run {
            pair: pair(),
            turn,
            extent: 20.0,
            size: Interval::point(1e-3),
            band,
            never: true,
            along: Along {
                from,
                toward: lift(Vec3::new(0.0, 0.0, 1.0)),
                to: None,
            },
        };
        let start = tube::on_the_edge(&run.pair, from, turn, (20.0, band.escalate())).unwrap();
        let edge = Track { start, end: None };
        let low = run
            .layer(&edge, (0.0, 1e-3), &mut Work(100_000))
            .unwrap()
            .top;
        let grown = |swept| run.grown_ball(&low, swept, &mut Work(100_000));
        assert!(grown(Vec::new()).is_ok());
        let told = grown(swept(&folded));
        assert!(
            matches!(told, Err(GrowthRefusal::Undecided { grown, .. }) if grown == shown),
            "{:?}",
            told.err()
        );
    }
}
