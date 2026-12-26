//! Walls that narrow and widen along their edge, beside a plane or another
//! such wall: which class the edge reads, and whether its folded faces open
//! from its ends. How far each wall lies above the plane `z = 0`, and how
//! wide it is, are stated by their coefficients, so what each row expects is
//! worked out from the shape.

use super::*;
use geom::{Curve3, Surface};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Interval, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall ruled across from the unit edge along `x`: how far out it goes and
/// how high it stands, a coefficient each along the edge.
#[derive(Clone, Debug)]
struct Wall {
    knots: Vec<f64>,
    degree: usize,
    out: Vec<f64>,
    up: Vec<f64>,
}

impl Wall {
    /// One span, `out` and `up` each a polynomial by its powers' factors.
    fn of_powers(degree: usize, out: &[(usize, f64)], up: &[(usize, f64)]) -> Self {
        let choose =
            |n: usize, k: usize| (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64);
        let row = |powers: &[(usize, f64)]| {
            let at = |i: usize| {
                let held = powers.iter().filter(|&&(k, _)| k <= i);
                held.map(|&(k, a)| a * choose(i, k) / choose(degree, k))
                    .sum()
            };
            (0..=degree).map(at).collect()
        };
        let mut knots = vec![0.0; degree + 1];
        knots.extend(vec![1.0; degree + 1]);
        Self {
            knots,
            degree,
            out: row(out),
            up: row(up),
        }
    }

    /// Straight between `points` `(x, out, up)`.
    fn straight(points: &[(f64, f64, f64)]) -> Self {
        let inner = points.iter().map(|p| p.0);
        Self {
            knots: core::iter::once(0.0).chain(inner).chain([1.0]).collect(),
            degree: 1,
            out: points.iter().map(|p| p.1).collect(),
            up: points.iter().map(|p| p.2).collect(),
        }
    }

    fn surface<T: Decide>(&self) -> Surface<T> {
        let knots = |v: Vec<f64>, d| {
            Knots::from(KnotVector::clamped(v, d).unwrap()).fixture_at(T::from_f64)
        };
        let n = self.degree;
        let greville = |i: usize| self.knots[i + 1..=i + n].iter().sum::<f64>() / n as f64;
        let point =
            |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
        let control: Vec<_> = (0..self.out.len())
            .flat_map(|i| {
                let x = greville(i);
                [point(x, 0.0, 0.0), point(x, self.out[i], self.up[i])]
            })
            .collect();
        let weights = vec![T::one(); control.len()];
        let (along, across) = (
            knots(self.knots.clone(), n),
            knots(vec![0.0, 0.0, 1.0, 1.0], 1),
        );
        let chart = geom::NurbsSurface::new(along, across, control, weights).unwrap();
        Surface::Nurbs(std::sync::Arc::new(chart))
    }
}

/// What the edge between `wall` and the floor reads, the floor `z = 0` or
/// the wall of the same widths that lies on it, folded over it or run on
/// from it: the class, and of a crease whether its folds open.
fn said<T: Decide + geom_core::Certifies + geom_core::CertifiedBounds>(
    wall: &Wall,
    floor_is_spline: bool,
    folded: bool,
    reach: f64,
) -> String {
    let (zero, one) = (T::zero(), T::one());
    let edge = Curve3::line(
        Point3::new(zero, zero, zero),
        geom_core::UnitVec3::exact_x(),
    );
    let floor = if floor_is_spline {
        let flat = Wall {
            up: vec![0.0; wall.up.len()],
            ..wall.clone()
        };
        flat.surface()
    } else {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(zero, zero, zero),
                Vec3::new(zero, zero, one),
                Vec3::new(one, zero, zero),
            ),
        }
    };
    let surface = wall.surface::<T>();
    let held = |face: &Surface<T>| {
        let row = crate::Pcurve::iso_row(zero, (zero, one), (zero, one));
        let row = crate::PcurveCache::certify(row, zero, one, &edge, face, band()).unwrap();
        SideImage::of_edge(row)
    };
    let walk = WedgeWalk::along_edge(
        crate::SideFace {
            surface: &surface,
            sense: crate::FaceSense::ALONG,
        },
        crate::SideFace {
            surface: &floor,
            sense: crate::FaceSense::of_same_sense(!folded),
        },
        &edge,
        zero,
        one,
    )
    .on_charts(Some(held(&surface)), floor_is_spline.then(|| held(&floor)))
    .bounded_by(Some(crate::NurbsLane::certified()));
    let lever = geom_core::test_support::fixture_lever(T::from_f64(reach));
    let reach = crate::ReachBounds::exact(lever);
    match edge_wedge_over(&walk, reach, band()) {
        WedgeVerdict::Crease {
            convexity, short, ..
        } => {
            let opens = walk.opens_where_folded(convexity, reach, band()).is_ok();
            let (short, opens) = (
                if short { ", short" } else { "" },
                if opens { "" } else { ", folds" },
            );
            format!("{convexity:?}{short}{opens}")
        }
        WedgeVerdict::Mixed(MixedStations::Turn { .. }) => "turns".into(),
        WedgeVerdict::InBand(e) => format!("undecided {:?}", e.rung()),
        other => format!("{other:?}"),
    }
}

/// [`said`] at both scalars, which have to agree.
fn both(wall: &Wall, floor_is_spline: bool, folded: bool, reach: f64) -> String {
    let point = said::<f64>(wall, floor_is_spline, folded, reach);
    let bracketed = said::<Interval>(wall, floor_is_spline, folded, reach);
    println!("{point} | {bracketed}");
    point
}

#[test]
fn probe() {
    let e = band().zero();
    for d in [1e-1, 1e-2, 4e-3, 2e-3, 5e-4] {
        let wall = Wall {
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            degree: 3,
            out: vec![1.0, 1.0 / 3.0, 0.0, 0.0],
            up: vec![1.0 - d, -d / 3.0, 0.0, 0.0],
        };
        for (s, f) in [(false, false), (false, true), (true, false)] {
            print!("narrows {d} {s} {f}: ");
            both(&wall, s, f, 1.0);
        }
    }
    let h = 0.5 * e;
    let far = 100.0 * e;
    for (name, points) in [
        ("widens", [(0.0, 1e-2, h), (0.5, 1.0, h), (1.0, 1.0, far)]),
        (
            "widens at once",
            [(0.0, 1e-2, h), (0.25, 1.0, h), (1.0, 1.0, far)],
        ),
        (
            "narrows in",
            [(0.0, 1.0, h), (0.5, 1e-2, h), (1.0, 1e-2, far)],
        ),
        (
            "together",
            [(0.0, 1.0, 0.0), (0.5, 1.0, 0.0), (1.0, 1.0, far)],
        ),
        ("dips", [(0.0, 1.0, far), (0.5, 1.0, 0.0), (1.0, 1.0, far)]),
    ] {
        for (s, f) in [(false, true), (true, true), (true, false)] {
            print!("thin {name} {s} {f}: ");
            both(&Wall::straight(&points), s, f, 2.0);
        }
    }
    for (w0, m, deep) in [(1e-3, 0.02, 0.0), (1e-3, 0.02, 0.5)] {
        let z0 = 0.4 * e * (w0 + m);
        let deep = deep * e * (w0 + m);
        let wall = Wall::of_powers(
            7,
            &[(0, w0), (1, 1.0)],
            &[
                (0, z0 - deep),
                (1, -2.0 * z0 / m),
                (2, z0 / (m * m)),
                (7, 0.3),
            ],
        );
        for s in [false, true] {
            print!("blade {w0} {m} {deep:e} {s}: ");
            both(&wall, s, true, 1.0);
        }
    }
    for at in [
        None,
        Some(0.5),
        Some(0.25),
        Some(1.0 / 16.0),
        Some(1.0 / 256.0),
    ] {
        for t in [60.0, 300.0, 1000.0, 3e3, 1e4, 1e5, 1e6] {
            let p = |x: f64| (x, 1e-3 + x, t * e * 1e-3 * (1.0 - x));
            let points: Vec<_> = [Some(0.0), at, Some(1.0)]
                .into_iter()
                .flatten()
                .map(p)
                .collect();
            print!("knot {at:?} {t}: ");
            both(&Wall::straight(&points), true, false, 1.0);
        }
    }
    panic!("shown");
}
