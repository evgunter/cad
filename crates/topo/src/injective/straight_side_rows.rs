//! Rows of the carrier read along a side that is a line
//! ([`Straight::psi`]): its bound against a wall's value in
//! double-double over random lines and walls, and the sides a walk reads,
//! on and off a wall, at every length.

use super::*;
use geom_core::Tol;
use geom_core::exact::Dd;
use geom_core::test_support::RawEnds as _;
use test_utils::fuzz;

type V = [f64; 3];

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

fn v3(v: V) -> Vec3<Interval> {
    Vec3::new(at(v[0]), at(v[1]), at(v[2]))
}

fn p3(v: V) -> Point3<Interval> {
    Point3::new(at(v[0]), at(v[1]), at(v[2]))
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a + s·b`.
fn on(a: V, s: f64, b: V) -> V {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

fn direction(rng: &mut fuzz::Rng) -> V {
    loop {
        let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let l = dot(v, v).sqrt();
        if (0.1..1.0).contains(&l) {
            return v.map(|x| x / l);
        }
    }
}

/// A unit direction square to `n`.
fn across(rng: &mut fuzz::Rng, n: V) -> V {
    loop {
        let v = direction(rng);
        let w = on(v, -dot(v, n), n);
        let l = dot(w, w).sqrt();
        if l > 0.1 {
            return w.map(|x| x / l);
        }
    }
}

/// `n` made unit, enclosed: no entry of `n` is taken as its unit vector's.
fn unit(n: V) -> UnitVec3<Interval> {
    let w = v3(n);
    UnitVec3::checked(w * (at(1.0) / w.dot(w).sqrt()))
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Cylinder { r: f64 },
    Cone { cos: f64, sin: f64, nappe: f64 },
}

/// A wall's numbers as stored: a point of its axis (a cone's apex), the axis,
/// unit to rounding, and its kind.
#[derive(Clone, Copy, Debug)]
struct Wall {
    o: V,
    n: V,
    kind: Kind,
}

impl Wall {
    fn separator(self) -> Psi {
        let axis = unit(self.n);
        Psi::Carrier(match self.kind {
            Kind::Cylinder { r } => Implicit::Cylinder {
                o: p3(self.o),
                axis,
                r: at(r),
            },
            Kind::Cone { cos, sin, nappe } => Implicit::Cone {
                apex: p3(self.o),
                axis,
                cos: at(cos),
                sin: at(sin),
                nappe: at(nappe),
            },
        })
    }

    /// The signed distance at `q + s·d`, in double-double.
    fn at(self, (q, d): (V, V), s: f64) -> f64 {
        let dd = |a: [Dd; 3], b: [Dd; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let w: [Dd; 3] =
            core::array::from_fn(|i| Dd::difference(q[i], self.o[i]) + Dd::product(s, d[i]));
        let n = self.n.map(Dd::of);
        let length = dd(n, n).sqrt();
        let n = n.map(|x| x / length);
        let h = dd(w, n);
        let off = [0, 1, 2].map(|i| w[i] - n[i] * h);
        let rho = dd(off, off).sqrt();
        match self.kind {
            Kind::Cylinder { r } => rho - Dd::of(r),
            Kind::Cone { cos, sin, nappe } => rho * Dd::of(cos) - h * Dd::of(nappe * sin),
        }
        .hi()
    }
}

/// **The bound along a line holds the wall's value at every point of it**
/// ([`Straight::psi`]): random cylinders, and cones from a needle to nearly
/// flat on either nappe, of sizes from a thousandth to a thousand, as far off
/// the origin, their axes turned any way, against lines up to a hundred sizes
/// long. A third are rulings, a third leave one by up to a millionth, and a
/// third run anywhere. The seed varies and is logged; the value is
/// double-double's, of the numbers as stored.
///
/// A ruling reads no more than rounding, at every length. Red if a coefficient
/// is dropped or halved, or the factor divided by is another.
#[test]
fn a_lines_bound_holds_the_walls_value_along_it() {
    let mut rng = fuzz::start("straight_side_bound");
    let (mut read, mut rulings) = (0_u32, 0_u32);
    let cases = fuzz::scaled(6_000);
    for case in 0..cases {
        let size = rng.log_uniform(1e-3, 1e3);
        let far = rng.log_uniform(1e-3, 1e3);
        let (o, n) = (direction(&mut rng).map(|x| x * far), direction(&mut rng));
        let half = size * rng.log_uniform(1e-4, 1e2);
        let (sin, cos) = rng.range(0.05, 1.5).sin_cos();
        let nappe = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let out = across(&mut rng, n);
        // The ruling, its middle and how thin the wall makes the reading.
        let (kind, ruling, middle, thin) = if case % 2 == 0 {
            (Kind::Cylinder { r: size }, n, on(o, size, out), 1.0)
        } else {
            let ruling = on(n.map(|x| x * cos * nappe), sin, out);
            // Further from the apex than half the length.
            let middle = on(o, half + size, ruling);
            (Kind::Cone { cos, sin, nappe }, ruling, middle, sin * cos)
        };
        let wall = Wall { o, n, kind };
        let class = (case / 2) % 3;
        let turn = match class {
            0 => 0.0,
            1 => rng.log_uniform(1e-14, 1e-6),
            _ => rng.range(0.1, 2.0),
        };
        let q = on(middle, turn * size, direction(&mut rng));
        let d = on(ruling, turn, direction(&mut rng));
        let side = Straight {
            q: p3(q),
            d: v3(d),
            t: Interval::from_bounds(-half, half),
        };
        let Some(bound) = side.psi(&wall.separator()) else {
            // A line that reaches the apex's height has no factor to divide by.
            assert!(
                class == 2 && case % 2 == 1,
                "case {case}: {wall:?} has no bound ({})",
                fuzz::replay()
            );
            continue;
        };
        read += 1;
        for k in -8_i32..=8 {
            let s = half * f64::from(k) / 8.0;
            let value = wall.at((q, d), s);
            assert!(
                bound.lo() <= value && value <= bound.hi(),
                "case {case}: {wall:?}, size {size}, half {half}, turn {turn}: {value:e} at {s} \
                 off {bound:?} ({})",
                fuzz::replay()
            );
        }
        if class == 0 {
            rulings += 1;
            let reach = far + size + half;
            let rounding = 1e-14 * reach * (reach / size) / thin;
            assert!(
                bound.hi() <= rounding,
                "case {case}: {wall:?}, size {size}, half {half}: a ruling reads {bound:?}, past \
                 {rounding:e} ({})",
                fuzz::replay()
            );
        }
    }
    let cases = u32::try_from(cases).expect("a count");
    assert!(
        read > 2 * (cases / 3) && rulings >= cases / 3,
        "{read} read, {rulings} rulings"
    );
}

fn presented(surface: &Surface<Interval>, map: Map, x: (f64, f64), y: (f64, f64)) -> Presented<'_> {
    Presented {
        surface,
        map,
        x,
        y,
        zero: Zero::None,
        corner: false,
        cache: Cache::default(),
        origin: None,
    }
}

/// **A side that lies on a wall reads zero along it at any length, and one
/// beside the wall does not** ([`on_side`]): a ruling of a cone and of a
/// cylinder and a plane's sides, on either axis and in a turned frame of the
/// chart, along the ruling of a cone or a cylinder of size one, from a
/// millionth to ten long. The wall moved off square to it by three times the
/// band reads no zero. The centred form reads none of the longest zero, so
/// it is the line's own form that does: red without it.
#[test]
fn a_side_along_a_wall_reads_it_zero_at_any_length_and_beside_it_never() {
    let past = 3.0 * band().escalate();
    let (sin, cos) = 0.7_f64.sin_cos();
    // The side: from `foot` along `d`, on the `x–z` plane.
    let (foot, d) = ([0.0, 0.0, 0.0], [sin, 0.0, cos]);
    let square = [cos, 0.0, -sin];
    let cylinder = |by: f64| {
        Wall {
            o: on(foot, 1.0 + by, square),
            n: d,
            kind: Kind::Cylinder { r: 1.0 },
        }
        .separator()
    };
    // A cone of another half-angle, its axis leaning off the side by it.
    let (s, c) = 0.4_f64.sin_cos();
    let cone = |by: f64| {
        Wall {
            o: on(foot, by, square),
            n: on(d.map(|x| c * x), s, square),
            kind: Kind::Cone {
                cos: c,
                sin: s,
                nappe: 1.0,
            },
        }
        .separator()
    };
    let axis = v3([0.0, 0.0, 1.0]);
    let own_cone = Surface::Cone {
        frame: geom::Frame::new(p3(foot), axis, v3([1.0, 0.0, 0.0])),
        half_angle: geom::HalfAngle::fixture(at(0.7)),
    };
    let own_cylinder = Surface::Cylinder {
        frame: geom::Frame::new(p3(on(foot, 0.5, square)), v3(d), v3(square.map(|x| -x))),
        radius: geom::Radius::fixture(at(0.5), Tol::witness()),
    };
    // A plane whose chart's `v` runs along the side, and one where a turned
    // frame of the chart does.
    let plane = |u: V, v: V| Surface::Plane {
        frame: geom::Frame::new(p3(foot), v3(u), v3(v)),
    };
    let across_it = [0.0, 1.0, 0.0];
    let (along_v, along_u) = (plane(square, across_it), plane(square, d));
    let turned = plane(across_it, [1.0, 0.0, 0.0]);
    // The frame's second leg is its axis's cross with the first.
    let second = |w: V, u: V| {
        [
            w[1] * u[2] - w[2] * u[1],
            w[2] * u[0] - w[0] * u[2],
            w[0] * u[1] - w[1] * u[0],
        ]
    };
    let leg = second(square, across_it);
    let up = dot(leg, d).signum();
    let leg = second(across_it, [1.0, 0.0, 0.0]);
    let slant = Map::Affine {
        o: [at(0.0); 2],
        a: [at(d[0]), at(d[2] * leg[2])],
        b: [at(-d[2]), at(d[0] * leg[2])],
    };
    let oriented = |(lo, hi): (f64, f64)| if up > 0.0 { (lo, hi) } else { (-hi, -lo) };
    for length in [1e-6, 1e-3, 0.5, 10.0] {
        let t = (5.0, 5.0 + length);
        let thick = (0.0, 0.1);
        for (what, p, x, y) in [
            (
                "a cone's ruling",
                presented(&own_cone, Map::Chart, thick, t),
                (0.0, 0.0),
                t,
            ),
            (
                "a cylinder's ruling",
                presented(&own_cylinder, Map::Chart, thick, t),
                (0.0, 0.0),
                t,
            ),
            (
                "a plane's side along v",
                presented(&along_v, Map::Chart, thick, oriented(t)),
                (0.0, 0.0),
                oriented(t),
            ),
            (
                "a plane's side along u",
                presented(&along_u, Map::Chart, t, thick),
                t,
                (0.0, 0.0),
            ),
            (
                "a turned frame's side",
                presented(&turned, slant, t, thick),
                t,
                (0.0, 0.0),
            ),
        ] {
            for (wall, of) in [
                ("a cylinder", &cylinder as &dyn Fn(f64) -> Psi),
                ("a cone", &cone),
            ] {
                let read = |psi: &Psi| on_side(psi, &p, x, y).expect("a carrier reads");
                let on_it = read(&of(0.0));
                assert!(
                    is_zero(on_it, band()),
                    "{what} on {wall}, {length} long: {on_it:?}"
                );
                if length > 1.0 {
                    let alone = centred(&of(0.0), &p, x, y).expect("a carrier reads");
                    assert!(!is_zero(alone, band()), "{what} on {wall}: {alone:?}");
                }
                let off = read(&of(past));
                assert!(
                    !is_zero(off, band()),
                    "{what} beside {wall}, {length} long: {off:?}"
                );
            }
        }
    }
}
