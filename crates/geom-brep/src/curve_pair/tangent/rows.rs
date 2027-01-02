//! Each kind of meeting against its closed form, at both duals: the
//! tangents [`meet`] hands out, and the base scalar's answer unmoved.

use geom::{Curve3, Frame};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual, Interval, Point3, Real, Size, TangentSlot, Tol, UnitVec3, Vec3};

use crate::curve_pair::{Hit, Meetings, Pose, Span, meet, pose};

/// The poses, one body per scalar: `v` is a number that moves with the
/// parameter at rate one (a constant at a scalar with no tangent).
struct Lane<T> {
    v: fn(f64) -> T,
}

type Side<T> = (Curve3<T>, (f64, f64));
/// A gap inside the band's zero: half of it.
fn gap() -> f64 {
    Tol::witness().eps() / 2.0
}
/// The angle, in radians, two curves pass each other at, its square two
/// thousand gaps.
fn shallow() -> f64 {
    (2e3 * gap()).sqrt()
}

/// The tangent of the angle [`Lane::walked_beside`] crosses at.
const SLANT: f64 = 0.2;
/// How far along the line that pose's witness stands from the crossing: in
/// the witness's ring, so the polished pair is not offered beside it.
fn beside() -> f64 {
    2.0 * Tol::witness().eps()
}

type Pair<T> = (Side<T>, Side<T>);

impl<T: geom::StoresFoot> Lane<T> {
    fn c(x: f64) -> T {
        T::from_f64(x)
    }
    fn at(&self, x: T, y: T, z: T) -> Point3<T> {
        Point3::new(x, y, z)
    }
    fn dir(x: f64, y: f64, z: f64) -> Vec3<T> {
        Vec3::new(Self::c(x), Self::c(y), Self::c(z))
    }
    fn line(&self, o: Point3<T>, d: Vec3<T>) -> Curve3<T> {
        Curve3::Line(geom::Line {
            origin: o,
            dir: UnitVec3::along(d),
        })
    }
    /// A circle in a plane of normal `z`, its angle from `+x`.
    fn circle(&self, x: T, y: T, r: T) -> Curve3<T> {
        Curve3::circle(
            self.at(x, y, Self::c(0.0)),
            Self::dir(0.0, 0.0, 1.0),
            Size::fixture(r),
            Self::dir(1.0, 0.0, 0.0),
        )
    }
    /// The ellipse of half-axes 2 along `x` and 1, centred at `x`.
    fn ellipse(&self, x: T) -> Curve3<T> {
        let frame = Frame::new(
            self.at(x, Self::c(0.0), Self::c(0.0)),
            Self::dir(0.0, 0.0, 1.0),
            Self::dir(1.0, 0.0, 0.0),
        );
        Curve3::Ellipse(geom::Ellipse::new(
            frame,
            Size::fixture(Self::c(2.0)),
            Size::fixture(Self::c(1.0)),
        ))
    }
    /// The parabola `y = (x − m)² + h` as a spline, its parameter
    /// `(x − m + 1)/2`.
    fn parabola(&self, m: T, h: T) -> Curve3<T> {
        let one = Self::c(1.0);
        let vector =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let knots = geom_core::spline::Knots::from(vector).fixture_at(Self::c);
        let points = [
            self.at(m - one, h + one, Self::c(0.0)),
            self.at(m, h - one, Self::c(0.0)),
            self.at(m + one, h + one, Self::c(0.0)),
        ];
        let net = geom::NurbsCurve3::new(knots, points.to_vec(), vec![one; 3]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    }

    /// A circle of radius `r` rolling round the unit circle, inside or
    /// outside, its contact at the angle `0.4 + p` of both.
    fn rolling(&self, r: f64, outside: bool) -> Pair<T> {
        let f = (self.v)(0.4);
        let far = if outside { 1.0 + r } else { 1.0 - r };
        // Outside, the rolling circle's own angle at the contact is a half
        // turn on.
        let own = if outside {
            0.4 + core::f64::consts::PI
        } else {
            0.4
        };
        let still = self.circle(Self::c(0.0), Self::c(0.0), Self::c(1.0));
        let rolls = self.circle(f.cos() * Self::c(far), f.sin() * Self::c(far), Self::c(r));
        ((still, (-0.6, 1.4)), (rolls, (own - 1.0, own + 1.0)))
    }
    fn rolling_outside(&self) -> Pair<T> {
        self.rolling(3.0, true)
    }
    fn rolling_inside(&self) -> Pair<T> {
        self.rolling(0.5, false)
    }
    /// The unit circle, sliding along the line `y = 1`.
    fn sliding(&self) -> Pair<T> {
        let circle = self.circle((self.v)(0.0), Self::c(0.0), Self::c(1.0));
        let o = self.at(Self::c(0.0), Self::c(1.0), Self::c(0.0));
        let line = self.line(o, Self::dir(1.0, 0.0, 0.0));
        ((circle, (0.6, 2.4)), (line, (-1.0, 1.0)))
    }
    /// The unit circle, and a tangent line that lifts off it.
    fn parting(&self) -> Pair<T> {
        let circle = self.circle(Self::c(0.0), Self::c(0.0), Self::c(1.0));
        let o = self.at(Self::c(0.0), (self.v)(1.0), Self::c(0.0));
        let line = self.line(o, Self::dir(1.0, 0.0, 0.0));
        ((circle, (0.6, 2.4)), (line, (-1.0, 1.0)))
    }
    /// A circle of radius 1/2 rolling round the ellipse, its contact at the
    /// ellipse's parameter `0.9 + p`.
    fn rolling_on_an_ellipse(&self) -> Pair<T> {
        let th = (self.v)(0.9);
        let (px, py) = (th.cos() * Self::c(2.0), th.sin());
        let n = Vec3::new(th.cos(), th.sin() * Self::c(2.0), Self::c(0.0)).normalize();
        let half = Self::c(0.5);
        let rolls = self.circle(px + n.x * half, py + n.y * half, half);
        (
            (self.ellipse(Self::c(0.0)), (0.2, 1.6)),
            (rolls, (3.3, 5.3)),
        )
    }
    /// The ellipse, and a circle about its centre that slides along `x`:
    /// they cross.
    fn crossing_ellipse(&self) -> Pair<T> {
        let slides = self.circle((self.v)(0.0), Self::c(0.0), Self::c(1.5));
        (
            (self.ellipse(Self::c(0.0)), (0.1, 1.4)),
            (slides, (0.1, 1.4)),
        )
    }
    /// The ellipse, and a unit circle rolling inside it, its contact at the
    /// ellipse's parameter `p`: it touches there and crosses the ellipse
    /// twice more, at `x = 2/3`.
    fn touch_beside_crossings(&self) -> Pair<T> {
        let th = (self.v)(0.0);
        let n = Vec3::new(th.cos(), th.sin() * Self::c(2.0), Self::c(0.0)).normalize();
        let within = self.circle(th.cos() * Self::c(2.0) - n.x, th.sin() - n.y, Self::c(1.0));
        (
            (self.ellipse(Self::c(0.0)), (-1.9, 1.9)),
            (within, (-2.6, 2.6)),
        )
    }
    /// A circle standing at `(1 + p, p, 0)` on the unit circle's plane, and
    /// the unit circle: the first touches the *plane* there, and crosses the
    /// unit circle square on.
    fn standing(&self) -> Pair<T> {
        let flat = self.circle(Self::c(0.0), Self::c(0.0), Self::c(1.0));
        let upright = Curve3::circle(
            self.at((self.v)(1.0), (self.v)(0.0), Self::c(1.0)),
            Self::dir(0.0, 1.0, 0.0),
            Size::fixture(Self::c(1.0)),
            Self::dir(0.0, 0.0, -1.0),
        );
        ((upright, (-0.7, 1.0)), (flat, (-1.0, 1.5)))
    }
    /// The unit circle, and a line [`gap`] above its top, sliding with it.
    fn apart(&self) -> Pair<T> {
        let ring = self.circle((self.v)(0.0), Self::c(0.0), Self::c(1.0));
        let over = self.at(Self::c(0.0), Self::c(1.0 + gap()), Self::c(0.0));
        (
            (ring, (0.6, 2.4)),
            (self.line(over, Self::dir(1.0, 0.0, 0.0)), (-1.0, 1.0)),
        )
    }
    /// A circle standing on the origin along `x`, sliding along `y`, and a
    /// line that passes [`gap`] above it at the angle [`shallow`].
    fn passing(&self) -> Pair<T> {
        self.passing_at(shallow())
    }
    fn passing_at(&self, angle: f64) -> Pair<T> {
        let upright = Curve3::circle(
            self.at(Self::c(0.0), (self.v)(0.0), Self::c(1.0)),
            Self::dir(0.0, -1.0, 0.0),
            Size::fixture(Self::c(1.0)),
            Self::dir(0.0, 0.0, -1.0),
        );
        let over = self.at(Self::c(0.0), Self::c(0.0), Self::c(gap()));
        let along = Self::dir(angle.cos(), angle.sin(), 0.0);
        (
            (upright, (-0.5, 0.6)),
            (self.line(over, along), (-0.5, 0.6)),
        )
    }
    /// Two lines crossing at the origin, the second sliding along the
    /// first.
    fn lines(&self) -> Pair<T> {
        let o = self.at(Self::c(0.0), Self::c(0.0), Self::c(0.0));
        let moved = self.at((self.v)(0.0), Self::c(0.0), Self::c(0.0));
        (
            (self.line(o, Self::dir(1.0, 0.0, 0.0)), (-1.0, 1.0)),
            (self.line(moved, Self::dir(1.0, 1.0, 0.0)), (-1.0, 1.0)),
        )
    }
    /// The parabola, sliding along `x`, and the vertical line through its
    /// lowest point, which it meets at its span's middle.
    fn walked_middle(&self) -> Pair<T> {
        let o = self.at(Self::c(0.0), Self::c(0.0), Self::c(0.0));
        (
            (self.parabola((self.v)(0.0), Self::c(0.0)), (0.0, 1.0)),
            (self.line(o, Self::dir(0.0, 1.0, 0.0)), (-0.5, 0.7)),
        )
    }
    /// The parabola `y = x² − s²/4`, and the line `y = p` it crosses at the
    /// sine `s` within rounding, its span's middle [`beside`] the crossing.
    fn walked_beside(&self) -> Pair<T> {
        let o = self.at(Self::c(0.0), (self.v)(0.0), Self::c(0.0));
        let middle = (SLANT / 2.0 + beside() + 1.0) / 2.0;
        (
            (
                self.parabola(Self::c(0.0), Self::c(-SLANT * SLANT / 4.0)),
                (middle - SLANT / 8.0, middle + SLANT / 8.0),
            ),
            (self.line(o, Self::dir(1.0, 0.0, 0.0)), (-0.5, 0.7)),
        )
    }
    /// The parabola, sliding, and the vertical line `x = 0.3`.
    fn walked(&self) -> Pair<T> {
        let o = self.at(Self::c(0.3), Self::c(0.0), Self::c(0.0));
        (
            (self.parabola((self.v)(0.0), Self::c(0.0)), (0.0, 1.0)),
            (self.line(o, Self::dir(0.0, 1.0, 0.0)), (-0.5, 0.7)),
        )
    }
}

type Pick<T> = fn(&Lane<T>) -> Pair<T>;

fn found<T: geom::StoresFoot>(v: fn(f64) -> T, pick: Pick<T>, swap: bool) -> Meetings<T> {
    let (mut a, mut b) = pick(&Lane { v });
    if swap {
        core::mem::swap(&mut a, &mut b);
    }
    let over = |(lo, hi): (f64, f64)| (T::from_f64(lo), T::from_f64(hi));
    let (a, b) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
    meet(&a, &b, Band::linear(Tol::witness()).unwrap()).unwrap()
}

/// One meeting inside both spans: each side's value and slope as a bracket.
type Read = [(f64, (f64, f64)); 2];

macro_rules! lane {
    ($name:ident, $base:ty) => {
        fn $name(pick: Pick<Dual<$base>>, plain: Pick<$base>) -> Vec<Read> {
            let bracket = |x: $base| (x.lo(), x.hi());
            let sides = |on_a: Hit<Dual<$base>>, on_b: Hit<Dual<$base>>| {
                [on_a, on_b].map(|hit| {
                    let Hit::On { t, .. } = hit else {
                        panic!("inside both spans: {hit:?}")
                    };
                    let (lo, hi) = bracket(t.value);
                    ((lo + hi) / 2.0, bracket(t.slot(TangentSlot(0)).unwrap()))
                })
            };
            let base = |x: f64| <$base as Real>::from_f64(x);
            let met = found(
                |x| Dual::variable(<$base as Real>::from_f64(x)),
                pick,
                false,
            );
            let alone = found(base, plain, false);
            let same = |x: $base, y: $base| {
                let ((a, b), (c, d)) = (bracket(x), bracket(y));
                a.to_bits() == c.to_bits() && b.to_bits() == d.to_bits()
            };
            assert_eq!(met.points.len(), alone.points.len(), "the base's answer");
            for (m, n) in met.points.iter().zip(&alone.points) {
                for (x, y) in [(m.on_a, n.on_a), (m.on_b, n.on_b)] {
                    let (Hit::On { t, .. }, Hit::On { t: s, .. }) = (x, y) else {
                        panic!("inside both spans: {x:?} {y:?}")
                    };
                    assert!(same(t.value, s), "the base's value: {t:?} {s:?}");
                }
                assert!(same(m.point.x.value, n.point.x) && same(m.point.y.value, n.point.y));
            }
            // The point moves as the first curve's own point at its parameter.
            let first = pick(&Lane {
                v: |x| Dual::variable(<$base as Real>::from_f64(x)),
            })
            .0
            .0;
            for m in &met.points {
                let Hit::On { t, .. } = m.on_a else {
                    panic!("inside both spans: {m:?}")
                };
                let on = first.eval(t);
                for (x, y) in [(m.point.x, on.x), (m.point.y, on.y), (m.point.z, on.z)] {
                    let slope = |x: Dual<$base>| bracket(x.slot(TangentSlot(0)).unwrap());
                    let ((a, b), (c, d)) = (slope(x), slope(y));
                    assert!(
                        a == c && b == d,
                        "the point's slope: {a}..{b}, not {c}..{d}"
                    );
                }
            }
            // Read with the operands exchanged, the slopes exchange too.
            let turned = found(|x| Dual::variable(<$base as Real>::from_f64(x)), pick, true);
            let mut out: Vec<Read> = met.points.iter().map(|m| sides(m.on_a, m.on_b)).collect();
            let mut back: Vec<Read> = turned
                .points
                .iter()
                .map(|m| sides(m.on_b, m.on_a))
                .collect();
            out.sort_by(|x, y| x[0].0.total_cmp(&y[0].0));
            back.sort_by(|x, y| x[0].0.total_cmp(&y[0].0));
            for (x, y) in out.iter().flatten().zip(back.iter().flatten()) {
                let near = (x.1.0 - y.1.0).abs() < 1e-5 * x.1.0.abs().max(1.0);
                assert!(near, "real in either order: {out:?} {back:?}");
            }
            out
        }
    };
}
lane!(at_f64, f64);
lane!(at_interval, Interval);

/// Both duals' readings of one pose.
macro_rules! both {
    ($pose:ident) => {
        [
            ("Dual<f64>", at_f64(Lane::$pose, Lane::$pose)),
            ("Dual<Interval>", at_interval(Lane::$pose, Lane::$pose)),
        ]
    };
}

/// `read`'s slopes are `want`, one pair a meeting.
fn slopes(read: [(&str, Vec<Read>); 2], want: &[[f64; 2]]) {
    for (scalar, met) in read {
        assert_eq!(met.len(), want.len(), "{scalar}: {met:?}");
        for (m, want) in met.iter().zip(want) {
            for ((_, (lo, hi)), want) in m.iter().zip(want) {
                // Relative past one: a shallow crossing's slope is large.
                let of = want.abs().max(1.0);
                assert!(
                    lo - 1e-6 * of <= *want && *want <= hi + 1e-6 * of && hi - lo < 1e-5 * of,
                    "{scalar}: {lo}..{hi}, not {want}, of {met:?}"
                );
            }
        }
    }
}

/// **Two circles that touch, one rolling round the other**, outside and
/// inside: the contact runs both at the parameter's own rate. Red where a
/// contact is read by a crossing's equations.
#[test]
fn two_circles_rolling_contact() {
    slopes(both!(rolling_outside), &[[1.0, 1.0]]);
    slopes(both!(rolling_inside), &[[1.0, 1.0]]);
}

/// **A circle sliding along a line it touches**: the contact stays at the
/// circle's top and runs along the line with it. Red as the row above.
#[test]
fn a_circle_sliding_on_a_line() {
    slopes(both!(sliding), &[[0.0, 1.0]]);
}

/// **A touch that parts as the parameter moves has the tangent of the
/// touch held** (module docs): nothing refuses, and the level, parallel
/// place stays put. Red where a contact is asked whether it lasts, and
/// where it is read by a crossing's equations.
#[test]
fn a_touch_that_parts_is_held() {
    slopes(both!(parting), &[[0.0, 0.0]]);
}

/// **A circle rolling round an ellipse**, whose contact the subdivision
/// places at a constant: on the ellipse at rate one, and on the circle at
/// the normal's, `2/(cos² + 4 sin²)`. Red where a touch of the subdivision
/// keeps the tangent of its own parameter.
#[test]
fn a_circle_rolling_on_an_ellipse() {
    let (sin, cos) = 0.9_f64.sin_cos();
    let turn = 2.0 / (cos * cos + 4.0 * sin * sin);
    slopes(both!(rolling_on_an_ellipse), &[[1.0, turn]]);
}

/// **An ellipse and a circle that cross**: `θ′ = −2/(3 sin θ)` on the
/// ellipse, with `cos²θ = 5/12`, and half that on the circle. Red where a
/// crossing of the subdivision keeps the tangent of its own parameter.
#[test]
fn an_ellipse_and_a_circle_crossing() {
    let slope = -2.0 / (3.0 * (7.0_f64 / 12.0).sqrt());
    slopes(both!(crossing_ellipse), &[[slope, slope / 2.0]]);
}

/// **A touch beside two crossings, in one generic pose**: each meeting is
/// read by what it is, the contact at rates `1` and `2` and the crossings
/// at `−1` and `−2`. Red where the pose, and not the reading that found the
/// candidate, says what it is.
#[test]
fn a_touch_beside_crossings_is_read_apart() {
    let still = Lane { v: |x| x };
    let (a, b) = still.touch_beside_crossings();
    let (a, b) = (Span::new(&a.0, a.1), Span::new(&b.0, b.1));
    let read = pose(&a, &b, Band::linear(Tol::witness()).unwrap()).unwrap();
    assert!(matches!(read, Pose::Generic(_)), "the trap: {read:?}");
    let want = [[-1.0, -2.0], [1.0, 2.0], [-1.0, -2.0]];
    slopes(both!(touch_beside_crossings), &want);
}

/// **A circle that touches the other's plane where it crosses the other**
/// is a crossing. The pose reads the pair by the steeper of the two
/// heights, the flat circle's; the other reading, by the height's double
/// root, is `pose::root_rows`'. Red where it is read as a contact.
#[test]
fn a_touch_of_the_plane_is_a_crossing_of_the_curve() {
    slopes(both!(standing), &[[1.0, 1.0]]);
}

/// **Two curves the band reads as meeting, a gap apart at a shallow angle,
/// keep their closest pair's tangent**: the circle's bend towards the line
/// moves it by the gap over the squared sine. Red where a crossing's step
/// leaves out the curves' second derivatives.
#[test]
fn a_crossing_a_gap_apart_is_its_closest_pairs() {
    let (sin, cos) = shallow().sin_cos();
    let det = sin * sin - gap();
    slopes(
        both!(passing),
        &[[sin * cos / det, sin * (1.0 - gap()) / det]],
    );
}

/// **Two lines crossing.** Red where a crossing is read by a contact's
/// equations.
#[test]
fn two_lines_crossing() {
    slopes(both!(lines), &[[1.0, 0.0]]);
}

/// **A walked meeting, at its span's middle and off it**: the middle is
/// the walk's own witness, a constant. Red where a walked meeting keeps the
/// tangent of the parameter it was found at.
#[test]
fn a_walked_crossing() {
    slopes(both!(walked_middle), &[[-0.5, 0.0]]);
    slopes(both!(walked), &[[-0.5, -0.6]]);
}

/// **A crossing found by a witness beside it is named at its root, with its
/// tangent.** The spline's middle is within the band of the line and not on
/// it. The curves turn between the two, so the closest pair's equations at the
/// middle would give a slope off by `6·d/s`, `d` the way between them. Red
/// where the middle is handed out.
#[test]
fn a_witness_beside_a_crossing_has_the_crossings_tangent() {
    let off = 6.0 * beside() / SLANT;
    for (scalar, met) in both!(walked_beside) {
        assert_eq!(met.len(), 1, "{scalar}: {met:?}");
        let [(s, spline), (_, line)] = met[0];
        let root = f64::midpoint(SLANT / 2.0, 1.0);
        assert!((s - root).abs() < beside() / 1e3, "{scalar}: at {s}");
        for ((lo, hi), want) in [(spline, 0.5 / SLANT), (line, 1.0 / SLANT)] {
            let slack = want * off / 20.0;
            assert!(
                lo - slack <= want && want <= hi + slack && hi - lo < slack,
                "{scalar}: {lo}..{hi}, not {want}"
            );
        }
    }
}

/// The first meeting of a pose handed out again as `root` says, and the
/// tangent of each side.
macro_rules! as_root {
    ($base:ty, $pose:ident, $root:expr) => {{
        let lane = Lane {
            v: |x| Dual::<$base>::variable(<$base as Real>::from_f64(x)),
        };
        let (a, b) = lane.$pose();
        let over = |(lo, hi): (f64, f64)| (Real::from_f64(lo), Real::from_f64(hi));
        let (a, b) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
        let band = Band::linear(Tol::witness()).unwrap();
        let m = meet(&a, &b, band).unwrap().points[0];
        let again = super::meeting((&a, &b), $root, (m.point, m.on_a, m.on_b), band);
        [(m.on_a, again.on_a), (m.on_b, again.on_b)].map(|(was, is)| {
            let (Hit::On { t, .. }, Hit::On { t: s, .. }) = (was, is) else {
                panic!("inside both spans")
            };
            assert_eq!(
                (t.value.lo(), t.value.hi()),
                (s.value.lo(), s.value.hi()),
                "the value stands"
            );
            let slope = s.slot(TangentSlot(0)).unwrap();
            (slope.lo(), slope.hi())
        })
    }};
}

/// **A pair no reading decided at an angle has a tangent only where the
/// angle is past the curves' turning**: two lines square enough are read as
/// a crossing, and at a touch the tangent is not real, the value standing
/// and nothing refusing, where the two stand a gap apart as well. Red where
/// that is not read, which hands on a finite slope at `Dual<f64>` for a sine
/// that is rounding, and where only the divisor is, which the gap holds
/// positive at no angle at all.
#[test]
fn an_unread_pair_has_a_tangent_where_it_stands_at_an_angle() {
    use crate::curve_pair::Root;
    for [a, b] in [
        as_root!(f64, lines, Root::Unread),
        as_root!(Interval, lines, Root::Unread),
    ] {
        assert!(
            (a.0 - 1.0).abs() < 1e-6 && (a.1 - 1.0).abs() < 1e-6,
            "{a:?}"
        );
        assert!(b.0.abs() < 1e-6 && b.1.abs() < 1e-6, "{b:?}");
    }
    for read in [
        as_root!(f64, rolling_outside, Root::Unread),
        as_root!(Interval, rolling_outside, Root::Unread),
        as_root!(f64, apart, Root::Unread),
        as_root!(Interval, apart, Root::Unread),
    ] {
        for (lo, hi) in read {
            assert!(!lo.is_finite() && !hi.is_finite(), "not real: {lo}..{hi}");
        }
    }
}

/// **An unread pair the curves' bend leaves no least distance at has no
/// tangent**: the circle and the line of [`Lane::passing`] at a sine whose
/// square is under the gap, a saddle of their distance. Red where only the
/// angle is read, which hands on a slope of the wrong sign.
#[test]
fn an_unread_saddle_has_no_tangent() {
    use crate::curve_pair::Root;
    macro_rules! at {
        ($base:ty) => {{
            let lane = Lane {
                v: |x| Dual::<$base>::variable(<$base as Real>::from_f64(x)),
            };
            let over = |(lo, hi): (f64, f64)| (Real::from_f64(lo), Real::from_f64(hi));
            let band = Band::linear(Tol::witness()).unwrap();
            let read = |angle: f64, at: Option<Hit<Dual<$base>>>| {
                let (a, b) = lane.passing_at(angle);
                let (a, b) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
                let place = at.unwrap_or_else(|| meet(&a, &b, band).unwrap().points[0].on_a);
                let Hit::On { margin, .. } = place else {
                    panic!("inside the circle's span")
                };
                let t = Dual::<$base>::from_f64(0.0);
                let on = Hit::On {
                    t,
                    margin,
                    members: crate::curve_pair::Members::Enclosed,
                };
                super::meeting((&a, &b), Root::Unread, (a.carrier().eval(t), on, on), band)
            };
            let shallow = read(shallow(), None);
            [shallow, read((gap() / 5.0).sqrt(), Some(shallow.on_a))].map(|m| {
                let Hit::On { t, .. } = m.on_a else {
                    panic!("the side stands")
                };
                let slope = t.slot(TangentSlot(0)).unwrap();
                slope.lo().is_finite() && slope.hi().is_finite()
            })
        }};
    }
    assert_eq!([at!(f64), at!(Interval)], [[true, false]; 2]);
}

/// **Beside a meeting at the other span's end the parameter is the foot**
/// of that end, whatever the reading that found the pair: a segment ending
/// [`gap`] outside the unit circle at the angle `0.4 + p`. Red where such a
/// pair is read as a crossing, and where the foot's divisor leaves out the
/// circle's bend, which puts the slope off by the gap.
#[test]
fn a_parameter_beside_an_end_is_its_foot() {
    use crate::curve_pair::{Root, SpanEnd};
    macro_rules! at {
        ($base:ty) => {{
            let lane = Lane {
                v: |x| Dual::<$base>::variable(<$base as Real>::from_f64(x)),
            };
            let c = |x: f64| Dual::<$base>::from_f64(x);
            let f = (lane.v)(0.4);
            let rim = lane.circle(c(0.0), c(0.0), c(1.0));
            let out = c(1.0 + gap());
            let o = lane.at(f.cos() * out, f.sin() * out, c(0.0));
            let rod = lane.line(o, Lane::dir(1.0, 0.0, 0.0));
            let (a, b) = (
                Span::new(&rim, (c(-1.0), c(1.5))),
                Span::new(&rod, (c(0.0), c(1.0))),
            );
            let band = Band::linear(Tol::witness()).unwrap();
            let margin = {
                let met = meet(&a, &b, band).unwrap();
                let Hit::On { margin, .. } = met.points[0].on_a else {
                    panic!("inside the rim")
                };
                margin
            };
            let (t, end) = (Dual::constant(f.value), Hit::End(SpanEnd::Start));
            let m = super::meeting(
                (&a, &b),
                Root::Crossing,
                (
                    o,
                    Hit::On {
                        t,
                        margin,
                        members: crate::curve_pair::Members::Enclosed,
                    },
                    end,
                ),
                band,
            );
            let Hit::On { t, .. } = m.on_a else {
                panic!("the side stands")
            };
            let slope = t.slot(TangentSlot(0)).unwrap();
            (slope.lo(), slope.hi())
        }};
    }
    for (lo, hi) in [at!(f64), at!(Interval)] {
        assert!(
            (lo - 1.0).abs() < gap() / 10.0 && (hi - 1.0).abs() < gap() / 10.0,
            "{lo}..{hi}"
        );
    }
}

/// **An unread box that may be a touch has no tangent**: the pose of
/// [`Lane::apart`] over a box of places whose sine straddles the turn the
/// circle can make, its divisor held positive by the gap. A crossing's
/// tangent is real over the box, which is the trap. Red where a box that
/// cannot tell is read as a crossing.
#[test]
fn an_unread_box_that_may_be_a_touch_has_no_tangent() {
    use crate::curve_pair::Root;
    let lane = Lane {
        v: |x| Dual::<Interval>::variable(Interval::from_f64(x)),
    };
    let over = |(lo, hi): (f64, f64)| (Real::from_f64(lo), Real::from_f64(hi));
    let (a, b) = lane.apart();
    let (a, b) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
    let band = Band::linear(Tol::witness()).unwrap();
    let m = meet(&a, &b, band).unwrap().points[0];
    let Hit::On { margin, .. } = m.on_a else {
        panic!("inside the circle's span")
    };
    // The turn is twice the escalation, the circle's radius being one.
    let e = band.escalate();
    let place = |lo: f64, hi: f64| Hit::On {
        t: Dual::<Interval>::constant(Interval::from_bounds(lo, hi)),
        margin,
        members: crate::curve_pair::Members::Enclosed,
    };
    let top = core::f64::consts::FRAC_PI_2;
    let at = (m.point, place(top + e, top + 3.0 * e), place(-3.0 * e, -e));
    let real = [Root::Crossing, Root::Unread].map(|root| {
        let Hit::On { t, .. } = super::meeting((&a, &b), root, at, band).on_a else {
            panic!("the side stands")
        };
        let slope = t.slot(TangentSlot(0)).unwrap();
        slope.lo().is_finite() && slope.hi().is_finite()
    });
    assert_eq!(real, [true, false]);
}

/// **A searched pair is stored with the tangent of the crossing it stands
/// at, at a shallow angle too** ([`crate::curve_face::stored_beside`]): a
/// line through the unit circle's lowest point, out of its plane by a sine,
/// the circle sliding along its own tangent there at rate 1 and its centre
/// known to `±half` across. Where the two meet the crossing stands still,
/// and a member that passes them `h` apart is off that by `h` over the
/// squared sine. So the stored tangent is finite, holds 0 to rounding, and is
/// as wide as that allows and rounding over the squared sine. Red where the pair's own
/// tangent reaches the door: its slope holds the gap times the circle's
/// curvature, and straddles zero.
#[test]
fn a_shallow_searched_crossing_at_the_storing_door() {
    type D = Dual<Interval>;
    use crate::curve_face::{TrimMember, stored_beside};
    let band = Band::new(1e-9, 1e-8).unwrap();
    let c = D::from_f64;
    for (half, sine) in [
        (0.0, 1e-6),
        (0.0, 1e-7),
        (1e-11, 1e-5),
        (1e-11, 3e-6),
        (1e-10, 1e-5),
    ] {
        let x = D::new(Interval::from_f64(0.0), Interval::from_f64(1.0));
        let y = D::new(
            Interval::from_bounds(1.0 - half, 1.0 + half),
            Interval::from_f64(0.0),
        );
        let circle = Curve3::circle(
            Point3::new(x, y, c(0.0)),
            Vec3::unit_z(),
            geom_core::Size::fixture(c(1.0)),
            -Vec3::unit_y(),
        );
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::along(Vec3::new(c(1.0), c(0.0), c(sine))),
        });
        let (line, circle) = (
            Span::new(&line, (c(-0.5), c(0.6))),
            Span::new(&circle, (c(-0.5), c(0.6))),
        );
        let [t, u] = line.beside(&circle, c(1e-9), band);
        let stored = stored_beside(t, &line, TrimMember::Edge(&circle, u)).unwrap();
        let (lo, hi) = (stored.deriv.lo(), stored.deriv.hi());
        let wide = 1.01 * (half + 1e-15) / (sine * sine);
        assert!(
            -wide <= lo && lo <= 1e-16 && -1e-16 <= hi && hi <= wide,
            "half {half:e} sine {sine:e}: [{lo:e}, {hi:e}] past {wide:e}"
        );
    }
}

/// **A searched pair is stored with its crossing's own rate**
/// ([`crate::curve_face::stored_beside`]): a line along `x` crossed by one
/// up `y` that slides along it at rate 1, and by one at 45 degrees that
/// does, each at both duals. The search hands out values, so there is no
/// tangent of its own that could reach the door. Red where the door's
/// equation loses the member's motion.
#[test]
fn a_searched_pairs_tangent_at_the_storing_door() {
    fn run<T: crate::curve_face::StoresCrossing + geom::StoresFoot>(
        v: fn(f64) -> T,
        rate: fn(T) -> f64,
    ) {
        use crate::curve_face::{TrimMember, stored_beside};
        let band = Band::linear(Tol::witness()).unwrap();
        let (lane, c) = (Lane { v }, T::from_f64);
        let still = lane.line(Point3::origin(), Lane::dir(1.0, 0.0, 0.0));
        let still = Span::new(&still, (c(0.0), c(1.0)));
        for dir in [Lane::dir(0.0, 1.0, 0.0), Lane::dir(1.0, 1.0, 0.0)] {
            let member = lane.line(Point3::new(v(0.25), c(0.0), c(0.0)), dir);
            let member = Span::new(&member, (c(-1.0), c(1.0)));
            let [t, u] = still.beside(&member, c(0.3), band);
            let edge = stored_beside(t, &still, TrimMember::Edge(&member, u)).unwrap();
            assert!(
                (rate(edge) - 1.0).abs() <= 1e-12,
                "beside an edge: {edge:?}"
            );
            let point = member.carrier().eval(c(0.0));
            let vertex = stored_beside(t, &still, TrimMember::Vertex(point)).unwrap();
            assert!(
                (rate(vertex) - 1.0).abs() <= 1e-12,
                "at a vertex: {vertex:?}"
            );
        }
    }
    run::<Dual<f64>>(|x| Dual::new(x, 1.0), |t| t.deriv);
    run::<Dual<Interval>>(
        |x| Dual::new(Interval::from_f64(x), Interval::from_f64(1.0)),
        |t| 0.5 * (t.deriv.lo() + t.deriv.hi()),
    );
}

/// **A searched pair is read at with no tangent, not with a zero one**
/// ([`super::placed`]), at both duals, its values bit for bit. Red where a
/// pair enters standing still.
#[test]
fn a_searched_pair_is_placed_with_no_tangent() {
    let [s, t] = super::placed::<Dual<f64>>([0.25, -3.0]);
    assert_eq!([s.value, t.value], [0.25, -3.0]);
    assert!(s.deriv.is_nan() && t.deriv.is_nan(), "{s:?} {t:?}");
    let pair = [0.25, -3.0].map(Interval::from_f64);
    for (x, at) in super::placed::<Dual<Interval>>(pair).into_iter().zip(pair) {
        assert_eq!((x.value.lo(), x.value.hi()), (at.lo(), at.hi()));
        assert!(
            !(x.deriv.lo().is_finite() && x.deriv.hi().is_finite()),
            "{x:?}"
        );
    }
}
