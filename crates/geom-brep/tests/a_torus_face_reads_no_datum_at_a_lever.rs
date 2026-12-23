//! **A torus face reads no datum at a lever**
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, curved_face_loops, loop_vector_area, loops_anchor,
    state_vertex_points,
};
use geom_core::{Band, Bounds, Interval, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// Where a torus stands: its centre and its frame.
#[derive(Clone, Copy)]
struct Placed {
    major: f64,
    minor: f64,
    c: Point3<f64>,
    a: Vec3<f64>,
    x: Vec3<f64>,
}

impl Placed {
    /// The torus with its point at `(u, v)` on the world origin; `placed`
    /// turns it 1.3 rad about `(1, 2, 3)` and moves it 600 m along `x`.
    fn about(major: f64, minor: f64, (u, v): (f64, f64), placed: bool) -> Self {
        let (at, about, angle) = if placed {
            (v3(600.0, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
        } else {
            (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
        };
        let n = about / about.norm();
        let a = turn(v3(0.0, 0.0, 1.0), n, angle);
        let x = turn(v3(1.0, 0.0, 0.0), n, angle);
        let y = a.cross(x);
        let e = x * u.cos() + y * u.sin();
        let c = p3(0.0, 0.0, 0.0) + at - e * (major + minor * v.cos()) - a * (minor * v.sin());
        Self {
            major,
            minor,
            c,
            a,
            x,
        }
    }

    fn surface(&self) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(self.c, self.a, self.x),
            ring: geom::RingTorus::fixture_at(self.major, self.minor, Tol::witness()),
        }
    }

    fn radial(&self, u: f64) -> Vec3<f64> {
        self.x * u.cos() + self.a.cross(self.x) * u.sin()
    }

    fn rim(&self, v: f64, (u0, u1): (f64, f64), tags: (u32, u32)) -> LoopEdge<f64> {
        edge(
            Curve3::circle(
                self.c + self.a * (self.minor * v.sin()),
                self.a,
                geom_core::Size::fixture(self.major + self.minor * v.cos()),
                self.x,
            ),
            u0,
            u1,
            tags.0,
            tags.1,
        )
    }

    fn meridian(&self, u: f64, (v0, v1): (f64, f64), tags: (u32, u32)) -> LoopEdge<f64> {
        let e = self.radial(u);
        edge(
            Curve3::circle(
                self.c + e * self.major,
                e.cross(self.a),
                geom_core::Size::fixture(self.minor),
                e,
            ),
            v0,
            v1,
            tags.0,
            tags.1,
        )
    }

    /// The loop through the chart corners `at`, each a rim's or a
    /// meridian's end from the one before; closed through its vertices'
    /// stored points where `stored`.
    fn chain(&self, at: &[(f64, f64)], stored: bool) -> Vec<LoopEdge<f64>> {
        let n = at.len();
        // Corners a whole turn apart are one vertex.
        let same = |a: f64, b: f64| {
            let turns = (a - b) / TAU;
            (turns - turns.round()).abs() < 1e-12
        };
        let tag = |i: usize| {
            (0..n)
                .find(|&j| same(at[i].0, at[j].0) && same(at[i].1, at[j].1))
                .expect("a corner is itself") as u32
        };
        let edges: Vec<LoopEdge<f64>> = (0..n)
            .map(|i| {
                let ((u0, v0), (u1, v1)) = (at[i], at[(i + 1) % n]);
                let tags = (tag(i), tag((i + 1) % n));
                if v0 == v1 {
                    self.rim(v0, (u0, u1), tags)
                } else {
                    self.meridian(u0, (v0, v1), tags)
                }
            })
            .collect();
        if !stored {
            return edges;
        }
        let points = edges.iter().map(LoopEdge::traversal_start).collect();
        state_vertex_points(edges, points).expect("every tag has its point")
    }

    fn patch(&self, u: (f64, f64), v: (f64, f64)) -> Vec<LoopEdge<f64>> {
        self.chain(&[(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)], true)
    }
}

type Record = (String, Surface<f64>, Vec<Vec<LoopEdge<f64>>>);

/// Every record the rows and the oracle read.
fn records() -> Vec<Record> {
    let mut out = Vec::new();
    for placed in [false, true] {
        let tag = if placed { "placed" } else { "home" };
        // A 1 m × 1 m patch about each quarter of the tube.
        for (major, minor) in [
            (700.0, 50.0),
            (3.0, 1.0),
            (1e4, 1e3),
            (2e5, 50.0),
            (2e5, 1.25e4),
        ] {
            for (side, v) in [
                ("outer", 0.0),
                ("top", FRAC_PI_2),
                ("inner", PI),
                ("slant", 0.7),
            ] {
                let t = Placed::about(major, minor, (0.4, v), placed);
                let (du, dv) = (0.5 / (major + minor * v.cos()), 0.5 / minor);
                out.push((
                    format!("{major}/{minor} {side} {tag}"),
                    t.surface(),
                    vec![t.patch((0.4 - du, 0.4 + du), (v - dv, v + dv))],
                ));
            }
        }
        // A 1 m × 1 µm ribbon.
        let t = Placed::about(700.0, 50.0, (0.4, 0.7), placed);
        out.push((
            format!("ribbon {tag}"),
            t.surface(),
            vec![t.patch((0.4 - 7e-4, 0.4 + 7e-4), (0.7, 0.7 + 2e-8))],
        ));
        // Faces whose vertices' mean stands on the core circle, on the
        // axis, and on neither: halves of the tube, halves of the ring.
        let t = Placed::about(3.0, 1.0, (0.0, 0.0), placed);
        for (name, u, v) in [
            ("tube half", (0.2, 1.2), (0.0, PI)),
            ("ring half", (0.2, 0.2 + PI), (0.3, 1.3)),
            ("ring half, tube half", (0.2, 0.2 + PI), (0.0, PI)),
            ("ring seamed", (0.2, 0.2 + TAU), (0.3, 1.3)),
            ("tube seamed", (0.2, 1.2), (0.3, 0.3 + TAU)),
            ("both seamed", (0.2, 0.2 + TAU), (0.3, 0.3 + TAU)),
            ("inner half", (0.2, 2.2), (FRAC_PI_2, 1.5 * PI)),
        ] {
            out.push((format!("{name} {tag}"), t.surface(), vec![t.patch(u, v)]));
        }
        // The throat of a ring whose hole is a millimetre in radius.
        let t = Placed::about(1.0, 0.999, (0.0, PI), placed);
        out.push((
            format!("throat {tag}"),
            t.surface(),
            vec![t.patch((0.2, 0.2 + PI), (PI - 0.04, PI + 0.03))],
        ));
        // A notched patch with a hole.
        let t = Placed::about(700.0, 50.0, (0.4, 0.7), placed);
        let at = |i: f64, j: f64| (0.4 + 1e-3 * i, 0.7 + 1e-2 * j);
        out.push((
            format!("notched, holed {tag}"),
            t.surface(),
            vec![
                t.chain(
                    &[
                        at(0., 0.),
                        at(3., 0.),
                        at(3., 2.),
                        at(2., 2.),
                        at(2., 3.),
                        at(0., 3.),
                    ],
                    true,
                ),
                t.chain(&[at(1., 1.), at(1., 2.), at(1.5, 2.), at(1.5, 1.)], true),
            ],
        ));
        // The same patch stated without vertex points.
        out.push((
            format!("no vertices {tag}"),
            t.surface(),
            vec![t.chain(&[at(0., 0.), at(1., 0.), at(1., 1.), at(0., 1.)], false)],
        ));
    }
    out
}

/// A record's `f64` reading and its shape term: its flux less `a·A⃗`,
/// `a` the face's anchor.
fn read(surface: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>]) -> (FaceContribution<f64>, f64) {
    let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    let f = curved_face_loops(surface, &slices, FaceSense::ALONG, band()).unwrap();
    let anchor = loops_anchor(&slices).unwrap();
    let mut va = v3(0.0, 0.0, 0.0);
    for l in &slices {
        va = va + loop_vector_area(l, anchor.lever).unwrap();
    }
    let shape = f.flux - anchor.from(Point3::origin()).dot(va);
    (f, shape)
}

/// A record's interval reading: its carriers lifted, its spans stated.
fn interval_read(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
) -> FaceContribution<Interval> {
    let isurf = surface.fixture_at(geom_core::lift::Embed);
    let iloops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|l| {
            l.iter()
                .map(geom_core::scalar_map::Reads::read_brackets)
                .collect()
        })
        .collect();
    let slices: Vec<&[LoopEdge<Interval>]> = iloops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&isurf, &slices, FaceSense::ALONG, band()).unwrap()
}

/// **The records' stored values, for `scripts/oracles/torus_face_mpmath.py`**:
/// one `TORDUMP` JSON line per record, with the reading's `f64` and
/// interval values, which the oracle meets with its 60-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_torus_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_torus_oracle() {
    let v = |x: f64, y: f64, z: f64| format!("[{x:?},{y:?},{z:?}]");
    for (name, surface, loops) in records() {
        let Surface::Torus { frame, ring } = &surface else {
            unreachable!("a torus")
        };
        let edges = |l: &Vec<LoopEdge<f64>>| {
            let each: Vec<String> = l
                .iter()
                .map(|e| {
                    let Curve3::Circle(c) = e.carrier else {
                        unreachable!("every edge is a circle")
                    };
                    let (o, n, x) = (c.frame().origin(), c.frame().axis(), c.frame().u_ref());
                    let ends = e.vertex_points().map_or("null".to_owned(), |(a, b)| {
                        format!("[{},{}]", v(a.x, a.y, a.z), v(b.x, b.y, b.z))
                    });
                    format!(
                        "{{\"ends\":{ends},\"c\":{},\"n\":{},\"x\":{},\"rad\":{:?},\"t0\":{:?},\"t1\":{:?},\"forward\":{}}}",
                        v(o.x, o.y, o.z),
                        v(n.x, n.y, n.z),
                        v(x.x, x.y, x.z),
                        c.radius(),
                        e.t0,
                        e.t1,
                        e.forward
                    )
                })
                .collect();
            format!("[{}]", each.join(","))
        };
        let (f, shape) = read(&surface, &loops);
        let i = interval_read(&surface, &loops);
        let anchor = loops_anchor(&loops).unwrap();
        let (o, k) = (frame.origin(), frame.axis());
        let (l, d) = (anchor.lever, anchor.offset);
        println!(
            "TORDUMP {{\"name\":{name:?},\"c\":{},\"k\":{},\"R\":{:?},\"r\":{:?},\"loops\":[{}],\"lever\":{},\"offset\":{},\"flux\":{:?},\"area\":{:?},\"shape\":{shape:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            v(o.x, o.y, o.z),
            v(k.x, k.y, k.z),
            ring.major_radius(),
            ring.minor_radius(),
            loops.iter().map(edges).collect::<Vec<_>>().join(","),
            v(l.x, l.y, l.z),
            v(d.x, d.y, d.z),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}
