//! **A plane along a spline wall's image of an edge** ([`super`]): walls
//! that are graphs `z = f(x, y)` over the unit square, trimmed along
//! `y = ½ − bend·x²`, where `f` is written down, against the plane `z = 0`.
//! The wall keeps `y` above the edge.

use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Interval, Point3, Real as _, Sign, Vec3};

use super::super::margin_rows::{along, band, key};
use super::super::quadric::rows::{Height, net, poses, wall, with};
use super::super::{
    Along, Ball, Boundary, Cache, ChartCurve, Curved, Departs, End, FaceKey, Form, Implicit, Local,
    Map, Piece, Presentation, Presented, Psi, Rim, RunOn, Side, Surface, Zero, at, run_edge,
    unsigned_by_row,
};
use super::{departs, may_read};

/// The wall's slope across the edge.
const SLOPE: f64 = 0.5;

/// The wall `z = SLOPE·(y − ½ + bend·x²)`, zero along the edge.
fn sloped(bend: f64) -> Height {
    let zero = [[0.0; 4]; 4];
    let c = with(with(zero, (0, 1), SLOPE), (0, 0), -SLOPE / 2.0);
    with(c, (2, 0), SLOPE * bend)
}

fn quadratic() -> Knots<Interval> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Knots::from(knots).fixture_at(Interval::from_f64)
}

/// Where a tent stands: between the middles of two stretches of a whole
/// curve's sixteen (`0.469` and `0.531`), and inside one of them.
const TENT: [f64; 3] = [0.502, 0.512, 0.522];

/// What one row asks: the wall, its edge and the plane.
#[derive(Clone, Copy)]
struct Asked {
    wall: Height,
    bend: f64,
    /// A tent of this height on the wall, flat but over [`TENT`].
    wall_tent: f64,
    /// A tent of this height, along `y`, on the chart curve, straight but over
    /// [`TENT`].
    curve_tent: f64,
    /// The stored curve's `z` controls, and how far it is moved along `y`:
    /// `moved` all along it, and `leant` more at its end.
    z: [f64; 3],
    moved: f64,
    leant: f64,
    /// The plane `z = lift + tilt·x`.
    lift: f64,
    tilt: f64,
    /// The cell: `x` from 0, and `y` to.
    x: f64,
    y: f64,
}

impl Asked {
    fn of(bend: f64) -> Self {
        Self {
            wall: sloped(bend),
            bend,
            wall_tent: 0.0,
            curve_tent: 0.0,
            z: [0.0; 3],
            moved: 0.0,
            leant: 0.0,
            lift: 0.0,
            tilt: 0.0,
            x: 1.0,
            y: 0.8,
        }
    }

    /// The wall, its boundary and the plane, in `pose`.
    fn built(&self, pose: &Affine3<f64>) -> (Surface<Interval>, Boundary, Psi) {
        let y = [0.5, 0.5, 0.5 - self.bend];
        let points = core::array::from_fn::<_, 3, _>(|i| {
            let x = [0.0, 0.5, 1.0][i];
            let p = Point3::new(x, y[i] + self.moved + self.leant * x, self.z[i]);
            pose.transform_point(p).map(at)
        });
        let curve = geom::NurbsCurve3::new(quadratic(), points.to_vec(), vec![at(1.0); 3]).unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(curve));
        let boundary = Boundary {
            edges: vec![Rim {
                key: key(1),
                arc: Some(run_edge((carrier, (at(0.0), at(1.0))))),
                ends: [key(1), key(2)],
                ..Rim::bare()
            }],
            ..Boundary::default()
        };
        let q = pose.transform_point(Point3::new(0.0, 0.0, self.lift));
        let n = pose.transform_vec(Vec3::new(-self.tilt, 0.0, 1.0));
        let plane = Psi::Linear {
            n: n.map(at),
            q: q.map(at),
        };
        (self.surface(pose), boundary, plane)
    }

    /// The wall. With a tent it is straight along `x` between its knots.
    fn surface(&self, pose: &Affine3<f64>) -> Surface<Interval> {
        if self.wall_tent == 0.0 {
            return wall(&self.wall, pose);
        }
        let [a, top, b] = TENT;
        let mut points = Vec::new();
        for x in [0.0, a, top, b, 1.0] {
            let raised = if x == top { self.wall_tent } else { 0.0 };
            for y in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0] {
                let p = Point3::new(x, y, SLOPE * (y - 0.5) + raised);
                points.push(pose.transform_point(p).map(at));
            }
        }
        net(vec![0.0, 0.0, a, top, b, 1.0, 1.0], 1, points)
    }

    /// The wall's chart curve.
    fn chart_curve(&self) -> geom::NurbsCurve2<Interval> {
        let on = |points: &[[f64; 2]]| -> Vec<_> {
            let point = |&[u, v]: &[f64; 2]| geom_core::Point2::new(at(u), at(v));
            points.iter().map(point).collect()
        };
        let [a, top, b] = TENT;
        let (knots, points) = if self.curve_tent == 0.0 {
            let controls = [[0.0, 0.5], [0.5, 0.5], [1.0, 0.5 - self.bend]];
            (quadratic(), on(&controls))
        } else {
            let knots = KnotVector::clamped(vec![0.0, 0.0, a, top, b, 1.0, 1.0], 1).unwrap();
            let raised = 0.5 + self.curve_tent;
            let controls = [[0.0, 0.5], [a, 0.5], [top, raised], [b, 0.5], [1.0, 0.5]];
            let knots = Knots::from(knots).fixture_at(Interval::from_f64);
            (knots, on(&controls))
        };
        let weights = vec![at(1.0); points.len()];
        geom::NurbsCurve2::new(knots, points, weights).unwrap()
    }

    /// The wall's part of the cell, met along the edge.
    fn presented<'a>(&self, surface: &'a Surface<Interval>) -> Presented<'a> {
        let row = geom_brep::Pcurve::General(std::sync::Arc::new(self.chart_curve()));
        let chart = ChartCurve::of(row, (0.0, 1.0), false).expect("a chart curve");
        let form = Form::of(surface, chart).expect("a form");
        assert!(matches!(form, Form::Row(_)), "read by its enclosures");
        Presented {
            surface,
            map: Map::Chart,
            x: (0.0, self.x),
            y: (0.5 - self.bend * self.x * self.x, self.y),
            zero: Zero::Curve(
                Side::YLo,
                Box::new(Curved {
                    form,
                    t: (0.0, self.x),
                    along: Along {
                        whole: false,
                        on_edges: false,
                        ..along(1)
                    },
                    past: None,
                    run: None,
                    next: None,
                }),
            ),
            corner: false,
            cache: Cache::default(),
            origin: None,
        }
    }

    /// The side the wall is read leaving the plane to, in each pose.
    fn read(&self) -> [Option<Sign>; 2] {
        poses().map(|pose| {
            let (surface, boundary, plane) = self.built(&pose);
            let p = self.presented(&surface);
            departs(&plane, &p, &boundary, band()).map(|d| match d {
                Departs::At(side) | Departs::Clear(side) => side,
            })
        })
    }
}

const ABOVE: [Option<Sign>; 2] = [Some(Sign::Positive); 2];
const UNREAD: [Option<Sign>; 2] = [None; 2];

/// The longest cell whose bound closes well within ε on the curved edge: a
/// sixteenth of it is `√ε/2`, and the bound is the square of that by the
/// wall's bend.
fn short() -> f64 {
    8.0 * band().zero().sqrt()
}

/// **A wall is read leaving the plane that holds its edge**: over a whole
/// straight edge, and on a curved one over a short cell. Over the whole
/// curved edge the bound is past ε, and a smaller cell is asked.
#[test]
fn a_wall_leaves_the_plane_that_holds_its_image_of_the_edge() {
    assert_eq!(Asked::of(0.0).read(), ABOVE, "straight");
    let curved = Asked::of(0.2);
    let x = short();
    assert_eq!(Asked { x, ..curved }.read(), ABOVE, "curved");
    assert_eq!(curved.read(), UNREAD, "curved, the whole edge");
}

/// **A plane tilted off the edge is not read as holding it**: through the
/// one end of the edge, and off the vertex at the other by 1.01 ε either way,
/// and by 0.98 ε, which is conceded. Red if the image is read at its start, or
/// at points short of its end without its rate between them, or if the rate is
/// taken half as far as the stretch's end.
#[test]
fn a_plane_tilted_off_the_edges_end_is_read_only_within_eps() {
    let zero = band().zero();
    for (share, want) in [(1.01, UNREAD), (-1.01, UNREAD), (0.98, ABOVE)] {
        let at_the_end = Asked {
            tilt: share * zero,
            ..Asked::of(0.0)
        };
        assert_eq!(at_the_end.read(), want, "off by {share} ε at the end");
        let at_the_start = Asked {
            lift: -share * zero,
            ..at_the_end
        };
        assert_eq!(at_the_start.read(), want, "off by {share} ε at the start");
    }
    let x = short();
    let asked = Asked {
        x,
        tilt: 3.0 * zero / x,
        ..Asked::of(0.2)
    };
    assert_eq!(asked.read(), UNREAD, "on the curved edge");
}

/// **The image's own error is read between points too**: the stored curve
/// leaves the image within the plane, by 1.01 ε at its end and by 0.98 ε.
/// Red if its rate is not read, or half as far.
#[test]
fn an_image_off_the_edges_end_is_read_only_within_eps() {
    for (share, want) in [(1.01, UNREAD), (0.98, ABOVE)] {
        let asked = Asked {
            leant: share * band().zero(),
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "the image off by {share} ε at the end");
    }
}

/// **The two errors are held within ε summed**: the plane off the image and the
/// stored curve off it, 0.6 ε each at the edge's end, are not conceded, and
/// 0.4 ε each are. Red if either is decided by itself.
#[test]
fn the_plane_and_the_image_off_by_a_share_each_are_read_by_their_sum() {
    for (share, want) in [(0.6, UNREAD), (0.4, ABOVE)] {
        let off = share * band().zero();
        let asked = Asked {
            tilt: off,
            leant: off,
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "{share} ε each");
    }
}

/// **An edge that touches the plane at both ends and leaves it between them
/// is not on it**: wall and edge alike stand 3 ε off in the middle, and
/// 0.9 ε, which is conceded. Red if the image is read at its ends alone.
#[test]
fn an_edge_off_the_plane_between_its_ends_is_not_read() {
    let zero = band().zero();
    for (share, want) in [(3.0, UNREAD), (0.9, ABOVE)] {
        let off = share * zero;
        // `4·off·x·(1 − x)`, on the wall and on the stored curve.
        let wall = with(with(sloped(0.0), (1, 0), 4.0 * off), (2, 0), -4.0 * off);
        let asked = Asked {
            wall,
            z: [0.0, 2.0 * off, 0.0],
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "{share} ε off in the middle");
    }
}

/// **A wall that rises off the plane inside one stretch is not read there**:
/// flat but for a tent between the middles of two stretches, 3 ε high and 30 ε,
/// over a stored edge that stays in the plane. The points at the middles are all
/// on it. Red if the wall's partials are read at the middles and not over their
/// stretches.
#[test]
fn a_wall_that_rises_inside_one_stretch_is_not_read() {
    for (height, want) in [(1e-3, ABOVE), (3.0, UNREAD), (30.0, UNREAD)] {
        let asked = Asked {
            wall_tent: height * band().zero(),
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "a tent of {height} ε");
    }
}

/// **A chart curve that bends inside one stretch is read over it**: straight but
/// for a tent there, 3 ε high and 30 ε, which takes the wall's image off the
/// plane by half as much and off the stored edge by as much. Red if the curve's
/// rate is read at the middles alone.
#[test]
fn a_chart_curve_that_bends_inside_one_stretch_is_not_read() {
    for (height, want) in [(1e-3, ABOVE), (3.0, UNREAD), (30.0, UNREAD)] {
        let asked = Asked {
            curve_tent: height * band().zero(),
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "a tent of {height} ε");
    }
}

/// **The plane's normal may be of any length**, and the plane a face's own
/// carrier, as the arm hands it: 0.98 ε off is conceded and 1.02 ε is not. Red
/// if the plane's value is taken for a distance undivided.
#[test]
fn a_normal_of_any_length_reads_the_same_distance() {
    for (share, want) in [(0.98, true), (1.02, false)] {
        let asked = Asked {
            lift: share * band().zero(),
            ..Asked::of(0.0)
        };
        let (surface, boundary, _) = asked.built(&Affine3::identity());
        let p = asked.presented(&surface);
        let q = Point3::new(at(0.0), at(0.0), at(asked.lift));
        for length in [0.25, 1.0, 4.0] {
            let n = Vec3::new(at(0.0), at(0.0), at(length));
            for psi in [
                Psi::Linear { n, q },
                Psi::Carrier(Implicit::Plane { o: q, n }),
            ] {
                let read = departs(&psi, &p, &boundary, band()).is_some();
                assert_eq!(read, want, "{share} ε, a normal {length} long: {psi:?}");
            }
        }
    }
}

/// **A closed edge is not read over its join** ([`super::CarrierLaps`]): a
/// flat wall in the plane, trimmed by a square whose join is inside one side,
/// so nothing bends there. The stored curve starts 3 ε off the plane and ends
/// in it. Beside the join its last lap is read, and its first is read off.
/// Red if a stretch over the join is read as if the curve went on: the
/// stretch's middle is in the plane, and no derivative holds the step.
#[test]
fn a_closed_edge_is_not_read_over_its_join() {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.125, 0.375, 0.625, 0.875, 1.0, 1.0], 1);
    let knots = Knots::from(knots.unwrap()).fixture_at(Interval::from_f64);
    let square = [
        [0.5, 0.25],
        [0.75, 0.25],
        [0.75, 0.75],
        [0.25, 0.75],
        [0.25, 0.25],
        [0.5, 0.25],
    ];
    let image = square.map(|[u, v]| geom_core::Point2::new(at(u), at(v)));
    let mut stored = square.map(|[x, y]| Point3::new(at(x), at(y), at(0.0)));
    stored[0].z = at(3.0 * band().zero());
    let ones = vec![at(1.0); square.len()];
    let image = geom::NurbsCurve2::new(knots.clone(), image.to_vec(), ones.clone()).unwrap();
    let stored = geom::NurbsCurve3::new(knots, stored.to_vec(), ones).unwrap();

    let asked = Asked {
        wall: [[0.0; 4]; 4],
        ..Asked::of(0.0)
    };
    let (surface, mut boundary, plane) = asked.built(&Affine3::identity());
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(stored));
    boundary.edges[0].arc = Some(run_edge((carrier, (at(0.0), at(1.0)))));
    boundary.edges[0].ends = [key(1); 2];
    let row = geom_brep::Pcurve::General(std::sync::Arc::new(image));
    let chart = ChartCurve::of(row, (0.0, 1.0), true).expect("a chart curve");
    let held = |t| {
        let mut p = asked.presented(&surface);
        let Zero::Curve(_, c) = &mut p.zero else {
            panic!("a curved side");
        };
        c.form = Form::of(&surface, chart.clone()).expect("a form");
        c.t = t;
        let row = super::WallRow::of(&plane, &p).expect("a row");
        super::held(&plane, &row, &boundary.edges[0], band())
    };
    assert_eq!(held((0.9, 1.0)), Some(true), "short of the join");
    assert_eq!(
        held((0.0, 0.1)),
        Some(false),
        "past the join, on its own lap"
    );
    assert_eq!(held((0.9, 1.0025)), None, "over the join");
}

/// **A wall that crosses the plane again beside the edge is read only short
/// of where it turns back**: it leaves the edge at the slope, bends down,
/// turns at `y = 0.55` and crosses at `y = 0.6`. Red if the wall's rate is
/// not read over the whole cell.
#[test]
fn a_wall_that_crosses_the_plane_beside_the_edge_is_not_read_there() {
    // `SLOPE·(y − ½) − 5·(y − ½)²`.
    let bent = with(sloped(0.0), (0, 2), -5.0);
    let wall = with(with(bent, (0, 1), 5.0), (0, 0), -1.25);
    for (y, want) in [(0.54, ABOVE), (0.56, UNREAD), (0.8, UNREAD)] {
        let asked = Asked {
            wall,
            y,
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "to y = {y}");
    }
}

/// The plane lifted `lift` ε off the edge, and the stored curve moved `moved` ε
/// off the image within the plane.
fn off_by(lift: f64, moved: f64) -> [Option<Sign>; 2] {
    let zero = band().zero();
    Asked {
        lift: lift * zero,
        moved: moved * zero,
        ..Asked::of(0.0)
    }
    .read()
}

/// **The plane's distance is held within ε, and so is the image's own
/// error**, to either side: a wall whose image runs across the plane beside
/// the edge by more than that is not read. Red if either is not read.
#[test]
fn the_plane_or_the_image_alone_is_conceded_one_eps() {
    assert_eq!(off_by(0.95, 0.0), ABOVE, "the plane");
    assert_eq!(off_by(0.0, 0.95), ABOVE, "the image");
    for share in [1.05, -1.05] {
        assert_eq!(off_by(share, 0.0), UNREAD, "the plane by {share} ε");
        assert_eq!(off_by(0.0, share), UNREAD, "the image by {share} ε");
    }
}

/// **The two share one ε**, whichever way each is off. Red if each is held
/// within ε alone.
#[test]
fn the_plane_and_the_images_own_error_are_conceded_one_eps_together() {
    for (up, along) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        for (share, want) in [(0.45, ABOVE), (0.55, UNREAD)] {
            let read = off_by(up * share, along * share);
            assert_eq!(read, want, "{share} ε each, {up}, {along}");
        }
    }
}

/// **What is not read, nor exempted** ([`may_read`]): the curve run on past a
/// vertex, or along the next edge, whose far part is not this edge's; a side at a
/// vertex and along two edges; a wall in no chart of its own, and a face that is
/// no spline; and a carrier that is no plane. An edge the boundary does not hold
/// is not read. Red for each condition dropped.
#[test]
fn only_a_plane_along_the_edge_itself_is_read() {
    let asked = Asked::of(0.0);
    let (surface, boundary, plane) = asked.built(&Affine3::identity());
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(1.0), at(0.0), at(0.0)),
        ),
        radius: geom::Radius::fixture(at(1.0), geom_core::Tol::witness()),
    };
    // Whether it is read, and whether it is exempt.
    let asks = |psi: &Psi, change: &dyn Fn(&mut Presented<'_>)| {
        let mut p = asked.presented(&surface);
        change(&mut p);
        let read = departs(psi, &p, &boundary, band()).is_some();
        (read, may_read(psi, &p))
    };
    let curved = |change: &dyn Fn(&mut Curved)| {
        asks(&plane, &|p| {
            let Zero::Curve(_, c) = &mut p.zero else {
                panic!("a curved side");
            };
            change(c);
        })
    };
    let run = RunOn {
        edge: key(9),
        end: End::Finish,
    };
    const NEITHER: (bool, bool) = (false, false);
    assert_eq!(asks(&plane, &|_| ()), (true, true), "the control");
    assert_eq!(curved(&|c| c.past = Some(key(2))), NEITHER, "past a vertex");
    assert_eq!(curved(&|c| c.run = Some(run)), NEITHER, "along the next");
    let at_a_vertex = curved(&|c| c.along.vertex = Some(key(1)));
    assert_eq!(at_a_vertex, NEITHER, "a side at a vertex");
    let two = curved(&|c| c.along.edges.push(key(9)));
    assert_eq!(two, NEITHER, "along two edges");
    let another = curved(&|c| c.along = along(9));
    assert!(!another.0, "an edge the boundary does not hold");
    let mapped = asks(&plane, &|p| {
        p.map = Map::Affine {
            o: [at(0.0); 2],
            a: [at(1.0), at(0.0)],
            b: [at(0.0), at(1.0)],
        };
    });
    assert_eq!(mapped, NEITHER, "in no chart of its own");
    let off = asked.presented(&surface);
    let off = Presented {
        surface: &cylinder,
        map: Map::Chart,
        x: off.x,
        y: off.y,
        zero: off.zero,
        corner: false,
        cache: Cache::default(),
        origin: None,
    };
    assert!(!may_read(&plane, &off), "a cylinder is not exempt");
    let read = departs(&plane, &off, &boundary, band());
    assert!(read.is_none(), "a cylinder is not read");
    let sphere = Psi::Carrier(Implicit::Sphere {
        c: Point3::new(at(0.5), at(0.5), at(1.0)),
        r: at(1.0),
    });
    assert_eq!(asks(&sphere, &|_| ()), NEITHER, "a sphere");
}

/// **A wall met along a row is not stuck where a plane may sign it**
/// ([`unsigned_by_row`]): beside a part stuck at the edge's vertex the wall
/// is typed stuck there with no carrier, or a sphere's, and not with a
/// plane's, which a smaller cell may read. Red if the plane is not exempt,
/// or any carrier is.
#[test]
fn a_wall_a_plane_may_sign_is_not_stuck_beside_a_stuck_part() {
    let asked = Asked::of(0.0);
    let (surface, boundary, plane) = asked.built(&Affine3::identity());
    let local = Local {
        edges: vec![0],
        vertices: vec![key(1)],
    };
    let piece = Piece {
        toward: None,
        folded: false,
        face: FaceKey::default(),
        surface: &surface,
        whole: false,
        boundary: &boundary,
        u: (0.0, 1.0),
        v: (0.5, 0.8),
        local: &local,
        ball: Ball::holding(Point3::origin(), Point3::origin()),
    };
    let read = Ok(Presentation::Of(Box::new(asked.presented(&surface))));
    let sphere = Psi::Carrier(Implicit::Sphere {
        c: Point3::new(at(0.5), at(0.5), at(1.0)),
        r: at(1.0),
    });
    let stuck = |psi| unsigned_by_row(&piece, &read, &[key(1)], psi);
    assert_eq!(stuck(None), vec![key(1)], "no carrier");
    assert_eq!(stuck(Some(&sphere)), vec![key(1)], "a sphere");
    assert!(stuck(Some(&plane)).is_empty(), "a plane");
}
