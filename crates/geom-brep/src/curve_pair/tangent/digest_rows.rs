//! The answers of `meet` and `Span::beside` over drawn pairs, spelled as a
//! digest per scalar, so two trees can be held against each other.

use core::hash::{Hash, Hasher};
use geom::{Curve3, Frame};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual, Interval, Point3, Real, Size, Sym, UnitVec3, Vec3};

use crate::curve_pair::{Span, meet};

pub(super) struct Rng(pub(super) u64);
impl Rng {
    pub(super) fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }
    pub(super) fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
}

/// A curve's numbers: its kind and twelve draws.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn(pub(super) usize, pub(super) [f64; 12]);

pub(super) fn draw(rng: &mut Rng, kind: usize) -> Drawn {
    Drawn(kind, core::array::from_fn(|_| rng.r(-1.0, 1.0)))
}

/// The curve through (about) the origin, slid along by `by`.
pub(super) fn built<T: geom::StoresFoot>(Drawn(kind, d): Drawn, by: [T; 3]) -> Curve3<T> {
    let c = T::from_f64;
    let slid = |x: f64, y: f64, z: f64| Point3::new(c(x) + by[0], c(y) + by[1], c(z) + by[2]);
    let v = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
    match kind {
        0 => Curve3::Line(geom::Line {
            origin: slid(0.0, 0.0, 0.0),
            dir: UnitVec3::squared(v(d[0], d[1], d[2] + 0.1)),
        }),
        1 | 2 => {
            let axis = v(d[0], d[1], d[2] + 0.1).normalize();
            let toward = axis.cross(v(d[3], d[4] + 0.2, d[5])).normalize();
            // Through the origin at angle 0.
            let r = 1.0 + 0.5 * d[6];
            let o = slid(0.0, 0.0, 0.0) - toward * c(r);
            if kind == 1 {
                Curve3::circle(o, axis, Size::fixture(c(r)), toward)
            } else {
                Curve3::Ellipse(geom::Ellipse::new(
                    Frame::new(o, axis, toward),
                    Size::fixture(c(r)),
                    Size::fixture(c(0.8 + 0.3 * d[7])),
                ))
            }
        }
        _ => {
            let vector = geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let knots = geom_core::spline::Knots::from(vector).fixture_at(c);
            let at = |k: usize| {
                #[allow(clippy::cast_precision_loss)]
                let s = (k as f64 - 2.0) * 0.5;
                slid(
                    s * (1.0 + 0.3 * d[0]) + 0.1 * d[k],
                    s * d[1] + 0.2 * d[k + 4] * s,
                    s * d[2] + 0.2 * d[k + 6] * s,
                )
            };
            let w = [1.0, 1.0 + 0.3 * d[3], 1.0, 1.0 + 0.3 * d[4], 1.0].map(c);
            let net = geom::NurbsCurve3::new(knots, (0..5).map(at).collect(), w.to_vec());
            Curve3::Nurbs(std::sync::Arc::new(net.unwrap()))
        }
    }
}

pub(super) fn run_of(kind: usize) -> (f64, f64) {
    if kind < 3 { (-0.8, 0.9) } else { (0.0, 1.0) }
}

/// `meet` and `beside` on every drawn pair, each answer handed to `said`.
fn all<T: geom::StoresFoot>(n: usize, moving: fn(f64) -> T, mut said: impl FnMut(String)) {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for i in 0..n {
        let kinds = [
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 2),
            (1, 1),
            (0, 3),
            (1, 3),
            (3, 3),
        ][i % 8];
        let (a, b) = (draw(&mut rng, kinds.0), draw(&mut rng, kinds.1));
        // A third apart by a little, the rest through one point.
        let off = [0.0, 0.0, 1e-3][i / 8 % 3];
        let z = T::from_f64;
        let ca = built(a, [moving(off), z(0.0), z(0.0)]);
        let cb = built(b, [z(0.0), z(0.0), z(0.0)]);
        let ends = |kind: usize| {
            let (lo, hi) = run_of(kind);
            // One in four ends at the shared point, or short of it.
            match i / 24 % 4 {
                0 if kind < 3 => (z(0.0), z(hi)),
                1 if kind < 3 => (z(0.25), z(hi)),
                2 => (z(hi), z(lo)),
                _ => (z(lo), z(hi)),
            }
        };
        let (sa, sb) = (Span::new(&ca, ends(a.0)), Span::new(&cb, ends(b.0)));
        said(format!("{:?}", meet(&sa, &sb, band)));
        said(format!(
            "{:?}",
            sa.beside(&sb, geom::mid_param(sa.params().0, sa.params().1), band)
        ));
    }
}

fn digest<T: geom::StoresFoot>(name: &str, n: usize, moving: fn(f64) -> T, strip: bool) {
    let started = std::time::Instant::now();
    let mut h = std::hash::DefaultHasher::new();
    let (mut count, mut met) = (0, 0);
    let mut first = String::new();
    all(n, moving, |s| {
        count += 1;
        met += usize::from(s.starts_with("Ok") && !s.contains("points: []"));
        if strip {
            // A dual's value channel alone.
            let mut rest = s.as_str();
            while let Some(at) = rest.find("deriv: ") {
                rest[..at].hash(&mut h);
                let after = &rest[at..];
                rest = after.find('}').map_or("", |e| &after[e..]);
            }
            rest.hash(&mut h);
        } else {
            s.hash(&mut h);
        }
        if first.is_empty() && s.starts_with("Ok") {
            first = s.chars().take(400).collect();
        }
    });
    println!(
        "DIGEST {name}: {:016x} over {count} answers, {met} meets; {:?}\n  e.g. {first}",
        h.finish(),
        started.elapsed()
    );
}

#[test]
fn digest_f64_and_interval() {
    digest::<f64>("f64", 1600, |x| x, false);
    digest::<Interval>("Interval", 800, Interval::from_f64, false);
}

#[test]
fn digest_duals() {
    digest::<Dual<f64>>("Dual<f64> values", 800, |x| Dual::new(x, 1.0), true);
    digest::<Dual<Interval>>(
        "Dual<Interval> values",
        400,
        |x| Dual::new(Interval::from_f64(x), Interval::from_f64(1.0)),
        true,
    );
}

#[test]
fn digest_sym() {
    let budget = geom_core::SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let ((), _) = geom_core::sym::with_session(budget, || {
        digest::<Sym<f64>>("Sym<f64>", 120, Sym::opaque, false);
    });
}

#[test]
fn digest_sym_interval() {
    let budget = geom_core::SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let ((), _) = geom_core::sym::with_session(budget, || {
        digest::<Sym<Interval>>(
            "Sym<Interval>",
            96,
            |x| Sym::opaque(Interval::from_f64(x)),
            false,
        );
    });
}

/// `beside` of two splines, timed alone.
#[test]
fn time_spline_beside() {
    fn time<T: geom::StoresFoot>(name: &str, moving: fn(f64) -> T, reps: usize) {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let mut rng = Rng(77);
        let z = T::from_f64;
        let a = built(draw(&mut rng, 3), [moving(0.0), z(0.0), z(0.0)]);
        let b = built(draw(&mut rng, 3), [z(0.0), z(0.0), z(0.0)]);
        let ends = (z(0.0), z(1.0));
        let (sa, sb) = (Span::new(&a, ends), Span::new(&b, ends));
        let best = (0..7)
            .map(|_| {
                let t = std::time::Instant::now();
                for _ in 0..reps {
                    core::hint::black_box(sa.beside(&sb, z(0.4), band));
                }
                t.elapsed() / u32::try_from(reps).unwrap()
            })
            .min();
        let meets = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                core::hint::black_box(meet(&sa, &sb, band)).ok();
                t.elapsed()
            })
            .min();
        println!("TIME {name}: beside {best:?}, meet {meets:?}");
    }
    time::<f64>("f64", |x| x, 200);
    time::<Interval>("Interval", Interval::from_f64, 100);
    time::<Dual<f64>>("Dual<f64>", |x| Dual::new(x, 1.0), 200);
    time::<Dual<Interval>>(
        "Dual<Interval>",
        |x| Dual::new(Interval::from_f64(x), Interval::from_f64(1.0)),
        100,
    );
}

/// The trim side's two steps, `beside` then the storing door, where a line
/// crosses a unit circle at a shallow angle and the circle's centre is known
/// to a box: printed, since which angles answer is the finding.
#[test]
fn a_shallow_searched_crossing_at_the_storing_door() {
    use crate::curve_face::{TrimMember, stored_beside};
    type D = Dual<Interval>;
    let band = Band::new(1e-9, 1e-8).unwrap();
    let z = D::from_f64;
    for half in [0.0, 1e-13, 1e-11, 1e-10] {
        for sine in [1e-2, 1e-3, 1e-4, 1e-5, 3e-6, 1e-6, 1e-7] {
            // The circle through the origin, tangent to `x` there; slides
            // along `x` at rate 1.
            let x = D::new(Interval::from_f64(0.0), Interval::from_f64(1.0));
            let y = D::new(
                Interval::from_bounds(1.0 - half, 1.0 + half),
                Interval::from_f64(0.0),
            );
            let circle = Curve3::circle(
                Point3::new(x, y, z(0.0)),
                Vec3::new(z(0.0), z(0.0), z(1.0)),
                Size::fixture(z(1.0)),
                Vec3::new(z(0.0), z(-1.0), z(0.0)),
            );
            // Out of the circle's plane, so the crossing is one point.
            let line = Curve3::Line(geom::Line {
                origin: Point3::new(z(0.0), z(0.0), z(0.0)),
                dir: UnitVec3::squared(Vec3::new(z(1.0), z(0.0), z(sine))),
            });
            let (sa, sb) = (
                Span::new(&line, (z(-0.5), z(0.6))),
                Span::new(&circle, (z(-0.5), z(0.6))),
            );
            let (t, u) = sa.beside(&sb, z(1e-9), band);
            let stored = stored_beside(t, &sa, TrimMember::Edge(&sb, u));
            let d = |t: D| format!("[{:.3e}, {:.3e}]", t.deriv.lo(), t.deriv.hi());
            println!(
                "SHALLOW box {half:e} sine {sine:e}: beside {} {}, stored {}",
                d(t),
                d(u),
                stored.map_or_else(|e| format!("refused {e:?}").chars().take(40).collect(), d)
            );
        }
    }
}
