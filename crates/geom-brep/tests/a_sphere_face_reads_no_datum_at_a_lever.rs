//! **A sphere face reads no datum at a lever**
//! (`[geom-brep.face-anchored.shape]`). A sphere face's flux about the
//! world origin is `a·A⃗ + S(a)`: `A⃗` summed about the face's anchor `a`,
//! and the shape term `S(a) = ∫(x − a)·n dA` read in the face's own frame.
//! The centre, a radius from a small face, levers no term of it, and the
//! face's area is read over the face.
//!
//! The faces here are caps of height `1e-2` to `1e-8` of the radius,
//! caps and rings beside a chart pole, metre patches bounded by tilted
//! circles on spheres of radius 10 m to 200 km, a patch with a small
//! hole, and faces that span a share of their sphere. Each is read at
//! home, its middle at the world origin, and again turned 1.3 rad about
//! `(1, 2, 3)` and moved 600 m. The references are 50-digit mpmath
//! readings of each face's stored record
//! (`scripts/oracles/sphere_face_mpmath.py`). Read as `R·Area + c·A⃗`, the
//! shape term of a cap `1e-8` of its radius high missed by more than its
//! own size
//! (`work/nearpoint/a-sphere-faces-flux-cancels-r-times-its-area-against-its-vector-area.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::TAU;
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, curved_face_loops, loop_vector_area, loops_anchor, sphere_offset,
    state_vertex_points,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// **The band the faces are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε**, since a circle stored on a
/// sphere of 200 km stands about `1e-11` off it. What these rows measure
/// is the reading's miss against its reference, which no band moves.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v / v.norm()
}

/// A face's outline on its sphere, about its middle.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A cap this share of the radius high, one whole rim; the chart's
    /// pole a quarter turn from its middle.
    Cap(f64),
    /// The same cap with the chart's pole one and a half of its angular
    /// radii from its middle, half its radius past its rim.
    CapByPole(f64),
    /// The ring between that cap's rim and one half its radius about its
    /// middle.
    Ring(f64),
    /// A metre square of four arcs whose planes lean these angles off
    /// their great circles.
    Patch([f64; 4]),
    /// That patch with a round hole of this radius (m) in its middle.
    Holed([f64; 4], f64),
    /// The belt a metre wide about a great circle, two whole rims.
    Belt,
}

use Shape::{Belt, Cap, CapByPole, Holed, Patch, Ring};

const LEANS: [f64; 4] = [0.0, 0.5, -0.7, 0.2];

/// A face's record: its surface and its loops, closed through their
/// vertices' stored points as a body's are.
type Record = (Surface<f64>, Vec<Vec<LoopEdge<f64>>>);

/// The sphere a face is stated on: its centre, its radius and the frame
/// `(x, y, d)` whose `d` points at the face's middle.
struct Ball {
    c: Point3<f64>,
    r: f64,
    x: Vec3<f64>,
    y: Vec3<f64>,
    d: Vec3<f64>,
}

impl Ball {
    fn new(r: f64, placed: bool) -> Self {
        let (at, about, angle) = if placed {
            (v3(600.0, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
        } else {
            (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
        };
        let n = unit(about);
        let d = turn(v3(0.0, 0.0, 1.0), n, angle);
        let x = turn(v3(1.0, 0.0, 0.0), n, angle);
        let y = d.cross(x);
        Self {
            c: p3(0.0, 0.0, 0.0) + at - d * r,
            r,
            x,
            y,
            d,
        }
    }

    /// The whole circle at angular radius `th` about `d`, run
    /// counterclockwise about it where `forward`.
    fn rim(&self, th: f64, forward: bool) -> Vec<LoopEdge<f64>> {
        let circle = Curve3::circle(
            self.c + self.d * (self.r * th.cos()),
            self.d,
            geom_core::Size::fixture(self.r * th.sin()),
            self.x,
        );
        let (a, b) = if forward { (0.0, TAU) } else { (TAU, 0.0) };
        vec![edge(circle, a, b, 0, 0)]
    }

    /// The arc from the direction `a` to `b`, counterclockwise about its
    /// axis, whose plane leans `lean` off the great circle through them.
    fn arc(&self, a: Vec3<f64>, b: Vec3<f64>, lean: f64, tags: (u32, u32)) -> LoopEdge<f64> {
        let (s, c) = lean.sin_cos();
        let n = unit(unit(a.cross(b)) * c + unit(a + b) * s);
        let h = n.dot(a);
        let from = a - n * h;
        let u = unit(from);
        let to = b - n * h;
        let span = n.dot(u.cross(to)).atan2(u.dot(to));
        edge(
            Curve3::circle(
                self.c + n * (self.r * h),
                n,
                geom_core::Size::fixture(self.r * from.norm()),
                u,
            ),
            0.0,
            if span < 0.0 { span + TAU } else { span },
            tags.0,
            tags.1,
        )
    }

    fn record(&self, shape: Shape) -> Record {
        let angle = |hr: f64| 2.0 * (0.5 * hr).sqrt().asin();
        let (pole, loops) = match shape {
            Cap(hr) => (self.x, vec![self.rim(angle(hr), true)]),
            CapByPole(hr) => (
                turn(self.d, self.y, 1.5 * angle(hr)),
                vec![self.rim(angle(hr), true)],
            ),
            Ring(hr) => (
                turn(self.d, self.y, 1.5 * angle(hr)),
                vec![self.rim(angle(hr), true), self.rim(0.5 * angle(hr), false)],
            ),
            Patch(leans) => (self.x, vec![self.patch(leans)]),
            Holed(leans, hole) => (
                self.x,
                vec![self.patch(leans), self.rim(hole / self.r, false)],
            ),
            Belt => {
                let half = 0.5 / self.r;
                let quarter = core::f64::consts::FRAC_PI_2;
                (
                    self.d,
                    vec![
                        self.rim(quarter + half, true),
                        self.rim(quarter - half, false),
                    ],
                )
            }
        };
        let u = unit(if pole.cross(self.y).norm() > 0.5 {
            pole.cross(self.y)
        } else {
            pole.cross(self.x)
        });
        let surface = Surface::Sphere {
            frame: geom::Frame::new(self.c, pole, u),
            radius: geom::Radius::new(self.r, band()).expect("positive on the rows' band"),
        };
        let loops = loops
            .into_iter()
            .map(|lp| {
                let points = lp.iter().map(LoopEdge::traversal_start).collect();
                state_vertex_points(lp, points).expect("a vertex per edge")
            })
            .collect();
        (surface, loops)
    }

    fn patch(&self, leans: [f64; 4]) -> Vec<LoopEdge<f64>> {
        let s = 0.5 / self.r;
        let corners = [(-s, -s), (s, -s), (s, s), (-s, s)]
            .map(|(x, y)| unit(self.d + self.x * x + self.y * y));
        (0..4)
            .map(|i| {
                let j = (i + 1) % 4;
                self.arc(
                    corners[i],
                    corners[j],
                    leans[i],
                    (u32::try_from(i).unwrap(), u32::try_from(j).unwrap()),
                )
            })
            .collect()
    }
}

/// Every face the rows read: its outline, its sphere's radius, and
/// whether it is turned and moved.
fn faces() -> Vec<(Shape, f64, bool)> {
    let mut out = Vec::new();
    for placed in [false, true] {
        for r in [1.0, 50.0] {
            for hr in [1e-2, 1e-4, 1e-6, 1e-8] {
                out.push((Cap(hr), r, placed));
            }
        }
        out.push((CapByPole(1e-6), 50.0, placed));
        out.push((Ring(1e-6), 50.0, placed));
        for r in [10.0, 250.0, 1e4, 2e5] {
            out.push((Patch(LEANS), r, placed));
        }
        for (r, hole) in [(10.0, 1e-3), (1e4, 0.05)] {
            out.push((Holed(LEANS, hole), r, placed));
        }
        out.push((Belt, 10.0, placed));
        // Either side of where a face is read about its anchor, and past
        // it.
        for hr in [0.04, 0.06, 0.9] {
            out.push((Cap(hr), 10.0, placed));
        }
    }
    out
}

fn what((shape, r, placed): (Shape, f64, bool)) -> String {
    format!(
        "{shape:?} on R {r:e}, {}",
        if placed {
            "turned and moved"
        } else {
            "at home"
        }
    )
}

fn slices<T: geom_core::Real>(loops: &[Vec<LoopEdge<T>>]) -> Vec<&[LoopEdge<T>]> {
    loops.iter().map(Vec::as_slice).collect()
}

/// A face's `f64` reading: its shape term (its flux less `a·A⃗`, both
/// summed as the face sums them), its flux and its area.
fn read((surface, loops): &Record) -> (f64, f64, f64) {
    let f = curved_face_loops(surface, &slices(loops), FaceSense::ALONG, band()).unwrap();
    let anchor = loops_anchor(loops).unwrap();
    let mut va = v3(0.0, 0.0, 0.0);
    for lp in loops {
        va = va + loop_vector_area(lp, anchor.lever).unwrap();
    }
    (
        f.flux - anchor.from(p3(0.0, 0.0, 0.0)).dot(va),
        f.flux,
        f.area,
    )
}

/// A face's interval reading, its record read by its brackets.
fn interval_read((surface, loops): &Record) -> FaceContribution<Interval> {
    use geom_core::scalar_map::Reads;
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|lp| lp.iter().map(Reads::read_brackets).collect())
        .collect();
    curved_face_loops(
        &surface.read_brackets(),
        &slices(&loops),
        FaceSense::ALONG,
        band(),
    )
    .unwrap()
}

/// One face's record at 50 digits: its flux about the world origin, its
/// area and its shape term about the anchor its record gives; the misses
/// its `f64` shape term and area are held to, and the widths its interval
/// flux and area are, relative to its area (four times those read,
/// rounded up, and no tighter than four ulps of an area).
type Reference = ([f64; 3], [f64; 2], [f64; 2]);

/// [`faces`]'s references, in its order.
#[allow(clippy::approx_constant)] // a cap's `2πRh` is `π/2` here
#[rustfmt::skip]
const REFERENCES: [Reference; 40] = [
    ([0.0003141592653589792, 0.06283185307179585, 0.0009393362034233484], [2e-18, 9e-16], [3e-15, 2e-14]),
    ([3.141592653589794e-08, 0.0006283185307179587, 9.424463801503329e-08], [2e-19, 9e-16], [3e-17, 2e-14]),
    ([3.141592653589794e-12, 6.283185307179586e-06, 9.424774819357403e-12], [3e-21, 9e-16], [3e-19, 2e-14]),
    ([3.1415926535897943e-16, 6.283185307179586e-08, 9.424777960924947e-16], [4e-23, 9e-16], [3e-21, 2e-14]),
    ([39.2699081698724, 157.07963267948963, 117.41702542791849], [5e-16, 9e-16], [2e-13, 2e-14]),
    ([0.0039269908169872435, 1.5707963267948966, 0.011780579751884046], [2e-17, 9e-16], [2e-15, 1e-14]),
    ([3.9269908169872417e-07, 0.015707963267948963, 1.1780968524231633e-06], [3e-20, 9e-16], [2e-17, 2e-14]),
    ([3.926990816987244e-11, 0.00015707963267948965, 1.1780972503474212e-10], [2e-21, 9e-16], [2e-19, 2e-14]),
    ([3.9269908169872417e-07, 0.015707963267948963, 1.1780968524231633e-06], [3e-20, 9e-16], [2e-17, 2e-14]),
    ([3.681553829566288e-07, 0.011780971960087748, 7.363105358115175e-07], [9e-20, 9e-16], [2e-17, 3e-14]),
    ([0.008280397867108552, 0.9967367489104356, 0.03308513648619086], [3e-17, 1e-15], [3e-14, 2e-13]),
    ([0.00033331201836132754, 0.9999649085039698, 0.0013332695938471557], [4e-17, 2e-15], [2e-14, 3e-12]),
    ([8.333321632277521e-06, 0.999999220200648, 3.3333302167028284e-05], [1e-16, 8e-13], [2e-14, 2e-10]),
    ([4.166666375163437e-07, 0.9999999611331035, 1.6666542791744675e-06], [6e-17, 5e-11], [2e-14, 3e-9]),
    ([0.008280397867030012, 0.9967336073177846, 0.028124107513658243], [3e-18, 9e-16], [3e-14, 3e-13]),
    ([8.33283075539914e-06, 0.9921452385666899, 2.8200537580454748e-05], [1e-16, 8e-13], [3e-12, 2e-10]),
    ([628.0567640531355, 62.80567640531355, 628.0567640531355], [9e-15, 9e-16], [1e-12, 3e-14]),
    ([5.02654824574367, 25.13274122871834, 14.87858280740127], [2e-15, 9e-16], [2e-13, 3e-14]),
    ([11.309733552923252, 37.69911184307752, 33.250616645594356], [8e-16, 9e-16], [3e-13, 4e-14]),
    ([2544.6900494077327, 565.4866776461628, 5343.849103756238], [2e-15, 9e-16], [9e-14, 4e-15]),
    ([25.20775031133055, 0.06283185307179594, 0.000939336203423621], [4e-14, 3e-15], [8e-12, 3e-12]),
    ([0.2533284312175104, 0.0006283185307179588, 9.42446380386933e-08], [4e-15, 9e-16], [6e-12, 9e-13]),
    ([0.002533409404985524, 6.283185307179587e-06, 9.424774977212e-12], [2e-13, 9e-16], [7e-12, 8e-13]),
    ([2.5334106559136286e-05, 6.283185307179586e-08, 9.424757895275554e-16], [6e-14, 9e-16], [6e-12, 8e-13]),
    ([63057.86028833285, 157.07963267948963, 117.41702542791717], [3e-14, 9e-16], [8e-12, 7e-14]),
    ([633.3249264947766, 1.5707963267948966, 0.011780579751817401], [2e-13, 1e-15], [7e-12, 4e-14]),
    ([6.33352389730891, 0.015707963267948963, 1.1780968517507375e-06], [8e-14, 9e-16], [6e-12, 4e-14]),
    ([0.06333526643632521, 0.00015707963267948965, 1.178097258106849e-10], [2e-13, 1e-15], [7e-12, 4e-14]),
    ([6.33352389730891, 0.015707963267948963, 1.1780968517507375e-06], [8e-14, 9e-16], [6e-12, 4e-14]),
    ([4.750142204921921, 0.011780971960087748, 7.363105359817056e-07], [4e-14, 9e-16], [2e-11, 4e-12]),
    ([401.7292423470519, 0.9967367489103879, 0.033085136486161244], [1e-13, 6e-14], [2e-10, 6e-12]),
    ([403.19074638279506, 0.9999649085039438, 0.0013332695938505475], [9e-14, 2e-14], [4e-9, 2e-11]),
    ([403.20452452808, 0.9999992202015817, 3.333330064064149e-05], [8e-14, 1e-12], [2e-7, 5e-10]),
    ([403.2048155503589, 0.9999999611288284, 1.6666502216599761e-06], [6e-14, 2e-10], [3e-6, 1e-8]),
    ([401.7279756417218, 0.996733607317737, 0.028124107513637], [2e-14, 6e-14], [2e-10, 7e-12]),
    ([400.03776119192895, 0.9921452385676236, 2.8200536479002706e-05], [7e-14, 1e-12], [2e-7, 5e-10]),
    ([628.0567640531586, 62.805676405315864, 628.0567640531586], [7e-14, 7e-15], [6e-11, 2e-12]),
    ([9935.996368958866, 25.13274122871837, 14.878582807402141], [2e-13, 9e-16], [2e-11, 6e-13]),
    ([14755.759824509652, 37.69911184307752, 33.250616645595386], [4e-14, 3e-15], [2e-11, 9e-13]),
    ([127948.51814259643, 565.4866776461649, 5343.849103756276], [2e-13, 9e-15], [4e-12, 2e-13]),
];

/// **Every face reads its record's shape term and area to its own
/// digits, and its interval reading holds them**: at home, turned and
/// moved, at every radius. A patch of a 200 km sphere, turned and moved,
/// missed its shape term by `7.8e-2` of its area when it was read against
/// the centre, its area by `3.9e-7`, and its interval flux read 130 times
/// its area wide; a turned cap of height `1e-8` on a 50 m sphere read its
/// interval flux `5.2e-2` of its area wide, where it now reads the lever
/// to the world origin alone.
#[test]
fn a_sphere_face_reads_its_shape_term_to_its_own_digits() {
    let faces = faces();
    assert_eq!(faces.len(), REFERENCES.len());
    for (face, ([flux, area, shape], miss, width)) in faces.into_iter().zip(REFERENCES) {
        let (outline, r, placed) = face;
        let record = Ball::new(r, placed).record(outline);
        let (got_shape, _, got_area) = read(&record);
        let i = interval_read(&record);
        for (name, got, want, miss) in [
            ("shape term", got_shape, shape, miss[0]),
            ("area", got_area, area, miss[1]),
        ] {
            assert!(
                (got - want).abs() <= miss * area,
                "{}: the {name} {got:e} misses {want:e} by {:e} of the area",
                what(face),
                (got - want).abs() / area
            );
        }
        for (name, got, want, width) in [
            ("flux", i.flux, flux, width[0]),
            ("area", i.area, area, width[1]),
        ] {
            let (lo, hi) = (got.lo(), got.hi());
            // The reference is its real value rounded once.
            let slack = f64::EPSILON * want.abs();
            assert!(
                lo.is_finite() && hi.is_finite() && lo - slack <= want && want <= hi + slack,
                "{}: the interval {name} [{lo:e}, {hi:e}] must contain {want:e}",
                what(face)
            );
            assert!(
                hi - lo <= width * area,
                "{}: the interval {name} reads {:e} of the area wide",
                what(face),
                (hi - lo) / area
            );
        }
    }
}

/// **A face turned inside out reads its shape term's negative and the
/// same area**: its loops reversed and its sense bit flipped, as `revert`
/// writes it.
#[test]
fn a_reversed_face_reads_its_negative() {
    for (face, ([_, area, _], miss, _)) in faces().into_iter().zip(REFERENCES) {
        let (outline, r, placed) = face;
        let (surface, loops) = Ball::new(r, placed).record(outline);
        let forward = curved_face_loops(&surface, &slices(&loops), FaceSense::ALONG, band());
        let reversed: Vec<Vec<LoopEdge<f64>>> = loops
            .iter()
            .map(|lp| {
                lp.iter()
                    .rev()
                    .map(|e| LoopEdge {
                        forward: !e.forward,
                        start: e.end,
                        end: e.start,
                        ..e.clone()
                    })
                    .collect()
            })
            .collect();
        let back = curved_face_loops(&surface, &slices(&reversed), FaceSense::AGAINST, band());
        let (f, b) = (forward.unwrap(), back.unwrap());
        // The loops' order alone moves a rounding of the flux's own terms.
        let distance = if placed { 600.0 } else { r.min(1.0) };
        assert!(
            (f.flux + b.flux).abs() <= 8.0 * f64::EPSILON * (f.flux.abs() + distance * area)
                && (f.area - b.area).abs() <= (2.0 * miss[1]).max(8.0 * f64::EPSILON) * area,
            "{}: flux {:e} and {:e}, area {:e} and {:e}",
            what(face),
            f.flux,
            b.flux,
            f.area,
            b.area
        );
    }
}

/// **A rim stored off its sphere is read where it stands on it**
/// (`[geom-brep.face-anchored.shape]`: the sphere's record is the
/// surface). Two faces of one cap, its rim stored on the sphere and `δ`
/// farther from the centre along every ray, well inside the band, bound
/// the same region, so the shape term moves only by the rim's anchor:
/// read about the foot of each anchor they agree to a thousandth of `δ`
/// times the area, where a reading of the rim as it stands is off by
/// about twice `δ` times it.
#[test]
fn a_rim_stood_off_its_sphere_moves_no_shape_term() {
    let (r, hr, off) = (50.0, 1e-6, 5e-10);
    let ball = Ball::new(r, false);
    let (surface, on) = ball.record(Cap(hr));
    let grown = Ball {
        r: r + off,
        ..Ball::new(r, false)
    };
    let (_, stood) = grown.record(Cap(hr));
    // About the anchor's foot on the sphere: `S(a)` plus the anchor's
    // offset times the vector area along its direction.
    let about_foot = |loops: Vec<Vec<LoopEdge<f64>>>| {
        let anchor = loops_anchor(&loops).unwrap();
        let w = anchor.from(ball.c);
        let va = loop_vector_area(&loops[0], anchor.lever).unwrap();
        let offset = sphere_offset(&anchor, ball.c, r);
        let record = (surface.clone(), loops);
        let (shape, _, area) = read(&record);
        (shape + offset * va.dot(w) / w.norm(), offset, area)
    };
    let (want, near, area) = about_foot(on);
    let (got, far, _) = about_foot(stood);
    assert!(
        near.abs() < 1e-3 * off && (far - off).abs() < 1e-3 * off,
        "the anchors stand on the sphere and {off:e} off it: {near:e}, {far:e}"
    );
    assert!(
        (got - want).abs() <= 1e-3 * off * area,
        "the stood-off rim reads {got:e} against {want:e}, {:e} of δ·A apart",
        (got - want).abs() / (off * area)
    );
}

/// **A vertex inserted on an arc moves no reading**
/// (`[geom-brep.face-anchored.closed]`): a cap's rim stored as one arc and
/// as five uneven ones reads one flux and one area, to the rounding of its
/// extent, though its anchor moves from the rim to near its middle.
#[test]
fn a_rim_in_pieces_reads_as_one() {
    for (r, placed) in [(1.0, false), (50.0, false), (50.0, true)] {
        let ball = Ball::new(r, placed);
        let hr = 1e-4;
        let whole = ball.record(Cap(hr));
        let rim = &whole.1[0][0];
        let cuts = [0.0, 0.7, 1.1, 3.5, 5.9, TAU];
        let pieces: Vec<LoopEdge<f64>> = (0..5u32)
            .map(|i| {
                let j = i as usize;
                edge(rim.carrier.clone(), cuts[j], cuts[j + 1], i, (i + 1) % 5)
            })
            .collect();
        let points = pieces.iter().map(LoopEdge::traversal_start).collect();
        let pieces = state_vertex_points(pieces, points).unwrap();
        let split = (whole.0.clone(), vec![pieces]);
        let ((_, flux, area), (_, split_flux, split_area)) = (read(&whole), read(&split));
        // The rounding of the pieces' ends, at the face's own distance
        // from the world origin, times its extent for the area and that
        // distance again for the flux.
        let extent = r * (2.0_f64 * hr).sqrt() + if placed { 600.0 } else { 0.0 };
        let turned = 16.0 * f64::EPSILON * extent * area.sqrt();
        assert!(
            (split_area - area).abs() <= turned && (split_flux - flux).abs() <= turned * extent,
            "R {r}, placed {placed}: {split_flux:e} against {flux:e}, area {split_area:e} against \
             {area:e}, {turned:e} allowed"
        );
    }
}

/// **The records' stored values, for `scripts/oracles/sphere_face_mpmath.py`**:
/// one `SPHDUMP` JSON line per face, with its `f64` shape term, flux and
/// area and its interval flux and area, which the oracle meets with its
/// 50-digit readings.
#[test]
#[ignore = "an oracle dump: cargo test -p geom-brep --test all -- --ignored a_sphere_face_reads_no_datum_at_a_lever::dump --nocapture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_mpmath_oracle() {
    let v = |x: f64, y: f64, z: f64| format!("[{x:?},{y:?},{z:?}]");
    let p = |q: Point3<f64>| v(q.x, q.y, q.z);
    let w = |q: Vec3<f64>| v(q.x, q.y, q.z);
    for face in faces() {
        let (shape, r, placed) = face;
        let record = Ball::new(r, placed).record(shape);
        let (surface, loops) = &record;
        let Surface::Sphere { frame, radius } = surface else {
            unreachable!("a sphere")
        };
        let rows: Vec<String> = loops
            .iter()
            .flatten()
            .map(|e| {
                let Curve3::Circle(circle) = e.carrier else {
                    unreachable!("a circle")
                };
                let f = circle.frame();
                let (a, b) = e.vertex_points().unwrap();
                format!(
                    "{{\"c\":{},\"n\":{},\"x\":{},\"rho\":{:?},\"t0\":{:?},\"t1\":{:?},\"forward\":{},\"v0\":{},\"v1\":{}}}",
                    p(f.origin()),
                    w(f.axis()),
                    w(f.u_ref()),
                    circle.radius(),
                    e.t0,
                    e.t1,
                    e.forward,
                    p(a),
                    p(b)
                )
            })
            .collect();
        let anchor = loops_anchor(loops).unwrap();
        let (s, flux, area) = read(&record);
        let i = interval_read(&record);
        println!(
            "SPHDUMP {{\"name\":{:?},\"c\":{},\"R\":{:?},\"loops\":{:?},\"arcs\":[{}],\"lever\":{},\"offset\":{},\"shape\":{s:?},\"flux\":{flux:?},\"area\":{area:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            what(face),
            p(frame.origin()),
            radius.size().get(),
            loops.iter().map(Vec::len).collect::<Vec<_>>(),
            rows.join(","),
            p(anchor.lever),
            w(anchor.offset),
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}
