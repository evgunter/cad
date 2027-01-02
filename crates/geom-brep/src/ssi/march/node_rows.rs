//! What a march does at a node's box, on both lanes: a saddle cut level with
//! its middle, in two lines that cross at the node, or a little above it, in
//! two branches that pass one another there.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::SQRT_2;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point3, Vec3};

use super::{
    BallExit, Exit, LocalSystem, MarchContext, MarchTol, NodeCube, NodeExit, NormalPair, RectEnd,
    RectExit, SpaceEnd, StepperMode, Trace, TransversalityData, UvRect, march,
};
use crate::ssi::system::ImplicitChartR2;

const ORIGIN: Point3<f64> = Point3 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
};

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

/// Turns by a tenth of a radian about an axis that keeps none of the world's.
fn turns() -> impl Iterator<Item = Affine3<f64>> {
    let about = Vec3::new(1.0, 2.0, 3.0).normalize();
    (0..24).map(move |k| Affine3::rotation_about_axis(ORIGIN, about, 0.1 * f64::from(k)))
}

/// `z = x² − y²` over `[−0.1, 0.1]²` cut by the plane `above` its middle,
/// both turned: the wall's chart is its square, the node at its middle.
fn in_the_chart<R>(
    turn: &Affine3<f64>,
    above: f64,
    read: impl FnOnce(&ImplicitChartR2<'_>, MarchContext<2>) -> R,
) -> R {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let (at, square) = ([-0.1, 0.0, 0.1], [0.01, -0.01, 0.01]);
    let net = (0..9).map(|n| {
        let (i, j) = (n / 3, n % 3);
        turn.transform_point(Point3::new(at[i], at[j], square[i] - square[j]))
    });
    let wall = NurbsSurface::new(k(), k(), net.collect(), vec![1.0; 9]).unwrap();
    let level = Surface::Plane {
        frame: geom::Frame::new(
            turn.transform_point(Point3::new(0.0, 0.0, above)),
            turn.linear * Vec3::unit_z(),
            turn.linear * Vec3::unit_x(),
        ),
    };
    let ctx = MarchContext {
        domain: [[0.0, 1.0]; 2],
        extent: 0.2,
        tol: MarchTol::of(band()),
        max_steps: 4096,
        spent: Default::default(),
    };
    read(&ImplicitChartR2::new(&level, &wall), ctx)
}

fn box_about_the_middle(half: f64) -> UvRect {
    let side = (0.5 - half, 0.5 + half);
    UvRect { u: side, v: side }
}

/// The saddle about `middle` and the plane `above` that, in space: `turn` is
/// where its `x`, `y` and the plane's normal stand. Its equation is written out
/// in powers of the point, as a surface's implicit form is, so that beside the
/// node it is read to the rounding of its terms and not of its value.
struct Saddle {
    turn: Affine3<f64>,
    middle: Vec3<f64>,
    above: f64,
}

impl Saddle {
    /// `v` read along the turned `x`, `y` and `z`.
    fn read(&self, v: &[f64; 3]) -> [f64; 3] {
        let v = Vec3::from_array(*v);
        [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|e| (self.turn.linear * e).dot(v))
    }

    /// The gradient of the cut's equation at `x`.
    fn gradient(&self, x: &[f64; 3]) -> Vec3<f64> {
        let ([p, q, _], [a, b, _]) = (self.read(x), self.read(&self.middle.to_array()));
        self.turn.linear * Vec3::new(2.0 * (p - a), -2.0 * (q - b), 0.0)
    }

    fn normal(&self) -> Vec3<f64> {
        self.turn.linear * Vec3::unit_z()
    }
}

impl LocalSystem<2, 3> for Saddle {
    fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
        let ([p, q, r], [a, b, c]) = (self.read(x), self.read(&self.middle.to_array()));
        let squares = p * p - q * q;
        let ends = a * a - b * b - self.above;
        [squares - 2.0 * (p * a - q * b) + ends, r - c]
    }

    fn jacobian(&self, x: &[f64; 3]) -> [[f64; 3]; 2] {
        [self.gradient(x), self.normal()].map(|g| g.to_array())
    }

    fn rhs2(&self, _x: &[f64; 3], d1: &[f64; 3]) -> [f64; 2] {
        let [p, q, _] = self.read(d1);
        [-2.0 * (p * p - q * q), 0.0]
    }

    fn rhs3(&self, _x: &[f64; 3], d1: &[f64; 3], d2: &[f64; 3]) -> [f64; 2] {
        let ([p, q, _], [a, b, _]) = (self.read(d1), self.read(d2));
        [-6.0 * (p * a - q * b), 0.0]
    }

    fn point(&self, x: &[f64; 3]) -> Point3<f64> {
        Point3::from_array(*x)
    }

    fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
        [1.0; 3]
    }

    fn tangent_speed(&self, _x: &[f64; 3], d: &[f64; 3]) -> f64 {
        Vec3::from_array(*d).norm()
    }

    fn carrier_jet(
        &self,
        _x: &[f64; 3],
        d1: &[f64; 3],
        d2: &[f64; 3],
        d3: &[f64; 3],
    ) -> [Vec3<f64>; 3] {
        [*d1, *d2, *d3].map(Vec3::from_array)
    }
}

impl TransversalityData<3> for Saddle {
    fn normals(&self, x: &[f64; 3]) -> NormalPair {
        (self.gradient(x) - self.normal(), self.normal())
    }

    fn max_curvature(&self, _x: &[f64; 3]) -> f64 {
        2.0
    }
}

/// A metre each way from `middle`.
fn in_space(middle: Vec3<f64>) -> MarchContext<3> {
    MarchContext {
        domain: middle.to_array().map(|m| [m - 1.0, m + 1.0]),
        extent: 1.0,
        tol: MarchTol::of(band()),
        max_steps: 4096,
        spent: Default::default(),
    }
}

/// The ball that holds a metre each way from `middle`.
fn within(middle: Vec3<f64>) -> BallExit {
    BallExit(crate::ExtentBall::fixture(ORIGIN + middle, 3.0_f64.sqrt()).into())
}

/// The march from `seed` that `wanted` picks of the two ways: the other
/// leaves the domain at once, or runs away from the node.
fn marched<const M: usize, const N: usize, S, E>(
    (sys, exit): (&S, &E),
    seed: [f64; N],
    ctx: MarchContext<N>,
    wanted: impl Fn(&Trace<N, E::End>) -> bool,
) -> Option<Trace<N, E::End>>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
    E: Exit<M, N, S>,
{
    [1.0, -1.0]
        .into_iter()
        .filter_map(|way| march(sys, exit, seed, ctx, StepperMode::Realized, way, band()).ok())
        .find(wanted)
}

/// **A step onto a node ends the march there**, however the pair is turned,
/// in the chart: from a corner of the wall the first step's end is predicted
/// on the two lines' crossing itself, where the gradient vanishes. Every state
/// stands on the line that the march set out on.
///
/// Red against: the box asked for of the settled end alone. The settle moves
/// it off the node by centimetres, and on some turns along the other line.
#[test]
fn a_step_onto_a_node_ends_there_in_the_chart() {
    let nodes = [box_about_the_middle(1e-3)];
    for (k, turn) in turns().enumerate() {
        for corner in [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]] {
            let trace = in_the_chart(&turn, 0.0, |sys, ctx| {
                marched((sys, &RectExit::chart_with(&nodes)), corner, ctx, |t| {
                    t.states.len() > 1 || matches!(t.end, RectEnd::Node { .. })
                })
            });
            let at = format!("turn {k}, from {corner:?}");
            let trace = trace.unwrap_or_else(|| panic!("{at}: a march"));
            let RectEnd::Node { outside, .. } = trace.end else {
                panic!("{at}: it ends at {:?} after {:?}", trace.end, trace.states);
            };
            for x in trace.states.iter().chain([&outside]) {
                let [a, b] = [0, 1].map(|k| (x[k] - corner[k]) * (1.0 - 2.0 * corner[k]));
                assert!((a - b).abs() < 1e-6, "{at}: {x:?} is on its line");
            }
        }
    }
}

/// [`a_step_onto_a_node_ends_there_in_the_chart`], in space: each march
/// starts the length of one of its steps from the node.
#[test]
fn a_step_onto_a_node_ends_there_in_space() {
    let middle = Vec3::new(0.3, -0.2, 0.25);
    let nodes = [NodeCube {
        point: ORIGIN + middle,
        half: 1e-3,
        guard: 1e-3,
        listed: true,
    }];
    let exit = NodeExit {
        inner: &within(middle),
        nodes: &nodes,
        apexes: super::Apexes::NONE,
    };
    // A quarter of the domain's diagonal, which is what a straight branch is
    // stepped by.
    let step = 0.25 * 12.0_f64.sqrt();
    for (k, turn) in turns().enumerate() {
        let sys = Saddle {
            turn,
            middle,
            above: 0.0,
        };
        for (p, q) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let along = turn.linear * Vec3::new(p / SQRT_2, q / SQRT_2, 0.0);
            let seed = (middle + along * step).to_array();
            let at = format!("turn {k}, from {seed:?}");
            let trace = marched((&sys, &exit), seed, in_space(middle), |t| {
                t.end == SpaceEnd::Node(0)
            });
            let trace = trace.unwrap_or_else(|| panic!("{at}: a march to the node"));
            for x in &trace.states {
                let off = (Vec3::from_array(*x) - middle).cross(along).norm();
                assert!(off < 1e-6, "{at}: {:?} stand on its line", trace.states);
            }
        }
    }
}

/// **A chord through two nodes' cubes enters the one it comes to first**, in
/// whichever order the section names them.
#[test]
fn a_chord_through_two_cubes_enters_the_first_along_it() {
    let cube = |x: f64| NodeCube {
        point: ORIGIN + Vec3::new(x, 0.0, 0.0),
        half: 0.1,
        guard: 0.1,
        listed: true,
    };
    for (nodes, first) in [([cube(0.3), cube(0.7)], 0), ([cube(0.7), cube(0.3)], 1)] {
        let exit = NodeExit {
            inner: &within(Vec3::new(0.0, 0.0, 0.0)),
            nodes: &nodes,
            apexes: super::Apexes::NONE,
        };
        let (k, at) = exit.entry(&[0.0; 3], &[1.0, 0.0, 0.0]).unwrap();
        assert_eq!(k, first);
        assert!((at[0] - 0.2).abs() < 1e-12, "{at:?}");
    }
}

/// The nearest a branch comes to the middle of the saddle, in metres, on the
/// rows where it passes the node's box.
const NEAREST: f64 = 0.01;

/// The box's half width, as a share of [`NEAREST`], and whether the branch
/// enters it: on either side of the rim, and with the branch some boxes off.
const BOXES: [(f64, bool); 4] = [(1.01, true), (0.99, false), (0.25, false), (0.1, false)];

/// **A branch that passes beside a node's box marches on**, and one that
/// enters it ends there, in the chart: the plane stands a little above the
/// saddle's middle, so its two branches pass one another at two centimetres.
#[test]
fn a_branch_beside_a_nodes_box_passes_it_in_the_chart() {
    // The chart is five to the metre, and the branch starts on the side where
    // `x` is a tenth.
    let seed = [1.0, 0.5 - 5.0 * (0.01 - NEAREST * NEAREST).sqrt()];
    for (share, enters) in BOXES {
        let nodes = [box_about_the_middle(5.0 * share * NEAREST)];
        for (k, turn) in turns().enumerate().step_by(12) {
            let end = in_the_chart(&turn, NEAREST * NEAREST, |sys, ctx| {
                let exit = RectExit::chart_with(&nodes);
                marched((sys, &exit), seed, ctx, |t| t.states.len() > 1).map(|t| t.end)
            });
            let at = format!("a box of {share}, turn {k}: {end:?}");
            match end {
                Some(RectEnd::Node { .. }) => assert!(enters, "{at}"),
                Some(RectEnd::Left { outside, .. }) => {
                    assert!(!enters && outside[1] > 0.9, "{at}");
                }
                _ => panic!("{at}"),
            }
        }
    }
}

/// [`a_branch_beside_a_nodes_box_passes_it_in_the_chart`], in space.
#[test]
fn a_branch_beside_a_nodes_box_passes_it_in_space() {
    let turn = Affine3::rotation_about_axis(ORIGIN, Vec3::unit_z(), 0.0);
    let sys = Saddle {
        turn,
        middle: Vec3::new(0.0, 0.0, 0.0),
        above: NEAREST * NEAREST,
    };
    let seed = [(NEAREST * NEAREST + 0.25).sqrt(), -0.5, 0.0];
    for (share, enters) in BOXES {
        let half = share * NEAREST;
        let nodes = [NodeCube {
            point: ORIGIN,
            half,
            guard: half,
            listed: true,
        }];
        let exit = NodeExit {
            inner: &within(sys.middle),
            nodes: &nodes,
            apexes: super::Apexes::NONE,
        };
        // The way that nears the node runs up `y`.
        let trace = marched((&sys, &exit), seed, in_space(sys.middle), |t| {
            t.states.last().is_some_and(|x| x[1] > -0.4)
        });
        let trace = trace.unwrap_or_else(|| panic!("a cube of {share}: a march"));
        let at = format!("a cube of {share}: {:?}", trace.end);
        match trace.end {
            SpaceEnd::Node(0) => assert!(enters, "{at}"),
            SpaceEnd::Cut(()) => assert!(!enters && trace.states.last().unwrap()[1] > 0.9, "{at}"),
            _ => panic!("{at}"),
        }
    }
}
