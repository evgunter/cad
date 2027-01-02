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
    /// The unit circle in four arcs.
    Quartered,
    /// The square of half-side 1 less the one of half-side 1/2.
    Hollow,
}

/// A loft of `shape` scaled by `radii`, one station a unit of height.
#[derive(Clone, Copy, Debug)]
struct Loft {
    shape: Shape,
    radii: &'static [f64],
    /// How much wider the third station is than `radii` says: a few ε, which
    /// the integrals leave out and allow for.
    off: f64,
}

const BARREL: Loft = Loft {
    shape: Shape::Square,
    radii: &[1.0, 1.4, 1.0],
    off: 0.0,
};
const WAIST: Loft = Loft {
    radii: &[1.4, 1.0, 1.4],
    ..BARREL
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
    off: 0.0,
};

/// A round loft with a knot at `z = 1.5`, where it is also widest.
const ROUND_KNOTTED: Loft = Loft {
    shape: Shape::Quartered,
    ..KNOTTED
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
        let station = |(i, &r): (usize, &f64)| -> Section {
            let r = if i == 2 { r + self.off } else { r };
            let outer: ProfileLoop<f64> = match self.shape {
                Shape::Square | Shape::Hollow => RawLoop::polygon(square(r)),
                Shape::Round => bulge_loop(vec![
                    (Point2::new(r, 0.0), 1.0),
                    (Point2::new(-r, 0.0), 1.0),
                ]),
                Shape::Quartered => {
                    let quarter = (std::f64::consts::PI / 8.0).tan();
                    let corners = [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)];
                    bulge_loop(corners.map(|(x, y)| (Point2::new(x, y), quarter)).to_vec())
                }
            };
            let mut loops = vec![outer];
            if self.shape == Shape::Hollow {
                let mut hole = square(0.5 * r);
                hole.reverse();
                loops.push(RawLoop::polygon(hole));
            }
            loops
        };
        let sections: Vec<Section> = self.radii.iter().enumerate().map(station).collect();
        #[allow(clippy::cast_precision_loss)]
        let heights: Vec<f64> = (0..self.radii.len()).map(|i| i as f64).collect();
        let loft = sweep::loft_body::<f64>(
            &sections,
            &stacked_at(&heights),
            &sweep::LoftMatch::InOrder,
            2,
            tol(),
        )
        .expect("the loft builds");
        finished("the loft", loft.body.into_body(), tol())
    }

    /// `(r, z, z')` at `v` in `[0, 1]`: the quadratic through three evenly
    /// spaced stations, or the quadratic spline of one knot through four, its
    /// parameters the mean of the chord lengths along each row of a wall's net.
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
        let second = |out: f64| {
            let slant = (1.0 + out * (b - a).powi(2)).sqrt();
            2.0 * slant / (2.0 * slant + 1.0)
        };
        // A quarter's rows are its two ends, `r` out, and between them the
        // corner of their tangents, `√2 r` out as a square's corner is.
        let t = match self.shape {
            Shape::Square | Shape::Hollow => second(2.0),
            Shape::Quartered => (2.0 * second(1.0) + second(2.0)) / 3.0,
            Shape::Round => panic!("a half circle's rows are not worked out here"),
        };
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
            Shape::Round | Shape::Quartered => clipped_disc(r, &lines),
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
            .flat_map(|w| midpoints(w[0], w[1], 20_000))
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

/// The area of the disc of radius `r` inside `lines`, each level or
/// upright in `x`.
fn clipped_disc(r: f64, lines: &[[f64; 3]]) -> f64 {
    let (mut from, mut to) = (-r, r);
    for &[a, b, c] in lines {
        assert!(b == 0.0, "a round loft is cut across x or z alone");
        if a > 0.0 {
            from = from.max(c / a);
        } else if a < 0.0 {
            to = to.min(c / a);
        } else if c > 0.0 {
            return 0.0;
        }
    }
    if to <= from {
        return 0.0;
    }
    let primitive = |x: f64| x * (r * r - x * x).max(0.0).sqrt() + r * r * (x / r).asin();
    primitive(to) - primitive(from)
}

/// What the midpoint rule here is off by at most, of a unit volume.
const MIDPOINT: f64 = 1e-7;

/// `body`'s volume and its half-width.
fn weighed(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let resolution = topo::test_support::pinned_resolution(tol());
    let got = topo::mass_properties(body, tol(), resolution)
        .unwrap_or_else(|e| panic!("{what} has a volume: {e:?}"))
        .enclosure;
    (got.volume, got.volume_pad)
}

/// The widest half-width a piece here may have, of its volume. An image read
/// over more than its edge widens the bracket to a quarter of the volume and
/// more, which holds any answer; the pieces' own go by ε, and stay under two
/// thirds of this at 1e-6 and at 1e-9.
///
fn widest() -> f64 {
    1e-6 + 3e4 * tol().eps()
}

/// `body` is `loft` inside `sides`, to a bracket that says so, and its mesh
/// closes: its half-width.
fn held(what: &str, body: &AtRestBody<f64>, loft: Loft, sides: &[Half]) -> f64 {
    let ((volume, pad), want) = (weighed(what, body), loft.volume(sides));
    assert!(
        (volume - want).abs() <= pad + MIDPOINT * want + 20.0 * loft.off.abs(),
        "{what}: {volume} ± {pad:e}, and the clipped sections integrate to {want}"
    );
    assert!(
        pad <= widest() * want,
        "{what}: ± {pad:e} says little of {want}"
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

/// **The integrals are the lofts'**: each whole loft weighs its own.
#[test]
fn each_loft_weighs_its_sections() {
    for loft in [BARREL, ROUND, HOLLOW, KNOTTED, ROUND_KNOTTED] {
        held(&format!("{loft:?}"), &loft.body(), loft, &[]);
    }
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

/// **A cut that clips a barrel's belly** leaves two of its walls a piece
/// between the cut and one straight corner edge.
///
/// Red against: a lane that refuses a loop of two edges, or that reads the
/// cut's image as its chord.
#[test]
fn a_cut_clips_a_barrels_belly() {
    cut_in_turn(BARREL, &[x_past(1.1)]);
    cut_in_turn(BARREL, &[leaning([1.0, 0.1, 0.15], [1.2, 0.0, 1.0])]);
}

/// **A loft cut upright past its waist, where the middle of the section is a
/// foot Newton rounds across the wall's middle line**
/// (`geom::NurbsSurface::invert_within`): each place builds both ways.
///
/// Red against: a chart cell proved to hold one foot held to its own edges
/// at the inversion's floor (each place refuses).
#[test]
fn a_cut_past_a_lofts_waist_builds_where_a_foot_rounds_across_the_wall() {
    for x in [1.02, 1.03, 1.045] {
        cut_in_turn(WAIST, &[x_past(x)]);
    }
}

/// **A round loft cut aslant through its walls' knot**, where they are also
/// widest: both halves build and hold their integrals at every ε.
///
/// Red against: a new edge whose bound on its distance from its faces reads
/// in the band there (at ε 1.37e-12 it read 4.8e-12 at this slope).
#[test]
fn a_round_loft_is_cut_aslant_through_its_knot() {
    cut_in_turn(ROUND_KNOTTED, &[leaning([0.4, 0.0, 1.0], [0.0, 0.0, 1.5])]);
}

/// **A round loft clipped across its seam**: each of its two rational walls
/// keeps a piece between the cut and a stretch of the seam.
///
/// Red against: a rational wall's two-edged piece refused or read short.
#[test]
fn a_cut_clips_a_round_loft_across_its_seam() {
    cut_in_turn(ROUND, &[x_past(1.2)]);
}

/// **A hollow loft clipped through its rims' own side of the bore**, so the
/// bore's walls keep two-edged pieces too.
///
/// Red against: the bore's piece added where it is to be taken.
#[test]
fn a_cut_clips_a_hollow_lofts_bore() {
    cut_in_turn(HOLLOW, &[x_past(0.5)]);
}

/// **A loft cut upright and then level**: the edge that the first cut left
/// spans part of its own curve after the second.
///
/// Red against: a lane that refuses an edge over part of its image, or that
/// reads the whole image for it.
#[test]
fn a_loft_is_cut_twice() {
    cut_in_turn(BARREL, &[x_past(0.3), z_past(0.7)]);
    cut_in_turn(ROUND, &[x_past(0.3), z_past(0.7)]);
}

/// **A clipped piece cut twice again**, across both of its edges.
///
/// Red against: a two-edged piece read over the whole of either image.
#[test]
fn a_clipped_belly_is_cut_again() {
    cut_in_turn(BARREL, &[x_past(1.1), z_past(0.7), y_past(0.4)]);
}

/// **A clipped piece with a knot of its wall inside it**: a leaning plane,
/// and upright ones, which meet each corner edge on either side of the knot
/// where that edge is flat.
///
/// Red against: an image that loses its knot, and a corner edge's crossing
/// refused for the slope rounding leaves at the knot.
#[test]
fn a_clipped_belly_holds_a_knot() {
    cut_in_turn(KNOTTED, &[leaning([1.0, 0.0, 0.2], [1.2, 0.0, 1.5])]);
    for c in [1.05, 1.2, 1.36] {
        cut_in_turn(KNOTTED, &[x_past(c)]);
    }
}

/// **Every upright cut of the knotted barrel, from its rims to its top.**
///
/// Red against: a corner edge's crossing refused where its slope at the knot
/// is rounding.
#[test]
fn a_knotted_barrel_is_clipped_at_every_depth() {
    for c in [1.05, 1.1, 1.15, 1.19, 1.21, 1.3, 1.36] {
        cut_in_turn(KNOTTED, &[x_past(c)]);
    }
}

/// **The knotted barrel a few ε off symmetric**, clipped upright: its corner
/// edges are flat a little to one side of the knot.
#[test]
fn a_nearly_symmetric_knotted_barrel_is_clipped() {
    for off in [-3.0, 0.3, 3.0] {
        let off = off * tol().eps();
        cut_in_turn(Loft { off, ..KNOTTED }, &[x_past(1.2)]);
    }
}

/// The widest half-width a thinning piece may have, of its volume.
const THIN: f64 = 0.03;

/// **A clipped piece thinning from 0.4 to 10 ε** holds its closed form, and
/// its mesh closes: at every zero while it is a millimetre wide, and on to
/// 1e6 ε at a fine one. Nearer the belly's top the cut may refuse, and only
/// as undecided whether the box's face passes the edge or touches it.
///
/// Red against: a thin piece's volume lost to its half-width's floor, or a
/// cut that builds a body of the wrong volume near the touch.
/// Pinned red at the least ε since PR 10478, refused uncertified: `work/sectarms/two-rows-moved-when-a-corner-is-cut-clear.md`.
#[test]
fn a_clipped_belly_thins_to_nothing() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_clipped_belly_thins_to_nothing",
        &[
            "1.37e-8 wide refuses as a near touch",
            "DescriptionUncertified",
            "ResidualExceeded",
        ],
        a_clipped_belly_thins_to_nothing_row,
    );
}

fn a_clipped_belly_thins_to_nothing_row() {
    let eps = tol().eps();
    let loft = BARREL.body();
    for width in [0.4, 1e-2, 1e-4, 1e4 * eps, 10.0 * eps] {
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
                    pad <= THIN * want,
                    "{width:e} wide: ± {pad:e} says little of {want:e}"
                );
                let mesh = mesh::tessellate(&piece, 0.05, tol()).expect("the piece tessellates");
                mesh::validate::check_mesh(&mesh)
                    .unwrap_or_else(|e| panic!("{width:e} wide: the mesh: {e:?}"));
            }
            Err(e) => {
                assert!(
                    width < (1e6 * eps).min(1e-3),
                    "{width:e} wide is no touch, and builds: {e:?}"
                );
                assert!(
                    matches!(e, BooleanError::Escalated(..)),
                    "{width:e} wide refuses as a near touch: {e:?}"
                );
            }
        }
    }
}
