//! **A spheroid face's area and flux carry their rates in every parameter of
//! the face**, to 100:1 both ways: a dual's tangent against a difference
//! quotient of the certified measure, which reads each moved plane as the
//! section aslant that it is. The planes that cut it are parallels,
//! meridians and sections aslant, and each is turned off its place, turned
//! about the axis and moved off its distance. The spheroid's radii, its
//! centre and its axis move too, and the face is on either side of it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::quad::RoundWindow;
use geom_brep::props::{
    FaceContribution, LoopEdge, PropsError, curved_face_loops, spheroid_face_rounds,
    state_vertex_points,
};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Decide, Dual64, DualInterval, ParamSymbol, Point3, Real, Size, Sym, Tol, Vec3,
};

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// A plane `x·n = d` over the unit sphere, its normal `n` at `lean` off the
/// polar axis and at the azimuth `about`. The face is where every plane's
/// `x·n` is at least its `d`.
#[derive(Clone, Copy)]
struct Plane<T> {
    lean: T,
    about: T,
    d: T,
    /// The section is a parallel, whose carrier is a circle.
    round: bool,
}

/// Where a spheroid is: its centre, and its axis by its angle from the
/// world's `z` and the azimuth that it leans at.
const PLACE: [f64; 5] = [5.0, 0.0, -7.0, 0.4, 0.7];

/// A spheroid of radii `(a, a·ratio)` at a [`PLACE`], and the planes, about
/// its own axes.
#[derive(Clone)]
struct Face<T> {
    a: T,
    ratio: T,
    /// The ratio's value, by which each section's longer axis is known.
    value: f64,
    planes: Vec<Plane<T>>,
    place: [T; 5],
    /// The material is on the spheroid's inner side: its loop is run the
    /// other way, against each edge's own carrier.
    against: bool,
    /// How far short of its vertex the first edge ends, in its parameter.
    short: f64,
    /// How far the first edge stands off its place, on the spheroid's own
    /// axes.
    off: [T; 3],
}

impl Face<f64> {
    /// The face of these planes at [`PLACE`], along the spheroid's normal.
    fn of(a: f64, ratio: f64, planes: Vec<Plane<f64>>) -> Self {
        Self {
            a,
            ratio,
            value: ratio,
            planes,
            place: PLACE,
            against: false,
            short: 0.0,
            off: [0.0; 3],
        }
    }

    /// How many numbers it is of.
    fn numbers(&self) -> usize {
        2 + 3 * self.planes.len() + PLACE.len()
    }

    /// It at `T`, each number by `by`, which is told its place. The first
    /// edge's offset is past the face's own [`Self::numbers`].
    fn lifted<T: Real>(&self, by: impl Fn(usize, f64) -> T) -> Face<T> {
        let plane = |(i, p): (usize, &Plane<f64>)| Plane {
            lean: by(2 + 3 * i, p.lean),
            about: by(3 + 3 * i, p.about),
            d: by(4 + 3 * i, p.d),
            round: p.round,
        };
        Face {
            a: by(0, self.a),
            ratio: by(1, self.ratio),
            value: self.value,
            planes: self.planes.iter().enumerate().map(plane).collect(),
            place: core::array::from_fn(|i| by(2 + 3 * self.planes.len() + i, self.place[i])),
            against: self.against,
            short: self.short,
            off: core::array::from_fn(|i| by(self.numbers() + i, self.off[i])),
        }
    }
}

impl<T: Decide> Face<T> {
    fn centre(&self) -> Point3<T> {
        let [x, y, z, ..] = self.place;
        Point3::new(x, y, z)
    }

    /// Its own axes, the polar one last.
    fn own_axes(&self) -> [Vec3<T>; 3] {
        let [.., lean, at] = self.place;
        let ((sin, cos), (su, cu)) = (lean.sin_cos(), at.sin_cos());
        [
            Vec3::new(cos * cu, cos * su, -sin),
            Vec3::new(-su, cu, T::zero()),
            Vec3::new(sin * cu, sin * su, cos),
        ]
    }

    fn sense(&self) -> FaceSense {
        FaceSense::of_same_sense(!self.against)
    }

    fn surface(&self) -> Surface<T> {
        let [x, _, z] = self.own_axes();
        Surface::Spheroid {
            frame: Frame::new(self.centre(), z, x),
            radii: SpheroidRadii::fixture(self.a, self.a * self.ratio, Tol::witness()),
        }
    }

    /// A vector of the unit sphere's, stretched and on the spheroid's axes.
    fn stretched(&self, v: Vec3<T>) -> Vec3<T> {
        let [x, y, z] = self.own_axes();
        (x * v.x + y * v.y + z * (v.z * self.ratio)) * self.a
    }

    /// A plane's normal and the two axes of its circle, the first level.
    fn axes(p: &Plane<T>) -> [Vec3<T>; 3] {
        let ((sin, cos), (su, cu)) = (p.lean.sin_cos(), p.about.sin_cos());
        let n = Vec3::new(sin * cu, sin * su, cos);
        let level = Vec3::new(-su, cu, T::zero());
        [n, level, n.cross(level)]
    }

    /// Where the circle of `p` leaves the side of `q`.
    fn corner(p: &Plane<T>, q: &Plane<T>) -> Vec3<T> {
        let ([m, ..], [n, ..]) = (Self::axes(p), Self::axes(q));
        let (one, dot) = (T::one(), m.dot(n));
        let less = one - dot.powi(2);
        let foot = m * ((p.d - q.d * dot) / less) + n * ((q.d - p.d * dot) / less);
        foot + m.cross(n) * ((one - foot.norm_squared()) / less).sqrt()
    }

    /// The face's loop, counterclockwise about each plane's normal, or
    /// [`Self::against`] it. Where the
    /// face may have `moved`, an edge that is a circle on it is an ellipse.
    fn edges(&self, moved: bool) -> Vec<LoopEdge<T>> {
        let n = self.planes.len();
        let edge = |i: usize| {
            let p = &self.planes[i];
            let [normal, level, up] = Self::axes(p);
            let r = (T::one() - p.d.powi(2)).sqrt();
            let turn = |v: Vec3<T>| v.dot(up).atan2(v.dot(level));
            let ends = if n == 1 {
                (T::zero(), T::tau())
            } else {
                let from = turn(Self::corner(&self.planes[(i + n - 1) % n], p));
                let to = turn(Self::corner(p, &self.planes[(i + 1) % n]));
                let short = to.middle().unwrap() < from.middle().unwrap();
                (from, if short { to + T::tau() } else { to })
            };
            let first = |x: T| if i == 0 { x } else { T::zero() };
            let ([x, y, z], [dx, dy, dz]) = (self.own_axes(), self.off.map(first));
            let raised = x * dx + y * dy + z * dz;
            let centre = self.centre() + self.stretched(normal * p.d) + raised;
            let [u, v] = [level, up].map(|axis| self.stretched(axis * r));
            let [long, high] = [u, v].map(|v| Size::fixture(v.norm()));
            let (carrier, from) = if !moved && (p.round || self.value == 1.0) {
                (Curve3::circle(centre, u.cross(v), long, u), T::zero())
            } else if v.norm().middle().unwrap() < u.norm().middle().unwrap() {
                let frame = Frame::new(centre, u.cross(v), u);
                (Curve3::Ellipse(Ellipse::new(frame, long, high)), T::zero())
            } else {
                let frame = Frame::new(centre, u.cross(v), v);
                let quarter = T::pi() * T::from_f64(0.5);
                (Curve3::Ellipse(Ellipse::new(frame, high, long)), quarter)
            };
            let tag = |i: usize| u32::try_from(i % n).unwrap();
            LoopEdge::hand_built(
                carrier,
                ends.0 - from,
                ends.1 - from - first(T::from_f64(self.short)),
                true,
                tag(i),
                tag(i + 1),
            )
        };
        let edges: Vec<_> = (0..n).map(edge).collect();
        let points = edges.iter().map(LoopEdge::traversal_start).collect();
        let edges = state_vertex_points(edges, points).expect("a vertex per edge");
        if !self.against {
            return edges;
        }
        let back = |e: LoopEdge<T>| LoopEdge {
            forward: !e.forward,
            start: e.end,
            end: e.start,
            ..e
        };
        edges.into_iter().rev().map(back).collect()
    }

    /// By [`curved_face_loops`], its carriers as a moved face's or not.
    fn read(&self, moved: bool) -> Result<FaceContribution<T>, PropsError> {
        curved_face_loops(&self.surface(), &[&self.edges(moved)], self.sense(), band())
    }
}

/// The certified area and flux of the face that these edges bound, at their
/// middles.
fn enclosed(face: &Face<f64>, edges: &[LoopEdge<Interval>]) -> Result<[f64; 2], PropsError> {
    spheroid_face_rounds::<f64>(
        &face.surface().read_brackets(),
        &[edges],
        &[],
        face.sense(),
        Point3::origin(),
        band(),
        RoundWindow::at(0),
        &mut |_, _| Ok(true),
    )
    .map(|run| [run.bounds.area, run.bounds.flux].map(|x: Interval| 0.5 * (x.lo() + x.hi())))
}

/// A face's own ([`enclosed`]).
fn certified(face: &Face<f64>, moved: bool) -> [f64; 2] {
    let edges = face.edges(moved);
    let edges: Vec<_> = edges.iter().map(LoopEdge::read_brackets).collect();
    enclosed(face, &edges).unwrap_or_else(|e| panic!("the certified measure: {e}"))
}

fn plane(lean: f64, about: f64, d: f64) -> Plane<f64> {
    Plane {
        lean,
        about,
        d,
        round: lean == 0.0 || lean == PI,
    }
}

/// The half space east of the meridian plane at the azimuth `u`, and west.
fn east(u: f64) -> Plane<f64> {
    plane(FRAC_PI_2, u + FRAC_PI_2, 0.0)
}
fn west(u: f64) -> Plane<f64> {
    plane(FRAC_PI_2, u - FRAC_PI_2, 0.0)
}
fn above(s: f64) -> Plane<f64> {
    plane(0.0, 0.4, s)
}
fn below(s: f64) -> Plane<f64> {
    plane(PI, 0.4, -s)
}

/// Each face, by its planes in the loop's order.
fn faces() -> Vec<(&'static str, Vec<Plane<f64>>)> {
    vec![
        (
            "a rectangle",
            vec![above(-0.3), west(1.1), below(0.6), east(0.0)],
        ),
        (
            "a rectangle by the pole",
            vec![above(0.95), west(1.1), below(0.985), east(0.0)],
        ),
        ("a sector", vec![above(0.2), west(2.0), east(0.3)]),
        (
            "a triangle to a section aslant",
            vec![plane(0.7, 0.9, 0.3), west(1.5), east(0.1)],
        ),
        ("a cap", vec![plane(0.7, 0.3, 0.3)]),
        ("a cap round a pole", vec![above(0.4)]),
        (
            "a lens over the pole",
            vec![plane(0.4, 1.0, 0.6), east(-0.6)],
        ),
        (
            "a triangle of sections aslant",
            vec![
                plane(0.5, 0.0, 0.2),
                plane(1.3, 2.2, 0.1),
                plane(1.4, -2.0, 0.15),
            ],
        ),
    ]
}

/// The eighth-order central difference's weights.
const WEIGHTS: [f64; 4] = [4.0 / 5.0, -1.0 / 5.0, 4.0 / 105.0, -1.0 / 280.0];

/// **A dual's rates are the measure's**, for every number of every face: a
/// rate `Dual64` reads against the difference quotient of its own values,
/// each face moved a step, which are held to the certified measure's where
/// the face stands and where each plane leans farthest. `DualInterval`'s
/// holds `Dual64`'s.
///
/// Mutants: the closed form's own rate kept, of a rectangle or of any face;
/// a meridian's circle about the edge's axis and not its image's; the rule's
/// nodes held at their places; its panels not halved, or as long
/// as the edge on a round one; a parallel's rate read
/// about the iso circle; the axis's tangent or the centre's dropped; the
/// edges' sum not signed by the face's side.
fn rates(value: f64, against: bool) {
    // Every second one on the inner side: a face of each kind of edge.
    for (name, planes) in faces().into_iter().step_by(1 + usize::from(against)) {
        let face = Face {
            against,
            ..Face::of(1.3, value, planes)
        };
        let size = 1.3 * 1.3 * value.max(1.0);
        let sizes = [size, size * (10.0 + 1.3 * value.max(1.0))];
        let read = |face: &Face<f64>, moved: bool, checked: bool| {
            let dual = face.lifted(|_, x| Dual64::constant(x)).read(moved);
            let read = dual.unwrap_or_else(|e| panic!("{name} at {value}: {e}"));
            let read = [read.area.value, read.flux.value];
            if checked {
                for (k, base) in certified(face, moved).into_iter().enumerate() {
                    let off = (read[k] - base).abs() / sizes[k];
                    assert!(off <= 1e-12, "{name} at {value}, {k}: {} {base}", read[k]);
                }
            }
            read
        };
        read(&face, false, true);
        let leans: Vec<usize> = (0..face.planes.len()).map(|i| 2 + 3 * i).collect();
        for i in 0..face.numbers() {
            let step = 2e-3 * value.min(1.0 / value) * if i == 1 { value } else { 1.0 };
            let at = |m: f64| {
                let face = face.lifted(|j, x| if i == j { x + m * step } else { x });
                read(&face, i >= 1, m == 4.0 && leans.contains(&i))
            };
            let mut want = [0.0; 2];
            for (m, by) in (1..).map(f64::from).zip(WEIGHTS) {
                let (up, down) = (at(m), at(-m));
                for (want, (up, down)) in want.iter_mut().zip(up.into_iter().zip(down)) {
                    *want += by * (up - down) / step;
                }
            }
            let name = format!("{name} at {value}, number {i}");
            // A round one's carriers are circles at that ratio alone.
            let moved = value == 1.0 && i == 1;
            let dual = face.lifted(|j, x| {
                if i == j {
                    Dual64::variable(x)
                } else {
                    Dual64::constant(x)
                }
            });
            let got = dual.read(moved).unwrap_or_else(|e| panic!("{name}: {e}"));
            let boxed = face.lifted(|j, x| {
                let x = Interval::from_f64(x);
                if i == j {
                    DualInterval::variable(x)
                } else {
                    DualInterval::constant(x)
                }
            });
            let boxed = boxed.read(moved).unwrap_or_else(|e| panic!("{name}: {e}"));
            // The rate in the ratio is of an oblate one's own size.
            let per = if i == 1 { value.min(1.0) } else { 1.0 };
            for (k, (got, boxed)) in [(got.area, boxed.area), (got.flux, boxed.flux)]
                .into_iter()
                .enumerate()
            {
                let (rate, bounds) = (got.deriv, boxed.deriv);
                let of = |x: f64| x / sizes[k] * per;
                let off = of((rate - want[k]).abs());
                assert!(off <= 1e-8, "{name}, {k}: {rate:e} against {:e}", want[k]);
                let miss = of((bounds.lo() - rate).max(rate - bounds.hi()));
                assert!(miss <= 1e-13, "{name}, {k}: {rate:e} outside {bounds:?}");
                // The sphere's own form is wide where the anchor's vertex
                // moves on a face of parallels
                // (work/nearpoint/a-sphere-faces-rate-is-wide-at-an-interval-dual-where-its-anchor-moves.md).
                if !face.planes.iter().any(|p| p.round) {
                    let wide = of(bounds.hi() - bounds.lo());
                    // An exact edge's offset is enclosed to its rounding,
                    // which the ratio magnifies, and its strip's rate takes
                    // that times the sharpest curvature beside it
                    // (`Stretch::strip_rests`).
                    let extreme = !(0.05..=20.0).contains(&value);
                    let most = if extreme { 2e-5 } else { 1e-7 };
                    assert!(wide <= most, "{name}, {k}: {bounds:?}");
                }
            }
        }
    }
}

/// **A rate with a face's numbers moving at once**, so that an edit to the
/// rule alone is answered in the fast set: a rectangle on the inner side,
/// whose edges run back, against the difference quotient of its values. What
/// would turn a parallel or a meridian into a section aslant holds still, so
/// that the values are the closed form's and not the rule's.
///
/// Mutants: the axis or the centre held still; the edges' sum not signed by
/// the face's side, or by an edge's direction.
#[test]
fn a_dual_carries_a_rectangles_rate_as_it_moves() {
    let planes = vec![above(-0.3), west(1.1), below(0.6), east(0.0)];
    let face = Face {
        against: true,
        ..Face::of(1.3, 1.5, planes)
    };
    // Every plane's lean and a meridian's distance.
    let still = [2, 5, 7, 8, 11, 13];
    let way = |i: usize| {
        if still.contains(&i) || i >= face.numbers() {
            0.0
        } else {
            (1.0 + 2.0 * i as f64).cos()
        }
    };
    let read = |m: f64| {
        let read = face.lifted(|i, x| Dual64::new(x + m * way(i), way(i)));
        let read = read.read(false).unwrap();
        [read.area, read.flux]
    };
    let step = 2e-3;
    let mut want = [0.0; 2];
    for (m, by) in (1..).map(f64::from).zip(WEIGHTS) {
        let (up, down) = (read(m * step), read(-m * step));
        for k in 0..2 {
            want[k] += by * (up[k].value - down[k].value) / step;
        }
    }
    for (got, want) in read(0.0).into_iter().zip(want) {
        let off = (got.deriv - want).abs() / want.abs();
        assert!(off <= 1e-8, "{got:?} against {want}");
    }
}

#[test]
fn a_dual_carries_every_rate_of_a_round_face() {
    rates(1.0, false);
}

#[test]
fn a_dual_carries_every_rate_of_an_oblate_face() {
    rates(0.1, false);
}

#[test]
fn a_dual_carries_every_rate_of_a_prolate_face() {
    rates(10.0, false);
}

#[test]
fn a_dual_carries_every_rate_of_an_oblate_face_on_the_inner_side() {
    rates(0.1, true);
}

#[test]
fn a_dual_carries_every_rate_of_a_prolate_face_on_the_inner_side() {
    rates(10.0, true);
}

#[test]
fn a_dual_carries_every_rate_of_a_flat_face() {
    rates(0.01, false);
}

#[test]
fn a_dual_carries_every_rate_of_a_slender_face() {
    rates(100.0, false);
}

/// **A meridian that turns off the axis moves the area by its tilt's rate
/// times `∫G dt`**: a sector's, where `∫G` has a closed form, `sin·cos·G +
/// V(cos) − M·cos` with `V(x) = ∫₀ˣ √(1 + (κ² − 1)x²)`. A reference that
/// takes no difference.
///
/// Mutant: the closed form's own rate kept.
#[test]
fn a_meridians_tilt_has_its_own_rate() {
    for value in [0.01, 0.1, 10.0, 100.0_f64] {
        let face = Face::of(1.0, value, vec![above(0.2), west(2.0), east(0.3)]);
        let tilted = |ratio: f64| {
            let face = Face {
                ratio,
                value: ratio,
                ..face.clone()
            };
            let dual = face.lifted(|j, x| {
                if j == 2 + 3 {
                    Dual64::variable(x)
                } else {
                    Dual64::constant(x)
                }
            });
            dual.read(false).unwrap().area.deriv
        };
        // `∫₀ˣ √(p + q·x²)`, and the element's mean over the sphere.
        let integral = |p: f64, q: f64, x: f64| {
            let e = q.abs().sqrt();
            let turn = if q > 0.0 {
                (e * x / p.sqrt()).asinh()
            } else {
                (e * x / p.sqrt()).asin()
            };
            0.5 * (x * (p + q * x * x).sqrt() + p * turn / e)
        };
        let sq = value * value;
        let element = |s: f64| integral(sq, 1.0 - sq, s);
        let whole = element(1.0);
        // From the parallel up to the pole, along the angle from the equator.
        let over = |v: f64| {
            let (s, x) = v.sin_cos();
            let at_pole = (x.abs() < 1e-12).then_some(0.0);
            let form = at_pole.unwrap_or_else(|| s * (element(s) - whole * s) / x);
            form + integral(1.0, sq - 1.0, x) - whole * x
        };
        let sum = over(FRAC_PI_2) - over(0.2_f64.asin());
        // The plane leans, so the edge's tilt is `n·k`'s rate, `−1`; the
        // sphere's own rate, and where the corner moves, `M` times the
        // sphere's sector's: read at a round one.
        let sphere = tilted(1.0);
        let got = tilted(value);
        let corner = {
            // The parallel's end moves by the azimuth that the leaning plane
            // meets it at, `tan v` of its lean.
            let v = 0.2_f64.asin();
            let turned = -v.tan();
            turned * (element(0.2) - whole * 0.2)
        };
        let want = whole * sphere + sum - corner;
        assert!(
            (got - want).abs() <= 1e-12 * value.max(1.0),
            "{value}: {got} against {want}"
        );
    }
}

/// **The values are the closed form's, bit for bit, whatever the tangent**.
///
/// Mutant: the rule's own value kept beside its rate.
#[test]
fn a_duals_value_is_the_closed_forms() {
    for value in [0.1, 1.0, 10.0] {
        for (name, planes) in faces().into_iter().take(3) {
            let face = Face::of(1.3, value, planes);
            let plain = face.read(false).unwrap();
            let dual = face.lifted(|_, x| Dual64::variable(x)).read(false).unwrap();
            assert_eq!(plain.area.to_bits(), dual.area.value.to_bits(), "{name}");
            assert_eq!(plain.flux.to_bits(), dual.flux.value.to_bits(), "{name}");
        }
    }
}

/// A face's area at a dual that carries no rate, and by the certified measure.
fn both(face: &Face<f64>) -> [Result<f64, PropsError>; 2] {
    let read = face.lifted(|_, x| Dual64::constant(x)).read(false);
    let edges = face.edges(false);
    let edges: Vec<_> = edges.iter().map(LoopEdge::read_brackets).collect();
    [
        read.map(|read| read.area.value),
        enclosed(face, &edges).map(|[area, _]| area),
    ]
}

/// **A gap that the band leaves in a loop is closed as the certified measure
/// closes it**: an edge aslant ends short of its vertex, and the area is the
/// certified one far within what the gap takes.
///
/// Mutant: the joins left out of the rule's sum.
#[test]
fn a_gap_beside_an_edge_aslant_is_closed() {
    for value in [0.1, 10.0] {
        let (_, planes) = faces().pop().unwrap();
        let face = Face::of(1.0, value, planes);
        let [whole, _] = both(&face).map(Result::unwrap);
        let short = 5e-10 / value.max(1.0);
        let [got, want] = both(&Face { short, ..face }).map(Result::unwrap);
        assert!((got - want).abs() <= 1e-13 * value.max(1.0), "{got} {want}");
        assert!(
            (got - whole).abs() <= 1e-9 * value.max(1.0),
            "{got} {whole}"
        );
    }
}

/// **A `DualInterval`'s area holds the area inside the feet of an edge that
/// stands off its spheroid** by half the band: a cap's, its section moved
/// along the axis. The feet are taken to the first order, and the area moves
/// by the strip out to them. What it is on the spheroid is the dual's own
/// value, which [`rates`] holds to the certified measure's.
///
/// Mutant: what the edges' strips move the area by left out.
#[test]
fn an_enclosure_holds_the_area_inside_the_feet() {
    for ratio in [0.1, 1.5] {
        let off = 5e-10;
        let face = Face::of(1.0, ratio, vec![plane(1.3, 0.3, 0.5)]);
        let [n, level, up] = Face::axes(&face.planes[0]);
        let r = 0.75_f64.sqrt();
        let count = 256;
        let strip = |k: u32| {
            let step = core::f64::consts::TAU / f64::from(count);
            let (sin, cos) = (f64::from(k) * step).sin_cos();
            let at = n * 0.5 + (level * cos + up * sin) * r;
            let along = (up * cos - level * sin) * r;
            let m = Vec3::new(at.x, at.y, at.z / (ratio * ratio));
            let rise = off / ratio;
            let moved = Vec3::unit_z() * rise - m * (at.z * rise / at.dot(m));
            let element = (ratio * ratio * (1.0 - at.z * at.z) + at.z * at.z).sqrt();
            element * moved.dot(along.cross(at)) * step
        };
        let moved: f64 = (0..count).map(strip).sum();
        let on = face.lifted(|_, x| Dual64::constant(x)).read(false);
        let want = on.unwrap().area.value + moved;
        let face = Face {
            off: [0.0, 0.0, off],
            ..face
        };
        let read = face.lifted(|_, x| DualInterval::constant(Interval::from_f64(x)));
        let area = read.read(false).unwrap().area.value;
        assert!(moved.abs() > 1e-12, "{ratio}: moved by {moved:e}");
        assert!(
            area.lo() <= want && want <= area.hi(),
            "{ratio}: {want} outside {area:?}, moved by {moved:e}"
        );
    }
}

/// **What a cap's rim moves its area and its flux by where it stands off its
/// section**, to the first order in `off`: the strip inside the feet, and the
/// volume out to the rim about the world's origin.
fn strip(face: &Face<Dual64>) -> [Dual64; 2] {
    let [x, y, z] = face.own_axes();
    let [n, level, up] = Face::axes(&face.planes[0]);
    let (d, one) = (face.planes[0].d, Dual64::one());
    let r = (one - d.powi(2)).sqrt();
    let (a, squared) = (face.a, face.ratio.powi(2));
    let [dx, dy, dz] = face.off;
    let raised = Vec3::new(dx / a, dy / a, dz / (a * face.ratio));
    let out = x * dx + y * dy + z * dz;
    let count = 256_u32;
    let step = core::f64::consts::TAU / f64::from(count);
    (0..count).fold([Dual64::zero(); 2], |[area, flux], k| {
        let (sin, cos) = Dual64::constant(f64::from(k) * step).sin_cos();
        let at = n * d + (level * cos + up * sin) * r;
        let along = (up * cos - level * sin) * r;
        let m = Vec3::new(at.x, at.y, at.z / squared);
        let moved = raised - m * (at.dot(raised) / at.dot(m));
        let element = (squared * (one - at.z.powi(2)) + at.z.powi(2)).sqrt();
        let point = (face.centre() - Point3::origin()) + face.stretched(at);
        let by = Dual64::constant(step);
        [
            area + a.powi(2) * element * moved.dot(along.cross(at)) * by,
            flux + point.dot(out.cross(face.stretched(along))) * by,
        ]
    })
}

/// **A rate's enclosure holds the rate where an edge stands off its
/// spheroid, and where it leaves it**: of a cap's area and flux, in every
/// number of the face and of its rim's offset, one at a time and all
/// together. The rim is a parallel and two sections aslant, half the band off,
/// a hundredth of it, and exactly on with an offset that moves. The truth is
/// the face's own rate on its spheroid, which [`rates`] holds to the
/// certified measure's, and the strip's ([`strip`]).
///
/// Where the rim is a section that moves as its spheroid does, the enclosure
/// is narrow.
///
/// Mutants, each of `Stretch::strip_rests`: the offset's rate across the axis
/// left out; the offset's slope times the strip, which is nothing on the
/// spheroid. The other numbers' are red in the rows below that move an
/// edge's own, and in the strip's own row, which moves each alone
/// (`each_of_a_strips_numbers_has_its_own_rate`).
#[test]
fn an_enclosure_holds_the_rate_of_an_edge_that_stands_off() {
    for ratio in [0.01, 0.1, 1.5, 10.0] {
        let mixed = [3e-10, -2e-10, 1e-10];
        for (lean, offs) in [
            (0.0, [[0.0; 3], [0.0, 0.0, 5e-12], [0.0, 0.0, 5e-10]]),
            (0.7, [[0.0; 3], [0.0, 0.0, 5e-10], mixed]),
            (1.4, [[0.0; 3], [0.0, 0.0, 5e-10], mixed]),
        ] {
            for off in offs {
                let face = Face {
                    off,
                    ..Face::of(1.0, ratio, vec![plane(lean, 0.3, 0.3)])
                };
                let numbers = face.numbers() + 3;
                let hold = |way: &dyn Fn(usize) -> f64, narrow: bool, what: &str| {
                    let moved = face.lifted(|i, x| Dual64::new(x, way(i)));
                    let on = Face {
                        off: [Dual64::zero(); 3],
                        ..moved.clone()
                    };
                    let (on, by) = (on.read(false).unwrap(), strip(&moved));
                    let point = Interval::from_f64;
                    let boxed = face.lifted(|i, x| DualInterval::new(point(x), point(way(i))));
                    let boxed = boxed.read(false).unwrap();
                    let size = ratio.max(1.0);
                    for (k, (on, by, got)) in [
                        (on.area.deriv, by[0].deriv, boxed.area.deriv),
                        (on.flux.deriv, by[1].deriv, boxed.flux.deriv),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let want = on + by;
                        // The truth is an `f64`'s.
                        let slack = 1e-12 * size * if k == 0 { 1.0 } else { 20.0 };
                        assert!(
                            got.lo() <= want + slack && want - slack <= got.hi(),
                            "{ratio}, lean {lean}, off {off:?}, {what}, {k}: {want} outside {got:?}"
                        );
                        let wide = (got.hi() - got.lo()) / size;
                        assert!(
                            !narrow || wide < if ratio < 0.05 { 1e-6 } else { 1e-7 },
                            "{ratio}, {what}, {k}: {got:?}"
                        );
                    }
                };
                for i in 0..numbers {
                    // A parallel's circle that leans is no section.
                    let on = off == [0.0; 3] && lean > 0.0 && i < face.numbers();
                    let one = |j: usize| f64::from(u8::from(i == j));
                    hold(&one, on, &format!("number {i}"));
                }
                hold(&|_| 1.0, false, "together");
                let signs = |j: usize| if j % 3 == 1 { -1.0 } else { 1.0 };
                hold(&signs, false, "together, both ways");
            }
        }
    }
}

/// **A rate's enclosure over a box holds each member's rate**, at the box's
/// ends and not at its middle alone: a cap whose rim's offset is known to a
/// hundredth of the band, about the spheroid itself and about half the band off
/// it, in the offset's own three numbers and in the plane's distance.
///
/// Mutant: the strip's rate left out. That a slope counts by its most over
/// the box is geom-core's row (`a_remainder_is_known_only_to_its_bound`).
#[test]
fn an_enclosure_over_a_box_holds_each_members_rate() {
    for (ratio, lean, off) in [(0.1, 0.0, 0.0), (1.5, 0.7, 0.0), (1.5, 1.4, 4e-10)] {
        let face = Face {
            off: [0.0, 0.0, off],
            ..Face::of(1.0, ratio, vec![plane(lean, 0.3, 0.3)])
        };
        let first = face.numbers();
        for moves in [4, first, first + 1, first + 2] {
            let way = |i: usize| f64::from(u8::from(i == moves));
            let boxed = face.lifted(|i, x| {
                let wide = if i >= first { 1e-11 } else { 0.0 };
                let x = Interval::from_bounds(x - wide, x + wide);
                DualInterval::new(x, Interval::from_f64(way(i)))
            });
            let boxed = boxed.read(false).unwrap();
            for corner in 0..8 {
                let at = |i: usize, x: f64| {
                    let side = i >= first && corner >> (i - first) & 1 == 1;
                    let wide = if i < first { 0.0 } else { 1e-11 };
                    Dual64::new(if side { x + wide } else { x - wide }, way(i))
                };
                let moved = face.lifted(at);
                let on = Face {
                    off: [Dual64::zero(); 3],
                    ..moved.clone()
                };
                let (on, by) = (on.read(false).unwrap(), strip(&moved));
                for (want, got) in [
                    (on.area.deriv + by[0].deriv, boxed.area.deriv),
                    (on.flux.deriv + by[1].deriv, boxed.flux.deriv),
                ] {
                    // The truth is an `f64`'s.
                    let slack = 2e-11;
                    assert!(
                        got.lo() <= want + slack && want - slack <= got.hi(),
                        "{ratio}, lean {lean}, off {off}, number {moves}, corner {corner}: \
                         {want} outside {got:?}"
                    );
                }
            }
        }
    }
}

/// **A rate's enclosure holds the rate of a rim that leaves its spheroid along
/// the axis beside a slender one's pole**, where the surface is steep to the
/// axis and the offset's part along it is most of what moves.
///
/// Mutant: the offset's rate along the axis left out of
/// `Stretch::strip_rests`.
#[test]
fn an_enclosure_holds_the_rate_of_a_rim_lifted_beside_a_pole() {
    let face = Face::of(1.0, 10.0, vec![above(0.99)]);
    let way = |i: usize| f64::from(u8::from(i == face.numbers() + 2));
    let want = strip(&face.lifted(|i, x| Dual64::new(x, way(i))));
    let point = Interval::from_f64;
    let held = face.lifted(|i, x| DualInterval::new(point(x), point(way(i))));
    let held = held.read(false).unwrap();
    for (want, got) in [
        (want[0].deriv, held.area.deriv),
        (want[1].deriv, held.flux.deriv),
    ] {
        assert!(
            got.lo() <= want && want <= got.hi(),
            "{want} outside {got:?}"
        );
    }
}

/// **A rate's enclosure holds the rate of an edge that slides along itself**,
/// its own far end moved alone, or its own circle turned in its plane: a
/// triangle of great circles of a ball, whose first edge stands off it by half
/// the band, across its plane or in it, and so ends that far from its corner's stored point. What moves is
/// the corner that the loop is closed by, from the edge's end to that point:
/// half the triangle of the end's own move and the gap.
///
/// Mutants, each of `Stretch::strip_rests`: the span's rate left out; the
/// circle's, both parts.
#[test]
fn an_enclosure_holds_the_rate_of_an_edge_that_slides() {
    let planes = [0.0, 2.1, 4.2].map(|about| plane(1.2, about, 0.0));
    for off in [[5e-10, 0.0, 0.0], [0.0, 5e-10, 0.0], [0.0, -5e-10, 0.0]] {
        let face = Face {
            off,
            ..Face::of(1.0, 1.0, planes.to_vec())
        };
        let edges = face.edges(false);
        let Curve3::Circle(rim) = &edges[0].carrier else {
            panic!("a ball's sections are circles");
        };
        let (frame, radius) = (rim.frame(), rim.radius());
        let (sin, cos) = edges[0].t1.sin_cos();
        let (u, v) = (frame.u_ref(), frame.v_ref());
        let end = frame.origin() + (u * cos + v * sin) * radius;
        let corner = edges[1].traversal_start();
        let moves = (v * cos - u * sin) * radius;
        let swept = moves.cross(corner - end) * 0.5;
        let want = [
            swept.dot((end - face.centre()).normalize()),
            swept.dot(end - Point3::origin()),
        ];
        for turned in [false, true] {
            let still = |x: f64| DualInterval::constant(Interval::from_f64(x));
            let held = face.lifted(|_, x| still(x));
            let mut edges = held.edges(false);
            let slides = DualInterval::variable(Interval::from_f64(0.0));
            if turned {
                let Curve3::Circle(rim) = &edges[0].carrier else {
                    panic!("a ball's sections are circles");
                };
                let frame = rim.frame();
                let u = frame.u_ref() + frame.v_ref() * slides;
                let size = Size::fixture(rim.radius());
                edges[0].carrier = Curve3::circle(frame.origin(), frame.axis(), size, u);
            } else {
                edges[0].t1 = edges[0].t1 + slides;
            }
            let read = curved_face_loops(&held.surface(), &[&edges], held.sense(), band());
            let read = read.unwrap();
            for (want, got) in want.into_iter().zip([read.area.deriv, read.flux.deriv]) {
                assert!(
                    got.lo() <= want + 1e-15 && want - 1e-15 <= got.hi(),
                    "{off:?}, turned {turned}: {want:e} outside {got:?}"
                );
            }
        }
    }
}

/// **The rate that a raised parallel's area has in the ratio**, against the
/// area inside its feet by Newton's foot at 50 digits: the cap of a spheroid
/// about the origin, its rim raised half the band.
///
/// Mutant: the strip's rate left out, which misses by `8.6e-6` of the first.
#[test]
fn a_raised_parallels_rate_is_its_feets() {
    for (ratio, want) in [
        (0.01, 0.047_049_596_925_479_7),
        (0.1, 0.461_260_430_161_216_3),
        (1.5, 2.635_305_881_624_139_4),
    ] {
        let face = Face {
            place: [0.0; 5],
            off: [0.0, 0.0, 5e-10],
            ..Face::of(1.0, ratio, vec![above(0.3)])
        };
        let one = |i: usize| Interval::from_f64(f64::from(u8::from(i == 1)));
        let read = face.lifted(|i, x| DualInterval::new(Interval::from_f64(x), one(i)));
        let rate = read.read(false).unwrap().area.deriv;
        assert!(rate.lo() <= want && want <= rate.hi(), "{ratio}: {rate:?}");
        assert!(rate.hi() - rate.lo() < 1e-2 * want, "{ratio}: {rate:?}");
    }
}

/// **A side off the centre by part of the band carries its plane's own
/// rate**, in its enclosure: the flux's in how far a side of a rectangle
/// stands off, against the spheroid's own integral at 45 digits. About the
/// plane that the closed form reads a meridian in it is `1.6e-10` off.
///
/// Mutant: a meridian read by the rule about that plane.
#[test]
fn a_side_off_the_centre_in_the_band_has_its_planes_rate() {
    let planes = vec![
        plane(0.0, 0.4, -0.3),
        plane(FRAC_PI_2, 1.1 - FRAC_PI_2, 3e-10),
        plane(PI, 0.4, -0.6),
        plane(FRAC_PI_2, FRAC_PI_2, 0.0),
    ];
    let face = Face {
        place: [0.5, -1.0, 2.0, 0.0, 0.0],
        ..Face::of(1.0, 1.5, planes)
    };
    let seed = |i: usize, x: f64| {
        DualInterval::new(
            Interval::from_f64(x),
            Interval::from_f64(f64::from(u8::from(i == 7))),
        )
    };
    let rate = face.lifted(seed).read(false).unwrap().flux.deriv;
    let want = -0.833_216_493_309_918_1;
    assert!(
        rate.lo() <= want && want <= rate.hi(),
        "{want} outside {rate:?}"
    );
    assert!(rate.hi() - rate.lo() < 1e-10, "{rate:?}");
}

/// **A dual refuses a face cut aslant whose edges meet away from their
/// vertices**, as the certified quadrature does: a cap with a round hole
/// across its rim. The hole inside the cap is measured.
///
/// Mutant: the question not asked where the rule reads the face.
#[test]
fn a_hole_across_an_aslant_rim_refuses_at_a_dual() {
    fn read<T: Decide>(hole: f64) -> Result<(), PropsError> {
        let of = |lean: f64, d: f64, against: bool| {
            let face = Face::of(1.0, 1.5, vec![plane(lean, 0.3, d)]);
            Face { against, ..face }.lifted(|_, x| T::from_f64(x))
        };
        let (rim, hole) = (of(0.7, 0.3, false), of(hole, 0.98, true));
        let loops = [rim.edges(false), hole.edges(false)];
        let loops = loops.each_ref().map(Vec::as_slice);
        curved_face_loops(&rim.surface(), &loops, FaceSense::ALONG, band()).map(|_| ())
    }
    // The rim stands `acos 0.3` off the cap's middle.
    let across = 0.7 + 0.3_f64.acos();
    for got in [read::<Dual64>(across), read::<DualInterval>(across)] {
        let Err(PropsError::SphereLoop { what }) = got else {
            panic!("{got:?}");
        };
        assert_eq!(what, geom_brep::SphereFaceRead::EdgesApart.key());
    }
    for got in [read::<Dual64>(1.2), read::<DualInterval>(1.2)] {
        got.unwrap();
    }
}

/// **A dual of structure reads a spheroid's face too**, its value the plain
/// dual's.
///
/// Mutant: the rule asked for at a scalar with an arm of its own alone.
#[test]
fn a_symbol_of_a_dual_reads_a_face() {
    let face = Face::of(1.0, 1.5, vec![plane(0.7, 0.3, 0.3)]);
    let want = face.lifted(|i, x| Dual64::new(x, f64::from(u8::from(i == 1))));
    let want = want.read(false).unwrap().area;
    let budget = geom_core::sym::SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (got, _) = geom_core::sym::with_session(budget, || {
        let of = |i: usize, x: f64| {
            if i == 1 {
                let name = ParamSymbol::new(test_utils::symbol_id("ratio"));
                Sym::param(name, Dual64::variable(x))
            } else {
                Sym::from_f64(x)
            }
        };
        face.lifted(of).read(false).unwrap().area.value()
    });
    assert!(
        (got.value - want.value).abs() <= 1e-14 * want.value.abs(),
        "{got:?} {want:?}"
    );
    assert!((got.deriv - want.deriv).abs() <= 1e-13, "{got:?} {want:?}");
}

/// **An edge aslant off its spheroid refuses at a dual** as it does by the
/// certified quadrature.
///
/// Mutant: its place not asked.
#[test]
fn an_edge_aslant_off_its_spheroid_refuses_at_a_dual() {
    for off in [1e-7, 1e-3] {
        let face = Face {
            off: [0.0, 0.0, off],
            ..Face::of(1.0, 1.5, vec![plane(0.7, 0.3, 0.3)])
        };
        for read in both(&face) {
            assert!(
                matches!(read, Err(PropsError::OffSurface { .. })),
                "{off}: {read:?}"
            );
        }
    }
}
