//! **A body that overlaps itself where the product of its faces' normals swings
//! round is not proved apart, however long the proof runs**
//! ([`super::run_sheets::keep_apart`]).
//!
//! One shell: a C whose two jaws rest on each other along a keel, the touch on
//! record. Each jaw's keel is a spline between two faces, and over it the
//! angle from the one jaw's upper wall to the other's, both of them splines,
//! is `θ(x)`: positive at both ends, zero at [`CROSS`], and negative between, where the walls
//! have passed each other. At each crossing both the walls pass through their
//! jaw's lower wall's plane too, so there the product of each jaw's two
//! normals turns round. The keel ripples by a part of ε, so that it turns
//! without being zero.
//!
//! Red, at 1e-9 and at 1e-6, where the turn of two sheets is read about the
//! product of one edge's two normals: both change sign at one place, and the
//! walls are proved apart after 9,077 to 11,935 pairs.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::construction::{Rechart, Redescription};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Tol};
use std::sync::Arc;

type P = Point3<f64>;

/// Where along the keel, of `0..1`, the walls pass each other.
const CROSS: [f64; 2] = [0.27, 0.36];
/// The other jaw's lean by the first's.
pub(super) const BETA: f64 = 0.25;
/// The gap below the keel by the lean.
const GAP: f64 = 0.02;

fn tol() -> Tol {
    Tol::witness()
}

/// The jaws' lean, the keel's length in ε, and how much of `2·w` is mixed into
/// the angle between the walls: none, and they overlap, or half, and they do
/// not.
#[derive(Clone, Copy, Debug)]
struct Jaws {
    w: f64,
    long: f64,
    lift: f64,
}

/// The four arguments of pole `i`'s blossom, of a quartic over `0..1`.
fn blossom_at(i: usize) -> [f64; 4] {
    core::array::from_fn(|j| if j < i { 1.0 } else { 0.0 })
}

fn ends(p: usize) -> KnotVector {
    KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap()
}

/// The keel's ripple at pole `i`: `ε·t(1 − t)(1 − 2t)`.
fn ripple(i: usize) -> f64 {
    let t = blossom_at(i);
    let f = |a: f64, b: f64, c: f64| (a + b + c) / 3.0 - (a * b + b * c + c * a) + 2.0 * a * b * c;
    tol().eps()
        * (f(t[0], t[1], t[2]) + f(t[0], t[1], t[3]) + f(t[0], t[2], t[3]) + f(t[1], t[2], t[3]))
        / 4.0
}

impl Jaws {
    fn length(&self) -> f64 {
        self.long * tol().eps()
    }

    /// `θ` at pole `i`: `(t − c₀)(t − c₁)(r₀ + (r₁ − r₀)t)`, `2w` at both ends.
    fn theta(&self, i: usize) -> f64 {
        let ([a, b], w) = (CROSS, self.w);
        let (r0, r1) = (2.0 * w / (a * b), 2.0 * w / ((1.0 - a) * (1.0 - b)));
        let d = r1 - r0;
        let c = [a * b * r0, a * b * d - (a + b) * r0, r0 - (a + b) * d, d];
        let at = blossom_at(i);
        let (mut two, mut three) = (0.0, 0.0);
        for i in 0..4 {
            for j in 0..i {
                two += at[i] * at[j];
                for k in 0..j {
                    three += at[i] * at[j] * at[k];
                }
            }
        }
        let one = at.iter().sum::<f64>();
        let v = c[0] + c[1] * one / 4.0 + c[2] * two / 6.0 + c[3] * three / 4.0;
        (1.0 - self.lift) * v + self.lift * 2.0 * w
    }

    /// The upper wall of the jaw on `side`.
    fn wall(&self, side: f64) -> Surface<f64> {
        let w = self.w;
        let mut net = Vec::new();
        for i in 0..5 {
            let theta = self.theta(i);
            let y = if side < 0.0 {
                [ripple(i), -theta / 2.0, -2.0 * w]
            } else {
                [0.0, BETA * theta / 2.0, 2.0 * BETA * w]
            };
            for (y, z) in y.into_iter().zip([0.0, 0.5, 1.0]) {
                net.push(P::new(self.length() * i as f64 / 4.0, y, z));
            }
        }
        let net = NurbsSurface::new(ends(4), ends(2), net, vec![1.0; 15]).unwrap();
        Surface::Nurbs(Arc::new(net))
    }

    /// What the proof of the run says within `most` pairs.
    fn proof(&self, most: usize) -> Result<(), WedgeRefusal> {
        let keel = (0..5)
            .map(|i| P::new(self.length() * i as f64 / 4.0, ripple(i), 0.0))
            .collect();
        Cee {
            w: self.w,
            length: self.length(),
            keel: Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(ends(4), keel, vec![1.0; 5]).unwrap(),
            )),
            walls: [-1.0, 1.0].map(|side| self.wall(side)),
            image: (0.0, 1.0),
        }
        .proof(most)
    }
}

/// **A C whose two jaws rest on each other along a keel**, the upper wall of
/// each on a chart of its own.
pub(super) struct Cee {
    /// The jaws' lean.
    pub(super) w: f64,
    /// The keel's length, along +x from the origin.
    pub(super) length: f64,
    /// Both keels' carrier, over `0..1`.
    pub(super) keel: Curve3<f64>,
    /// The upper walls of the jaws at `y ≤ 0` and `y ≥ 0`: each in the plane
    /// `x = 0` at its keel's start, `x = length` at its end, and `z = 1` along the
    /// top, where they are at `y = −2w` and `2·BETA·w`.
    pub(super) walls: [Surface<f64>; 2],
    /// The keel's image on each: the row `v = 0`, from here to here in `u`.
    pub(super) image: (f64, f64),
}

impl Cee {
    /// The body, and the touches of its two keels.
    fn body(&self) -> (Body<f64>, Vec<(crate::Cell, crate::Cell)>) {
        let w = self.w;
        let outline = [
            (0.0, 0.0),
            (GAP * w, -1.0),
            (1.0, -1.0),
            (1.0, 2.0),
            (-1.0, 2.0),
            (-1.0, -1.0),
            (0.0, -1.0),
            (0.0, 0.0),
            (-2.0 * w, 1.0),
            (2.0 * BETA * w, 1.0),
        ];
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &outline,
            (0.0, self.length),
            |y, z, x| P::new(x, y, z),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        let at = |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let on_axis = |body: &Body<f64>, v| at(body, v).y == 0.0 && at(body, v).z == 0.0;
        let tips: Vec<_> = body
            .vertices()
            .map(|(v, _)| v)
            .filter(|&v| on_axis(&body, v))
            .collect();
        let keels: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                on_axis(&body, a) && on_axis(&body, b)
            })
            .collect();
        let mut pairs = vec![(crate::Cell::Edge(keels[0]), crate::Cell::Edge(keels[1]))];
        for (i, &p) in tips.iter().enumerate() {
            for &q in &tips[i + 1..] {
                if at(&body, p).x == at(&body, q).x {
                    pairs.push((crate::Cell::Vertex(p), crate::Cell::Vertex(q)));
                }
            }
        }
        assert_eq!((keels.len(), pairs.len()), (2, 3));
        for keel in keels {
            self.recharted(&mut body, keel);
        }
        crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
        (body, pairs)
    }

    /// Puts the upper wall by `keel` on its spline, and the keel on its row.
    fn recharted(&self, body: &mut Body<f64>, keel: EdgeKey) {
        let at = |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let around = |body: &Body<f64>, f| {
            let outer = body.get_loop(body.get_face(f).unwrap().outer).unwrap();
            let crate::entity::LoopBoundary::Cycle { first } = outer.boundary else {
                panic!("a wall has a cycle")
            };
            body.loop_cycle(first).unwrap()
        };
        let surface = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
        let (from, to) = body.edge_vertices(keel).unwrap();
        assert!(at(body, from).x < at(body, to).x);
        let (f, g) = crate::readback::edge_sides(body, keel).unwrap().faces();
        let outward = crate::face_normal::face_outward_normal(body, f).unwrap();
        let side = if outward.vec().y < 0.0 { 1.0 } else { -1.0 };
        let is_up = around(body, f)
            .into_iter()
            .any(|he| at(body, body.get_half_edge(he).unwrap().start).z > 0.5);
        let (up, down) = if is_up { (f, g) } else { (g, f) };
        let spec = |description| EdgeCurveSpec {
            description,
            carrier: StatedCurve::new(self.keel.clone()),
            param_start: 0.0,
            param_end: 1.0,
        };
        let bottom = surface(body, down);
        let describing: Vec<_> = around(body, up)
            .into_iter()
            .map(|he| {
                let e = body.get_half_edge(he).unwrap().edge;
                let (f, g) = crate::readback::edge_sides(body, e).unwrap().faces();
                let other = surface(body, if f == up { g } else { f });
                let how = if e == keel {
                    Redescription::TakesCurve(spec(EdgeDescriptionSpec::chart(bottom)))
                } else {
                    Redescription::KeepsCurve(EdgeDescriptionSpec::chart(other))
                };
                (e, how)
            })
            .collect();
        let sense = if side < 0.0 {
            FaceSense::ALONG.reversed()
        } else {
            FaceSense::ALONG
        };
        let wall = self.walls[usize::from(side > 0.0)].clone();
        body.lifting_rechart_refusals_for_tests(|b| {
            let chart = Rechart::new(wall.clone(), up, sense);
            b.set_face_surfaces_describing(vec![chart], &describing, tol())
        })
        .unwrap();
        let row = [self.image.0, self.image.1].map(|u| Point2::new(u, 0.0));
        let image = NurbsCurve2::new(ends(1), row.to_vec(), vec![1.0; 2]).unwrap();
        let image = geom_brep::Pcurve::General(Arc::new(image));
        let spec = spec(EdgeDescriptionSpec::chart_image(surface(body, up), image));
        body.set_edge_curve(keel, spec, tol()).unwrap();
    }

    /// What the proof of the run says within `most` pairs.
    pub(super) fn proof(&self, most: usize) -> Result<(), WedgeRefusal> {
        let (body, touches) = self.body();
        let records = crate::test_support::records(&body, touches);
        let run = records.edge_edge().next().unwrap();
        let band = Band::linear(tol()).unwrap();
        // Both keels run along +x.
        let way = super::run_sheets::Run::Together;
        super::run_sheets::keep_apart_within(&body, run, way, band, most)
    }

    #[allow(warnings)]
    pub(super) fn proof_old(&self, most: usize) -> Result<(), WedgeRefusal> {
        let (body, touches) = self.body();
        let records = crate::test_support::records(&body, touches);
        let run = records.edge_edge().next().unwrap();
        let band = Band::linear(tol()).unwrap();
        // Both keels run along +x.
        let way = super::run_sheets_old::Run::Together;
        super::run_sheets_old::keep_apart_within(&body, run, way, band, most)
    }
}

/// Four times the pairs that the proof ended after about the product of the
/// normals, and sixteen times what tier 3′ spends.
pub(super) const MANY: usize = 65_536;

#[test]
fn walls_that_pass_each_other_where_their_keel_swings_are_not_proved_apart() {
    for (w, long) in [(0.01, 1e5), (0.02, 5e4), (0.03, 5e4)] {
        let jaws = Jaws { w, long, lift: 0.0 };
        let proof = jaws.proof(MANY);
        assert!(
            matches!(
                proof,
                Err(WedgeRefusal::Unread(
                    _,
                    TouchUnread::Curved(CurvedUnread::SheetsNotShownApart)
                ))
            ),
            "{jaws:?}: {proof:?}"
        );
    }
}

/// The same walls, kept from each other, are.
#[test]
fn walls_that_keep_apart_beside_them_are_proved_apart() {
    let jaws = Jaws {
        w: 0.01,
        long: 1e5,
        lift: 0.5,
    };
    let proof = jaws.proof(4096);
    assert!(proof.is_ok(), "{proof:?}");
}
