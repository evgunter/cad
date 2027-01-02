//! **A torus face is its torus inside the feet of its boundary, and the
//! strip that joins the two** (`[geom-brep.face-anchored.strip]`). A face
//! whose stored edges stand off its record reads one real: the flux and the
//! vector area of the torus out to each boundary point's foot (the tube's
//! nearest point) with the strip between them, and the area of the torus
//! alone.
//!
//! The records are a patch, one over the throat and half the ring, one that
//! a seam closes, a patch with a hole, a metre of a ring 700 m in radius, and
//! faces of an apple and of a lemon, one of them up to the lemon's apex. Every
//! rim is off the axis, tipped, and at a radius and a height of its own;
//! every meridian's centre is off the core circle, its plane leans and its
//! radius is its own; and every vertex stands off its edges, each by up to
//! `3e-8`. Each stands at home and turned 1.3 rad about `(1, 2, 3)` and moved
//! 600 m. The references are 50-digit quadratures of the definition over the
//! stored records (`scripts/oracles/torus_face_mpmath.py`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use crate::shared::torus_dump;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LiftedEnd, LoopEdge, curved_face_about, state_vertex_points,
};
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

/// The band the faces are read in, pinned to how far their records stand
/// off rather than to the run's ε.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-6).unwrap()
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// Where a torus stands.
#[derive(Clone, Copy)]
enum Pose {
    /// Its axis `z`, its centre the origin.
    Home,
    /// Turned 1.3 rad about `(1, 2, 3)` and moved 600 m.
    Away,
    /// Turned by so many quarters about `z`, exactly.
    Quarters(u8),
}

impl Pose {
    fn dir(self, v: Vec3<f64>) -> Vec3<f64> {
        match self {
            Self::Home => v,
            Self::Away => {
                let n = v3(1.0, 2.0, 3.0);
                turn(v, n / n.norm(), 1.3)
            }
            Self::Quarters(k) => (0..k).fold(v, |v, _| v3(-v.y, v.x, v.z)),
        }
    }

    fn at(self, x: f64, y: f64, z: f64) -> Point3<f64> {
        let far = if matches!(self, Self::Away) {
            600.0
        } else {
            0.0
        };
        p3(far, 0.0, 0.0) + self.dir(v3(x, y, z))
    }
}

/// How far an edge stands off its torus, in units of [`UNIT`].
type Off = [f64; 7];

const UNIT: f64 = 1e-8;

/// A carrier, and the parameters its edge runs between.
type Bare = (Curve3<f64>, f64, f64);

/// A torus, or a spindle sheet, in its pose.
#[derive(Clone, Copy)]
struct Ring {
    major: f64,
    minor: f64,
    pose: Pose,
}

impl Ring {
    fn surface(self) -> Surface<f64> {
        let frame = geom::Frame::new(
            self.pose.at(0.0, 0.0, 0.0),
            self.pose.dir(v3(0.0, 0.0, 1.0)),
            self.pose.dir(v3(1.0, 0.0, 0.0)),
        );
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

    /// The circle about `n`, which need not be unit, through the directions
    /// near `x`.
    fn circle(self, c: Vec3<f64>, n: Vec3<f64>, x: Vec3<f64>, radius: f64) -> Curve3<f64> {
        let n = n / n.norm();
        let x = x - n * x.dot(n);
        Curve3::circle(
            self.pose.at(c.x, c.y, c.z),
            self.pose.dir(n),
            geom_core::Size::fixture(radius),
            self.pose.dir(x / x.norm()),
        )
    }

    /// The rim near the tube angle `v` from the azimuth `u0` to `u1`: `off`
    /// is its centre's miss, its axis' tip over its radius along `x` and `y`,
    /// its radius' excess, and its ends' own.
    fn rim(self, v: f64, (u0, u1): (f64, f64), off: Off) -> Bare {
        let [dx, dy, dz, tx, ty, dr, du] = off.map(|x| x * UNIT);
        let r = self.major + self.minor * v.cos();
        let carrier = self.circle(
            v3(dx, dy, self.minor * v.sin() + dz),
            v3(tx / r, ty / r, 1.0),
            v3(1.0, 0.0, 0.0),
            r + dr,
        );
        (carrier, u0 + du / r, u1 - du / r)
    }

    /// The meridian near the azimuth `u` from the tube angle `v0` to `v1`:
    /// `off` is its centre's miss, its axis' lean over its radius about the
    /// axis and about its way out, its radius' excess, and its ends' own.
    fn meridian(self, u: f64, (v0, v1): (f64, f64), off: Off) -> Bare {
        let [dx, dy, dz, lz, lx, dr, dv] = off.map(|x| x * UNIT);
        let (s, c) = u.sin_cos();
        let e = v3(c, s, 0.0);
        let carrier = self.circle(
            e * self.major + v3(dx, dy, dz),
            v3(s, -c, 0.0) + (v3(0.0, 0.0, lz) + e * lx) / self.minor,
            e,
            self.minor + dr,
        );
        (carrier, v0 + dv / self.minor, v1 - dv / self.minor)
    }

    /// The patch `u0..u1` by `v0..v1`, its boundary counterclockwise from
    /// outside.
    fn patch(self, (u0, u1): (f64, f64), (v0, v1): (f64, f64)) -> Vec<Bare> {
        vec![
            self.rim(v0, (u0, u1), [2.0, -1.0, 1.0, 2.0, -3.0, 2.0, 1.0]),
            self.meridian(u1, (v0, v1), [1.0, -2.0, 1.0, -2.0, 1.5, -1.0, 2.0]),
            self.rim(v1, (u1, u0), [-1.0, 2.0, -2.0, -1.0, -2.0, -3.0, -1.5]),
            self.meridian(u0, (v1, v0), [2.0, 1.0, -1.0, 1.0, 2.5, 2.0, -1.0]),
        ]
    }

    /// A point about a metre off the torus at the azimuth `0.4`, where
    /// every record has boundary.
    fn about(self) -> Point3<f64> {
        let (v, u) = (0.7f64, 0.4f64);
        let out = self.major + self.minor * v.cos();
        let z = self.minor * v.sin();
        self.pose
            .at(out * u.cos() + 0.5, out * u.sin() - 0.7, z + 0.4)
    }

    fn face(self, name: &str, loops: Vec<Vec<LoopEdge<f64>>>, width: f64) -> Face {
        let place = match self.pose {
            Pose::Home => "home",
            Pose::Away => "turned, 600 m out",
            Pose::Quarters(_) => "turned by quarters",
        };
        Face {
            name: format!("{name}, {place}"),
            surface: self.surface(),
            loops,
            about: self.about(),
            width,
        }
    }
}

/// A loop through `edges`, each of its vertices, by `tags`, off the end of the
/// first edge that reaches it by `off` along each of `x`, `y` and `z`.
fn closed(edges: Vec<Bare>, tags: &[u32], off: f64) -> Vec<LoopEdge<f64>> {
    let n = edges.len();
    let miss = off * UNIT;
    let vertices = *tags.iter().max().unwrap() + 1;
    let points = (0..vertices)
        .map(|tag| {
            let i = (0..n).find(|i| tags[(i + 1) % n] == tag).unwrap();
            let (carrier, _, end) = &edges[i];
            carrier.eval(*end) + v3(miss, -miss, miss)
        })
        .collect();
    let edges = edges
        .into_iter()
        .enumerate()
        .map(|(i, (c, from, to))| edge(c, from, to, tags[i], tags[(i + 1) % n]))
        .collect();
    state_vertex_points(edges, points).unwrap()
}

struct Face {
    name: String,
    surface: Surface<f64>,
    loops: Vec<Vec<LoopEdge<f64>>>,
    /// The point its flux is read about.
    about: Point3<f64>,
    /// How wide its interval reading may be, over its area: about twice the
    /// wider of its flux and its area as measured.
    width: f64,
}

impl Face {
    fn read(&self) -> FaceContribution<f64> {
        read_about(&self.surface, &self.loops, self.about)
    }

    fn interval(&self) -> FaceContribution<Interval> {
        let loops: Vec<Vec<LoopEdge<Interval>>> = self
            .loops
            .iter()
            .map(|l| l.iter().map(|e| e.read_brackets()).collect())
            .collect();
        interval_about(&self.surface, &loops, self.about)
    }
}

fn read_about(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
    about: Point3<f64>,
) -> FaceContribution<f64> {
    let loops: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    curved_face_about(surface, &loops, &[], FaceSense::ALONG, band(), about)
        .unwrap()
        .unwrap()
}

fn interval_about(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<Interval>>],
    about: Point3<f64>,
) -> FaceContribution<Interval> {
    let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
    curved_face_about(
        &surface.read_brackets(),
        &loops,
        &[],
        FaceSense::ALONG,
        band(),
        about.map(Interval::from_f64),
    )
    .unwrap()
    .unwrap()
}

const SQUARE: [u32; 4] = [0, 1, 2, 3];

fn faces() -> Vec<Face> {
    let mut out = Vec::new();
    for (pose, far) in [(Pose::Home, 0), (Pose::Away, 1)] {
        let ring = |major, minor| Ring { major, minor, pose };
        let round = ring(3.0, 1.0);
        out.push(round.face(
            "patch",
            vec![closed(round.patch((0.2, 1.2), (0.3, 1.3)), &SQUARE, 2.0)],
            [6e-11, 7e-11][far],
        ));
        out.push(round.face(
            "throat, half round",
            vec![closed(
                round.patch((0.2, 0.2 + PI), (FRAC_PI_2, 1.5 * PI)),
                &SQUARE,
                -1.0,
            )],
            [4e-11, 5e-11][far],
        ));
        out.push(round.face(
            "seamed",
            vec![closed(
                round.patch((0.2, 0.2 + TAU), (0.3, 1.3)),
                &[0, 0, 1, 1],
                1.5,
            )],
            [3e-10, 3e-10][far],
        ));
        // The hole's own patch, walked the other way round.
        let mut hole = round.patch((0.5, 0.9), (0.6, 1.0));
        hole.reverse();
        let hole = hole.into_iter().map(|(c, a, b)| (c, b, a)).collect();
        out.push(round.face(
            "holed",
            vec![
                closed(round.patch((0.2, 1.2), (0.3, 1.3)), &SQUARE, 1.0),
                closed(hole, &SQUARE, -2.0),
            ],
            [8e-11, 1e-10][far],
        ));
        let wide = ring(700.0, 50.0);
        out.push(wide.face(
            "a metre at 700 m",
            vec![closed(
                wide.patch((0.4 - 7e-4, 0.4 + 7e-4), (0.69, 0.71)),
                &SQUARE,
                1.0,
            )],
            [1e-9, 2e-9][far],
        ));
        let apple = ring(0.5, 1.0);
        out.push(apple.face(
            "apple",
            vec![closed(apple.patch((0.2, 1.5), (-0.4, 1.9)), &SQUARE, -1.5)],
            [1e-10, 9e-11][far],
        ));
        let lemon = ring(-0.5, 1.0);
        out.push(lemon.face(
            "lemon",
            vec![closed(lemon.patch((0.2, 1.5), (-0.6, 0.7)), &SQUARE, 1.0)],
            [8e-11, 9e-11][far],
        ));
        // Up to the apex: a rim, and two meridians that meet on the axis.
        let apex = 0.5f64.acos();
        let tip = vec![
            lemon.rim(0.5, (0.2, 1.5), [2.0, -1.0, 1.0, 2.0, -3.0, 2.0, 1.0]),
            lemon.meridian(1.5, (0.5, apex), [1.0, -2.0, 1.0, -2.0, 1.5, -1.0, 2.0]),
            lemon.meridian(0.2, (apex, 0.5), [2.0, 1.0, -1.0, 1.0, 2.5, 2.0, -1.0]),
        ];
        let mut tip = closed(tip, &[0, 1, 2], 1.0);
        tip[1] = tip[1].clone().lifted_at(LiftedEnd {
            exit: apex,
            tip: None,
        });
        out.push(lemon.face("lemon's tip", vec![tip], [4e-8, 4e-8][far]));
    }
    out
}

/// The 50-digit flux about each record's `about` and its area, in
/// [`faces`]' order.
const REFERENCES: [[f64; 2]; 16] = [
    [0.11980884400406386, 3.668037988333571],
    [-18.75013980269254, 23.32562791823839],
    [53.718811980711216, 23.046962672656957],
    [0.17441527581508556, 3.077306565819673],
    [-0.4139767526343044, 1.0335380490022341],
    [0.9757040552697619, 3.231433823506964],
    [0.3340245310984333, 0.7265181649202045],
    [-0.010504044422258954, 0.1469013897414096],
    [0.11980884400402265, 3.668037988333527],
    [-18.750139802691482, 23.32562791823844],
    [53.71881198070941, 23.046962672657013],
    [0.17441527581505217, 3.077306565819634],
    [-0.41397675263423617, 1.03353804900223],
    [0.9757040552698049, 3.2314338235070132],
    [0.3340245310984325, 0.7265181649202335],
    [-0.010504044422259086, 0.14690138974140374],
];

/// **Every record reads its strip**, at `f64` within what the second order
/// leaves and a rounding, and at the interval scalar enclosed. Read with no
/// strip the fluxes miss by about `1e-7` of the area.
#[test]
fn every_torus_face_reads_its_strip() {
    let faces = faces();
    assert_eq!(faces.len(), REFERENCES.len());
    for (face, [flux, area]) in faces.iter().zip(REFERENCES) {
        let (name, got) = (&face.name, face.read());
        for (what, got, want) in [("flux", got.flux, flux), ("area", got.area, area)] {
            assert!(
                (got - want).abs() <= 2e-12 * area,
                "{name}: the {what} reads {got:e} against {want:e}, off by {:e} of the area",
                (got - want).abs() / area
            );
        }
        let got = face.interval();
        for (what, got, want) in [("flux", got.flux, flux), ("area", got.area, area)] {
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                lo <= want && want <= hi && hi - lo <= face.width * area,
                "{name}: the {what} [{lo:e}, {hi:e}] must hold {want:e}, {:e} of the area wide",
                (hi - lo) / area
            );
        }
    }
}

/// **A cut edge reads as the whole one**: each edge of each face of
/// [`faces`] is cut at a point of its own span, on its carrier, and no
/// reading moves by more than the second order leaves.
#[test]
fn a_vertex_added_on_a_torus_faces_edge_moves_nothing() {
    for face in faces() {
        let whole = face.read();
        for (i, j) in
            (0..face.loops.len()).flat_map(|i| (0..face.loops[i].len()).map(move |j| (i, j)))
        {
            let mut loops = face.loops.clone();
            loops[i] = cut(&loops[i], j);
            let read = read_about(&face.surface, &loops, face.about);
            for (what, read, whole_read) in [
                ("flux", read.flux, whole.flux),
                ("area", read.area, whole.area),
            ] {
                assert!(
                    (read - whole_read).abs() <= 2e-12 * whole.area,
                    "{}: edge {j} of loop {i} cut moves the {what} from {whole_read:e} to {read:e}",
                    face.name
                );
            }
        }
    }
}

/// The loop with its edge `j` cut three tenths along, at a vertex on its
/// carrier.
fn cut(lp: &[LoopEdge<f64>], j: usize) -> Vec<LoopEdge<f64>> {
    let tag = lp.iter().map(|e| e.start.max(e.end)).max().unwrap() + 1;
    let mut points = vec![p3(0.0, 0.0, 0.0); tag as usize];
    for e in lp {
        points[e.start as usize] = e.vertex_points().unwrap().0;
    }
    let e = &lp[j];
    let (from, to) = if e.forward {
        (e.t0, e.t1)
    } else {
        (e.t1, e.t0)
    };
    let at = from + (to - from) * 0.3;
    points.push(e.carrier.eval(at));
    let mut edges = lp.to_vec();
    let last = edge(e.carrier.clone(), at, to, tag, e.end);
    edges[j] = match e.lifted {
        Some(lifted) => last.lifted_at(lifted),
        None => last,
    };
    edges.insert(j, edge(e.carrier.clone(), from, at, e.start, tag));
    state_vertex_points(edges, points).unwrap()
}

/// **The point a loop is read about moves nothing.** A metre patch of a
/// 700 m ring whose one rim stands `2e-10` outside it and the other as far
/// inside, turned by each quarter about the axis, which changes which of its
/// vertices comes first by its coordinates, and so the point that it is read
/// about. Read with no strip, the two rims' points part by `4e-10` of the
/// area, and their enclosures do not meet.
#[test]
fn a_torus_loop_reads_alike_from_every_vertex() {
    let read: Vec<(FaceContribution<f64>, FaceContribution<Interval>)> = (0..4)
        .map(|k| {
            let ring = |off| Ring {
                major: 700.0,
                minor: 50.0 + off,
                pose: Pose::Quarters(k),
            };
            let (u, v) = ((0.4 - 7e-4, 0.4 + 7e-4), (0.69, 0.71));
            let on = [0.0; 7];
            let edges = vec![
                ring(2e-10).rim(v.0, u, on),
                ring(0.0).meridian(u.1, v, on),
                ring(-2e-10).rim(v.1, (u.1, u.0), on),
                ring(0.0).meridian(u.0, (v.1, v.0), on),
            ];
            let face = ring(0.0).face("stepped", vec![closed(edges, &SQUARE, 0.0)], 0.0);
            (face.read(), face.interval())
        })
        .collect();
    let (first, _) = &read[0];
    for (k, (point, boxed)) in read.iter().enumerate() {
        assert!(
            (point.flux - first.flux).abs() <= 3e-12 * first.area,
            "{k} quarters on the flux reads {:e}, and {:e} at home",
            point.flux,
            first.flux
        );
        assert!(
            read.iter().all(|(_, other)| {
                boxed.flux.lo() <= other.flux.hi() && other.flux.lo() <= boxed.flux.hi()
            }),
            "{k} quarters on the enclosure [{:e}, {:e}] must meet every other's",
            boxed.flux.lo(),
            boxed.flux.hi()
        );
    }
}

/// **A box holds its members' readings.** A patch whose four vertices tie
/// along `x`, one rim `2e-9` outside the torus and the other as far inside.
/// A box that leaves each vertex's `x` open by `1e-13` leaves the order of
/// the vertices open with it, and is read about the first that the loop
/// states; a member with one vertex `1e-13` nearer is read about that one.
/// Read with no strip the two are `4e-9` of the area apart.
#[test]
fn a_box_of_torus_loops_holds_each_members_reading() {
    let ring = Ring {
        major: 3.0,
        minor: 1.0,
        pose: Pose::Home,
    };
    let (u, v) = (0.3, 0.4);
    // The torus' two parallels at `±v`, each raised: the one comes out and
    // the other goes in.
    let raise = 2e-9 / v.sin() / UNIT;
    let raised = [0.0, 0.0, raise, 0.0, 0.0, 0.0, 0.0];
    let on = [0.0; 7];
    let edges = vec![
        ring.rim(-v, (-u, u), raised),
        ring.meridian(u, (-v, v), on),
        ring.rim(v, (u, -u), raised),
        ring.meridian(-u, (v, -v), on),
    ];
    let loops = vec![closed(edges, &SQUARE, 0.0)];
    let surface = ring.surface();
    let about = p3(4.0, -0.7, 0.4);
    let stored: Vec<Point3<f64>> = loops[0]
        .iter()
        .map(|e| {
            let p = e.vertex_points().unwrap().0;
            p3(loops[0][0].vertex_points().unwrap().0.x, p.y, p.z)
        })
        .collect();
    let miss = 1e-13;
    let boxed = {
        let points = stored
            .iter()
            .map(|p| {
                Point3::new(
                    Interval::from_bounds(p.x - miss, p.x + miss),
                    Interval::from_f64(p.y),
                    Interval::from_f64(p.z),
                )
            })
            .collect();
        let edges = loops[0].iter().map(|e| e.read_brackets()).collect();
        let edges = state_vertex_points(edges, points).unwrap();
        interval_about(&surface, &[edges], about)
    };
    assert!(boxed.flux.hi() - boxed.flux.lo() <= 1e-10 * boxed.area.lo());
    for nearest in 0..4 {
        let mut points = stored.clone();
        points[nearest].x -= miss;
        let edges = state_vertex_points(loops[0].clone(), points).unwrap();
        let member = read_about(&surface, &[edges], about);
        for (what, member, (lo, hi)) in [
            ("flux", member.flux, (boxed.flux.lo(), boxed.flux.hi())),
            ("area", member.area, (boxed.area.lo(), boxed.area.hi())),
        ] {
            assert!(
                lo <= member && member <= hi,
                "read from vertex {nearest}, the {what} {member:e} is outside the box's \
                 [{lo:e}, {hi:e}]"
            );
        }
    }
}

/// **An edge slid along the tube's normal moves the flux by its strip's
/// part, and the area not at all.** The strip's part is `∮ h·(x − c)·(n ×
/// dx)`, summed here over the slid rim's, or the slid meridian's, own points.
#[test]
fn an_edge_slid_off_its_torus_moves_the_strips_term_alone() {
    let ring = |off| Ring {
        major: 3.0,
        minor: 1.0 + off,
        pose: Pose::Home,
    };
    let (u, v) = ((0.2, 1.2), (0.3, 1.3));
    let on = [0.0; 7];
    let about = p3(4.0, -0.7, 0.4);
    let slid = 1e-8;
    let bare = |which: usize| -> Vec<LoopEdge<f64>> {
        let by = |i| ring(if i == which { slid } else { 0.0 });
        let edges = vec![
            by(0).rim(v.0, u, on),
            by(1).meridian(u.1, v, on),
            by(2).rim(v.1, (u.1, u.0), on),
            by(3).meridian(u.0, (v.1, v.0), on),
        ];
        // Each vertex on the torus, off the slid edge's end.
        let corners = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
        let points = corners.map(|(u, v)| {
            let out = 3.0 + v.cos();
            p3(out * u.cos(), out * u.sin(), v.sin())
        });
        let edges = edges
            .into_iter()
            .zip(0..)
            .map(|((c, from, to), i)| edge(c, from, to, i, (i + 1) % 4))
            .collect();
        state_vertex_points(edges, points.to_vec()).unwrap()
    };
    let surface = ring(0.0).surface();
    let still = read_about(&surface, &[bare(4)], about);
    for which in 0..4 {
        let lp = bare(which);
        let e = &lp[which];
        let n = 4000;
        let (from, to) = if e.forward {
            (e.t0, e.t1)
        } else {
            (e.t1, e.t0)
        };
        let strip: f64 = (0..n)
            .map(|i| {
                let at = |i: f64| from + (to - from) * i / f64::from(n);
                let (a, b) = (
                    e.carrier.eval(at(f64::from(i))),
                    e.carrier.eval(at(f64::from(i) + 1.0)),
                );
                let x = e.carrier.eval(at(f64::from(i) + 0.5));
                let core = v3(x.x, x.y, 0.0);
                let out = x - p3(0.0, 0.0, 0.0) - core * (3.0 / core.norm());
                slid * (x - about).dot((out / out.norm()).cross(b - a))
            })
            .sum();
        let moved = read_about(&surface, &[lp], about);
        assert!(
            (moved.flux - still.flux - strip).abs() <= 1e-6 * strip.abs() + 2e-14,
            "edge {which} slid moves the flux by {:e}, and its strip's is {strip:e}",
            moved.flux - still.flux
        );
        assert!(
            (moved.area - still.area).abs() <= 1e-14,
            "edge {which} slid moves the area by {:e}",
            moved.area - still.area
        );
    }
}

/// **The records' stored values, for `scripts/oracles/torus_face_mpmath.py`**:
/// one `TORDUMP` JSON line per record, with the reading's `f64` and
/// interval values, which the oracle meets with its 50-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_torus_strip_oracle)' --no-capture"]
fn dump_for_the_torus_strip_oracle() {
    for face in faces() {
        let (f, i) = (face.read(), face.interval());
        println!(
            "TORDUMP {{{},\"flux\":{:?},\"area\":{:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            torus_dump::torus_record(&face.name, &face.surface, &face.loops, face.about),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}
