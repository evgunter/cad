//! **A torus face reads no datum at a lever**
//! (`[geom-brep.face-anchored.shape]`). A torus face's flux about the
//! world origin is `a·A⃗ + S(a)`: `A⃗` its loops' vector area, summed about
//! the face's anchor `a`, and the shape term `S(a) = ∫(x − a)·n dA` read
//! about a point of the torus beside a point of the face's own. The
//! centre, a major radius from a small face, levers no term.
//!
//! The records are metre patches at each quarter of the tube of tori from
//! 700 m to 200 km across, a micrometre ribbon, faces whose vertices'
//! mean stands on the core circle or on the axis, seamed faces, the
//! throat of a nearly closed ring, a notched patch with a hole, a patch
//! that states no vertex points, one walked the other way round, patches
//! whose rims, or whose every edge, stand off the torus within the band,
//! and faces of an apple and of a lemon: a strip that ends a tenth of a
//! micrometre short of either apex, and a tip that reaches one. Each is
//! read at home and turned 1.3 rad about `(1, 2, 3)` and moved 600 m, and
//! the strips 12 km off too. The references are 50-digit mpmath
//! readings of each stored record. Read about the centre, the 700 m
//! patch's shape term missed by 5e-11 of its area, the 200 km one's by
//! 3e-6 and the ribbon's by 5e-5, the ribbon's area by 8e-9
//! (`work/nearpoint/a-torus-face-sums-its-flux-about-the-torus-centre.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use crate::shared::torus_dump;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LiftedEnd, LoopEdge, curved_face_about, curved_face_loops, loop_vector_area,
    loops_anchor, state_vertex_points,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};

/// **The band the records are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε.** A placed 200 km torus'
/// rims round to about `3e-11` off it, and at an ε of `1e-12` the parse
/// refuses them before any reading. What these rows measure is the
/// reading's miss, which no band moves.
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
    fn about(major: f64, minor: f64, at: (f64, f64), placed: bool) -> Self {
        Self::moved(major, minor, at, if placed { 600.0 } else { 0.0 })
    }

    /// [`Placed::about`], moved `far` where that is not zero.
    fn moved(major: f64, minor: f64, (u, v): (f64, f64), far: f64) -> Self {
        let (at, about, angle) = if far > 0.0 {
            (v3(far, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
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

    /// The torus, or the spindle sheet these radii are of.
    fn surface(&self) -> Surface<f64> {
        let frame = geom::Frame::new(self.c, self.a, self.x);
        if self.major > self.minor {
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture_at(self.major, self.minor, Tol::witness()),
            }
        } else {
            Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(self.major, self.minor, Tol::witness()),
            }
        }
    }

    /// The torus `off` outside this one, about the same core circle.
    fn outside(&self, off: f64) -> Self {
        Self {
            minor: self.minor + off,
            ..*self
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

    /// The patch with its rims `off` outside the torus and its meridians
    /// on it, its vertices at the rims' ends.
    fn rims_outside(&self, u: (f64, f64), v: (f64, f64), off: f64) -> Vec<LoopEdge<f64>> {
        let corners = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
        let on = self.chain(&corners, false);
        let out = self.outside(off).chain(&corners, false);
        let [_, m0, _, m1] = <[_; 4]>::try_from(on).expect("four edges");
        let [r0, _, r1, _] = <[_; 4]>::try_from(out).expect("four edges");
        let ((p0, p1), (p2, p3)) = (r0.traversal_ends(), r1.traversal_ends());
        state_vertex_points(vec![r0, m0, r1, m1], vec![p0, p1, p2, p3])
            .expect("every tag has its point")
    }

    /// The tip of a sheet from the rim at `v` up to its upper apex,
    /// between two meridians.
    fn tip(&self, (u0, u1): (f64, f64), v: f64) -> Vec<LoopEdge<f64>> {
        let apex = (-self.major / self.minor).acos();
        let edges = vec![
            self.rim(v, (u0, u1), (0, 1)),
            self.meridian(u1, (v, apex), (1, 2)).lifted_at(LiftedEnd {
                exit: apex,
                tip: None,
            }),
            self.meridian(u0, (apex, v), (2, 0)),
        ];
        let points = edges.iter().map(LoopEdge::traversal_start).collect();
        state_vertex_points(edges, points).expect("every tag has its point")
    }
}

type Record = (String, Surface<f64>, Vec<Vec<LoopEdge<f64>>>);

/// Every record the rows and the oracle read.
fn records() -> Vec<Record> {
    let mut out = Vec::new();
    for placed in [false, true] {
        let tag = if placed { "placed" } else { "home" };
        // A 1 m × 1 m patch about each quarter of the tube.
        for (major, minor) in [(700.0, 50.0), (1e4, 1e3), (2e5, 50.0)] {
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
        // It again, walked the other way round.
        out.push((
            format!("reversed {tag}"),
            t.surface(),
            vec![t.chain(&[at(0., 1.), at(1., 1.), at(1., 0.), at(0., 0.)], true)],
        ));
        // A patch whose rims alone stand off the torus, and one that does
        // whole, within the band.
        let (u, v) = ((0.4 - 7e-4, 0.4 + 7e-4), (0.69, 0.71));
        out.push((
            format!("rims 2e-10 out {tag}"),
            t.surface(),
            vec![t.rims_outside(u, v, 2e-10)],
        ));
        out.push((
            format!("loop 1e-10 out {tag}"),
            t.surface(),
            vec![t.outside(1e-10).patch(u, v)],
        ));
        // An apple's wall, and a lemon's tip.
        let t = Placed::about(0.5, 1.0, (0.4, 0.3), placed);
        out.push((
            format!("apple {tag}"),
            t.surface(),
            vec![t.patch((0.2, 1.5), (-0.4, 1.9))],
        ));
        let t = Placed::about(-0.5, 1.0, (0.85, 0.9), placed);
        out.push((
            format!("lemon tip {tag}"),
            t.surface(),
            vec![t.tip((0.2, 1.5), 0.7)],
        ));
    }
    // A strip of a lemon that ends 0.1 µm short of an apex, on a rim of
    // radius 87 nm.
    let apex = 0.5f64.acos();
    for (tag, far) in [("home", 0.0), ("placed", 600.0), ("12 km off", 1.2e4)] {
        for (end, v) in [
            ("upper", (apex - 0.3, apex - 1e-7)),
            ("lower", (1e-7 - apex, 0.3 - apex)),
        ] {
            let t = Placed::moved(-0.5, 1.0, (0.85, 0.5 * (v.0 + v.1)), far);
            out.push((
                format!("{end} strip {tag}"),
                t.surface(),
                vec![t.patch((0.2, 1.5), v)],
            ));
        }
    }
    out
}

/// A record's name; its 50-digit flux about the world origin, area and
/// shape term about its anchor; and, relative to its area, the misses its
/// `f64` shape term and its area are held to and the widths of its interval
/// flux about the world origin, of its interval area and of its interval
/// shape term. The shape's miss is four units in the last place of how far
/// the record's own coordinates reach, its radii and how far it is moved (for
/// the placed ribbon, whose area is a millionth of its length, four times that
/// read). The area's is twice that read, and four units in its own last place
/// at least: a face ends at the feet of its stored boundary, so its area is as
/// fine as its edges' coordinates are, as its flux is. The widths are two to
/// four times those read.
type Reference = (&'static str, [f64; 3], [f64; 5]);

#[rustfmt::skip]
const READ: [Reference; 62] = [
    ("700/50 outer home", [0.0008888820666242936, 0.9999988888944514, 0.003555479734116052], [7e-13, 2e-14, 2e-11, 4e-12, 2e-11]),
    ("700/50 top home", [0.0008333293083979314, 0.9999999999999412, 0.0033332672341836803], [7e-13, 7e-15, 5e-12, 4e-12, 5e-12]),
    ("700/50 inner home", [0.0007692295136597432, 1.0000012820448339, 0.003076864527833048], [7e-13, 9e-14, 3e-11, 4e-12, 3e-11]),
    ("700/50 slant home", [0.0008764951519890665, 0.9999991366446177, 0.0035059318763895056], [7e-13, 5e-14, 3e-11, 4e-12, 3e-11]),
    ("10000/1000 outer home", [4.54545440742191e-05, 0.9999999962125087, 0.00018181817090487937], [1e-11, 7e-13, 3e-10, 6e-11, 3e-10]),
    ("10000/1000 top home", [4.166666604685939e-05, 1.0000000000010674, 0.00016666665823980808], [1e-11, 5e-13, 9e-11, 6e-11, 9e-11]),
    ("10000/1000 inner home", [3.7037036351332526e-05, 1.0000000046293007, 0.00014814814113665766], [1e-11, 3e-13, 3e-10, 5e-11, 3e-10]),
    ("10000/1000 slant home", [4.46270833559346e-05, 0.9999999970409345, 0.0001785083269008283], [1e-11, 2e-12, 5e-10, 6e-11, 5e-10]),
    ("200000/50 outer home", [0.000833537450584125, 0.9999999958527507, 0.0033340997724092183], [2e-10, 2e-11, 4e-9, 2e-9, 4e-9]),
    ("200000/50 top home", [0.0008333291667127946, 0.9999999999824396, 0.0033332666672967093], [2e-10, 4e-12, 2e-11, 2e-9, 5e-12]),
    ("200000/50 inner home", [0.0008331207801742391, 1.000000004167097, 0.00333243314578197], [2e-10, 7e-12, 7e-9, 2e-9, 7e-9]),
    ("200000/50 slant home", [0.0008334884658007317, 0.9999999967960644, 0.003333903894917714], [2e-10, 6e-12, 7e-9, 2e-9, 7e-9]),
    ("ribbon home", [4.765871300523097e-11, 1.033538967090063e-06, 1.9063483816123509e-10], [7e-13, 5e-15, 6e-7, 4e-12, 6e-7]),
    ("tube half home", [9.52926887072643, 9.424777960769378, 10.171828345031884], [4e-15, 9e-16, 4e-14, 2e-14, 4e-14]),
    ("ring half home", [38.96881247226267, 11.523481167147743, 30.095531209370318], [4e-15, 9e-16, 3e-13, 3e-14, 3e-13]),
    ("ring half, tube half home", [46.90977224537958, 29.608813203268074, 44.41321980490211], [4e-15, 9e-16, 5e-14, 8e-15, 5e-14]),
    ("ring seamed home", [70.01682602433614, 23.046962334295486, 60.191062418740636], [4e-15, 9e-16, 3e-13, 4e-14, 3e-13]),
    ("tube seamed home", [19.05853774145286, 18.849555921538755, 17.818168254988016], [4e-15, 9e-16, 6e-14, 2e-14, 5e-14]),
    ("both seamed home", [177.65287921960842, 118.4352528130723, 177.65287921960842], [4e-15, 9e-16, 6e-14, 2e-14, 5e-14]),
    ("inner half home", [-0.9214728702512213, 14.84955592153876, 0.3567243911049129], [4e-15, 9e-16, 2e-13, 2e-14, 2e-13]),
    ("throat home", [-2.3357643673566124e-07, 0.00026724050526327, -2.0869011829849447e-07], [2e-15, 9e-16, 2e-13, 2e-13, 2e-13]),
    ("notched, holed home", [0.020025777904931426, 2.76673857447713, 0.01398544432983731], [7e-13, 3e-14, 5e-11, 4e-12, 7e-11]),
    ("no vertices home", [0.00034208044212611537, 0.36904020945961746, 0.0003421066044790137], [7e-13, 2e-15, 4e-11, 6e-12, 5e-11]),
    ("reversed home", [-0.00034208044212611537, 0.36904020945961746, -0.0003421066044839302], [7e-13, 2e-15, 3e-11, 6e-12, 3e-11]),
    ("rims 2e-10 out home", [0.0009089345459369925, 1.0335380607985145, 0.0036356881980709518], [7e-13, 5e-15, 3e-11, 4e-12, 3e-11]),
    ("loop 1e-10 out home", [0.000908934545957112, 1.0335380607984606, 0.003635688301448899], [7e-13, 5e-15, 3e-11, 4e-12, 3e-11]),
    ("apple home", [1.1230706308694958, 3.2314339589948844, 2.6507095109275984], [2e-15, 9e-16, 2e-13, 3e-14, 1e-13]),
    ("lemon tip home", [0.0007793582145932022, 0.06267162323298335, 0.002997612966283842], [2e-15, 9e-16, 8e-14, 8e-14, 8e-14]),
    ("700/50 outer placed", [20.68423965706521, 0.9999988888944132, 0.0035554797341360426], [2e-12, 5e-14, 2e-8, 8e-12, 7e-11]),
    ("700/50 top placed", [403.1989933097111, 0.9999999999999861, 0.003333267234271944], [2e-12, 2e-14, 2e-8, 7e-12, 6e-11]),
    ("700/50 inner placed", [-20.68263053553776, 1.0000012820448778, 0.003076864527835413], [2e-12, 1e-13, 2e-8, 7e-12, 6e-11]),
    ("700/50 slant placed", [275.56708063830746, 0.9999991366446089, 0.0035059318764685456], [2e-12, 5e-14, 2e-8, 8e-12, 1e-10]),
    ("10000/1000 outer placed", [20.68376452254107, 0.9999999962126536, 0.00018181817270435718], [2e-11, 2e-12, 2e-7, 2e-10, 1e-9]),
    ("10000/1000 top placed", [403.20485582040754, 1.0000000000005764, 0.00016666665886013826], [2e-11, 3e-13, 2e-7, 1e-10, 8e-10]),
    ("10000/1000 inner placed", [-20.68368219977942, 1.0000000046300495, 0.0001481481399384863], [2e-11, 1e-13, 2e-7, 9e-11, 9e-10]),
    ("10000/1000 slant placed", [275.5714960788446, 0.999999997040103, 0.0001785083282880055], [2e-11, 6e-13, 2e-7, 2e-10, 2e-9]),
    ("200000/50 outer placed", [20.684208737351174, 0.9999999958545269, 0.0033340997776051496], [2e-10, 7e-12, 4e-6, 2e-9, 2e-8]),
    ("200000/50 top placed", [403.19894423276713, 0.9999999999801751, 0.003333266665994818], [2e-10, 3e-11, 3e-6, 2e-9, 2e-8]),
    ("200000/50 inner placed", [-20.682542239444622, 1.0000000041488029, 0.0033324331432565825], [2e-10, 2e-11, 3e-6, 2e-9, 2e-8]),
    ("200000/50 slant placed", [275.56770341441313, 0.9999999968056849, 0.00333390391136901], [2e-10, 2e-11, 4e-6, 2e-9, 3e-8]),
    ("ribbon placed", [0.000284813911568397, 1.0335389396595168e-06, 1.906348251193464e-10], [2e-11, 4e-11, 6e-3, 5e-7, 3e-5]),
    ("tube half placed", [2260.9643129558895, 9.424777960769427, 10.171828345031976], [6e-13, 9e-16, 3e-11, 3e-14, 8e-12]),
    ("ring half placed", [1038.153930514952, 11.523481167147832, 30.09553120937056], [6e-13, 9e-16, 8e-11, 4e-14, 2e-11]),
    ("ring half, tube half placed", [6293.467018436327, 29.608813203268078, 44.41321980490211], [6e-13, 9e-16, 3e-11, 8e-15, 5e-12]),
    ("ring seamed placed", [6363.183918426734, 23.046962334295806, 60.19106241874118], [6e-13, 9e-16, 3e-11, 4e-14, 4e-13]),
    ("tube seamed placed", [-316.5293434645284, 18.849555921538855, 17.818168254988095], [6e-13, 9e-16, 2e-11, 2e-14, 2e-12]),
    ("both seamed placed", [177.652879219604, 118.4352528130723, 177.65287921960845], [6e-13, 9e-16, 4e-12, 2e-14, 6e-14]),
    ("inner half placed", [2265.004623367085, 14.84955592153873, 0.35672439110571835], [6e-13, 9e-16, 4e-11, 2e-14, 9e-12]),
    ("throat placed", [0.074007762594334, 0.0002672405052632743, -2.0869011830993627e-07], [6e-13, 9e-15, 4e-9, 2e-12, 9e-12]),
    ("notched, holed placed", [772.2232207702511, 2.766738574476975, 0.013985444329965648], [2e-12, 2e-14, 3e-8, 8e-12, 3e-10]),
    ("no vertices placed", [102.17762983236538, 0.3690402094595832, 0.0003421066045251309], [2e-12, 6e-14, 2e-8, 2e-11, 2e-10]),
    ("reversed placed", [-102.17762983236538, 0.3690402094595832, -0.00034210660452893137], [2e-12, 6e-14, 3e-8, 2e-11, 2e-10]),
    ("rims 2e-10 out placed", [284.8093149931562, 1.0335380607985607, 0.0036356881980840684], [2e-12, 6e-14, 2e-8, 8e-12, 1e-10]),
    ("loop 1e-10 out placed", [284.80931499254217, 1.0335380607985258, 0.003635688301529124], [2e-12, 6e-14, 2e-8, 8e-12, 1e-10]),
    ("apple placed", [132.82348455848376, 3.231433958994894, 2.6507095109276086], [6e-13, 9e-16, 3e-11, 6e-14, 6e-12]),
    ("lemon tip placed", [11.450443491299586, 0.06267162323298721, 0.0029976129662840317], [6e-13, 9e-16, 2e-10, 2e-13, 1e-11]),
    ("upper strip home", [0.00044119695817254894, 0.04737178988112108, 0.0016484047636868284], [2e-15, 9e-16, 5e-14, 6e-14, 5e-14]),
    ("lower strip home", [0.00044119695817254894, 0.04737178988112108, 0.0016484047636868286], [2e-15, 9e-16, 4e-14, 6e-14, 3e-14]),
    ("upper strip placed", [9.231186490694665, 0.04737178988112207, 0.0016484047636868735], [6e-13, 9e-16, 2e-10, 2e-13, 2e-11]),
    ("lower strip placed", [-19.37110415625295, 0.047371789881120424, 0.0016484047636894207], [6e-13, 9e-16, 1e-10, 2e-13, 9e-12]),
    ("upper strip 12 km off", [184.615347071688, 0.047371789881096596, 0.0016484047636840871], [2e-11, 9e-16, 3e-9, 2e-13, 2e-10]),
    ("lower strip 12 km off", [-387.4304658672643, 0.047371789881094944, 0.0016484047637100037], [2e-11, 9e-16, 2e-9, 2e-13, 2e-10]),
];

/// The sense of a record's face: a loop walked the other way round bounds
/// its patch under the other bit, and under this one the rest of the torus.
fn sense_of(name: &str) -> FaceSense {
    if name.starts_with("reversed") {
        FaceSense::AGAINST
    } else {
        FaceSense::ALONG
    }
}

/// A record's `f64` reading about the world origin, and its shape term:
/// its flux read about its anchor's lever, less the anchor's offset from
/// there against the vector area.
fn read(
    name: &str,
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
) -> (FaceContribution<f64>, f64) {
    let sense = sense_of(name);
    let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    let f = curved_face_loops(surface, &slices, sense, band()).unwrap();
    let anchor = loops_anchor(&slices).unwrap();
    let near = curved_face_about(surface, &slices, &[], sense, band(), anchor.lever)
        .expect("a torus reads about any point")
        .unwrap();
    assert_eq!(near.area.to_bits(), f.area.to_bits());
    let va = vector_area(&slices, anchor.lever);
    (f, near.flux - anchor.offset.dot(va))
}

/// The loops' vector area, summed about `lever` as the face sums it.
fn vector_area<T: Decide>(loops: &[&[LoopEdge<T>]], lever: Point3<T>) -> Vec3<T> {
    loops.iter().fold(Vec3::zero(), |va, l| {
        va + loop_vector_area(l, lever).unwrap()
    })
}

/// A record's interval reading and shape term, as [`read`]'s: its
/// carriers lifted, its spans stated.
fn interval_read(
    name: &str,
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
) -> (FaceContribution<Interval>, Interval) {
    let sense = sense_of(name);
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
    let f = curved_face_loops(&isurf, &slices, sense, band()).unwrap();
    let anchor = loops_anchor(&slices).unwrap();
    let near = curved_face_about(&isurf, &slices, &[], sense, band(), anchor.lever)
        .expect("a torus reads about any point")
        .unwrap();
    let va = vector_area(&slices, anchor.lever);
    (f, near.flux - anchor.offset.dot(va))
}

/// **Every record's shape term and area are its own**, wherever it
/// stands: the shape term to the guards of [`READ`], which are the
/// record's own rounding, and the area to its own.
#[test]
fn a_torus_face_reads_its_shape_term_and_area_as_stored() {
    let records = records();
    assert_eq!(records.len(), READ.len(), "a reference per record");
    for ((name, surface, loops), (of, [_, area, shape], [miss, missed, ..])) in
        records.iter().zip(READ)
    {
        assert_eq!(name, of, "the references stand in the records' order");
        let (f, got) = read(name, surface, loops);
        assert!(
            (got - shape).abs() <= miss * area,
            "{name}: shape {got:e} against {shape:e}"
        );
        assert!(
            (f.area - area).abs() <= missed * area,
            "{name}: area {:e} against {area:e}",
            f.area
        );
    }
}

/// **The interval lane encloses every record's flux, area and shape
/// term, to the widths it read.** A placed record's flux about the world
/// origin is wide by its vector area's width at 600 m, which would hide a
/// term gone missing from its shape: that is read about the face's own
/// lever, a thousandth as wide.
#[test]
fn the_interval_lane_encloses_every_torus_face() {
    for ((name, surface, loops), (_, [flux, area, shape], [_, _, widths @ ..])) in
        records().iter().zip(READ)
    {
        let (f, near) = interval_read(name, surface, loops);
        for ((what, got, want), width) in [
            ("flux", f.flux, flux),
            ("area", f.area, area),
            ("shape", near, shape),
        ]
        .into_iter()
        .zip(widths)
        {
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                lo <= want && want <= hi,
                "{name}: the {what} [{lo:e}, {hi:e}] must contain {want:e}"
            );
            assert!(
                hi - lo <= width * area,
                "{name}: the {what} reads {:e} of the area wide",
                (hi - lo) / area
            );
        }
    }
}

/// **The records' stored values, for `scripts/oracles/torus_face_mpmath.py`**:
/// one `TORDUMP` JSON line per record, with the reading's `f64` and
/// interval values, which the oracle meets with its 50-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_torus_oracle)' --no-capture"]
fn dump_for_the_torus_oracle() {
    for (name, surface, loops) in records() {
        let (f, shape) = read(&name, &surface, &loops);
        let (i, ishape) = interval_read(&name, &surface, &loops);
        let anchor = loops_anchor(&loops).unwrap();
        println!(
            "TORDUMP {{{},\"lever\":{},\"offset\":{},\"flux\":{:?},\"area\":{:?},\"shape\":{shape:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}],\"ishape\":[{:?},{:?}]}}",
            torus_dump::torus_record(&name, &surface, &loops, p3(0.0, 0.0, 0.0)),
            torus_dump::point(anchor.lever),
            torus_dump::vector(anchor.offset),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi(),
            ishape.lo(),
            ishape.hi()
        );
    }
}
