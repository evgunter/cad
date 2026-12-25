//! **A torus face's closed form against sums of its own**: area and flux of
//! faces between parallels and meridians, about points on and off the axis,
//! by either bit and either way round, each against a quadrature of the
//! position's normal part written here from the torus's parametrisation.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Frame, RingTorus, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{FaceContribution, LoopEdge, PropsError, curved_face_about};
use geom_core::{Band, Point3, Size, Tol, Vec3};
use std::f64::consts::{PI, TAU};

const MAJOR: f64 = 1.5;
const MINOR: f64 = 0.5;

/// A rectangle of the chart, `u` then `v`, counterclockwise.
type Rect = [f64; 4];

struct Donut {
    o: Point3<f64>,
    k: Vec3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
}

impl Donut {
    fn at(o: Point3<f64>) -> Self {
        // 3-4-5 axes, so the frame is the numbers it says.
        let k = Vec3::new(0.6, 0.0, 0.8);
        let x = Vec3::new(0.8, 0.0, -0.6);
        Self {
            o,
            k,
            x,
            y: k.cross(x),
        }
    }
    fn radial(&self, u: f64) -> Vec3<f64> {
        self.x * u.cos() + self.y * u.sin()
    }
    fn surface(&self) -> Surface<f64> {
        Surface::Torus {
            frame: Frame::new(self.o, self.k, self.x),
            ring: RingTorus::fixture(MAJOR, MINOR, Tol::witness()),
        }
    }
    fn edge(&self, circle: Curve3<f64>, t: (f64, f64), tags: (u32, u32)) -> LoopEdge<f64> {
        let (t0, t1) = if t.0 < t.1 { t } else { (t.1, t.0) };
        LoopEdge::hand_built(circle, t0, t1, t.0 < t.1, tags.0, tags.1)
    }
    /// The parallel at `v` and the meridian at `u`, each walked as told, its
    /// carrier's parameter `turns` whole turns on.
    fn parallel(&self, v: f64, (a, b): (f64, f64), turns: f64, tags: (u32, u32)) -> LoopEdge<f64> {
        let radius = Size::fixture(MAJOR + MINOR * v.cos());
        let circle = Curve3::circle(self.o + self.k * (MINOR * v.sin()), self.k, radius, self.x);
        self.edge(circle, (a + turns * TAU, b + turns * TAU), tags)
    }
    fn meridian(&self, u: f64, (a, b): (f64, f64), turns: f64, tags: (u32, u32)) -> LoopEdge<f64> {
        let r = self.radial(u);
        let circle = Curve3::circle(self.o + r * MAJOR, r.cross(self.k), Size::fixture(MINOR), r);
        self.edge(circle, (a + turns * TAU, b + turns * TAU), tags)
    }
    /// The loop round `rect`, one way or the other, started at its `first`
    /// edge, its four edges on the turns `turns`.
    fn round(
        &self,
        rect: Rect,
        ccw: bool,
        first: usize,
        turns: [f64; 4],
        tag: u32,
    ) -> Vec<LoopEdge<f64>> {
        let [u0, u1, v0, v1] = rect;
        let full = |a: f64, b: f64| ((b - a) - TAU).abs() < 1e-12;
        // The corners' vertices, one where the chart wraps.
        let id = |i: bool, j: bool| {
            let i = i && !full(u0, u1);
            let j = j && !full(v0, v1);
            tag + u32::from(i) + 2 * u32::from(j)
        };
        let (a, b, c, d) = (
            id(false, false),
            id(true, false),
            id(true, true),
            id(false, true),
        );
        let mut edges = if ccw {
            vec![
                self.parallel(v0, (u0, u1), turns[0], (a, b)),
                self.meridian(u1, (v0, v1), turns[1], (b, c)),
                self.parallel(v1, (u1, u0), turns[2], (c, d)),
                self.meridian(u0, (v1, v0), turns[3], (d, a)),
            ]
        } else {
            vec![
                self.meridian(u0, (v0, v1), turns[3], (a, d)),
                self.parallel(v1, (u0, u1), turns[2], (d, c)),
                self.meridian(u1, (v1, v0), turns[1], (c, b)),
                self.parallel(v0, (u1, u0), turns[0], (b, a)),
            ]
        };
        edges.rotate_left(first);
        edges
    }
    /// `(∫(x − about)·n dA, area)` over `rect`, `n` outward, by the midpoint
    /// rule, which is exact here past the first harmonics where a side wraps
    /// and refined by Richardson where not.
    fn sums(&self, [u0, u1, v0, v1]: Rect, about: Point3<f64>) -> (f64, f64) {
        // Gauss of five points on sixteen cells each way.
        let (x, w) = (
            [
                0.0,
                0.538_469_310_105_683_1,
                -0.538_469_310_105_683_1,
                0.906_179_845_938_664,
                -0.906_179_845_938_664,
            ],
            [
                0.568_888_888_888_888_9,
                0.478_628_670_499_366_47,
                0.478_628_670_499_366_47,
                0.236_926_885_056_189_08,
                0.236_926_885_056_189_08,
            ],
        );
        let nodes = |a: f64, b: f64| {
            let h = (b - a) / 16.0;
            (0..16).flat_map(move |i| {
                (0..5).map(move |k| (a + h * (f64::from(i) + 0.5 + 0.5 * x[k]), 0.5 * h * w[k]))
            })
        };
        let mut out = (0.0, 0.0);
        for (u, wu) in nodes(u0, u1) {
            for (v, wv) in nodes(v0, v1) {
                let r = self.radial(u);
                let n = r * v.cos() + self.k * v.sin();
                let p = self.o + r * MAJOR + n * MINOR;
                let da = MINOR * (MAJOR + MINOR * v.cos()) * wu * wv;
                out.0 += (p - about).dot(n) * da;
                out.1 += da;
            }
        }
        out
    }
}

/// The face between `outer` and `holes` (all counterclockwise as stated),
/// run with (`ccw`) or against, and read by either bit, is what the loops
/// bound or the rest of the torus.
fn holds(what: &str, outer: Rect, holes: &[Rect], turns: [f64; 4]) {
    let band = Band::linear(Tol::witness()).unwrap();
    let far = Point3::new(300.0, -70.0, 41.0);
    for o in [Point3::origin(), far] {
        let donut = Donut::at(o);
        let surface = donut.surface();
        for about in [
            o,
            o + Vec3::new(7.0, -3.0, 2.0),
            Point3::new(-20.0, 5.0, 9.0),
        ] {
            let whole = donut.sums([0.0, TAU, 0.0, TAU], about);
            let patch = holes.iter().fold(donut.sums(outer, about), |s, &h| {
                let h = donut.sums(h, about);
                (s.0 - h.0, s.1 - h.1)
            });
            for ccw in [true, false] {
                for first in 0..4 {
                    let mut loops = vec![donut.round(outer, ccw, first, turns, 0)];
                    let mut tag = 10;
                    loops.extend(holes.iter().map(|&h| {
                        tag += 10;
                        donut.round(h, !ccw, first, turns, tag)
                    }));
                    let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
                    // The bit that agrees with the loops, and there alone where
                    // there is a hole: the other names no face.
                    let agrees = if ccw {
                        FaceSense::ALONG
                    } else {
                        FaceSense::AGAINST
                    };
                    let read = |bit| {
                        curved_face_about(&surface, &slices, &[], bit, band, about)
                            .expect("a torus reads about a point")
                    };
                    let near = |got: FaceContribution<f64>, (flux, area): (f64, f64)| {
                        let scale = whole.1 * (1.0 + (about - o).norm());
                        assert!(
                            (got.flux - flux).abs() < 1e-12 * scale
                                && (got.area - area).abs() < 1e-12 * whole.1,
                            "{what}, ccw {ccw}, from edge {first}: {got:?} is ({flux}, {area})"
                        );
                    };
                    let sign = if ccw { 1.0 } else { -1.0 };
                    near(read(agrees).unwrap(), (sign * patch.0, patch.1));
                    let other = if ccw {
                        FaceSense::AGAINST
                    } else {
                        FaceSense::ALONG
                    };
                    if holes.is_empty() {
                        near(
                            read(other).unwrap(),
                            (-sign * (whole.0 - patch.0), whole.1 - patch.1),
                        );
                    } else {
                        assert!(
                            matches!(read(other), Err(PropsError::RingWoundWithFace)),
                            "{what}: {:?}",
                            read(other)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_patch_and_its_rest() {
    holds("a patch", [0.4, 1.3, 0.9, 2.2], &[], [0.0; 4]);
    holds("across both seams", [-0.5, 0.7, -0.4, 0.8], &[], [0.0; 4]);
    holds(
        "across the tube's far seam",
        [2.8, 3.9, 2.5, 4.4],
        &[],
        [0.0; 4],
    );
    holds("most of it", [0.1, 6.1, 0.2, 5.9], &[], [0.0; 4]);
    holds("a sliver", [0.4, 1.3, 0.9, 0.900_1], &[], [0.0; 4]);
}

#[test]
fn its_images_a_turn_away() {
    for turns in [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0, 1.0],
        [1.0, -1.0, 1.0, -1.0],
    ] {
        holds("a patch", [0.4, 1.3, 0.9, 2.2], &[], turns);
        holds("a band", [0.3, 0.3 + TAU, 0.9, 2.2], &[], turns);
        holds("a tube's band", [0.3, 1.9, 0.7, 0.7 + TAU], &[], turns);
        holds(
            "holed",
            [0.3, 0.3 + TAU, 0.9, 2.2],
            &[[1.0, 2.0, 1.0, 1.5]],
            turns,
        );
    }
}

#[test]
fn a_band_and_its_rest() {
    holds("a band", [0.3, 0.3 + TAU, 0.9, 2.2], &[], [0.0; 4]);
    holds(
        "a band's other",
        [0.3, 0.3 + TAU, 2.2, 0.9 + TAU],
        &[],
        [0.0; 4],
    );
    holds("a tube's band", [0.3, 1.9, 0.7, 0.7 + TAU], &[], [0.0; 4]);
    holds("a long tube", [0.3, 6.4, 0.7, 0.7 + TAU], &[], [0.0; 4]);
}

#[test]
fn faces_with_holes() {
    holds(
        "a patch",
        [0.4, 1.9, 0.9, 2.2],
        &[[0.5, 0.9, 1.0, 1.5], [1.1, 1.8, 1.2, 2.1]],
        [0.0; 4],
    );
    holds(
        "a band",
        [0.3, 0.3 + TAU, 0.9, 2.2],
        &[[1.0, 2.0, 1.0, 1.5]],
        [0.0; 4],
    );
    holds(
        "a band all but gone",
        [0.3, 0.3 + TAU, 0.9, 2.2],
        &[[0.31, 0.29 + TAU, 0.91, 2.19]],
        [0.0; 4],
    );
    // The loop winds both channels, and the face is the torus less a disc.
    let whole = [0.3, 0.3 + TAU, 0.7, 0.7 + TAU];
    holds(
        "the torus less one",
        whole,
        &[[1.0, 2.0, 1.0, 1.5]],
        [0.0; 4],
    );
    holds(
        "the torus less two",
        whole,
        &[[1.0, 2.0, 1.0, 1.5], [3.0, 6.0, 1.0, 6.5]],
        [0.0; 4],
    );
}

/// The rest round two patches, stated by their loops alone: either loop
/// first.
#[test]
fn the_rest_round_two_patches() {
    let band = Band::linear(Tol::witness()).unwrap();
    let donut = Donut::at(Point3::origin());
    let about = Point3::new(7.0, -3.0, 2.0);
    let (a, b) = ([0.4, 1.3, 0.9, 2.2], [3.0, 6.1, 0.4, 5.9]);
    let whole = donut.sums([0.0, TAU, 0.0, TAU], about);
    let (sa, sb) = (donut.sums(a, about), donut.sums(b, about));
    for pair in [[a, b], [b, a]] {
        for (bit, ccw, sign) in [
            (FaceSense::ALONG, false, 1.0),
            (FaceSense::AGAINST, true, -1.0),
        ] {
            let loops = [
                donut.round(pair[0], ccw, 0, [0.0; 4], 0),
                donut.round(pair[1], ccw, 0, [0.0; 4], 10),
            ];
            let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
            let got = curved_face_about(&donut.surface(), &slices, &[], bit, band, about)
                .unwrap()
                .unwrap();
            let want = (sign * (whole.0 - sa.0 - sb.0), whole.1 - sa.1 - sb.1);
            assert!(
                (got.flux - want.0).abs() < 1e-10 && (got.area - want.1).abs() < 1e-11,
                "{got:?} is {want:?}"
            );
            // Turned, it is two patches and no one face.
            let other = if bit == FaceSense::ALONG {
                FaceSense::AGAINST
            } else {
                FaceSense::ALONG
            };
            let turned =
                curved_face_about(&donut.surface(), &slices, &[], other, band, about).unwrap();
            assert!(
                matches!(turned, Err(PropsError::RingWoundWithFace)),
                "{turned:?}"
            );
        }
    }
}

/// What the closed form says where nothing, or next to nothing, is left
/// outside the loops, and the bit says that the face is that.
#[test]
fn a_rest_too_thin_to_be_a_face() {
    let band = Band::linear(Tol::witness()).unwrap();
    let donut = Donut::at(Point3::origin());
    for gap in [0.0, 1e-12, 1e-10] {
        for rect in [
            [0.3, 0.3 + TAU, 0.7, 0.7 + TAU - gap],
            [0.3, 0.3 + TAU - gap, 0.7, 0.7 + TAU],
        ] {
            let l = donut.round(rect, true, 0, [0.0; 4], 0);
            let got = curved_face_about(
                &donut.surface(),
                &[&l],
                &[],
                FaceSense::AGAINST,
                band,
                Point3::origin(),
            )
            .unwrap();
            println!("gap {gap:e}, v {}: {got:?}", rect[3] - rect[2]);
            assert!(got.is_err(), "a face of no area is told: {got:?}");
        }
    }
    let _ = PI;
}
