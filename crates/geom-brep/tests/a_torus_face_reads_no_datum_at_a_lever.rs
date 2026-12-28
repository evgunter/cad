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
//! the strips 12 km off too. The references are 60-digit mpmath
//! readings of each stored record. Read about the centre, the 700 m
//! patch's shape term missed by 5e-11 of its area, the 200 km one's by
//! 3e-6 and the ribbon's by 5e-5, the ribbon's area by 8e-9
//! (`work/nearpoint/a-torus-face-sums-its-flux-about-the-torus-centre.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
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

/// A record's name; its 60-digit flux about the world origin, area and
/// shape term about its anchor; and, relative to its area, the miss its
/// `f64` shape term is held to and the widths of its interval flux about
/// the world origin, of its interval area and of its interval shape term.
/// The miss is four units in the last place of how far the record's own
/// coordinates reach, its radii and how far it is moved (for the placed
/// ribbon, whose area is a millionth of its length, four times that read);
/// the widths are four times those read.
type Reference = (&'static str, [f64; 3], [f64; 4]);

#[rustfmt::skip]
const READ: [Reference; 62] = [
    ("700/50 outer home", [0.00088888206663977, 0.9999988888944171, 0.003555479734131529], [7e-13, 2e-11, 3e-14, 2e-11]),
    ("700/50 top home", [0.0008333293083969308, 0.9999999999999397, 0.0033332672341826798], [7e-13, 5e-12, 3e-14, 5e-12]),
    ("700/50 inner home", [0.0007692295136926429, 1.0000012820448176, 0.0030768645278659475], [7e-13, 3e-11, 3e-14, 3e-11]),
    ("700/50 slant home", [0.0008764951519889058, 0.9999991366445931, 0.0035059318763893447], [7e-13, 3e-11, 3e-14, 3e-11]),
    ("10000/1000 outer home", [4.545454455478938e-05, 0.9999999962126767, 0.00018181817138544966], [1e-11, 3e-10, 3e-14, 3e-10]),
    ("10000/1000 top home", [4.166666618062746e-05, 1.0000000000007847, 0.00016666665837357614], [1e-11, 9e-11, 3e-14, 9e-11]),
    ("10000/1000 inner home", [3.7037036450778395e-05, 1.0000000046295199, 0.00014814814123610353], [1e-11, 3e-10, 3e-14, 3e-10]),
    ("10000/1000 slant home", [4.462708278056783e-05, 0.9999999970405153, 0.00017850832632546155], [1e-11, 5e-10, 3e-14, 5e-10]),
    ("200000/50 outer home", [0.0008335374420274691, 0.9999999958413858, 0.0033340997638505792], [2e-10, 4e-9, 3e-14, 4e-9]),
    ("200000/50 top home", [0.0008333291666629904, 0.9999999999903362, 0.003333266667246905], [2e-10, 2e-11, 2e-14, 5e-12]),
    ("200000/50 inner home", [0.0008331207854030632, 1.0000000041625718, 0.0033324331510107942], [2e-10, 7e-9, 3e-14, 7e-9]),
    ("200000/50 slant home", [0.0008334884643301949, 0.9999999967993057, 0.003333903893446033], [2e-10, 7e-9, 3e-14, 7e-9]),
    ("ribbon home", [4.765871663214734e-11, 1.0335389670900417e-06, 1.9063484178815145e-10], [7e-13, 6e-7, 3e-14, 6e-7]),
    ("tube half home", [9.529268870726431, 9.42477796076938, 10.171828345031884], [4e-15, 4e-14, 2e-14, 4e-14]),
    ("ring half home", [38.96881247226266, 11.523481167147743, 30.095531209370314], [4e-15, 3e-13, 3e-14, 3e-13]),
    ("ring half, tube half home", [46.90977224537958, 29.608813203268074, 44.41321980490211], [4e-15, 5e-14, 8e-15, 5e-14]),
    ("ring seamed home", [70.01682602433614, 23.046962334295486, 60.19106241874063], [4e-15, 3e-13, 4e-14, 3e-13]),
    ("tube seamed home", [19.05853774145286, 18.849555921538755, 17.818168254988016], [4e-15, 6e-14, 2e-14, 5e-14]),
    ("both seamed home", [177.6528792196084, 118.4352528130723, 177.6528792196084], [4e-15, 6e-14, 2e-14, 5e-14]),
    ("inner half home", [-0.9214728702512218, 14.84955592153876, 0.35672439110491233], [4e-15, 2e-13, 2e-14, 2e-13]),
    ("throat home", [-2.3357643673566058e-07, 0.00026724050526327, -2.0869011829849383e-07], [2e-15, 2e-13, 2e-13, 2e-13]),
    ("notched, holed home", [0.020025777905077723, 2.7667385744770767, 0.013985444329983708], [7e-13, 5e-11, 4e-14, 7e-11]),
    ("no vertices home", [0.00034208044214602544, 0.36904020945962335, 0.0003421066045026026], [7e-13, 4e-11, 3e-14, 5e-11]),
    ("reversed home", [-0.0003420804421497042, 0.36904020945962335, -0.0003421066045075191], [7e-13, 3e-11, 3e-14, 3e-11]),
    ("rims 2e-10 out home", [0.0009089347526697037, 1.0335380607984932, 0.003635688404803663], [7e-13, 3e-11, 3e-14, 3e-11]),
    ("loop 1e-10 out home", [0.0009089347526747107, 1.0335380607984392, 0.003635688508166498], [7e-13, 3e-11, 3e-14, 3e-11]),
    ("apple home", [1.1230706308694955, 3.2314339589948844, 2.650709510927598], [2e-15, 2e-13, 3e-14, 1e-13]),
    ("lemon tip home", [0.0007793582145932031, 0.06267162323298336, 0.002997612966283843], [2e-15, 8e-14, 8e-14, 8e-14]),
    ("700/50 outer placed", [20.68423965706517, 0.9999988888944171, 0.0035554797340854047], [2e-12, 2e-8, 3e-14, 7e-11]),
    ("700/50 top placed", [403.1989933097112, 0.9999999999999405, 0.003333267234226315], [2e-12, 2e-8, 4e-14, 6e-11]),
    ("700/50 inner placed", [-20.682630535537726, 1.000001282044839, 0.003076864527926695], [2e-12, 2e-8, 3e-14, 6e-11]),
    ("700/50 slant placed", [275.56708063830877, 0.9999991366445755, 0.0035059318764058367], [2e-12, 2e-8, 3e-14, 1e-10]),
    ("10000/1000 outer placed", [20.683764522540063, 0.9999999962128, 0.0001818181712628535], [2e-11, 2e-7, 3e-14, 1e-9]),
    ("10000/1000 top placed", [403.2048558204748, 1.000000000000785, 0.00016666665877702408], [2e-11, 2e-7, 4e-14, 8e-10]),
    ("10000/1000 inner placed", [-20.68368219972883, 1.0000000046295916, 0.0001481481417608678], [2e-11, 2e-7, 3e-14, 9e-10]),
    ("10000/1000 slant placed", [275.5714960788431, 0.9999999970404896, 0.00017850832671548715], [2e-11, 2e-7, 4e-14, 2e-9]),
    ("200000/50 outer placed", [20.684208737346612, 0.9999999958434693, 0.0033340997440507525], [2e-10, 4e-6, 3e-14, 2e-8]),
    ("200000/50 top placed", [403.1989442327703, 0.9999999999903081, 0.0033332666700615823], [2e-10, 3e-6, 4e-14, 2e-8]),
    ("200000/50 inner placed", [-20.682542239430013, 1.0000000041646766, 0.003332433165200972], [2e-10, 3e-6, 3e-14, 2e-8]),
    ("200000/50 slant placed", [275.5677034144002, 0.9999999967982847, 0.003333903882968801], [2e-10, 4e-6, 3e-14, 3e-8]),
    ("ribbon placed", [0.00028481391156841014, 1.0335389252931327e-06, 1.9063483412673175e-10], [2e-11, 6e-3, 3e-14, 3e-5]),
    ("tube half placed", [2260.9643129558904, 9.42477796076938, 10.171828345031857], [6e-13, 3e-11, 1e-14, 8e-12]),
    ("ring half placed", [1038.1539305149538, 11.523481167147901, 30.095531209371057], [6e-13, 8e-11, 4e-14, 2e-11]),
    ("ring half, tube half placed", [6293.46701843633, 29.608813203268078, 44.41321980490211], [6e-13, 3e-11, 8e-15, 5e-12]),
    ("ring seamed placed", [6363.183918426737, 23.046962334295802, 60.19106241874201], [6e-13, 3e-11, 4e-14, 4e-13]),
    ("tube seamed placed", [-316.5293434645283, 18.84955592153876, 17.818168254988], [6e-13, 2e-11, 2e-14, 2e-12]),
    ("both seamed placed", [177.65287921960396, 118.4352528130723, 177.65287921960842], [6e-13, 4e-12, 2e-14, 6e-14]),
    ("inner half placed", [2265.004623367084, 14.84955592153876, 0.35672439110498444], [6e-13, 4e-11, 2e-14, 9e-12]),
    ("throat placed", [0.074007762594334, 0.0002672405052632822, -2.086901183034161e-07], [6e-13, 4e-9, 2e-12, 9e-12]),
    ("notched, holed placed", [772.2232207702514, 2.766738574477032, 0.013985444329911315], [2e-12, 3e-8, 4e-14, 3e-10]),
    ("no vertices placed", [102.17762983235023, 0.3690402094595993, 0.0003421066044983168], [2e-12, 2e-8, 3e-14, 2e-10]),
    ("reversed placed", [-102.1776298323647, 0.3690402094595993, -0.00034210660449675653], [2e-12, 3e-8, 3e-14, 2e-10]),
    ("rims 2e-10 out placed", [284.80931499336697, 1.0335380607985227, 0.003635688404767139], [2e-12, 2e-8, 3e-14, 1e-10]),
    ("loop 1e-10 out placed", [284.8093149927529, 1.0335380607984694, 0.003635688508167973], [2e-12, 2e-8, 3e-14, 1e-10]),
    ("apple placed", [132.82348455848407, 3.231433958994877, 2.650709510927592], [6e-13, 3e-11, 6e-14, 6e-12]),
    ("lemon tip placed", [11.450443491299604, 0.06267162323298804, 0.0029976129662838817], [6e-13, 2e-10, 2e-13, 1e-11]),
    ("upper strip home", [0.0004411969581725483, 0.04737178988112108, 0.0016484047636868278], [2e-15, 5e-14, 6e-14, 5e-14]),
    ("lower strip home", [0.0004411969581725483, 0.04737178988112108, 0.001648404763686828], [2e-15, 4e-14, 6e-14, 3e-14]),
    ("upper strip placed", [9.231186490694679, 0.04737178988112333, 0.001648404763686778], [6e-13, 2e-10, 2e-13, 2e-11]),
    ("lower strip placed", [-19.37110415625294, 0.04737178988112333, 0.0016484047636887117], [6e-13, 1e-10, 2e-13, 9e-12]),
    ("upper strip 12 km off", [184.61534707168832, 0.04737178988112333, 0.001648404763687215], [2e-11, 3e-9, 2e-13, 2e-10]),
    ("lower strip 12 km off", [-387.43046586726405, 0.04737178988112333, 0.001648404763702476], [2e-11, 2e-9, 2e-13, 2e-10]),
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
/// record's own rounding, and the area to four ulps, a
/// ribbon's as a patch's.
#[test]
fn a_torus_face_reads_its_shape_term_and_area_as_stored() {
    let records = records();
    assert_eq!(records.len(), READ.len(), "a reference per record");
    for ((name, surface, loops), (of, [_, area, shape], [miss, ..])) in records.iter().zip(READ) {
        assert_eq!(name, of, "the references stand in the records' order");
        let (f, got) = read(name, surface, loops);
        assert!(
            (got - shape).abs() <= miss * area,
            "{name}: shape {got:e} against {shape:e}"
        );
        assert!(
            (f.area - area).abs() <= 4.0 * f64::EPSILON * area,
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
    for ((name, surface, loops), (_, [flux, area, shape], [_, widths @ ..])) in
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
/// interval values, which the oracle meets with its 60-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_torus_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_torus_oracle() {
    let v = |x: f64, y: f64, z: f64| format!("[{x:?},{y:?},{z:?}]");
    for (name, surface, loops) in records() {
        let (frame, (major, minor)) = match &surface {
            Surface::Torus { frame, ring } => (frame, (ring.major_radius(), ring.minor_radius())),
            Surface::Spindle { frame, sheet } => (frame, sheet.radii()),
            _ => unreachable!("a torus or a spindle sheet"),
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
        let (f, shape) = read(&name, &surface, &loops);
        let (i, ishape) = interval_read(&name, &surface, &loops);
        let anchor = loops_anchor(&loops).unwrap();
        let (o, k) = (frame.origin(), frame.axis());
        let (l, d) = (anchor.lever, anchor.offset);
        println!(
            "TORDUMP {{\"name\":{name:?},\"c\":{},\"k\":{},\"R\":{:?},\"r\":{:?},\"loops\":[{}],\"lever\":{},\"offset\":{},\"flux\":{:?},\"area\":{:?},\"shape\":{shape:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}],\"ishape\":[{:?},{:?}]}}",
            v(o.x, o.y, o.z),
            v(k.x, k.y, k.z),
            major,
            minor,
            loops.iter().map(edges).collect::<Vec<_>>().join(","),
            v(l.x, l.y, l.z),
            v(d.x, d.y, d.z),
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
