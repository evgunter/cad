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
//! radius, one at each station of a closed edge. Small enough, it runs beside
//! the edge and meets itself nowhere. Unfolded, it is a smooth sheet, one to
//! one beside each station, so two stations that share a point are never close
//! to each other. The sizes at which two do are then a closed set, which has a
//! least, `ρ`: there two of them share a point `p`. Two sheets that crossed
//! at `p` would cross at a size just under too, so there they touch. (On a
//! support, `p` would be the contact of both balls, whose centres would be
//! one.) So the two balls touch at `p`.
//! From the same side they would have one centre, which a path once round has
//! at one station. So they stand on either side of `p`, their centres `c₁`
//! and `c₂` are `2ρ` apart, and `u`, the way from the one to the other, points
//! between the contacts of the first ball and `−u` between those of the
//! second: with `m₁` and `m₂` the supports' slopes at `c₁`,
//!
//! `−u = α·m₁ + β·m₂`, `α, β > 0`, so that `α + β > 1`,
//!
//! and the like with `u` at `c₂`. **Where no pair of centres of one size
//! stands so, the band meets itself at no size.**
//!
//! **Kinds of supports between which that is no first meeting**
//! ([`kinds_say_so`]):
//!
//! - *Both distances convex*: the ball outside a sphere, a cylinder or a
//!   cone, or on a plane. At a point `x` of the edge both are nought, and
//!   neither is under its tangent at `c₁`: `0 ≥ ρ + mᵢ·(x − c₁)`. Weighed by
//!   `α` and `β` that says `u·(x − c₁) ≥ (α + β)·ρ > ρ`. From `c₂` it says
//!   `u·(c₂ − x) > ρ`, and together `u·(c₂ − c₁) > 2ρ`.
//! - *Both concave*: the ball inside. A distance that is `ρ` at both centres
//!   is no less between them, so `u·mᵢ ≥ 0` at `c₁`, and
//!   `1 = u·u = −(α·u·m₁ + β·u·m₂) ≤ 0`.
//! - *A plane or a sphere, with anything*. Two balls may stand so, but not at
//!   the first size. A plane has one slope, and a sphere's at `c₁` and `c₂`
//!   lie in the plane of its centre and theirs, so both arcs lie in one
//!   plane, as two circles that touch from outside. Beside `p` the first
//!   sheet is there on `c₁`'s side of the second. But as the size grows the
//!   first moves at `p` toward `c₁`, at the rate `α + β − 1`, and the second
//!   toward `c₂`: a moment before, the first was on `c₂`'s side. Two sheets
//!   change sides only through each other, so they had met before.
//!
//! The rest are a cylinder or a cone with the ball inside and one with the
//! ball outside, and a torus with any but a plane or a sphere. They are read
//! ([`far`]).
//!
//! **What is shown is that the band does not touch itself**, and not that it
//! stays clear by the band of the tolerance (`[verdicts.apart]`): *not yet*
//! (`work/canal/a-band-may-pass-within-the-tolerance-of-itself.md`). Nor is a
//! flat read, whose feet are not kept on the way
//! (`work/canal/a-grown-chamfers-region-is-not-kept.md`), nor an open edge,
//! whose end arcs may be met by a point of the band's side
//! (`work/canal/an-open-bands-far-parts-are-not-read-against-each-other.md`).

use geom_core::Interval;
use geom_core::interval::certification::Certification;

use super::read::turned;
use super::region::{Part, Swept};
use super::support::{Jet, Support, one_enclosure, square};
use super::tube::{Cell, Pair, jets};
use super::{V3, Work, greatest, halves, least};

/// How many pieces of the growth, and pairs of them, may be cut.
// work-bound: cap — the growth is told undecided past the sizes that are shown clear
pub(super) const CUTS: u32 = 60_000;

/// **Whether the supports' kinds alone say that no band between them runs
/// into a far part of itself**, by the argument on the module's page.
fn kinds_say_so(pair: &Pair) -> bool {
    pair.iter().all(Support::is_convex)
        || pair.iter().all(Support::is_concave)
        || pair.iter().any(Support::slopes_lie_in_one_plane)
}

/// Some stations of one part of a layer at some sizes: the centres, and the
/// supports' slopes and bends there.
#[derive(Clone, Copy)]
struct Bit<'a> {
    cell: &'a Cell,
    /// Its part's place round the edge.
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

    /// The least stretch of the part that holds this one and `stations`.
    fn out_to(&self, pair: &Pair, stations: Interval, size: Interval) -> Self {
        let all = Interval::hull(self.stations, stations);
        if one_enclosure(all, self.stations) {
            *self
        } else {
            self.at(pair, all, size)
        }
    }

    /// Whether it is the same stretch as `other`, both at the same sizes.
    fn is(&self, other: &Self) -> bool {
        self.place == other.place && one_enclosure(self.stations, other.stations)
    }
}

/// **That the band asked for runs into no far part of itself**, by the
/// layers the growth went through. The error is a size up to which it is
/// shown, and a centre beside which it is not past that.
pub(super) fn of_itself(pair: &Pair, swept: &[Swept], work: &mut Work) -> Result<(), (f64, V3)> {
    let settled = kinds_say_so(pair);
    for layer in swept {
        let size = layer.sizes;
        let bits: Vec<Bit> = layer
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| Bit::new(pair, (i, &part.cell), part.stations, size))
            .collect();
        room(pair, &bits, size, work)
            .and_then(|()| {
                if settled {
                    Ok(())
                } else {
                    far(pair, (&layer.parts, &bits), size, work)
                }
            })
            .map_err(|at| (least(size), at))?;
    }
    Ok(())
}

/// **That the band folds at no size of the layer** ([`turned`]). The error
/// is a centre beside which that is not shown.
fn room(pair: &Pair, bits: &[Bit], size: Interval, work: &mut Work) -> Result<(), V3> {
    let mut left: Vec<(Bit, Interval)> = bits.iter().map(|b| (*b, size)).collect();
    while let Some((bit, size)) = left.pop() {
        let turned = turned(pair, (bit.cell, bit.stations), size, (bit.x, &bit.jets));
        if greatest(turned.most) < 1.0 {
            continue;
        }
        if !work.spend() {
            return Err(bit.x);
        }
        let by_station = turned
            .by_station
            .unwrap_or(bit.stations.width() >= size.width());
        left.extend(cut(pair, &bit, size, by_station).ok_or(bit.x)?);
    }
    Ok(())
}

/// The two halves of a stretch at some sizes, by its stations or by its
/// sizes.
fn cut<'a>(
    pair: &Pair,
    bit: &Bit<'a>,
    size: Interval,
    by_station: bool,
) -> Option<[(Bit<'a>, Interval); 2]> {
    Some(if by_station {
        halves(bit.stations)?.map(|s| (bit.at(pair, s, size), size))
    } else {
        halves(size)?.map(|size| (bit.at(pair, bit.stations, size), size))
    })
}

/// **That no two centres of one size in the layer stand as two balls that
/// touch between their contacts do**: every pair of its cells is halved
/// until it is shown. The error is a centre beside which it is not.
fn far(
    pair: &Pair,
    (parts, bits): (&[Part], &[Bit]),
    size: Interval,
    work: &mut Work,
) -> Result<(), V3> {
    let unclear = |([a, b], size): &([Bit; 2], Interval)| !clear(pair, parts, [a, b], *size);
    let mut left: Vec<([Bit; 2], Interval)> = every_two(bits)
        .map(|two| (two, size))
        .filter(unclear)
        .collect();
    while let Some((two, size)) = left.pop() {
        if !work.spend() {
            return Err(two[0].x);
        }
        let cut = cut_two(pair, two, size).ok_or(two[0].x)?;
        left.extend(cut.into_iter().filter(unclear));
    }
    Ok(())
}

/// Every two of `bits`, each with itself among them.
fn every_two<'b, 'a>(bits: &'b [Bit<'a>]) -> impl Iterator<Item = [Bit<'a>; 2]> + 'b {
    bits.iter()
        .enumerate()
        .flat_map(|(i, a)| bits[i..].iter().map(|b| [*a, *b]))
}

/// Two stretches at some sizes in smaller pieces: halved in what is widest
/// of either's stations and the sizes, which both have.
fn cut_two<'a>(
    pair: &Pair,
    [a, b]: [Bit<'a>; 2],
    size: Interval,
) -> Option<Vec<([Bit<'a>; 2], Interval)>> {
    let (long, other) = if a.stations.width() >= b.stations.width() {
        (a, b)
    } else {
        (b, a)
    };
    if size.width() > long.stations.width() {
        let at = |size| ([a, b].map(|x| x.at(pair, x.stations, size)), size);
        return Some(halves(size)?.map(at).into());
    }
    let two = halves(long.stations)?.map(|s| long.at(pair, s, size));
    Some(if a.is(&b) {
        every_two(&two).map(|x| (x, size)).collect()
    } else {
        two.map(|half| ([half, other], size)).into()
    })
}

/// **Whether the path from the one stretch to the other turns by less than
/// a right angle from any of its places to any other**: within one part, or
/// from one into the next, where each stretch is taken as far as the seam
/// between them. The parts lap there, so a stretch that ends short of the
/// seam does not reach the next.
fn runs_on(pair: &Pair, parts: &[Part], [a, b]: [&Bit; 2], size: Interval) -> bool {
    let turns_little = |of: [Bit; 2]| {
        let all = |c: fn(V3) -> Interval| Interval::hull(c(of[0].along), c(of[1].along));
        let all = V3::new(all(|v| v.x), all(|v| v.y), all(|v| v.z));
        least(all.dot(all)) > 0.0
    };
    if a.place == b.place {
        return turns_little([a.out_to(pair, b.stations, size); 2]);
    }
    [[a, b], [b, a]].into_iter().any(|[a, b]| {
        (a.place + 1) % parts.len() == b.place
            && turns_little([
                a.out_to(pair, parts[a.place].seams[1], size),
                b.out_to(pair, parts[b.place].seams[0], size),
            ])
    })
}

/// **Whether no centre of the one and centre of the other, of one size among
/// `size`, stand as the module's page says**: they are not two radii apart,
/// or the line between them is not square to the path, or it does not run
/// between the contacts, at one of them.
fn clear(pair: &Pair, parts: &[Part], [a, b]: [&Bit; 2], size: Interval) -> bool {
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
    // Along a path that turns so little a chord is square to it at neither
    // end.
    runs_on(pair, parts, [a, b], size)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::*;
    use crate::SurfaceSide::{Inner, Outer};
    use crate::growth::moved::first_order;
    use crate::growth::region::Along;
    use crate::growth::tube::{self, Track};
    use crate::growth::{GrowthRefusal, Reading, Run, lift};
    use geom::Surface;
    use geom_core::interval::middle_of;
    use geom_core::{Band, Bounds, Decide, Point3, Tol, Vec3};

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
                let (convex, concave) = (it.is_convex(), it.is_concave());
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

    /// [`bars`] with a bore in the second's place, which the first runs
    /// into and which holds the balls from inside.
    fn bar_in_a_bore(lean: f64) -> Pair {
        let (sin, cos) = lean.sin_cos();
        let off = (1.5_f64 * 1.5 - cos * cos).sqrt();
        let bore = 1.0 + off.hypot(sin);
        let of = |axis, r, side| {
            let s = round([off, 0.0, 0.0], axis, X, r);
            Support::of(&s, side, lift(Vec3::new(0.0, 0.0, 1.0))).unwrap()
        };
        [
            of([0.0, cos, sin], 0.5, Outer),
            of([0.0, sin, cos], bore, Inner),
        ]
    }

    /// The parts about `at`, each `h` long either way, at sizes within `half`
    /// of `r`, taken for a whole layer.
    fn layer(pair: &Pair, at: &[Vec3<f64>], h: f64, (r, half): (f64, f64)) -> Swept {
        let part = |c: &Vec3<f64>| Part {
            cell: Cell::new(pair, *c, 1.0, h, (r, half)).unwrap(),
            stations: Interval::from_bounds(-h, h),
            seams: [-h, h].map(Interval::point),
            radii: Interval::from_bounds(-half, half),
        };
        Swept {
            sizes: Interval::from_bounds(r - half, r + half),
            parts: at.iter().map(part).collect(),
        }
    }

    /// The layer about the two unit balls of [`bars`].
    fn ends(pair: &Pair, h: f64, half: f64) -> Swept {
        let at = [-1.0, 1.0].map(|z| Vec3::new(0.0, 0.0, z));
        layer(pair, &at, h, (1.0, half))
    }

    fn bits<'a>(pair: &Pair, layer: &'a Swept, size: Interval) -> Vec<Bit<'a>> {
        let bit =
            |(i, part): (usize, &'a Part)| Bit::new(pair, (i, &part.cell), part.stations, size);
        layer.parts.iter().enumerate().map(bit).collect()
    }

    fn sizes((from, to): (f64, f64)) -> Interval {
        Interval::from_bounds(from, to)
    }

    /// **Two balls that touch between their contacts are found**, at the
    /// size where they do and at no size clear of it.
    #[test]
    fn two_balls_that_touch_between_their_contacts_are_found() {
        let pair = bars(0.4);
        let ends = ends(&pair, 0.02, 0.02);
        let read = |size| {
            let size = sizes(size);
            let bits = bits(&pair, &ends, size);
            far(&pair, (&ends.parts, &bits), size, &mut Work(FEW))
        };
        assert!(read((0.995, 1.005)).is_err());
        // The two centres part more slowly than the balls grow.
        assert!(read((0.985, 0.99)).is_ok());
        assert!(read((1.01, 1.015)).is_ok());
    }

    /// **The reading gives nothing away**: beside the touch, where the
    /// contacts are all but opposite each other, no two pieces are cleared
    /// for being nearly square to the path or nearly between them.
    #[test]
    fn a_touch_is_found_however_near_the_contacts_stand() {
        let pair = bar_in_a_bore(0.6);
        let size = sizes((1.0 - 1e-6, 1.0 + 1e-6));
        let ends = ends(&pair, 1e-5, 1e-4);
        let [a, b]: [Bit; 2] = bits(&pair, &ends, size).try_into().ok().unwrap();
        assert!(!clear(&pair, &ends.parts, [&a, &b], size));
        let away = -(b.x - a.x).dot(a.jets[0].m);
        assert!(
            greatest(away - a.jets[0].m.dot(a.jets[1].m) * -(b.x - a.x).dot(a.jets[1].m)) < 0.5
        );
    }

    /// **The two supports' kinds decide whether the pieces are read**, and
    /// what is read is told: a bar's outside and a bore's inside are, and two
    /// bars' outsides are settled by the argument.
    #[test]
    fn a_pair_that_no_argument_settles_is_read() {
        let run = |pair: &Pair| of_itself(pair, &[ends(pair, 0.002, 0.0005)], &mut Work(200));
        let (shown, _) = run(&bar_in_a_bore(0.4)).unwrap_err();
        assert!((shown - 0.9995).abs() < 1e-9, "{shown}");
        assert!(run(&bars(0.4)).is_ok());
    }

    /// **Every two stations of a layer are in some piece that is read**, a
    /// part with itself among them, and still are once a piece is cut, by its
    /// stations or by its sizes.
    #[test]
    fn no_two_stations_are_left_out() {
        let pair = bars(0.4);
        let ends = ends(&pair, 0.02, 0.02);
        let long = sizes((0.99, 1.01));
        let two: Vec<[Bit; 2]> = every_two(&bits(&pair, &ends, long)).collect();
        let places: Vec<_> = two.iter().map(|[a, b]| (a.place, b.place)).collect();
        assert_eq!(places, [(0, 0), (0, 1), (1, 1)]);
        let has = |x: Interval, v: f64| x.ends().is_some_and(|e| e.lo() <= v && v <= e.hi());
        let within = [-0.015, -0.005, 0.005, 0.015];
        for (whole, by_station) in [(long, true), (sizes((0.98, 1.02)), false)] {
            let read: Vec<([Bit; 2], Interval)> = every_two(&bits(&pair, &ends, whole))
                .flat_map(|two| cut_two(&pair, two, whole).unwrap())
                .collect();
            for (s, t) in within.iter().flat_map(|s| within.map(|t| (*s, t))) {
                for (places, r) in places
                    .iter()
                    .flat_map(|p| within.map(|r| (*p, 1.0 + r / 2.0)))
                {
                    let holds = |([a, b], size): &([Bit; 2], Interval)| {
                        let either = |s, t| has(a.stations, s) && has(b.stations, t);
                        (a.place, b.place) == places
                            && has(*size, r)
                            && (either(s, t) || (a.place == b.place && either(t, s)))
                    };
                    assert!(read.iter().any(holds), "{places:?} {s} {t} at {r}");
                }
            }
            let bit = bits(&pair, &ends, whole)[0];
            let halves = cut(&pair, &bit, whole, by_station).unwrap();
            for (s, r) in within
                .iter()
                .flat_map(|s| within.map(|r| (*s, 1.0 + r / 2.0)))
            {
                let holds = |(bit, size): &(Bit, Interval)| has(bit.stations, s) && has(*size, r);
                assert!(halves.iter().any(holds), "{s} at {r}");
            }
        }
    }

    /// **A chord is held against the whole path between its ends**: within a
    /// part all of the way from the one stretch to the other, and from a part
    /// into the next, round the end too, as far as the seam. Two stretches
    /// that end short of it, as they can where the parts lap, are not taken
    /// for all of the way.
    #[test]
    fn a_chord_is_held_against_the_whole_path_between_its_ends() {
        // Round a hole of radius 1, by balls of radius 1 on a plate: a circle
        // of radius 2, in parts that turn by a twelfth of a right angle.
        let plate = Surface::Plane {
            frame: frame([0.0; 3], Z, X),
        };
        let hole = round([0.0; 3], Z, X, 1.0);
        let at = |a: f64| Vec3::new(2.0 * a.cos(), 2.0 * a.sin(), 1.0);
        let pair = [&plate, &hole].map(|s| Support::of(s, Outer, lift(at(0.0))).unwrap());
        let twelfth = core::f64::consts::FRAC_PI_6 / 4.0;
        let turns: Vec<Vec3<f64>> = (0..48).map(|i| at(f64::from(i) * twelfth)).collect();
        let mut round = layer(&pair, &turns, 0.15, (1.0, 0.0));
        // Each part goes on into the next where a station of 0.15 stands in
        // it, and the seam is told as wide as the two lap.
        for part in &mut round.parts {
            part.seams = [(-0.15, -0.1), (0.1, 0.15)].map(sizes);
        }
        let size = Interval::one();
        let bit =
            |place: usize, of| Bit::new(&pair, (place, &round.parts[place].cell), sizes(of), size);
        let on = |a: (usize, (f64, f64)), b: (usize, (f64, f64))| {
            let (a, b) = (bit(a.0, a.1), bit(b.0, b.1));
            let read = runs_on(&pair, &round.parts, [&a, &b], size);
            assert_eq!(read, runs_on(&pair, &round.parts, [&b, &a], size));
            read
        };
        let (start, end) = ((-0.15, -0.14), (0.14, 0.15));
        assert!(on((0, start), (0, end)));
        assert!(on((0, end), (1, start)) && on((47, end), (0, start)));
        assert!(!on((0, start), (2, end)) && !on((0, end), (2, start)));

        // Two stretches whose own directions differ by less than a right
        // angle, where the seam between them is a long way back along both.
        let mut back = layer(&pair, &[at(0.0), at(1.5), at(3.0)], 0.15, (1.0, 0.0));
        let near = |parts: &[Part]| {
            let of =
                |place: usize, of| Bit::new(&pair, (place, &parts[place].cell), sizes(of), size);
            runs_on(&pair, parts, [&of(0, end), &of(1, start)], size)
        };
        assert!(near(&back.parts));
        back.parts[0].seams[1] = sizes(start);
        back.parts[1].seams[0] = sizes(end);
        assert!(!near(&back.parts));
    }

    /// **What is read is what a classifier passes**: a least that stands just
    /// at the band's upper end is clear, and one under it is not.
    #[test]
    fn a_reading_is_clear_where_a_classifier_passes_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let clear = |x: f64| {
            let reading = Reading {
                least: Interval::point(x),
                at: Point3::new(0.0, 0.0, 0.0),
            };
            let passes = Interval::point(x)
                .sign_within(band)
                .is_ok_and(|read| read.sign.is_positive());
            assert_eq!(reading.is_clear(band), passes, "{x}");
            reading.is_clear(band)
        };
        let end = band.escalate();
        assert!(clear(end) && clear(end.next_up()));
        assert!(!clear(end.next_down()) && !clear(0.0) && !clear(-end));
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
                let never = |of: [&Surface<f64>; 2]| {
                    let near = lift(Vec3::new(2.0, 0.0, 0.5));
                    kinds_say_so(&[0, 1].map(|i| Support::of(of[i], sides[i], near).unwrap()))
                };
                assert!(never([&plane, s]) && never([s, &ball]));
                assert!(!never([&ring, &rod]) && !never([&cone, &ring]));
                assert!(!never([&ring, &ring]));
                assert_eq!(never([&rod, &cone]), sides[0] == sides[1]);
                assert_eq!(never([&rod, &rod]), sides[0] == sides[1]);
            }
        }
    }

    /// **No support bends away from the ball by more than its kind allows**,
    /// at a ball beside each: a sphere, a wall, a cone and a ring from outside
    /// do by just that, along the tightest way round, and the ring from
    /// inside by it beside its hole.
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
                let (a, z) = (f64::from(i % 16) * 0.4, f64::from(i / 16) / 3.0);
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
            (&cone, Outer, [2.0, 0.0, 1.0], true),
            (&ring, Outer, [4.0 + r, 0.0, 0.0], true),
            (&ring, Outer, [2.0 - r, 0.0, 0.0], true),
            (&ring, Inner, [4.0 - r, 0.0, 0.0], false),
            (&ring, Inner, [2.0 + r, 0.0, 0.0], true),
        ] {
            let x = lift(Vec3::new(near[0], near[1], near[2]));
            let it = Support::of(s, side, x).unwrap();
            // The ball that rests on it there.
            let size = it.value(x);
            let most = it.bends_away_at_most(size, x).unwrap();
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
        // Past its apex a cone's wall has no point under the ball.
        let past = lift(Vec3::new(0.5, 0.0, -2.0));
        let it = Support::of(&cone, Outer, lift(Vec3::new(2.0, 0.0, 1.0))).unwrap();
        assert!(it.bends_away_at_most(Interval::one(), past).is_none());
    }

    /// **What is read over a range of stations and sizes holds every ball in
    /// it**, to first order too, beside each kind of support; and the first
    /// order is the narrower over a short range, as its error goes with the
    /// square of that.
    #[test]
    fn what_is_read_over_a_range_holds_every_ball_in_it() {
        let ring = Surface::Torus {
            frame: frame([0.0; 3], Z, X),
            ring: geom::RingTorus::fixture(25.0, 5.0, Tol::witness()),
        };
        let cone = geom::Cone::at_apex(frame([9.0, 0.0, 0.0], X, Z), geom::ConeSlope::fixture(1.0));
        let ball = Surface::Sphere {
            frame: frame([0.0; 3], Z, X),
            radius: geom::Radius::fixture(10.0, Tol::witness()),
        };
        let shaft = round([0.0; 3], Z, X, 10.0);
        let pairs = [
            (
                &shaft,
                Outer,
                &round([0.0, 7.2, 0.0], X, Z, 3.0),
                Outer,
                [12.0, 7.2, 7.0],
            ),
            (&shaft, Inner, &Surface::Cone(cone), Outer, [9.0, 0.0, 2.0]),
            (
                &ball,
                Inner,
                &round([0.0; 3], Z, X, 3.0),
                Outer,
                [4.0, 0.0, 8.0],
            ),
            (
                &ring,
                Outer,
                &round([0.0; 3], X, Z, 2.0),
                Outer,
                [31.0, 3.0, 0.0],
            ),
            (
                &ring,
                Inner,
                &round([25.0, 0.0, 0.0], Z, X, 2.0),
                Outer,
                [27.5, 0.0, 3.5],
            ),
        ];
        for (i, (a, sa, b, sb, near)) in pairs.into_iter().enumerate() {
            let near = Vec3::new(near[0], near[1], near[2]);
            let pair =
                [(a, sa), (b, sb)].map(|(s, side)| Support::of(s, side, lift(near)).unwrap());
            let r = 0.7;
            let c = tube::settled(&pair, near, r).unwrap();
            let cell = Cell::new(&pair, c, 1.0, 0.02, (r, 0.02)).unwrap();
            let bit = |s, size| Bit::new(&pair, (0, &cell), s, size);
            let read = |s, size| {
                let bit = bit(s, size);
                let at = (bit.x, &bit.jets);
                let most = turned(&pair, (&cell, s), size, at).most;
                (most, first_order(&pair, (&cell, s), size, at).unwrap().0)
            };
            // How much wider the first order is than what it holds, over
            // the ranges `h` and `q` either way.
            let slack = |h: f64, q: f64| {
                let (most, whole) = read(sizes((-h, h)), sizes((r - q, r + q)));
                let mut seen = (f64::INFINITY, f64::NEG_INFINITY);
                for k in 0..25 {
                    let part = |k: i32| f64::from(k) * 0.5 - 1.0;
                    let (s, size) = (part(k % 5) * h, r + part(k / 5) * q);
                    let (one, all) = read(Interval::point(s), Interval::point(size));
                    assert!(
                        least(most) <= greatest(one) && least(one) <= greatest(most),
                        "{i}"
                    );
                    let rounding = 1e-9;
                    assert!(least(whole) < least(all) + rounding, "{i}");
                    assert!(greatest(all) < greatest(whole) + rounding, "{i}");
                    seen = (seen.0.min(least(all)), seen.1.max(greatest(all)));
                }
                whole.width() - (seen.1 - seen.0)
            };
            let _held = [slack(0.02, 0.0), slack(0.0, 0.02)];
            let (over, under) = (slack(0.02, 0.02), slack(0.005, 0.005));
            assert!(under < over / 10.0, "{i}: {over} and {under}");
        }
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
        let swept = [layer(&pair, &[c], 0.2, (3.0, 0.1))];
        // With no cut: the bound of the hole's kind settles it.
        assert!(of_itself(&pair, &swept, &mut Work(0)).is_ok());
    }

    /// **A band that folds in one half of a range is not passed over**,
    /// whichever half: of a cell's stations, or of its sizes. The balls are
    /// round the thin side of a hole of radius 3 through a shaft of 10.
    #[test]
    fn a_band_that_folds_in_one_half_of_a_range_is_not_passed_over() {
        let (shaft, hole) = (round([0.0; 3], Z, X, 10.0), round([0.0; 3], X, Z, 3.0));
        let (long, wide) = ((0.05, 0.001), (0.005, 0.02));
        let (yes, no) = (true, false);
        // The ball and its angle round the hole, how far the cell runs in
        // stations and in sizes, and whether the band folds at each end of
        // the stations, at the least size and the largest.
        for (r, a, (h, half), folded) in [
            (3.04, -0.04, long, [[yes, yes], [no, no]]),
            (3.04, 0.04, long, [[no, no], [yes, yes]]),
            (3.3, 0.15, wide, [[yes, no], [yes, no]]),
            (3.02, 0.02, wide, [[no, yes], [no, yes]]),
        ] {
            let (y, z) = ((3.0 + r) * f64::cos(a), (3.0 + r) * f64::sin(a));
            let near = Vec3::new(((10.0_f64 - r).powi(2) - y * y).sqrt(), y, z);
            let pair = [(&shaft, Inner), (&hole, Outer)]
                .map(|(s, side)| Support::of(s, side, lift(near)).unwrap());
            let layer = layer(&pair, &[near], h, (r, half));
            let cell = &layer.parts[0].cell;
            let folds = |s: f64, size: f64| {
                let size = Interval::point(r + size);
                let bit = Bit::new(&pair, (0, cell), Interval::point(s), size);
                let most = turned(&pair, (cell, bit.stations), size, (bit.x, &bit.jets)).most;
                assert!(least(most) > 1.0 || greatest(most) < 1.0, "{most:?}");
                least(most) > 1.0
            };
            let at = [-h, h].map(|s| [-half, half].map(|size| folds(s, size)));
            assert_eq!(at, folded, "{r} {a}");
            let bits = bits(&pair, &layer, layer.sizes);
            assert!(room(&pair, &bits, layer.sizes, &mut Work(FEW)).is_err());
        }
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
        let swept = |sizes: &[f64]| -> Vec<Swept> {
            sizes
                .iter()
                .map(|&r| layer(&pair(), &[center(r)], 0.01, (r, 0.001)))
                .collect()
        };
        let read = |sizes: &[f64]| {
            of_itself(&pair(), &swept(sizes), &mut Work(FEW)).map_err(|(shown, _)| shown)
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
