//! **A round shape in fine facets imports, and is an operand; so is a bar
//! with a crown a few ε high** (DESIGN `[topology.conventions]`): a cone, a countersink or a cylinder whose
//! neighbouring facets are in the band between one plane and two. Each
//! facet stays a face, the volume is the polygon's own, and a union, a cut
//! and a split take the body, whose results export and import again.
//!
//! Lengths are in ε, at the sizes a few millimetres are at ε = 1e-6. A
//! facet's far corner stands about `r · (2π/n)² · cos(slope)` off its
//! neighbour's plane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, UnitVec3, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::test_support::{brick, finished};
use topo::{AtRestBody, BooleanResult, SplitPart, SplitPlane};

use crate::common::faceted::faceted;

fn tol() -> Tol {
    Tol::witness()
}

/// A frustum of `n` facets on `z = 0`, `r` to `s` in radius over `h`, all in
/// ε; a cone where `s` is 0.
#[derive(Clone, Copy, Debug)]
struct Round {
    r: f64,
    s: f64,
    h: f64,
    n: usize,
}

impl Round {
    const fn new(r: f64, s: f64, h: f64, n: usize) -> Self {
        Self { r, s, h, n }
    }

    /// Its radius at height `z`.
    fn at(self, z: f64) -> f64 {
        self.r + (self.s - self.r) * z / self.h
    }

    /// The volume between two heights, in ε³: a regular polygon's area is
    /// `n/2 · sin(2π/n)` of its radius squared.
    fn between(self, a: f64, b: f64) -> f64 {
        let n = self.n as f64;
        let area = 0.5 * n * (core::f64::consts::TAU / n).sin();
        let (p, q) = (self.at(a), self.at(b));
        area * (b - a) * (p * p + p * q + q * q) / 3.0
    }

    /// Its points, in metres, and its faces over them, the foot first.
    fn shell(self) -> (Vec<Point3<f64>>, Vec<Vec<usize>>) {
        let (n, eps) = (self.n, tol().eps());
        let ring = |r: f64, z: f64| {
            (0..n).map(move |i| {
                let (y, x) = (core::f64::consts::TAU * i as f64 / n as f64).sin_cos();
                Point3::new(r * x * eps, r * y * eps, z * eps)
            })
        };
        let mut points: Vec<_> = ring(self.r, 0.0).collect();
        let mut faces: Vec<Vec<usize>> = vec![(0..n).rev().collect()];
        let next = |i: usize| (i + 1) % n;
        if self.s > 0.0 {
            points.extend(ring(self.s, self.h));
            faces.push((n..2 * n).collect());
            faces.extend((0..n).map(|i| vec![i, next(i), n + next(i), n + i]));
        } else {
            points.push(Point3::new(0.0, 0.0, self.h * eps));
            faces.extend((0..n).map(|i| vec![i, next(i), n]));
        }
        (points, faces)
    }

    fn text(self, uncertainty: Option<f64>) -> String {
        let (points, faces) = self.shell();
        faceted(&points, &faces, uncertainty)
    }

    /// The body its file imports as, a face for each facet.
    fn body(self) -> AtRestBody<f64> {
        let body = import(&self.text(None)).unwrap_or_else(|e| panic!("{self:?}: {}", e.render()));
        let ends = if self.s > 0.0 { 2 } else { 1 };
        assert_eq!(body.faces().count(), self.n + ends, "{self:?}");
        holds(&format!("{self:?}"), &body, self.between(0.0, self.h));
        body
    }
}

fn import(text: &str) -> Result<AtRestBody<f64>, StepImportError> {
    match import_step(text, &ImportOptions::default(), tol())? {
        StepImport::Solid { body, .. } => Ok(body),
        StepImport::Wireframe { .. } => panic!("a solid"),
    }
}

/// How many pairs of `body`'s neighbours are not decided to be two
/// surfaces: what these rows are about.
fn not_two(body: &AtRestBody<f64>) -> usize {
    let band = Band::linear(tol()).unwrap();
    let read = topo::test_support::neighbours_by_value(body, band);
    read.one.len() + read.undecided.len()
}

/// `body` is a finished body of `volume` ε³.
fn holds(what: &str, body: &AtRestBody<f64>, volume: f64) {
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    let resolution = topo::test_support::pinned_resolution(tol());
    let read = topo::mass_properties(body, tol(), resolution).unwrap();
    let off = read.enclosure.volume / tol().eps().powi(3) / volume - 1.0;
    assert!(off.abs() < 1e-9, "{what}: {off:e} off its volume");
}

/// [`holds`], and so does the body its export imports as, face for face.
fn holds_and_returns(what: &str, body: &AtRestBody<f64>, volume: f64) {
    holds(what, body, volume);
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(body, &options, tol()).expect("the body exports");
    let back = import(&text).unwrap_or_else(|e| panic!("{what}, back: {}", e.render()));
    assert_eq!(back.faces().count(), body.faces().count(), "{what}, back");
    holds(&format!("{what}, back"), &back, volume);
}

/// A block in ε.
fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let eps = tol().eps();
    let [x, y, z] = [x, y, z].map(|(a, b)| (a * eps, b * eps));
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn made(what: &str, result: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The two parts of `body` either side of `z`, in ε, the lower first.
fn split(what: &str, body: &AtRestBody<f64>, z: f64) -> [AtRestBody<f64>; 2] {
    let plane = SplitPlane {
        origin: Point3::new(0.0, 0.0, z * tol().eps()),
        normal: UnitVec3::checked(Vec3::unit_z()),
    };
    let halves = topo::split(body, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    [halves.below, halves.above].map(|part| match part {
        SplitPart::Body(b) => b,
        SplitPart::Empty => panic!("{what}: a part is empty"),
    })
}

/// **Each imports with a face for each facet, at its polygon's volume.**
/// Red where two neighbours in the band refuse the import's merge or the
/// finished body.
#[test]
fn a_round_shape_in_fine_facets_imports_at_every_count() {
    let shapes = [
        Round::new(2000.0, 0.0, 5000.0, 80),
        Round::new(2000.0, 0.0, 5000.0, 100),
        Round::new(2000.0, 0.0, 5000.0, 200),
        Round::new(10_000.0, 0.0, 30_000.0, 240),
        Round::new(1000.0, 0.0, 5000.0, 64),
        Round::new(3000.0, 2000.0, 1000.0, 100),
        Round::new(4000.0, 2600.0, 1000.0, 100),
        Round::new(3000.0, 2000.0, 1000.0, 200),
        Round::new(2000.0, 2000.0, 5000.0, 80),
        Round::new(2000.0, 2000.0, 5000.0, 100),
        Round::new(2000.0, 2000.0, 5000.0, 200),
        // From here each facet lies within ε of the next one's plane.
        Round::new(2000.0, 0.0, 5000.0, 400),
        Round::new(3000.0, 2000.0, 1000.0, 400),
        Round::new(2000.0, 2000.0, 5000.0, 400),
    ];
    for shape in shapes {
        // At 80 facets each is decided two from the next, and the finer
        // shapes' neighbours are none of them decided so.
        let want = if shape.n == 80 { 0 } else { shape.n };
        assert_eq!(not_two(&shape.body()), want, "{shape:?}");
    }
}

/// `shape`'s body is an operand: a union with a block its base stands on, a
/// split square to its axis, and, where `cut` says so, a block that covers
/// its top cut away. Every result holds its volume and comes back from its
/// own file.
fn is_an_operand(shape: Round, cut: bool) {
    let (body, Round { r, h, .. }) = (shape.body(), shape);
    let whole = shape.between(0.0, h);
    let wide = 3.0 * r;

    let what = format!("{shape:?} on a block");
    let foot = block((-wide, wide), (-wide, wide), (-h, 0.0));
    let stood = made(&what, topo::union(&body, &foot, tol()));
    holds_and_returns(&what, &stood, whole + 4.0 * wide * wide * h);

    let mid = 0.5 * h;
    let what = format!("{shape:?} split");
    let [below, above] = split(&what, &body, mid);
    holds_and_returns(&format!("{what}, below"), &below, shape.between(0.0, mid));
    holds_and_returns(&format!("{what}, above"), &above, shape.between(mid, h));

    if cut {
        let what = format!("{shape:?} cut");
        let over = block((-wide, wide), (-wide, wide), (mid, 2.0 * h));
        let left = made(&what, topo::subtract(&body, &over, tol()));
        holds_and_returns(&what, &left, shape.between(0.0, mid));
    }
}

/// **Each shape is an operand** ([`is_an_operand`]). *Not yet*: a cut that
/// crosses the countersink's facets, which refuses
/// (`work/lever/a-union-with-a-part-sunk-into-fine-facets-refuses-on-which-side-a-sector-enters.md`).
#[test]
fn a_round_shape_in_fine_facets_is_an_operand() {
    is_an_operand(Round::new(2000.0, 0.0, 5000.0, 100), true);
    is_an_operand(Round::new(3000.0, 2000.0, 1000.0, 100), false);
    is_an_operand(Round::new(2000.0, 2000.0, 5000.0, 100), true);
}

/// **A file is read at the uncertainty it states**: a cone a thousand times
/// the size, whose facets stand in the band of that file's own width and well
/// past the run's.
#[test]
fn a_cone_in_fine_facets_imports_at_its_files_own_uncertainty() {
    let coarse = 1000.0;
    let cone = Round::new(2000.0 * coarse, 0.0, 5000.0 * coarse, 100);
    let body =
        import(&cone.text(Some(coarse * tol().eps()))).unwrap_or_else(|e| panic!("{}", e.render()));
    assert_eq!(body.faces().count(), 101);
    holds("a coarser file", &body, cone.between(0.0, cone.h));
}

/// **A facet stated as two faces beside neighbours in the band**: a cone of
/// 100 facets, one of them cut from the middle of its foot to the tip, its
/// halves on two records of one plane. The cone's records are one set that
/// none holds, so the halves stay two like any other neighbours.
#[test]
fn a_cone_with_one_facet_in_two_halves_imports_with_both() {
    let cone = Round::new(2000.0, 0.0, 5000.0, 100);
    let (mut points, mut faces) = cone.shell();
    let (foot, first, tip) = (points.len(), 0, cone.n);
    points.push(points[first] + (points[first + 1] - points[first]) * 0.5);
    let side = faces.iter().position(|f| *f == [first, first + 1, tip]);
    faces[side.expect("the first facet")] = vec![first, foot, tip];
    faces.push(vec![foot, first + 1, tip]);
    let base = faces[0].iter().position(|&p| p == first).unwrap();
    faces[0].insert(base, foot);
    let body = import(&faceted(&points, &faces, None)).unwrap_or_else(|e| panic!("{}", e.render()));
    assert_eq!(body.faces().count(), cone.n + 2);
    holds("a facet in two", &body, cone.between(0.0, cone.h));
}

/// **A cone of 240 facets, 20 000ε in radius, cut at three tip radii**: the
/// facets of the tip are narrower the nearer it is cut, down to neighbours
/// that all lie within ε of each other's planes. Each tip comes back from
/// its own file.
#[test]
fn a_cone_of_fine_facets_is_cut_near_its_tip() {
    let cone = Round::new(20_000.0, 0.0, 40_000.0, 240);
    let body = cone.body();
    for tip in [10_000.0, 2000.0, 1400.0] {
        let z = cone.h * (1.0 - tip / cone.r);
        let what = format!("a tip of {tip}ε");
        let [below, above] = split(&what, &body, z);
        assert_eq!(above.faces().count(), 241, "{what}");
        holds(&format!("{what}, below"), &below, cone.between(0.0, z));
        let volume = cone.between(z, cone.h);
        holds_and_returns(&what, &above, volume);
    }
}

/// The outline of a bar whose top is two slopes, each `w` wide and falling
/// by `t` to its side, and whose sides stand square to the slopes and end
/// `deep` along them; and its area.
fn crowned(w: f64, fold: f64, deep: f64) -> ([(f64, f64); 5], f64) {
    let (edge, foot) = ((w, -w * fold.tan()), {
        let (s, c) = fold.sin_cos();
        (w - deep * s, -w * fold.tan() - deep * c)
    });
    let section = [(0.0, 0.0), (-edge.0, edge.1), (-foot.0, foot.1), foot, edge];
    let area = (0..5)
        .map(|i| {
            let (p, q) = (section[i], section[(i + 1) % 5]);
            0.5 * (p.0 * q.1 - q.0 * p.1)
        })
        .sum();
    (section, area)
}

/// The prism over a loop of the xy plane, from `z` to `z + long`, in ε.
fn bar(corners: &[(f64, f64)], z: f64, long: f64) -> AtRestBody<f64> {
    let eps = tol().eps();
    let corners = corners
        .iter()
        .map(|&(x, y)| (Point2::new(x * eps, y * eps), 0.0));
    let body = sweep::test_support::prism_at(corners.collect(), z * eps, long * eps, tol());
    finished("a bar", body, tol())
}

/// **A bar with a crown a few ε high builds by both routes** and is an
/// operand: one `intersect` of a shallow roof with a narrow bar, and a file
/// that states it. Its two tops fold by a few degrees and the far edge of
/// each stands in the band off the other's plane, so they are two faces.
#[test]
fn a_bar_with_a_low_crown_builds_and_imports_and_is_an_operand() {
    let (long, deep) = (2e4, 1e3);
    for (w, degrees) in [(100.0, 2.0f64), (200.0, 1.0), (2000.0, 0.1)] {
        let fold = degrees.to_radians();
        let ([top, left, low_left, low_right, right], area) = crowned(w, fold, deep);
        let volume = area * long;
        let what = format!("{w}ε at {degrees}°");

        let (big, t) = (40.0 * w, fold.tan());
        let under = -big * t - 5.0 * deep;
        let roof = [
            (-big, under),
            (big, under),
            (big, -big * t),
            (0.0, 0.0),
            (-big, -big * t),
        ];
        // The sides run on past each slope's edge.
        let past = |(x, y): (f64, f64)| {
            let (s, c) = fold.sin_cos();
            (x + deep * s * x.signum(), y + deep * c)
        };
        let walls = [low_left, low_right, past(right), past(left)];
        let met = topo::intersect(
            &bar(&roof, 0.0, long),
            &bar(&walls, -long, 3.0 * long),
            tol(),
        );
        let met = made(&what, met);

        let section = [top, left, low_left, low_right, right];
        let eps = tol().eps();
        let points: Vec<_> = [0.0, long]
            .into_iter()
            .flat_map(|z| section.map(|(x, y)| Point3::new(x * eps, y * eps, z * eps)))
            .collect();
        let mut faces: Vec<Vec<usize>> = vec![(0..5).rev().collect(), (5..10).collect()];
        faces.extend((0..5).map(|i| {
            let j = (i + 1) % 5;
            vec![i, j, 5 + j, 5 + i]
        }));
        let read = import(&faceted(&points, &faces, None));
        let read = read.unwrap_or_else(|e| panic!("{what}: {}", e.render()));

        for (route, body) in [("met", met), ("read", read)] {
            let what = format!("{what}, {route}");
            assert_eq!(body.faces().count(), 7, "{what}");
            assert_eq!(not_two(&body), 1, "{what}: the two tops");
            holds_and_returns(&what, &body, volume);
            let slab = |z| block((-3.0 * w - deep, 3.0 * w + deep), (-3.0 * deep, deep), z);
            let across = (6.0 * w + 2.0 * deep) * 4.0 * deep;
            let stood = made(&what, topo::union(&body, &slab((-deep, 0.0)), tol()));
            holds_and_returns(&what, &stood, volume + across * deep);
            let cut = slab((0.25 * long, 0.5 * long));
            let left = made(&what, topo::subtract(&body, &cut, tol()));
            holds_and_returns(&what, &left, 0.75 * volume);
            let [below, above] = split(&what, &body, 0.25 * long);
            holds_and_returns(&what, &below, 0.25 * volume);
            holds_and_returns(&what, &above, 0.75 * volume);
        }
    }
}
