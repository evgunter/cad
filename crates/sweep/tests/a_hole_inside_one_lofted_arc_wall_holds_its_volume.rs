//! **A hole that lies inside one wall of a lofted arc, or a boss on it,
//! holds a volume worked out apart from the kernel.** The sections are arcs
//! of one sweep about the `z` axis at three heights, so the loft skins them
//! as a surface of revolution, `ρ = r(z)` with `r` the quadratic through the
//! three radii at the loft's own parameters. A tool that starts inside and
//! leaves through the wall holds of the loft what lies before the wall along
//! each of its own lines, which is a root of `ρ = r(z)` per line and a Gauss
//! rule over the tool's section.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Arc2, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{finished, prism_on, sketch_from_axes, stacked_at};
use topo::AtRestBody;

/// The sections' heights and radii.
const HEIGHTS: [f64; 3] = [0.0, 1.0, 2.0];
const RADII: [f64; 3] = [1.0, 1.3, 0.9];

/// The eight-point Gauss–Legendre rule on `[−1, 1]`, its positive half.
const GAUSS: [(f64, f64); 4] = [
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

/// `∫_a^b f`, on `n` equal pieces.
fn integral(a: f64, b: f64, n: u32, f: impl Fn(f64) -> f64) -> f64 {
    let half = (b - a) / f64::from(n) / 2.0;
    (0..n)
        .flat_map(|k| {
            let middle = a + half * f64::from(2 * k + 1);
            GAUSS.map(|(x, w)| (middle, x, w))
        })
        .map(|(middle, x, w)| half * w * (f(middle - half * x) + f(middle + half * x)))
        .sum()
}

/// The root of `f` on `[a, b]`, `f` positive at `a` and not at `b`.
fn root(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    assert!(f(a) > 0.0 && f(b) <= 0.0, "the root is bracketed");
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        if f(m) > 0.0 {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// The loft of `RADII` at `HEIGHTS`, and its parameter at each section.
struct Arcs {
    body: AtRestBody<f64>,
    params: Vec<f64>,
}

impl Arcs {
    /// Arcs sweeping `degrees` about the `z` axis, their middle on `+x`,
    /// each closed by its chord; or whole circles.
    fn of(degrees: Option<f64>, tol: Tol) -> Self {
        let section = |r: f64| -> Vec<ProfileLoop<f64>> {
            let at = |t: f64| Point2::new(r * t.cos(), r * t.sin());
            match degrees {
                Some(degrees) => {
                    let half = degrees.to_radians() / 2.0;
                    let (from, to) = (at(-half), at(half));
                    vec![profile::test_support::bulge_loop(vec![
                        (from, (half / 2.0).tan()),
                        (to, 0.0),
                    ])]
                }
                // From one radian, so that no joint meets the tool.
                None => vec![RawLoop::new([(
                    at(1.0),
                    Segment::Arc(Arc2 {
                        centre: Point2::new(0.0, 0.0),
                        radius: r,
                        sweep: TAU,
                    }),
                )])],
            }
        };
        let loft = sweep::loft_body::<f64>(&RADII.map(section), &stacked_at(&HEIGHTS), 2, tol)
            .expect("the arcs loft");
        Self {
            params: loft.section_params.clone(),
            body: loft.body,
        }
    }

    /// The quadratic through `y` at the sections' parameters.
    fn through(&self, y: &[f64; 3], v: f64) -> f64 {
        let p = &self.params;
        (0..3)
            .map(|i| {
                let others = (0..3).filter(|&j| j != i);
                y[i] * others.map(|j| (v - p[j]) / (p[i] - p[j])).product::<f64>()
            })
            .sum()
    }

    /// The wall's radius at height `z`.
    fn radius(&self, z: f64) -> f64 {
        let v = root(0.0, 1.0, |v| z - self.through(&HEIGHTS, v));
        self.through(&RADII, v)
    }
}

/// A square post: its axis from `from` along `along`, `2·half` across.
struct Post {
    from: [f64; 3],
    along: [f64; 3],
    half: f64,
}

/// The post's length: past the wall from inside it.
const LENGTH: f64 = 1.5;

impl Post {
    /// Unit vectors across the post and along it.
    fn frame(&self) -> [Vec3<f64>; 3] {
        let [x, y, z] = self.along;
        let w = Vec3::new(x, y, z);
        let w = w * (1.0 / w.norm());
        let u = Vec3::new(-y, x, 0.0);
        let u = u * (1.0 / u.norm());
        [u, w.cross(u), w]
    }

    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let [x, y, z] = self.from;
        let [u, v, _] = self.frame();
        let h = self.half;
        let square = [(h, h), (-h, h), (-h, -h), (h, -h)];
        let square = square.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let plane = sketch_from_axes(Point3::new(x, y, z), u, v, tol);
        finished("the post", prism_on(plane, square, LENGTH, tol), tol)
    }

    /// The volume of the part of the post inside `arcs`.
    fn inside(&self, arcs: &Arcs) -> f64 {
        let [x, y, z] = self.from;
        let [u, v, w] = self.frame();
        let depth = |a: f64, b: f64| {
            root(0.0, LENGTH, |t| {
                let p = Point3::new(x, y, z) + u * a + v * b + w * t;
                arcs.radius(p.z) - p.x.hypot(p.y)
            })
        };
        let h = self.half;
        integral(-h, h, 2, |a| integral(-h, h, 2, |b| depth(a, b)))
    }
}

/// **A slanted post through a wall 200° round, and a level one through a
/// whole turn**: taken out, and the first joined and met too. The loft's own
/// volume is the kernel's, read with no hole in it; the change each
/// operation makes is the oracle's.
///
/// Red against: a trimmed lane that takes no ring off its outer loop, or
/// takes it off twice.
#[test]
fn a_post_through_one_lofted_arc_wall_takes_off_what_lies_inside_the_arc() {
    let tol = Tol::witness();
    let measure = |what: &str, body: &AtRestBody<f64>| {
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the body measures")
            .met()
            .unwrap_or_else(|e| panic!("{what}: the measure settles: {e:?}"))
    };
    let slanted = Post {
        from: [0.5, -0.05, 0.8],
        along: [0.9, 0.1, 0.35],
        half: 0.17,
    };
    let level = Post {
        from: [0.5, -0.02, 0.99],
        along: [1.0, 0.0, 0.0],
        half: 0.19,
    };
    for (what, degrees, post) in [
        ("the 200° loft", Some(200.0), slanted),
        ("the whole turn", None, level),
    ] {
        let arcs = Arcs::of(degrees, tol);
        let tool = post.body(tol);
        let inside = post.inside(&arcs);
        let own = 4.0 * post.half * post.half * LENGTH;
        let whole = measure(what, &arcs.body);
        let mut runs = vec![(
            "less the post",
            topo::subtract(&arcs.body, &tool, tol),
            -inside,
        )];
        if degrees.is_some() {
            runs.push((
                "with the post",
                topo::union(&arcs.body, &tool, tol),
                own - inside,
            ));
            runs.push((
                "met by the post",
                topo::intersect(&arcs.body, &tool, tol),
                inside - whole.volume,
            ));
        }
        for (op, run, change) in runs {
            let run = run.unwrap_or_else(|e| panic!("{what} {op} builds: {e:?}"));
            let got = measure(op, &run.body().expect("never empty").body);
            let (want, pad) = (whole.volume + change, got.volume_pad + whole.volume_pad);
            assert!(
                (got.volume - want).abs() <= pad + 1e-12,
                "{what} {op}: {} ± {pad:e} against {want}",
                got.volume
            );
            assert!(
                pad < 1e-3 * inside,
                "{what} {op}: a half-width of {pad:e} would hold {inside} taken off or not"
            );
        }
    }
}
