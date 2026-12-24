//! **A loft's wall that cuts have clipped to two edges, or whose edges span
//! part of the curve they were cut from, has its volume**: each piece holds,
//! within the half-width the kernel states for it, the integral of the loft's
//! own cross-sections clipped by the same planes, and its mesh closes.
//!
//! The lofts are squares and circles of half-width `r(z)` through stations
//! at `z = 0, 1, 2, …`, skinned at degree 2. Similar sections skin to
//! similar sections, so each piece's volume is
//! `∫ area(section(v) ∩ half-planes) z'(v) dv`, computed here with no kernel
//! reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::Section;
use sweep::test_support::{finished, prism_on, stacked_at};
use topo::{AtRestBody, BooleanError};

fn tol() -> Tol {
    Tol::witness()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// The square of half-side 1.
    Square,
    /// The unit circle: two walls, their seams at `y = 0`.
    Round,
    /// The square of half-side 1 less the one of half-side 1/2.
    Hollow,
}

/// A loft of `shape` scaled by `radii`, one station a unit of height.
#[derive(Clone, Copy, Debug)]
struct Loft {
    shape: Shape,
    radii: &'static [f64],
}

const BARREL: Loft = Loft {
    shape: Shape::Square,
    radii: &[1.0, 1.4, 1.0],
};
const ROUND: Loft = Loft {
    shape: Shape::Round,
    ..BARREL
};
const HOLLOW: Loft = Loft {
    shape: Shape::Hollow,
    ..BARREL
};
/// Four stations at degree 2: the walls carry a knot at `z = 1.5`.
const KNOTTED: Loft = Loft {
    shape: Shape::Square,
    radii: &[1.0, 1.4, 1.4, 1.0],
};

/// The half space `n · (x − p) ≥ 0`.
#[derive(Clone, Copy, Debug)]
struct Half {
    n: [f64; 3],
    p: [f64; 3],
}

impl Half {
    fn flipped(self) -> Self {
        Self {
            n: self.n.map(|c| -c),
            p: self.p,
        }
    }

    /// A block over the half space, wide enough to hold any loft here.
    fn block(self) -> AtRestBody<f64> {
        let at = |s: [f64; 3]| Vec3::new(s[0], s[1], s[2]);
        let band = Band::linear(tol()).unwrap();
        let reading = geom_core::test_support::StandIn::Reading;
        let aim = UnitVec3::new(at(self.n), reading, band).unwrap();
        let roll = if self.n[0].abs() < 0.9 * at(self.n).norm() {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let origin = Point3::new(self.p[0], self.p[1], self.p[2]);
        let frame = RigidMotion::from_aim_and_reference(origin, aim, roll, reading, band).unwrap();
        let corners = [(-7.0, -7.1), (7.2, -7.1), (7.2, 7.3), (-7.0, 7.3)]
            .map(|(x, y)| (Point2::new(x, y), 0.0));
        let block = prism_on(SketchPlane::from_frame(frame), corners.to_vec(), 9.0, tol());
        finished("a half space's block", block, tol())
    }
}

const fn x_past(c: f64) -> Half {
    Half {
        n: [1.0, 0.0, 0.0],
        p: [c, 0.0, 0.0],
    }
}
const fn y_past(c: f64) -> Half {
    Half {
        n: [0.0, 1.0, 0.0],
        p: [0.0, c, 0.0],
    }
}
const fn z_past(c: f64) -> Half {
    Half {
        n: [0.0, 0.0, 1.0],
        p: [0.0, 0.0, c],
    }
}

/// `n` midpoints of `[a, b]`, and the step between them.
fn midpoints(a: f64, b: f64, n: u32) -> impl Iterator<Item = (f64, f64)> {
    let h = (b - a) / f64::from(n);
    (0..n).map(move |k| (a + h * (f64::from(k) + 0.5), h))
}

impl Loft {
    fn body(self) -> AtRestBody<f64> {
        let square = |half: f64| {
            [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| Point2::new(x, y))
        };
        let station = |&r: &f64| -> Section {
            let outer: ProfileLoop<f64> = match self.shape {
                Shape::Square | Shape::Hollow => RawLoop::polygon(square(r)),
                Shape::Round => bulge_loop(vec![
                    (Point2::new(r, 0.0), 1.0),
                    (Point2::new(-r, 0.0), 1.0),
                ]),
            };
            let mut loops = vec![outer];
            if self.shape == Shape::Hollow {
                let mut hole = square(0.5 * r);
                hole.reverse();
                loops.push(RawLoop::polygon(hole));
            }
            loops
        };
        let sections: Vec<Section> = self.radii.iter().map(station).collect();
        #[allow(clippy::cast_precision_loss)]
        let heights: Vec<f64> = (0..self.radii.len()).map(|i| i as f64).collect();
        let loft = sweep::loft_body::<f64>(&sections, &stacked_at(&heights), 2, tol())
            .expect("the loft builds");
        finished("the loft", loft.body.into_body(), tol())
    }

    /// `(r, z, z')` at `v` in `[0, 1]`: the quadratic through three evenly
    /// spaced stations, or the quadratic spline of one knot through four, its
    /// parameters the corner rail's chord lengths.
    fn at(self, v: f64) -> (f64, f64, f64) {
        let quadratic = |c: [f64; 3], t: f64| {
            let s = 1.0 - t;
            let value = c[0] * s * s + 2.0 * c[1] * s * t + c[2] * t * t;
            let slope = 2.0 * (s * (c[1] - c[0]) + t * (c[2] - c[1]));
            (value, slope)
        };
        if let &[a, b, c] = self.radii {
            let (r, _) = quadratic([a, 2.0 * b - 0.5 * (a + c), c], v);
            return (r, 2.0 * v, 2.0);
        }
        let &[a, b, c, d] = self.radii else {
            panic!("three stations or four")
        };
        assert!(a == d && b == c, "the four stations are symmetric");
        // Bézier halves joined smoothly at v = 1/2, symmetric about it: `r`
        // is flat there, `z` is 3/2, and each passes its second station at
        // `v = u`.
        let slant = (1.0 + 2.0 * (b - a).powi(2)).sqrt();
        let t = 2.0 * slant / (2.0 * slant + 1.0);
        let s = 1.0 - t;
        let r_mid = (b - a * s * s) / (2.0 * s * t + t * t);
        let z_in = (1.0 - 1.5 * t * t) / (2.0 * s * t);
        let low = v <= 0.5;
        let w = if low { 2.0 * v } else { 2.0 - 2.0 * v };
        let (r, _) = quadratic([a, r_mid, r_mid], w);
        let (z, dz) = quadratic([0.0, z_in, 1.5], w);
        (r, if low { z } else { 3.0 - z }, 2.0 * dz)
    }

    /// The section's area at `v` inside every one of `sides`.
    fn area(self, v: f64, sides: &[Half]) -> f64 {
        let (r, z, _) = self.at(v);
        // Each side cut to the section's plane: `a·x + b·y ≥ c`.
        let lines: Vec<[f64; 3]> = sides
            .iter()
            .map(|h| {
                let c = h.n[0] * h.p[0] + h.n[1] * h.p[1] + h.n[2] * (h.p[2] - z);
                [h.n[0], h.n[1], c]
            })
            .collect();
        match self.shape {
            Shape::Square => clipped_square(r, &lines),
            Shape::Hollow => clipped_square(r, &lines) - clipped_square(0.5 * r, &lines),
            Shape::Round => clipped_disc(r, &lines),
        }
    }

    /// The loft's volume inside every one of `sides`.
    fn volume(self, sides: &[Half]) -> f64 {
        // The integrand breaks at the knot and at each level side.
        let mut breaks = vec![0.0, 0.5, 1.0];
        for h in sides.iter().filter(|h| h.n[0] == 0.0 && h.n[1] == 0.0) {
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if self.at(mid).1 < h.p[2] {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            breaks.push(lo);
        }
        breaks.sort_by(f64::total_cmp);
        breaks
            .windows(2)
            .flat_map(|w| midpoints(w[0], w[1], 4_000))
            .map(|(v, h)| self.area(v, sides) * self.at(v).2 * h)
            .sum()
    }
}

/// The area of the square of half-side `r` inside `lines`.
fn clipped_square(r: f64, lines: &[[f64; 3]]) -> f64 {
    let mut kept = vec![(-r, -r), (r, -r), (r, r), (-r, r)];
    for &[a, b, c] in lines {
        let side = |p: (f64, f64)| a * p.0 + b * p.1 - c;
        let mut next = Vec::new();
        for (i, &p) in kept.iter().enumerate() {
            let q = kept[(i + 1) % kept.len()];
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                next.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                next.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
            }
        }
        kept = next;
    }
    let twice: f64 = (0..kept.len())
        .map(|i| {
            let (p, q) = (kept[i], kept[(i + 1) % kept.len()]);
            p.0 * q.1 - p.1 * q.0
        })
        .sum();
    0.5 * twice
}

/// The area of the disc of radius `r` inside `lines`, by strips across `x`
/// at even angles; a line upright in `x` bounds the strips' range.
fn clipped_disc(r: f64, lines: &[[f64; 3]]) -> f64 {
    let quarter = core::f64::consts::FRAC_PI_2;
    let (mut from, mut to) = (-quarter, quarter);
    let mut slanted = Vec::new();
    for &[a, b, c] in lines {
        if a == 0.0 && b == 0.0 {
            if c > 0.0 {
                return 0.0;
            }
        } else if b == 0.0 {
            let t = (c / a / r).clamp(-1.0, 1.0).asin();
            if a > 0.0 {
                from = from.max(t);
            } else {
                to = to.min(t);
            }
        } else {
            slanted.push([a, b, c]);
        }
    }
    let primitive = |t: f64| 0.5 * r * r * (t + t.sin() * t.cos());
    if to <= from {
        return 0.0;
    }
    if slanted.is_empty() {
        return 2.0 * (primitive(to) - primitive(from));
    }
    midpoints(from, to, 400)
        .map(|(t, h)| {
            let (x, half) = (r * t.sin(), r * t.cos());
            let (mut lo, mut hi) = (-half, half);
            for [a, b, c] in &slanted {
                let y = (c - a * x) / b;
                if *b > 0.0 {
                    lo = lo.max(y);
                } else {
                    hi = hi.min(y);
                }
            }
            (hi - lo).max(0.0) * half * h
        })
        .sum()
}

/// What this file's integrals are off by at most, `MIDPOINT` a unit volume.
const MIDPOINT: f64 = 2e-6;

/// `body`'s volume and its half-width.
fn weighed(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let resolution = topo::test_support::pinned_resolution(tol());
    let got = topo::mass_properties(body, tol(), resolution)
        .unwrap_or_else(|e| panic!("{what} has a volume: {e:?}"))
        .enclosure;
    (got.volume, got.volume_pad)
}

/// `body` is `loft` inside `sides`, and its mesh closes: its half-width.
fn held(what: &str, body: &AtRestBody<f64>, loft: Loft, sides: &[Half]) -> f64 {
    let ((volume, pad), want) = (weighed(what, body), loft.volume(sides));
    assert!(
        (volume - want).abs() <= pad + MIDPOINT * want,
        "{what}: {volume} ± {pad:e}, and the clipped sections integrate to {want}"
    );
    let mesh = mesh::tessellate(body, 0.05, tol()).expect("the piece tessellates");
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
    pad
}

/// `body` in common with the half space.
fn meet(body: &AtRestBody<f64>, side: Half) -> Result<AtRestBody<f64>, BooleanError> {
    let cut = topo::intersect(body, &side.block(), tol())?;
    Ok(cut.body().expect("never empty").body.clone())
}

/// `body` less the half space.
fn less(body: &AtRestBody<f64>, side: Half) -> Result<AtRestBody<f64>, BooleanError> {
    let cut = topo::subtract(body, &side.block(), tol())?;
    Ok(cut.body().expect("never empty").body.clone())
}

/// **Cuts `loft` by `sides` in turn**, the last one both ways: every body on
/// the way holds its integral, and the last two sum to the one they halve.
fn cut_in_turn(loft: Loft, sides: &[Half]) {
    let what = format!("{loft:?} by {sides:?}");
    let build = |r: Result<_, BooleanError>| r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let (&last, before) = sides.split_last().expect("a cut");
    let mut whole = loft.body();
    for (i, &side) in before.iter().enumerate() {
        whole = build(meet(&whole, side));
        held(&what, &whole, loft, &sides[..=i]);
    }
    let (kept, rest) = (build(meet(&whole, last)), build(less(&whole, last)));
    let mut other = before.to_vec();
    other.push(last.flipped());
    held(&what, &kept, loft, sides);
    held(&what, &rest, loft, &other);
    let [(a, pa), (b, pb), (w, pw)] = [&kept, &rest, &whole].map(|b| weighed(&what, b));
    assert!(
        (a + b - w).abs() <= pa + pb + pw + 1e-12 * w,
        "{what}: the halves {a} and {b} sum to {w}"
    );
}

/// A plane leaning off upright, `n` its normal through `p`.
const fn leaning(n: [f64; 3], p: [f64; 3]) -> Half {
    Half { n, p }
}

/// **A cut that clips a barrel's belly** leaves a wall bounded by the cut
/// and the wall's rims, or by two edges alone where it clears the rims:
/// through the rims' own side, 1 mm past it, a third of the way out, 1 cm
/// from the top, and leaning.
///
/// Red against: a lane that refuses a loop of two chart images, or that
/// reads the image between them as its chord.
#[test]
fn a_cut_clips_a_barrels_belly() {
    for c in [1.0, 1.001, 1.1, 1.39] {
        cut_in_turn(BARREL, &[x_past(c)]);
    }
    cut_in_turn(BARREL, &[leaning([1.0, 0.1, 0.15], [1.2, 0.0, 1.0])]);
}

/// **A round loft clipped across its seam**, so each of the two walls keeps
/// a piece whose edges are the cut and a stretch of the seam.
///
/// Red against: a rational wall's two-edged piece refused or read short.
#[test]
fn a_cut_clips_a_round_loft_across_its_seam() {
    cut_in_turn(ROUND, &[x_past(1.2)]);
}

/// **A hollow loft clipped at the bore's rim side and through its belly.**
///
/// Red against: the bore's two-edged piece added where it is to be taken.
#[test]
fn a_cut_clips_a_hollow_lofts_bore() {
    for c in [0.5, 0.6] {
        cut_in_turn(HOLLOW, &[x_past(c)]);
    }
}

/// **A clipped piece with a knot of its wall inside it**, and a wall cut
/// twice either side of that knot.
///
/// Red against: a part of an image that loses the knots inside it.
#[test]
fn a_knotted_wall_is_clipped_and_cut_twice() {
    cut_in_turn(KNOTTED, &[leaning([1.0, 0.0, 0.2], [1.2, 0.0, 1.5])]);
    cut_in_turn(KNOTTED, &[x_past(0.3), z_past(0.7)]);
}

/// **A barrel cut upright and then level, or level and then upright**, and
/// a third time across both cuts: the edge an earlier cut left spans part
/// of its own curve after the next.
///
/// Red against: a lane that refuses an edge over part of its image, or that
/// reads the whole image for it.
#[test]
fn a_barrel_is_cut_two_and_three_times() {
    cut_in_turn(BARREL, &[x_past(0.3), z_past(0.7), y_past(0.4)]);
    cut_in_turn(BARREL, &[z_past(0.7), x_past(0.3)]);
}

/// **The same of a round loft and of a hollow one**, and two leaning cuts.
#[test]
fn a_round_loft_and_a_hollow_one_are_cut_twice() {
    cut_in_turn(ROUND, &[x_past(0.3), z_past(0.7)]);
    cut_in_turn(HOLLOW, &[x_past(0.3), z_past(0.7)]);
    let first = leaning([1.0, 0.1, 0.15], [0.3, 0.0, 1.0]);
    cut_in_turn(BARREL, &[first, leaning([0.1, 0.2, 1.0], [0.0, 0.0, 0.7])]);
}

/// **A clipped piece cut again**, across both of its edges.
///
/// Red against: a two-edged loop read over the whole of either image.
#[test]
fn a_clipped_belly_is_cut_again() {
    cut_in_turn(BARREL, &[x_past(1.1), z_past(0.7), y_past(0.4)]);
}

/// **A clipped piece thinning from 0.4 to 10 ε** holds its closed form for
/// as long as the cut builds; where the cut is too near the belly's top to
/// tell it from touching, it refuses by name and no body comes out.
///
/// Red against: a thin piece's volume lost to its half-width's floor, or a
/// cut that builds a body of the wrong volume near the touch.
#[test]
fn a_clipped_belly_thins_to_nothing() {
    let eps = tol().eps();
    let loft = BARREL.body();
    let mut held_to = f64::INFINITY;
    for width in [0.4, 1e-2, 1e-4, 1e4 * eps, 1e2 * eps, 10.0 * eps] {
        // On the piece `r − c = width − 0.4 s²` and the section is `2 r`
        // wide, `s` the height off the middle.
        let s = (width / 0.4).sqrt();
        let want = 4.0
            * (1.4 * width * s - 0.4 * (1.4 + width) * s.powi(3) / 3.0 + 0.16 * s.powi(5) / 5.0);
        match meet(&loft, x_past(1.4 - width)) {
            Ok(piece) => {
                let (volume, pad) = weighed("the clipped piece", &piece);
                assert!(
                    (volume - want).abs() <= pad + 1e-9 * want,
                    "{width:e} wide: {volume:e} ± {pad:e} against {want:e}"
                );
                assert!(
                    pad < want,
                    "{width:e} wide: ± {pad:e} says nothing of {want:e}"
                );
                held_to = held_to.min(width);
            }
            Err(e) => assert!(
                !matches!(e, BooleanError::ResultInvalid { .. }),
                "{width:e} wide refuses at its cut, not at its result: {e:?}"
            ),
        }
    }
    assert!(held_to <= 1e-2, "the cut builds a centimetre from the top");
}
