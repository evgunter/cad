//! **A spline wall turned about an axis that its meridian reaches is meshed
//! at its poles.** Its net's end row is one point, and the boundary of a
//! face there is a side of its chart that is that point.
//!
//! The bodies are eggs (the meridian reaches the axis at both ends) and
//! domes (at one, the other a flat disc), through part of a turn or as four
//! walls meeting at the pole. An arc is written in several nets, since the
//! net sets the lattice and so what stands beside the pole, and with the
//! arc along either parameter.
//!
//! At some chordal bound each body here has a pole point on both sides of a
//! lattice column that the triangulation joins to the column's second node.
//! Laid as it stands that is one side of four triangles, two of them the
//! same three points.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, SQRT_2, TAU};

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
use topo::AtRestBody;

use crate::common::step_text::{Text, refs};

/// A homogeneous control point `(w·x, w·y, w)`.
type Hom = [f64; 3];

/// A clamped rational plane curve.
#[derive(Clone)]
pub(crate) struct Curve {
    degree: usize,
    knots: Vec<f64>,
    net: Vec<Hom>,
}

fn binom(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64)
}

/// The product of a curve and a polynomial, both in Bernstein form.
fn times(a: &[Hom], b: &[f64]) -> Vec<Hom> {
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut r = vec![[0.0; 3]; m + n + 1];
    for (i, p) in a.iter().enumerate() {
        for (j, f) in b.iter().enumerate() {
            let share = binom(m, i) * binom(n, j) / binom(m + n, i + j);
            for k in 0..3 {
                r[i + j][k] += share * p[k] * f;
            }
        }
    }
    r
}

/// The unit circle's point `q` quarters round, exact.
fn station(q: usize) -> [f64; 2] {
    [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]][q % 4]
}

impl Curve {
    fn bezier(net: Vec<Hom>) -> Self {
        let n = net.len();
        Self {
            degree: n - 1,
            knots: [vec![0.0; n], vec![1.0; n]].concat(),
            net,
        }
    }

    /// The quarter arc from `q` quarters, in degree 2.
    fn quarter(q: usize) -> Vec<Hom> {
        let ([a, b], [c, d]) = (station(q), station(q + 1));
        let w = 0.5 * SQRT_2;
        vec![[a, b, 1.0], [w * (a + c), w * (b + d), w], [c, d, 1.0]]
    }

    /// Three quarters of a turn in one quartic span: `x + iy = z²` over
    /// `|z|²`, `z` the quadratic through 0, 67.5 and 135 degrees whose
    /// middle control point is `r` out.
    pub(crate) fn one_span(r: f64) -> Self {
        let z = [(0.0, 1.0), (PI * 0.375, r), (PI * 0.75, 1.0)];
        let pair = |i: usize, j: usize| {
            let ((a, p), (b, q)) = (z[i], z[j]);
            [
                p * q * (a + b).cos(),
                p * q * (a + b).sin(),
                p * q * (a - b).cos(),
            ]
        };
        let (one, ends) = (pair(1, 1), pair(0, 2));
        let middle = core::array::from_fn(|k| (2.0 * one[k] + ends[k]) / 3.0);
        Self::bezier(vec![
            [1.0, 0.0, 1.0],
            pair(0, 1),
            middle,
            pair(1, 2),
            [0.0, -1.0, 1.0],
        ])
    }

    /// Three quarters of a turn in three quarter spans, each the quadratic
    /// arc times its factor, meeting `C¹` in homogeneous coordinates.
    fn three_spans(factors: [Vec<f64>; 3]) -> Self {
        let degree = factors[0].len() + 1;
        let mut net: Vec<Hom> = Vec::new();
        for (q, g) in factors.iter().enumerate() {
            let span = times(&Self::quarter(q), g);
            net.pop();
            net.extend(&span[usize::from(q > 0)..]);
        }
        let inner = |t: f64| vec![t; degree - 1];
        Self {
            degree,
            knots: [
                vec![0.0; degree + 1],
                inner(1.0 / 3.0),
                inner(2.0 / 3.0),
                vec![1.0; degree + 1],
            ]
            .concat(),
            net,
        }
    }

    /// Three `C¹` spans in degree 4.
    pub(crate) fn quartic_spans() -> Self {
        let g = || vec![1.0, 2.0 - 0.5 * SQRT_2, 1.0];
        Self::three_spans([g(), g(), g()])
    }

    /// Three `C¹` spans in degree 3: linear factors, the slope of each set
    /// by the one before it and the first's by the last ending at 1.
    pub(crate) fn cubic_spans() -> Self {
        let run = |g: f64| {
            let mut at = [1.0, 1.0 + g, 0.0, 0.0];
            for k in 1..3 {
                at[k + 1] = 2.0 * at[k] - at[k - 1] + 4.0 * (1.0 - 0.5 * SQRT_2) * at[k];
            }
            at
        };
        let (zero, one) = (run(0.0)[3], run(1.0)[3]);
        let mut at = run((1.0 - zero) / (one - zero));
        at[3] = 1.0;
        Self::three_spans([0, 1, 2].map(|k| vec![at[k], at[k + 1]]))
    }

    /// The same curve a degree up; one span only.
    pub(crate) fn raised(&self) -> Self {
        Self::bezier(times(&self.net, &[1.0, 1.0]))
    }

    /// The same curve with the knot `t` once more (Boehm).
    pub(crate) fn inserted(&self, t: f64) -> Self {
        let p = self.degree;
        let k = self.knots.iter().rposition(|&u| u <= t).unwrap();
        let net = (0..=self.net.len())
            .map(|i| {
                if i + p <= k {
                    self.net[i]
                } else if i > k {
                    self.net[i - 1]
                } else {
                    let a = (t - self.knots[i]) / (self.knots[i + p] - self.knots[i]);
                    core::array::from_fn(|c| (1.0 - a) * self.net[i - 1][c] + a * self.net[i][c])
                }
            })
            .collect();
        let mut knots = self.knots.clone();
        knots.insert(k + 1, t);
        Self {
            degree: p,
            knots,
            net,
        }
    }

    /// A cubic through the control points `(x, y, w)`, with one inner knot
    /// where there are five.
    pub(crate) fn cubic(points: &[Hom]) -> Self {
        let mut knots = vec![0.0; 4];
        knots.extend(vec![0.5; points.len() - 4]);
        knots.extend([1.0; 4]);
        Self {
            degree: 3,
            knots,
            net: points.iter().map(|&[x, y, w]| [w * x, w * y, w]).collect(),
        }
    }

    fn points(&self) -> Vec<[f64; 2]> {
        self.net.iter().map(|&[x, y, w]| [x / w, y / w]).collect()
    }

    /// The point at `t`, by de Boor on the homogeneous net.
    fn at(&self, t: f64) -> [f64; 2] {
        let p = self.degree;
        let s = (p..self.net.len())
            .rev()
            .find(|&k| self.knots[k] <= t && self.knots[k] < self.knots[k + 1])
            .unwrap();
        let mut d: Vec<Hom> = self.net[s - p..=s].to_vec();
        for r in 1..=p {
            for j in (r..=p).rev() {
                let i = j + s - p;
                let a = (t - self.knots[i]) / (self.knots[i + p + 1 - r] - self.knots[i]);
                d[j] = core::array::from_fn(|k| (1.0 - a) * d[j - 1][k] + a * d[j][k]);
            }
        }
        [d[p][0] / d[p][2], d[p][1] / d[p][2]]
    }

    /// The knots as STEP states them: multiplicities, then values.
    fn stated_knots(&self) -> (String, String) {
        let mut runs: Vec<(f64, usize)> = Vec::new();
        for &u in &self.knots {
            match runs.last_mut() {
                Some((v, n)) if v.to_bits() == u.to_bits() => *n += 1,
                _ => runs.push((u, 1)),
            }
        }
        let list = |v: Vec<String>| format!("({})", v.join(","));
        (
            list(runs.iter().map(|r| r.1.to_string()).collect()),
            list(runs.iter().map(|r| format!("{:?}", r.0)).collect()),
        )
    }
}

/// A turned body: its walls' arcs in order, whether they close a turn, and
/// its meridian, up the axis.
#[derive(Clone)]
pub(crate) struct Turned {
    pub(crate) arcs: Vec<Curve>,
    pub(crate) meridian: Curve,
    /// Whether the arc runs along `v`, the meridian along `u`.
    pub(crate) swapped: bool,
}

/// The four quarter walls of a whole turn.
pub(crate) fn four_quarters() -> Vec<Curve> {
    (0..4).map(|q| Curve::bezier(Curve::quarter(q))).collect()
}

impl Turned {
    fn closed(&self) -> bool {
        self.arcs.len() == 4
    }

    /// The enclosed volume, by the disc rule along the meridian.
    fn volume(&self) -> f64 {
        const N: u32 = 20_000;
        let at = |i: u32| self.meridian.at(f64::from(i) / f64::from(N));
        let discs: f64 = (0..N)
            .map(|i| {
                let ([a, y], [b, z]) = (at(i), at(i + 1));
                (z - y) * (a * a + a * b + b * b) / 3.0
            })
            .sum();
        PI * discs * if self.closed() { 1.0 } else { 0.75 }
    }

    /// The body as a STEP file, in millimetres.
    #[allow(clippy::too_many_lines)] // one file, entity by entity
    fn step(&self) -> String {
        const MM: f64 = 1000.0;
        let mut t = Text::default();
        let m = self.meridian.points();
        let ends = [m[0], m[m.len() - 1]];
        let pole = ends.map(|[r, _]| r == 0.0);
        // The stations round the axis, and one vertex of each at each end:
        // a pole's once.
        let count = if self.closed() { 4 } else { 2 };
        let stations: Vec<[f64; 2]> = (0..count)
            .map(|i| station(if self.closed() { i } else { 3 * i }))
            .collect();
        let place = |[x, y]: [f64; 2], [r, z]: [f64; 2]| [MM * r * x, MM * r * y, MM * z];
        let verts: Vec<[usize; 2]> = {
            let once: [Option<usize>; 2] =
                core::array::from_fn(|e| pole[e].then(|| t.vertex(place([1.0, 0.0], ends[e]))));
            stations
                .iter()
                .map(|&s| {
                    core::array::from_fn(|e| once[e].unwrap_or_else(|| t.vertex(place(s, ends[e]))))
                })
                .collect()
        };
        let (mult, knots) = self.meridian.stated_knots();
        let weights = |net: &[Hom]| {
            let w: Vec<String> = net.iter().map(|p| format!("{:?}", p[2])).collect();
            w.join(",")
        };
        let meridians: Vec<usize> = stations
            .iter()
            .zip(&verts)
            .map(|(&s, v)| {
                let ps: Vec<usize> = m.iter().map(|&p| t.point(place(s, p))).collect();
                let c = t.add(format!(
                    "( BOUNDED_CURVE() B_SPLINE_CURVE({},({}),.UNSPECIFIED.,.F.,.F.) \
                     B_SPLINE_CURVE_WITH_KNOTS({mult},{knots},.UNSPECIFIED.) CURVE() \
                     GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) \
                     REPRESENTATION_ITEM('') )",
                    self.meridian.degree,
                    refs(&ps),
                    weights(&self.meridian.net)
                ));
                t.edge(v[0], v[1], c)
            })
            .collect();
        let next = |i: usize| (i + 1) % count;
        let rims: [Vec<usize>; 2] = core::array::from_fn(|e| {
            if pole[e] {
                return Vec::new();
            }
            let [r, z] = ends[e];
            (0..self.arcs.len())
                .map(|i| {
                    let [x, y] = stations[i];
                    let c = t.circle([0.0, 0.0, MM * z], [0.0, 0.0, 1.0], [x, y, 0.0], MM * r);
                    t.edge(verts[i][e], verts[next(i)][e], c)
                })
                .collect()
        });
        let mut faces: Vec<usize> = self
            .arcs
            .iter()
            .enumerate()
            .map(|(i, arc)| {
                let s = self.wall(&mut t, arc);
                let mut uses = vec![(meridians[next(i)], true), (meridians[i], false)];
                if !pole[1] {
                    uses.insert(1, (rims[1][i], false));
                }
                if !pole[0] {
                    uses.insert(0, (rims[0][i], true));
                }
                t.face_sensed(s, &uses, !self.swapped)
            })
            .collect();
        // A wedge's sides, on the axis, and the discs of the ends off it.
        let mut spokes = [[0; 2]; 2];
        if !self.closed() {
            let up = t.line([0.0; 3], [0.0, 0.0, 1.0]);
            let on_axis: [usize; 2] = core::array::from_fn(|e| {
                if pole[e] {
                    verts[0][e]
                } else {
                    t.vertex([0.0, 0.0, MM * ends[e][1]])
                }
            });
            let axis = t.edge(on_axis[0], on_axis[1], up);
            for e in (0..2).filter(|&e| !pole[e]) {
                for (i, &[x, y]) in stations.iter().enumerate() {
                    let l = t.line([0.0, 0.0, MM * ends[e][1]], [x, y, 0.0]);
                    spokes[e][i] = t.edge(on_axis[e], verts[i][e], l);
                }
            }
            for (i, out) in [(0, -1.0), (1, 1.0)] {
                let [x, y] = stations[i];
                let f = t.frame([0.0; 3], [-out * y, out * x, 0.0], [x, y, 0.0]);
                let plane = t.add(format!("PLANE('',#{f})"));
                let mut uses = vec![(meridians[i], true)];
                if !pole[1] {
                    uses.push((spokes[1][i], false));
                }
                uses.push((axis, false));
                if !pole[0] {
                    uses.push((spokes[0][i], true));
                }
                faces.push(t.face(plane, &if i == 1 { reversed(uses) } else { uses }));
            }
        }
        for (e, up) in [(0, -1.0), (1, 1.0)] {
            if pole[e] {
                continue;
            }
            let f = t.frame([0.0, 0.0, MM * ends[e][1]], [0.0, 0.0, up], [1.0, 0.0, 0.0]);
            let plane = t.add(format!("PLANE('',#{f})"));
            let mut uses: Vec<(usize, bool)> = rims[e].iter().map(|&r| (r, true)).collect();
            if !self.closed() {
                uses.insert(0, (spokes[e][0], true));
                uses.push((spokes[e][1], false));
            }
            faces.push(t.face(plane, &if e == 0 { reversed(uses) } else { uses }));
        }
        t.solid(&faces, "1.E-06")
    }

    /// The wall over `arc`.
    fn wall(&self, t: &mut Text, arc: &Curve) -> usize {
        const MM: f64 = 1000.0;
        // The net, by the arc's points and then the meridian's.
        let net: Vec<Vec<(usize, f64)>> = arc
            .net
            .iter()
            .map(|&[x, y, w]| {
                self.meridian
                    .net
                    .iter()
                    .map(|&[r, z, v]| {
                        let r = r / v;
                        let p = [MM * r * x / w, MM * r * y / w, MM * z / v];
                        (t.point(p), w * v)
                    })
                    .collect()
            })
            .collect();
        let (first, second) = if self.swapped {
            (&self.meridian, arc)
        } else {
            (arc, &self.meridian)
        };
        let rows = |f: &dyn Fn((usize, f64)) -> String| {
            let row = |i: usize| {
                let row: Vec<String> = (0..second.net.len())
                    .map(|j| f(if self.swapped { net[j][i] } else { net[i][j] }))
                    .collect();
                format!("({})", row.join(","))
            };
            (0..first.net.len()).map(row).collect::<Vec<_>>().join(",")
        };
        let ((um, uk), (vm, vk)) = (first.stated_knots(), second.stated_knots());
        t.add(format!(
            "( BOUNDED_SURFACE() B_SPLINE_SURFACE({},{},({}),.UNSPECIFIED.,.F.,.F.,.F.) \
             B_SPLINE_SURFACE_WITH_KNOTS({um},{vm},{uk},{vk},.UNSPECIFIED.) \
             GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) \
             REPRESENTATION_ITEM('') SURFACE() )",
            first.degree,
            second.degree,
            rows(&|(p, _)| format!("#{p}")),
            rows(&|(_, w)| format!("{w:?}")),
        ))
    }

    /// The body, imported.
    pub(crate) fn body(&self, tol: Tol) -> Result<AtRestBody<f64>, String> {
        match import_step(self.step(), &ImportOptions::default(), tol) {
            Ok(StepImport::Solid { body, .. }) => Ok(body),
            Ok(_) => Err("not one solid".into()),
            Err(e) => Err(e.render().to_string()),
        }
    }
}

fn reversed(mut uses: Vec<(usize, bool)>) -> Vec<(usize, bool)> {
    uses.reverse();
    for u in &mut uses {
        u.1 = !u.1;
    }
    uses
}

/// An egg's meridian, up the axis from `(0, −1)` to `(0, 1.2)`.
pub(crate) fn egg() -> Curve {
    Curve::cubic(&[
        [0.0, -1.0, 1.0],
        [0.9, -1.0, 1.0],
        [1.1, 0.3, 1.0],
        [0.7, 1.2, 1.0],
        [0.0, 1.2, 1.0],
    ])
}

/// A meridian with its foot off the axis and its top on it, or the other
/// way up.
pub(crate) fn dome(pole_up: bool) -> Curve {
    let up = [
        [1.0, 0.0, 1.0],
        [1.1, 0.6, 1.0],
        [0.7, 1.2, 1.0],
        [0.0, 1.2, 1.0],
    ];
    let down = up.map(|[r, z, w]| [r, -z, w]);
    Curve::cubic(&if pole_up {
        up
    } else {
        [down[3], down[2], down[1], down[0]]
    })
}

/// The nets three quarters of a turn is written in here.
pub(crate) fn nets() -> Vec<(&'static str, Curve)> {
    let quintic = Curve::one_span(1.0).raised();
    vec![
        ("one quartic span", Curve::one_span(1.0)),
        ("one quintic span", quintic.clone()),
        (
            "a quintic with three knots",
            quintic.inserted(0.25).inserted(0.5).inserted(0.75),
        ),
        ("three quartic spans", Curve::quartic_spans()),
        ("three cubic spans", Curve::cubic_spans()),
    ]
}

/// **`turned` meshes at every bound**: closed, every triangle wound, the
/// boundary of a region, and its volume within the bound times its area.
fn meshes(what: &str, turned: &Turned) {
    let tol = Tol::witness();
    let body = turned
        .body(tol)
        .unwrap_or_else(|e| panic!("{what} imports: {e}"));
    let volume = turned.volume();
    for delta in [0.2, 0.1, 0.07, 0.05, 0.03, 0.02] {
        let m = mesh::tessellate(&body, delta, tol)
            .unwrap_or_else(|e| panic!("{what} at {delta}: {e}"));
        mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("{what} at {delta}: {e:?}"));
        mesh::validate::check_winding(&m).unwrap_or_else(|e| panic!("{what} at {delta}: {e:?}"));
        mesh::read_bounds(&m).unwrap_or_else(|e| panic!("{what} at {delta}: {e:?}"));
        let area: f64 = m
            .patches
            .iter()
            .flat_map(|p| &p.triangles)
            .map(|t| {
                let [a, b, c] = t.map(|i| m.positions[i as usize]);
                0.5 * (b - a).cross(c - a).norm()
            })
            .sum();
        let off = (mesh::validate::signed_volume(&m) - volume).abs();
        assert!(
            off <= 1.1 * delta * area,
            "{what} at {delta}: the volume is {off} off {volume}, over an area of {area}"
        );
    }
}

/// **Three quarters of an egg, its side one wall with a pole at each end,
/// meshes in every net.** Red in the three quartic spans, and in others,
/// where a pole's pockets are laid as they stand: `tessellate`'s census of
/// a repeated vertex's sides fires.
#[test]
fn three_quarters_of_an_egg_mesh_in_every_net() {
    for (what, arc) in nets() {
        meshes(
            what,
            &Turned {
                arcs: vec![arc],
                meridian: egg(),
                swapped: false,
            },
        );
    }
}

/// **So does the egg with the arc along `v`**, its poles the two `u` ends.
#[test]
fn an_egg_with_its_poles_at_the_ends_of_u_meshes() {
    for (what, arc) in nets() {
        meshes(
            what,
            &Turned {
                arcs: vec![arc],
                meridian: egg(),
                swapped: true,
            },
        );
    }
}

/// **One pole is enough, at either end**: three quarters of a dome, up and
/// down.
#[test]
fn a_dome_meshes_with_its_pole_at_either_end() {
    for up in [true, false] {
        for (what, arc) in nets() {
            meshes(
                &format!("{what}, pole up {up}"),
                &Turned {
                    arcs: vec![arc],
                    meridian: dome(up),
                    swapped: false,
                },
            );
        }
    }
}

/// **Four walls that meet at a pole mesh**: a whole egg and a whole dome.
#[test]
fn four_walls_that_meet_at_a_pole_mesh() {
    for (what, meridian) in [("egg", egg()), ("dome", dome(true))] {
        meshes(
            what,
            &Turned {
                arcs: four_quarters(),
                meridian,
                swapped: false,
            },
        );
    }
}

/// Each net is three quarters of the unit circle, once round.
#[test]
fn the_nets_are_three_quarters_of_a_turn() {
    for (what, arc) in nets() {
        let mut last = 0.0;
        for i in 0..=100 {
            let [x, y] = arc.at((f64::from(i) / 100.0).min(1.0 - 1e-16));
            assert!((x.hypot(y) - 1.0).abs() < 1e-13, "{what}: on the circle");
            let turn = y.atan2(x).rem_euclid(TAU);
            assert!(turn >= last, "{what}: once round");
            last = turn;
        }
        assert!((last - 0.75 * TAU).abs() < 1e-12, "{what}: to 270 degrees");
    }
}
