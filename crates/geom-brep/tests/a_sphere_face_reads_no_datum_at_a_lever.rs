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
//! hole, patches a micron wide, and faces that span a share of their
//! sphere. Each is read at home, its middle at the world origin, and
//! again turned 1.3 rad about `(1, 2, 3)` and moved 600 m. The references are 50-digit mpmath
//! readings of each face's stored record
//! (`scripts/oracles/sphere_face_mpmath.py`). Some have their boundary
//! stored off the sphere within the band, and each of those is its sphere
//! out to its boundary's feet and the strip that joins the two
//! (`[geom-brep.face-anchored.strip]`). Read as `R·Area + c·A⃗`, the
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
    FaceContribution, LoopEdge, curved_face_loops, loop_vector_area, loops_anchor,
    state_vertex_points,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// **The band the faces are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε**, since a circle stored on a
/// sphere of 200 km stands about `1e-11` off it, a chip is a micron
/// wide, and a stood-off rim is held to its own offset. What these rows
/// measure is the reading's miss against its reference, which no band
/// moves.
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
    /// A square of this side (m) with those leans.
    Chip([f64; 4], f64),
    /// That square with a round hole of this radius (m) in its middle.
    Holed([f64; 4], f64, f64),
    /// The belt a metre wide about a great circle, two whole rims.
    Belt,
    /// A cap this share of the radius high whose rim is stored [`OFF`]
    /// farther from the centre along every ray.
    Grown(f64),
    /// The same with its rim's plane [`OFF`] farther along its axis, and
    /// its radius as it was.
    Raised(f64),
    /// The metre square of [`Patch`], each circle and each vertex stored off
    /// the sphere its own way ([`MOVES`]), so that no circle's axis runs
    /// through the centre.
    Stood([f64; 4]),
    /// An eighth of the sphere, bounded by three great arcs, as a corner
    /// that three fillets meet at is: at home the least corner of its
    /// vertices' box is the sphere's centre. Each is stored off the sphere
    /// by this many [`MOVES`].
    Octant(f64),
}

use Shape::{Belt, Cap, CapByPole, Chip, Grown, Holed, Octant, Patch, Raised, Ring, Stood};

/// How far off its sphere a stood-off rim is stored: inside [`band`].
const OFF: f64 = 3e-10;

const LEANS: [f64; 4] = [0.0, 0.5, -0.7, 0.2];

/// How an edge is stored off its sphere, in [`OFF`]: its circle's centre
/// along the ball's `x`, `y` and `d`, and its radius. A vertex is moved by
/// the next edge's first three. Two neighbours so part by under two thirds
/// of ε.
const MOVES: [[f64; 4]; 4] = [
    [0.3, -0.2, 0.3, 0.2],
    [-0.4, 0.1, -0.2, -0.3],
    [0.1, 0.4, 0.2, 0.3],
    [-0.2, -0.3, -0.3, 0.1],
];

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
        self.circle(self.r * th.cos(), self.r * th.sin(), forward)
    }

    /// The whole circle of this radius about `d`, its plane this far
    /// along it, run counterclockwise about it where `forward`.
    fn circle(&self, along: f64, radius: f64, forward: bool) -> Vec<LoopEdge<f64>> {
        let circle = Curve3::circle(
            self.c + self.d * along,
            self.d,
            geom_core::Size::fixture(radius),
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
            Patch(leans) => (self.x, vec![self.patch(leans, 1.0)]),
            Chip(leans, side) => (self.x, vec![self.patch(leans, side)]),
            Holed(leans, side, hole) => (
                self.x,
                vec![self.patch(leans, side), self.rim(hole / self.r, false)],
            ),
            Grown(hr) => {
                let (s, c) = angle(hr).sin_cos();
                let out = self.r + OFF;
                (self.x, vec![self.circle(out * c, out * s, true)])
            }
            Raised(hr) => {
                let (s, c) = angle(hr).sin_cos();
                (
                    self.x,
                    vec![self.circle(self.r * c + OFF, self.r * s, true)],
                )
            }
            Stood(leans) => (self.x, vec![self.stood(self.patch(leans, 1.0), 1.0)]),
            Octant(off) => {
                let corners = [self.x, self.y, self.d];
                let arcs = (0..3u32)
                    .map(|i| {
                        let (a, b) = (i as usize, (i as usize + 1) % 3);
                        self.arc(corners[a], corners[b], 0.0, (i, (i + 1) % 3))
                    })
                    .collect();
                // A pole at a corner, as a cut's own sphere has it.
                (self.d, vec![self.stood(arcs, off)])
            }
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
                if lp.iter().all(|e| e.vertex_points().is_some()) {
                    return lp;
                }
                let points = lp.iter().map(LoopEdge::traversal_start).collect();
                state_vertex_points(lp, points).expect("a vertex per edge")
            })
            .collect();
        (surface, loops)
    }

    /// `loops`' edges and vertices stored off the sphere by this many of
    /// their [`MOVES`].
    fn stood(&self, lp: Vec<LoopEdge<f64>>, many: f64) -> Vec<LoopEdge<f64>> {
        let by = |[x, y, d, _]: [f64; 4]| (self.x * x + self.y * y + self.d * d) * (OFF * many);
        let points = lp
            .iter()
            .enumerate()
            .map(|(i, e)| e.traversal_start() + by(MOVES[(i + 1) % 4]))
            .collect();
        let moved = lp.into_iter().zip(MOVES).map(|(e, by_this)| {
            recircled(&e, |centre, radius| {
                (centre + by(by_this), radius + by_this[3] * OFF * many)
            })
        });
        state_vertex_points(moved.collect(), points).expect("a vertex per edge")
    }

    fn patch(&self, leans: [f64; 4], side: f64) -> Vec<LoopEdge<f64>> {
        let s = 0.5 * side / self.r;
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

/// `e` on the circle that `to` makes of its own centre and radius.
#[allow(clippy::disallowed_methods)]
fn recircled(
    e: &LoopEdge<f64>,
    to: impl FnOnce(Point3<f64>, f64) -> (Point3<f64>, f64),
) -> LoopEdge<f64> {
    let Curve3::Circle(circle) = e.carrier else {
        unreachable!("a circle")
    };
    let frame = circle.frame();
    let (centre, radius) = to(frame.origin(), circle.radius());
    LoopEdge {
        carrier: Curve3::circle(
            centre,
            frame.axis(),
            geom_core::Size::fixture(radius),
            frame.u_ref(),
        ),
        ..e.clone()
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
        for (r, side, hole) in [
            (10.0, 1.0, 1e-3),
            (1e4, 1.0, 0.05),
            (2e5, 1.0, 1e-3),
            (2e5, 1e-2, 1e-3),
        ] {
            out.push((Holed(LEANS, side, hole), r, placed));
        }
        for r in [1.0, 1e3] {
            out.push((Chip(LEANS, 1e-6), r, placed));
        }
        out.push((Belt, 10.0, placed));
        // A one-rim cap is read about its rim's vertex, so it is near its
        // anchor to about `0.067` of the radius high. These stand short of
        // that, just past it, where its rim still lies within two radii,
        // and far past it.
        for hr in [0.04, 0.0651, 0.069, 0.2, 0.9] {
            out.push((Cap(hr), 10.0, placed));
        }
    }
    // Off the sphere: small caps, and caps either side of that threshold.
    for off in [Grown(1e-6), Raised(1e-6)] {
        out.push((off, 50.0, false));
    }
    for hr in [0.0651, 0.069, 0.2] {
        out.push((Grown(hr), 1.0, false));
        out.push((Raised(hr), 1.0, false));
    }
    for placed in [false, true] {
        // A half sphere, a small share of one, and a square as wide as its
        // radius, which is read by its solid angle.
        out.push((Raised(1.0), 1.0, placed));
        for r in [0.8, 10.0, 250.0] {
            out.push((Stood(LEANS), r, placed));
        }
        out.push((Octant(0.0), 1.0, placed));
        out.push((Octant(1.0), 1.0, placed));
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
fn read(record: &Record) -> (f64, f64, f64) {
    read_as(record, FaceSense::ALONG)
}

fn read_as(record: &Record, sense: FaceSense) -> (f64, f64, f64) {
    read_in(record, sense, band())
}

fn read_in((surface, loops): &Record, sense: FaceSense, band: Band) -> (f64, f64, f64) {
    let f = curved_face_loops(surface, &slices(loops), sense, band).unwrap();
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
fn interval_read(record: &Record, sense: FaceSense) -> FaceContribution<Interval> {
    interval_read_in(record, sense, band())
}

fn interval_read_in(
    (surface, loops): &Record,
    sense: FaceSense,
    band: Band,
) -> FaceContribution<Interval> {
    use geom_core::scalar_map::Reads;
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|lp| lp.iter().map(Reads::read_brackets).collect())
        .collect();
    curved_face_loops(&surface.read_brackets(), &slices(&loops), sense, band).unwrap()
}

/// One face's record at 50 digits: its flux about the world origin, its
/// area and its shape term about the anchor its record gives; the misses
/// its `f64` shape term and area are held to, and the widths its interval
/// flux and area are, relative to its area (at most four times those read in
/// either sense, rounded up, and no tighter than four ulps of the value;
/// a moved face's misses turn on the last places of its pose, so each is
/// also at least twice the worst read over 21 poses, 0.007 rad apart about
/// the row's own). A strip is as sure as the boundary's points, which round
/// at their carrier's radius and at their distance from the world origin. So
/// a shape term is held to about `u·R` of the area and not to its own last
/// digit.
type Reference = ([f64; 3], [f64; 2], [f64; 2]);

/// [`faces`]'s references, in its order.
#[allow(clippy::approx_constant)] // a cap's `2πRh` is `π/2` here
#[rustfmt::skip]
const REFERENCES: [Reference; 72] = [
    ([0.0003141592653589806, 0.06283185307179585, 0.0009393362034233498], [2e-17, 9e-16], [3e-15, 2e-14]),
    ([3.141592653588409e-8, 0.0006283185307179587, 9.424463801501945e-8], [2e-19, 9e-16], [3e-17, 2e-14]),
    ([3.141592653951148e-12, 6.283185307179587e-6, 9.424774819718758e-12], [3e-21, 9e-16], [3e-19, 2e-14]),
    ([3.1415927167327805e-16, 6.283185307179588e-8, 9.424778024067934e-16], [4e-23, 9e-16], [3e-21, 2e-14]),
    ([39.26990816987243, 157.07963267948963, 117.41702542791852], [7e-16, 9e-16], [2e-13, 2e-14]),
    ([0.003926990816995277, 1.5707963267948968, 0.01178057975189208], [2e-17, 9e-16], [2e-15, 1e-14]),
    ([3.9269908175086926e-7, 0.015707963267948967, 1.1780968524753083e-6], [7e-20, 9e-16], [2e-17, 2e-14]),
    ([3.926991000552031e-11, 0.00015707963267948968, 1.1780972687038998e-10], [2e-21, 9e-16], [2e-19, 2e-14]),
    ([3.9269908175086926e-7, 0.015707963267948967, 1.1780968524753083e-6], [7e-20, 9e-16], [2e-17, 2e-14]),
    ([3.6815538302797005e-7, 0.01178097196008775, 7.363105358828588e-7], [9e-20, 9e-16], [2e-17, 3e-14]),
    ([0.008280397867107358, 0.9967367489104355, 0.033085136486189666], [8e-15, 2e-15], [2e-13, 2e-13]),
    ([0.0003333120183589559, 0.9999649085039698, 0.0013332695938518893], [2e-13, 3e-14], [3e-12, 3e-12]),
    ([8.333321543189948e-6, 0.999999220200648, 3.3333301623193714e-5], [3e-12, 8e-13], [2e-10, 2e-10]),
    ([4.166360986072106e-7, 0.9999999611331034, 1.6666237402653345e-6], [2e-11, 5e-11], [2e-9, 3e-9]),
    ([0.008280397867028819, 0.9967336073177845, 0.02812410751365705], [8e-15, 2e-15], [2e-13, 3e-13]),
    ([8.33283068295942e-6, 0.9921452385666899, 2.8200537147074695e-5], [3e-12, 8e-13], [2e-10, 2e-10]),
    ([4.1663609861899155e-7, 0.9999968195404497, 1.4166230766665757e-6], [2e-11, 5e-11], [2e-9, 3e-9]),
    ([8.997707604670175e-15, 9.685840705763476e-5, 2.023391496773139e-14], [2e-11, 6e-9], [3e-9, 3e-7]),
    ([8.326562471705153e-26, 9.999999921870889e-13, 3.3323233675841642e-25], [4e-17, 2e-10], [1e-14, 2e-8]),
    ([-9.737479851412034e-26, 1.000000120500148e-12, -1.5421822410655968e-25], [7e-14, 5e-8], [1e-11, 2e-5]),
    ([628.0567640531355, 62.80567640531355, 628.0567640531355], [9e-15, 9e-16], [2e-12, 6e-14]),
    ([5.026548245743688, 25.132741228718345, 14.878582807401287], [2e-15, 9e-16], [2e-13, 3e-14]),
    ([13.314101081840052, 40.90353634973912, 39.075555265092426], [9e-16, 9e-16], [4e-13, 4e-14]),
    ([14.95712262374111, 43.35397861953916, 43.839326410185045], [1e-15, 9e-16], [1e-12, 9e-14]),
    ([125.66370614359172, 125.66370614359172, 351.85837720205683], [3e-15, 9e-16], [3e-13, 2e-14]),
    ([2544.6900494077327, 565.4866776461628, 5343.849103756238], [9e-15, 9e-16], [9e-14, 4e-15]),
    ([25.20775031133055, 0.0628318530717975, 0.0009393362034251949], [2e-13, 6e-14], [8e-12, 3e-12]),
    ([0.2533284312175104, 0.0006283185307179929, 9.424463807271935e-8], [9e-14, 6e-14], [6e-12, 9e-13]),
    ([0.002533409404985524, 6.283185307179699e-6, 9.424775090205582e-12], [2e-13, 6e-14], [7e-12, 8e-13]),
    ([2.5334106559136286e-5, 6.283185307179582e-8, 9.424757466930314e-16], [6e-14, 1e-13], [6e-12, 8e-13]),
    ([63057.86028833284, 157.0796326794895, 117.41702542791], [5e-14, 9e-16], [8e-12, 7e-14]),
    ([633.3249264947766, 1.5707963267948954, 0.011780579751758304], [2e-13, 1e-15], [7e-12, 4e-14]),
    ([6.33352389730891, 0.01570796326794896, 1.1780968514895398e-6], [8e-14, 9e-16], [6e-12, 4e-14]),
    ([0.06333526643632521, 0.00015707963267948955, 1.1780972066879346e-10], [2e-13, 1e-15], [7e-12, 4e-14]),
    ([6.33352389730891, 0.01570796326794896, 1.1780968514895398e-6], [8e-14, 9e-16], [6e-12, 4e-14]),
    ([4.75014220492192, 0.011780971960087736, 7.363105354335364e-7], [8e-14, 1e-15], [1e-11, 6e-14]),
    ([401.7292423470519, 0.9967367489103877, 0.033085136486158635], [1e-13, 2e-13], [2e-10, 6e-12]),
    ([403.19074638279506, 0.9999649085039437, 0.0013332695938693484], [9e-14, 1e-13], [4e-9, 2e-11]),
    ([403.2045245280863, 0.9999992202016031, 3.333329937698242e-5], [4e-12, 6e-12], [2e-7, 5e-10]),
    ([403.2048155503418, 0.9999999611288283, 1.6666330733659139e-6], [7e-11, 2e-10], [3e-6, 1e-8]),
    ([401.7279756417218, 0.9967336073177366, 0.028124107513634377], [6e-14, 2e-13], [2e-10, 6e-12]),
    ([400.03776119193526, 0.992145238567645, 2.82005351513023e-5], [4e-12, 6e-12], [2e-7, 5e-10]),
    ([403.2035488450075, 0.9999968195361747, 1.4166380619114534e-6], [7e-11, 2e-10], [3e-6, 1e-8]),
    ([0.039053777823303854, 9.685840717553886e-5, 1.3137983285890241e-14], [9e-11, 2e-8], [0.0003, 1e-6]),
    ([4.032048274024863e-10, 9.99999980864801e-13, 2.7861861820858364e-25], [5e-14, 3e-7], [2e-5, 6e-6]),
    ([4.032050509376019e-10, 1.0000002118805654e-12, -1.776867013104214e-25], [3e-13, 4e-7], [0.02, 5e-5]),
    ([628.0567640531586, 62.805676405315864, 628.0567640531586], [8e-14, 8e-15], [5e-11, 2e-12]),
    ([9935.996368958868, 25.132741228718533, 14.878582807403777], [2e-13, 6e-15], [2e-11, 6e-13]),
    ([15968.986565966643, 40.90353634973895, 39.07555526508993], [6e-14, 3e-15], [2e-11, 1e-12]),
    ([16892.41232596552, 43.35397861953886, 43.83932641018146], [2e-13, 2e-14], [2e-11, 2e-12]),
    ([45727.05574003037, 125.66370614359101, 351.8583772020476], [5e-13, 4e-14], [1e-11, 6e-13]),
    ([127948.51814259643, 565.4866776461649, 5343.849103756276], [2e-13, 9e-15], [4e-12, 2e-13]),
    ([3.926896570232223e-7, 0.015707963267948963, 1.1780827153979747e-6], [8e-20, 9e-16], [2e-17, 2e-14]),
    ([3.92689657032647e-7, 0.015707963267760472, 1.178082715397975e-6], [7e-20, 9e-16], [2e-17, 2e-14]),
    ([0.013314100844407364, 0.4090353634973913, 0.0390755549321287], [2e-16, 9e-16], [4e-14, 4e-14]),
    ([0.013314100844407331, 0.4090353632599585, 0.03907555490894334], [3e-16, 2e-15], [4e-14, 4e-14]),
    ([0.014957122372591433, 0.4335397861953915, 0.043839326059454516], [2e-15, 9e-16], [3e-13, 3e-13]),
    ([0.014957122372591433, 0.433539785944242, 0.04383932603346054], [3e-15, 3e-15], [3e-13, 3e-13]),
    ([0.12566370546500757, 1.256637061435917, 0.3518583763877558], [2e-15, 2e-15], [2e-14, 2e-14]),
    ([0.12566370546500757, 1.2566370607573332, 0.3518583761841806], [2e-15, 9e-16], [2e-14, 2e-14]),
    ([3.1415926517048387, 6.283185305294632, 6.283185304352155], [1e-15, 1e-15], [6e-15, 3e-15]),
    ([0.05455535394024052, 0.7252787853991753, 0.18635671997498474], [3e-16, 1e-15], [3e-13, 3e-13]),
    ([0.008280397828411746, 0.9967367489353436, 0.033085136448212954], [2e-15, 2e-15], [2e-13, 3e-13]),
    ([0.00033331197875439555, 0.9999649085287899, 0.0013332695542723108], [2e-14, 4e-14], [3e-12, 4e-12]),
    ([0.7853981633974483, 1.5707963267948966, 0.7853981633974484], [5e-16, 1e-15], [4e-14, 2e-14]),
    ([0.7853981631318289, 1.570796326653525, 0.7853981633017846], [1e-15, 1e-15], [6e-14, 3e-14]),
    ([1269.846926926338, 6.283185305294782, 6.283185304352347], [4e-14, 1e-15], [3e-12, 3e-13]),
    ([274.3498290242583, 0.7252787853991813, 0.18635671997495973], [2e-13, 2e-13], [5e-11, 2e-11]),
    ([401.7292423658378, 0.9967367489353367, 0.03308513644813701], [2e-13, 1e-13], [2e-10, 5e-12]),
    ([403.19074639942187, 0.9999649085287518, 0.0013332695542871804], [2e-13, 2e-13], [4e-9, 2e-11]),
    ([153.42257289822007, 1.5707963267948968, 0.7853981633974553], [4e-14, 2e-15], [3e-11, 3e-12]),
    ([153.42257277012396, 1.5707963266534535, 0.7853981633017517], [7e-14, 2e-15], [3e-11, 3e-12]),
];

/// `loops` run backwards, each edge's stored span as it was.
fn backwards(loops: &[Vec<LoopEdge<f64>>]) -> Vec<Vec<LoopEdge<f64>>> {
    loops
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
        .collect()
}

/// **Every face reads its record's shape term and area to its own
/// digits, and its interval reading holds them**: at home, turned and
/// moved, at every radius, and turned inside out, its loops run backwards
/// under the other sense bit as `revert` writes it, where the flux and the
/// shape term are the negatives and the area is the same. Its premises
/// decide each of them, down to a chip a micron wide and a millimetre hole
/// on a sphere of 200 km, at both scalars.
fn faces_read_their_records(turned: bool, sense: FaceSense) {
    let faces = faces();
    assert_eq!(faces.len(), REFERENCES.len());
    for (face, ([flux, area, shape], miss, width)) in faces.into_iter().zip(REFERENCES) {
        let (outline, r, placed) = face;
        if placed != turned {
            continue;
        }
        let along = Ball::new(r, placed).record(outline);
        let (record, sign) = if sense == FaceSense::ALONG {
            (along, 1.0)
        } else {
            let run_back = backwards(&along.1);
            ((along.0, run_back), -1.0)
        };
        let what = format!("{}, sign {sign}", what(face));
        let (flux, shape) = (sign * flux, sign * shape);
        let (got_shape, _, got_area) = read_as(&record, sense);
        let i = interval_read(&record, sense);
        for (name, got, want, miss) in [
            ("shape term", got_shape, shape, miss[0]),
            ("area", got_area, area, miss[1]),
        ] {
            assert!(
                (got - want).abs() <= miss * area,
                "{what}: the {name} {got:e} misses {want:e} by {:e} of the area",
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
                "{what}: the interval {name} [{lo:e}, {hi:e}] must contain {want:e}"
            );
            assert!(
                hi - lo <= width * area,
                "{what}: the interval {name} reads {:e} of the area wide",
                (hi - lo) / area
            );
        }
    }
}

#[test]
fn a_sphere_face_at_home_reads_its_record_to_its_own_digits() {
    faces_read_their_records(false, FaceSense::ALONG);
}

#[test]
fn a_sphere_face_at_home_inside_out_reads_its_record_to_its_own_digits() {
    faces_read_their_records(false, FaceSense::AGAINST);
}

#[test]
fn a_sphere_face_turned_and_moved_reads_its_record_to_its_own_digits() {
    faces_read_their_records(true, FaceSense::ALONG);
}

#[test]
fn a_sphere_face_turned_moved_and_inside_out_reads_its_record_to_its_own_digits() {
    faces_read_their_records(true, FaceSense::AGAINST);
}

/// **A face whose boundary stands off its sphere reads its strip, whichever
/// form its size picks** (`[geom-brep.face-anchored.strip]`): its shape term
/// and its area meet the oracle's one real ([`REFERENCES`]) to `1e-6` of
/// what the stand-off moves either by, and the rounding of the boundary's
/// points at the radius. The caps stand either side of the size that picks
/// the form.
#[test]
fn a_face_off_its_sphere_reads_its_strip_whichever_form_reads_it() {
    let mut read_off = 0;
    for (face, ([_, area, shape], ..)) in faces().into_iter().zip(REFERENCES) {
        let (outline @ (Grown(_) | Raised(_) | Stood(_) | Octant(1.0)), r, false) = face else {
            continue;
        };
        read_off += 1;
        let (got_shape, _, got_area) = read(&Ball::new(r, false).record(outline));
        assert!(
            (got_shape - shape).abs() <= (1e-6 * OFF + f64::EPSILON * r) * area
                && (got_area - area).abs()
                    <= 1e-6 * OFF / r * area + 4.0 * f64::EPSILON * (area + r * area.sqrt()),
            "{}: the shape term {got_shape:e} misses {shape:e} by {:e} of δ·A, the area \
             {got_area:e} misses {area:e} by {:e} of δ·A/R",
            what(face),
            (got_shape - shape).abs() / (OFF * area),
            (got_area - area).abs() * r / (OFF * area)
        );
    }
    assert_eq!(read_off, 13);
}

/// **A boundary moved along the sphere's normal moves the strip alone**
/// (`[geom-brep.face-anchored.strip]`): each face's loops scaled about the
/// centre by `1 + δ/R` keep their feet, so the area stands, and the flux
/// moves by what the strip adds to the vector area, `(1 + δ/R)² − 1` of it,
/// at the centre. It is held to the rounding of the scaled records.
#[test]
fn a_boundary_moved_along_its_rays_moves_its_strip_alone() {
    for (outline, r) in [
        (Cap(1e-6), 50.0),
        (Cap(0.0651), 10.0),
        (Cap(0.069), 10.0),
        (Cap(0.9), 10.0),
        (Patch(LEANS), 10.0),
        (Holed(LEANS, 1.0, 0.05), 10.0),
        (Octant(0.0), 1.0),
    ] {
        let ball = Ball::new(r, false);
        let (surface, loops) = ball.record(outline);
        let scale = 1.0 + OFF / r;
        let out = |p: Point3<f64>| ball.c + (p - ball.c) * scale;
        let moved: Vec<Vec<LoopEdge<f64>>> = loops
            .iter()
            .map(|lp| {
                let edges = lp
                    .iter()
                    .map(|e| recircled(e, |centre, radius| (out(centre), radius * scale)))
                    .collect();
                let points = lp.iter().map(|e| out(e.vertex_points().unwrap().0));
                state_vertex_points(edges, points.collect()).unwrap()
            })
            .collect();
        let va = loops.iter().fold(v3(0.0, 0.0, 0.0), |va, lp| {
            va + loop_vector_area(lp, ball.c).unwrap()
        });
        let strip = (ball.c - p3(0.0, 0.0, 0.0)).dot(va) * ((OFF / r) * (2.0 + OFF / r));
        let (_, flux, area) = read(&(surface.clone(), loops));
        let (_, moved_flux, moved_area) = read(&(surface, moved));
        assert!(
            (moved_flux - flux - strip).abs() <= (1e-5 * OFF + 8.0 * f64::EPSILON * r) * area
                && (moved_area - area).abs() <= 1e-5 * OFF / r * area + 4.0 * f64::EPSILON * area,
            "{outline:?} on R {r}: the flux moves by {:e} where its strip is {strip:e}, the area \
             {area:e} by {:e}",
            moved_flux - flux,
            moved_area - area
        );
    }
}

/// **What a circle whose axis passes off the centre leaves out is enclosed,
/// and not padded onto a value** (`[geom-brep.face-anchored.strip]`): the
/// region between an arc whose circle is moved `p` across its axis, and the
/// great arc that closes it along the same rays. `p` is large, so the second
/// order in it shows. The arc's plane stands 0.516 of the radius off, where
/// the bound is closest to what it bounds. The `f64` reading is the first
/// order's, and misses by more than half the enclosure's half-width; the
/// enclosure is about it, and holds the one real. Half the bound would not.
///
/// The references are `scripts/oracles/sphere_face_mpmath.py`'s.
#[test]
fn a_circle_moved_across_its_axis_is_enclosed_to_its_second_order() {
    for (p, [flux, area]) in MOVED {
        let record = moved_segment(p);
        let (_, got_flux, got_area) = read_in(&record, FaceSense::ALONG, wide_band());
        let i = interval_read_in(&record, FaceSense::ALONG, wide_band());
        for (name, got, want, i) in [
            ("flux", got_flux, flux, i.flux),
            ("area", got_area, area, i.area),
        ] {
            let half = 0.5 * (i.hi() - i.lo());
            let miss = (got - want).abs();
            assert!(
                i.lo() <= want && want <= i.hi() && 0.5 * half < miss && miss < half,
                "p {p:e}: the {name} {got:e} misses {want:e} by {miss:e}, where it is enclosed in \
                 [{:e}, {:e}], {half:e} either side",
                i.lo(),
                i.hi()
            );
        }
    }
}

/// [`moved_segment`]'s flux about the world origin and its area, by `p`.
const MOVED: [(f64, [f64; 2]); 2] = [
    (2e-3, [0.03335330480125812, 0.03335330480125812]),
    (-2e-3, [0.0336972101851572, 0.0336972101851572]),
];

/// The band that admits a circle moved by [`MOVED`]'s `p`.
fn wide_band() -> Band {
    Band::linear_at(Tol::witness(), 2.5e-3).expect("a linear band")
}

/// On the unit sphere about the world origin, the face between an arc of a
/// radian and the great arc back: the arc's circle is at 0.516 along `z`,
/// moved by `p` toward the arc's middle.
fn moved_segment(p: f64) -> Record {
    let ball = Ball {
        c: p3(0.0, 0.0, 0.0),
        r: 1.0,
        x: v3(1.0, 0.0, 0.0),
        y: v3(0.0, 1.0, 0.0),
        d: v3(0.0, 0.0, 1.0),
    };
    let along: f64 = 0.516;
    let radius = (1.0 - along * along).sqrt();
    let circle = Curve3::circle(
        p3(p, 0.0, along),
        ball.d,
        geom_core::Size::fixture(radius),
        v3(0.5_f64.cos(), -(0.5_f64.sin()), 0.0),
    );
    let arc = edge(circle, 0.0, 1.0, 0, 1);
    let [from, to] = [arc.traversal_start(), arc.traversal_ends().1];
    let back = ball.arc(unit(to - ball.c), unit(from - ball.c), 0.0, (1, 0));
    let loops = state_vertex_points(vec![arc, back], vec![from, to]).expect("a vertex per edge");
    let surface = Surface::Sphere {
        frame: geom::Frame::new(ball.c, ball.x, ball.y),
        radius: geom::Radius::new(ball.r, wide_band()).expect("positive on the wide band"),
    };
    (surface, vec![loops])
}

/// **A vertex put on an edge of a boundary that stands off its sphere moves
/// nothing** (`[geom-brep.face-anchored.strip]`): each edge cut in two on its
/// own carrier, at a point that is its own stored one, to a millionth of what
/// the stand-off moves. The anchor moves with the vertices, and with the
/// small square's on a sphere of its own size the form too.
#[test]
fn a_vertex_on_an_edge_off_its_sphere_moves_nothing() {
    for (outline, r) in [
        (Stood(LEANS), 0.8),
        (Stood(LEANS), 10.0),
        (Octant(1.0), 1.0),
        (Raised(0.2), 1.0),
    ] {
        let (surface, loops) = Ball::new(r, false).record(outline);
        let cut: Vec<Vec<LoopEdge<f64>>> = loops
            .iter()
            .map(|lp| {
                let many = u32::try_from(2 * lp.len()).unwrap();
                let (mut edges, mut points) = (Vec::new(), Vec::new());
                for (e, k) in lp.iter().zip((0..many).step_by(2)) {
                    let at = e.t0 + 0.37 * (e.t1 - e.t0);
                    let carrier = || e.carrier.clone();
                    points.extend([e.vertex_points().unwrap().0, e.carrier.eval(at)]);
                    edges.push(edge(carrier(), e.t0, at, k, k + 1));
                    edges.push(edge(carrier(), at, e.t1, k + 1, (k + 2) % many));
                }
                state_vertex_points(edges, points).unwrap()
            })
            .collect();
        let (_, flux, area) = read(&(surface.clone(), loops));
        let (_, cut_flux, cut_area) = read(&(surface, cut));
        assert!(
            (cut_flux - flux).abs() <= 1e-6 * OFF * area
                && (cut_area - area).abs() <= 1e-6 * OFF / r * area + 4.0 * f64::EPSILON * area,
            "{outline:?} on R {r}: the flux {flux:e} moves by {:e}, the area {area:e} by {:e}",
            cut_flux - flux,
            cut_area - area
        );
    }
}

/// **An enclosure that holds both forms reads one area**: caps whose rim
/// reaches a radius from its vertex to within a few ulps, whole and with a
/// millimetre hole, where the interval reading of which form serves
/// straddles zero. Each reads its `f64` area and its own in either sense,
/// no wider than a cap clear of the threshold does. An area whose whole
/// spheres were chosen apart from the rest would span a sphere there, and
/// its premise refuse.
#[test]
fn a_cap_at_the_threshold_reads_one_area_at_an_enclosure() {
    let r = 10.0;
    let ball = Ball::new(r, false);
    // The rim's farthest third, `√3·ρ`, and half that third's run, `π/3·ρ`.
    let at = r / (3.0_f64.sqrt() + TAU / 6.0);
    let (surface, _) = ball.record(Cap(0.05));
    let plane = |rho: f64| ((r - rho) * (r + rho)).sqrt();
    let cap = |rho: f64| TAU * r * rho * rho / (r + plane(rho));
    let hole = 1e-3;
    for k in -8..=8 {
        let rho = at * (1.0 + f64::from(k) * 4e-16);
        for holed in [false, true] {
            let mut loops = vec![ball.circle(plane(rho), rho, true)];
            let mut exact = cap(rho);
            if holed {
                loops.push(ball.circle(plane(hole), hole, false));
                exact -= cap(hole);
            }
            let loops: Vec<_> = loops
                .into_iter()
                .map(|lp| {
                    let points = lp.iter().map(LoopEdge::traversal_start).collect();
                    state_vertex_points(lp, points).unwrap()
                })
                .collect();
            let against = (surface.clone(), backwards(&loops));
            for (record, sense) in [
                ((surface.clone(), loops), FaceSense::ALONG),
                (against, FaceSense::AGAINST),
            ] {
                let (_, _, area) = read_as(&record, sense);
                let i = interval_read(&record, sense).area;
                assert!(
                    (area - exact).abs() <= 8.0 * f64::EPSILON * exact
                        && i.lo() <= exact
                        && exact <= i.hi()
                        && i.hi() - i.lo() <= 1e-12 * exact,
                    "k {k}, holed {holed}, {sense:?}: {area:e} and [{:e}, {:e}] against {exact:e}",
                    i.lo(),
                    i.hi()
                );
            }
        }
    }
}

/// **A loop is closed over its vertices' gaps**
/// (`[geom-brep.face-anchored.closed]`): a cap's rim in three arcs, each
/// stopping [`OFF`] short of the vertex the next one starts at, bounds the
/// whole rim's region less three slivers of the third order in the gap.
/// Its flux and area meet the whole rim's to a thousandth of what the
/// strips from the gaps to the middle hold, where a shape term left open
/// there misses all of them.
#[test]
fn a_loop_is_closed_over_its_vertices_gaps() {
    let ball = Ball::new(1.0, false);
    let whole = ball.record(Cap(0.04));
    let rim = &whole.1[0][0];
    let Curve3::Circle(circle) = rim.carrier else {
        unreachable!("a circle")
    };
    let rho = circle.radius();
    let short = OFF / rho;
    let cuts = [0.0, 1.9, 4.1, TAU];
    let arcs: Vec<LoopEdge<f64>> = (0..3u32)
        .map(|i| {
            let j = i as usize;
            let end = cuts[j + 1] - short;
            edge(rim.carrier.clone(), cuts[j], end, i, (i + 1) % 3)
        })
        .collect();
    let points = arcs.iter().map(LoopEdge::traversal_start).collect();
    let open = state_vertex_points(arcs, points).unwrap();
    let ((_, flux, area), (_, closed_flux, closed_area)) =
        (read(&whole), read(&(whole.0.clone(), vec![open])));
    // Three strips `OFF` wide at the rim, `ρ` long, standing `ρ²/2` off the
    // tangent plane at the middle by their ends: their share of `S`.
    let strips = 3.0 * OFF * rho * (rho * rho / 2.0) / 4.0;
    assert!(
        (closed_flux - flux).abs() <= 1e-3 * strips
            && (closed_area - area).abs() <= 1e-3 * OFF * rho,
        "flux {closed_flux:e} against {flux:e}, {:e} of the strips; area {closed_area:e} against \
         {area:e}, {:e} of them",
        (closed_flux - flux).abs() / strips,
        (closed_area - area).abs() / (OFF * rho)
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
        // At the run's ε, which no size here comes near.
        let band = Band::linear(Tol::witness()).expect("the run's linear band");
        let read = |record| read_in(record, FaceSense::ALONG, band);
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
    let both = |face: (String, Record, Band)| {
        [(face.clone(), FaceSense::ALONG), (face, FaceSense::AGAINST)]
    };
    let stated = faces().into_iter().map(|face| {
        let (shape, r, placed) = face;
        (what(face), Ball::new(r, placed).record(shape), band())
    });
    let moved = MOVED.map(|(p, _)| (format!("moved {p:e}"), moved_segment(p), wide_band()));
    for ((name, mut record, band), sense) in stated.chain(moved).flat_map(both) {
        if !sense.same_sense() {
            record.1 = backwards(&record.1);
        }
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
        let (s, flux, area) = read_in(&record, sense, band);
        let i = interval_read_in(&record, sense, band);
        println!(
            "SPHDUMP {{\"name\":{:?},\"along\":{},\"c\":{},\"R\":{:?},\"loops\":{:?},\"arcs\":[{}],\"lever\":{},\"offset\":{},\"shape\":{s:?},\"flux\":{flux:?},\"area\":{area:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            name,
            sense.same_sense(),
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
