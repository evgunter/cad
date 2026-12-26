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
    across: Across,
}

/// How a wall's chart runs from the edge to its far side.
#[derive(Clone, Debug)]
struct Across {
    knots: Vec<f64>,
    degree: usize,
    /// How far each row of the net stands of the whole way.
    at: Vec<f64>,
    /// How far each stands out from the straight way, over it.
    bulge: Vec<f64>,
}

impl Across {
    /// Straight, in one even step.
    fn ruled() -> Self {
        Self {
            knots: vec![0.0, 0.0, 1.0, 1.0],
            degree: 1,
            at: vec![0.0, 1.0],
            bulge: vec![0.0; 2],
        }
    }

    /// `degree` across, its inner knots `inner` and its rows between the
    /// first and the last at `at`.
    fn of(degree: usize, inner: &[f64], at: &[f64], bulge: f64) -> Self {
        let mut knots = vec![0.0; degree + 1];
        knots.extend(inner);
        knots.extend(vec![1.0; degree + 1]);
        let mut rows = vec![0.0];
        rows.extend(at);
        rows.push(1.0);
        assert_eq!(rows.len(), knots.len() - degree - 1, "a row a control");
        let stands = |&s: &f64| bulge * s * (1.0 - s);
        Self {
            knots,
            degree,
            bulge: rows.iter().map(stands).collect(),
            at: rows,
        }
    }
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
            across: Across::ruled(),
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
                let rows = self.across.at.iter().zip(&self.across.bulge);
                rows.map(move |(&s, &b)| point(x, s * self.out[i], (s + b) * self.up[i]))
                    .collect::<Vec<_>>()
            })
            .collect();
        let weights = vec![T::one(); control.len()];
        let (along, across) = (
            knots(self.knots.clone(), n),
            knots(self.across.knots.clone(), self.across.degree),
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
        WedgeVerdict::InBand(_) => "undecided".into(),
        other => format!("{other:?}"),
    }
}

/// [`said`] at both scalars, which have to agree.
fn both(wall: &Wall, floor_is_spline: bool, folded: bool, reach: f64) -> String {
    let point = said::<f64>(wall, floor_is_spline, folded, reach);
    let bracketed = said::<Interval>(wall, floor_is_spline, folded, reach);
    assert_eq!(point, bracketed, "{wall:?}, reach {reach}");
    point
}

/// **A lean on a wall that narrows to a corner is read by how far the faces
/// part there** (C7). At `x` along the edge the wall is `(1 − x)²` wide, and
/// stands `(1 − x)²·(1 − x − δ)` over the floor: so past `x = 1 − δ` it is
/// under the floor, by an angle that grows to `δ` at the corner and by a
/// distance of `4/27·δ³` at the most. At `δ = 0.1` and `0.01` that is `10⁵`
/// and 148 of ε, and the edge turns. Below them it is 9.5, 1.2 and 0.02 of
/// ε, at angles far past it: the edge is undecided, and is no crease. The
/// same on the plane, folded over it, and run on from a spline wall. Red
/// where a piece's crossing is read over the norms of its whole first cut,
/// which take the wall to be as wide at the corner as at its start.
#[test]
fn a_lean_beside_the_corner_a_wall_narrows_to_is_found() {
    for (d, reads) in [
        (0.1, "turns"),
        (0.01, "turns"),
        (4e-3, "undecided"),
        (2e-3, "undecided"),
        (5e-4, "undecided"),
    ] {
        let wall = Wall {
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            degree: 3,
            out: vec![1.0, 1.0 / 3.0, 0.0, 0.0],
            up: vec![1.0 - d, -d / 3.0, 0.0, 0.0],
            across: Across::ruled(),
        };
        for (floor_is_spline, folded) in [(false, false), (false, true), (true, false)] {
            let got = both(&wall, floor_is_spline, folded, 1.0);
            assert_eq!(got, reads, "{d}, {floor_is_spline}, {folded}");
        }
    }
}

/// **A wall that widens faster than it rises closes on the floor it is
/// folded over** ([`crate::contact::fold`]): it starts `10⁻³` wide and
/// widens as the edge runs, its height touches zero at `x = 0.02` and rises
/// from there. Its angle falls from 8 ε to nothing before that, and its
/// sine's numerator, an angle times a width, by less than `10⁻⁴` of ε. It
/// is a crease, and folds; run on from the floor it is only a crease. Red
/// where the fall is the numerator's.
#[test]
fn a_blade_that_touches_its_floor_beside_its_tip_folds() {
    let (start, touch) = (1e-3, 0.02);
    let height = 0.4 * band().zero() * (start + touch);
    let wall = Wall::of_powers(
        7,
        &[(0, start), (1, 1.0)],
        &[
            (0, height),
            (1, -2.0 * height / touch),
            (2, height / (touch * touch)),
            (7, 0.3),
        ],
    );
    for floor_is_spline in [false, true] {
        let read = |folded| both(&wall, floor_is_spline, folded, 1.0);
        assert_eq!(read(true), "Convex, short, folds", "{floor_is_spline}");
        assert_eq!(read(false), "Concave, short", "{floor_is_spline}");
    }
}

#[test]
fn drawn_probe() {
    let mut rng = test_utils::fuzz::Rng::from_seed(20261226);
    let e = band().zero();
    for i in 0..1500 {
        let degree = 1 + rng.below(3);
        let closes = rng.below(3) == 0 && degree > 1;
        let mut out: Vec<f64> = (0..=degree).map(|_| rng.log_uniform(0.5, 2.0)).collect();
        let big = rng.log_uniform(3.0, 1e6) * e;
        let mut up: Vec<f64> = (0..=degree)
            .map(|_| big * rng.log_uniform(0.2, 1.0))
            .collect();
        if closes {
            out[degree] = 0.0;
            up[degree] = 0.0;
        }
        let dv = 1 + rng.below(4);
        let ni = if dv == 1 {
            1 + rng.below(3)
        } else {
            rng.below(3)
        };
        let mut inner: Vec<f64> = (0..ni)
            .map(|_| rng.log_uniform(if i % 5 == 0 { 1e-3 } else { 0.1 }, 0.9))
            .collect();
        inner.sort_by(f64::total_cmp);
        let low = if i % 5 == 0 {
            1e-3
        } else {
            [0.02, 0.1, 0.3][rng.below(3)]
        };
        let mut at: Vec<f64> = (0..dv + ni - 1)
            .map(|_| rng.log_uniform(low, 0.95))
            .collect();
        at.sort_by(f64::total_cmp);
        let bulge = if rng.below(2) == 0 {
            0.0
        } else {
            rng.range(-0.5, 1.0)
        };
        let mut knots = vec![0.0; degree + 1];
        knots.extend(vec![1.0; degree + 1]);
        let ruled = Wall {
            knots,
            degree,
            out,
            up,
            across: Across::ruled(),
        };
        let wall = Wall {
            across: Across::of(dv, &inner, &at, bulge),
            ..ruled.clone()
        };
        let spline = rng.below(2) == 0;
        // the real parting: sine at the edge times the wall's own extent there
        let bern = |c: &[f64], x: f64| {
            let mut c = c.to_vec();
            while c.len() > 1 {
                c = c.windows(2).map(|w| w[0] * (1.0 - x) + w[1] * x).collect();
            }
            c[0]
        };
        let first = (1.0 + wall.across.bulge[1] / wall.across.at[1], 1.0);
        let real = (0..=200)
            .map(|k| {
                let x = f64::from(k) / 200.0;
                let (o, u) = (bern(&wall.out, x), bern(&wall.up, x));
                if o == 0.0 {
                    0.0
                } else {
                    (first.0 * u / o).atan().sin() * o.hypot(u)
                }
            })
            .fold(0.0, f64::max)
            / e;
        println!(
            "DRAWN {i} {} | ruled {} | real {real:.3} closes {closes} spline {spline} dv {dv} inner {inner:?} at {at:?} bulge {bulge:.3}",
            said::<f64>(&wall, spline, false, 1.0),
            said::<f64>(&ruled, spline, false, 1.0)
        );
    }
    panic!("shown");
}
