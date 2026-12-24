//! **A plane along a spline wall's image of an edge** ([`super`]): walls
//! that are graphs `z = f(x, y)` over the unit square, trimmed along
//! `y = ½ − bend·x²`, where `f` is written down, against the plane `z = 0`.
//! The wall keeps `y` above the edge.

use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Interval, Point3, Real as _, Sign, Vec3};

use super::super::margin_rows::{along, band, key};
use super::super::quadric::rows::{Height, poses, wall, with};
use super::super::{
    Along, Ball, Boundary, Cache, ChartCurve, Curved, Departs, End, FaceKey, Form, Implicit, Local,
    Map, Piece, Presentation, Presented, Psi, Rim, RunOn, Side, Surface, Zero, at, run_edge,
    unsigned_by_row,
};
use super::departs;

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

/// What one row asks: the wall, its edge and the plane.
#[derive(Clone, Copy)]
struct Asked {
    wall: Height,
    bend: f64,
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
        (wall(&self.wall, pose), boundary, plane)
    }

    /// The wall's part of the cell, met along the edge.
    fn presented<'a>(&self, surface: &'a Surface<Interval>) -> Presented<'a> {
        let controls = [[0.0, 0.5], [0.5, 0.5], [1.0, 0.5 - self.bend]];
        let points = controls.map(|[u, v]| geom_core::Point2::new(at(u), at(v)));
        let row = geom::NurbsCurve2::new(quadratic(), points.to_vec(), vec![at(1.0); 3]).unwrap();
        let row = geom_brep::Pcurve::General(std::sync::Arc::new(row));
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
                Departs::At(side, _) | Departs::Clear(side) => side,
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
/// one end of the edge, and off the vertex at the other by 3 ε, by 1.02 ε
/// and by 0.98 ε, which is conceded. Red if the image is read at its start, or at points short of
/// its end without its rate between them.
#[test]
fn a_plane_tilted_off_the_edges_end_is_read_only_within_eps() {
    let zero = band().zero();
    for (share, want) in [(3.0, UNREAD), (1.02, UNREAD), (0.98, ABOVE)] {
        for tilt in [share * zero, -share * zero] {
            let at_the_end = Asked {
                tilt,
                ..Asked::of(0.0)
            };
            assert_eq!(at_the_end.read(), want, "off by {share} ε at the end");
            let at_the_start = Asked {
                lift: -tilt,
                ..at_the_end
            };
            assert_eq!(at_the_start.read(), want, "off by {share} ε at the start");
        }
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
/// leaves the image within the plane, by 1.02 ε at its end and by 0.98 ε.
/// Red if its rate is not read.
#[test]
fn an_image_off_the_edges_end_is_read_only_within_eps() {
    for (share, want) in [(1.02, UNREAD), (0.98, ABOVE)] {
        let asked = Asked {
            leant: share * band().zero(),
            ..Asked::of(0.0)
        };
        assert_eq!(asked.read(), want, "the image off by {share} ε at the end");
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

/// **The plane's distance and the image's own error share one ε**: the
/// plane lifted off the edge, the stored curve moved off the image within
/// the plane, and both, to either side: a wall whose image runs across the
/// plane beside the edge by more than that is not read. Red if the image's error is not read, or if each is
/// held within ε alone.
#[test]
fn the_plane_and_the_images_own_error_are_conceded_one_eps_together() {
    let zero = band().zero();
    for (lift, moved, want) in [
        (0.95, 0.0, ABOVE),
        (0.0, 0.95, ABOVE),
        (0.45, 0.45, ABOVE),
        (0.55, 0.55, UNREAD),
        (1.05, 0.0, UNREAD),
        (0.0, 1.05, UNREAD),
    ] {
        for (up, along) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            let asked = Asked {
                lift: up * lift * zero,
                moved: along * moved * zero,
                ..Asked::of(0.0)
            };
            assert_eq!(asked.read(), want, "{lift} ε and {moved} ε, {up}, {along}");
        }
    }
}

/// **What is not read**: the curve run on past a vertex, or along the next
/// edge, whose far part is not this edge's; an edge the boundary does not
/// hold; and a carrier that is no plane. Red for each condition dropped.
#[test]
fn only_a_plane_along_the_edge_itself_is_read() {
    let asked = Asked::of(0.0);
    let (surface, boundary, plane) = asked.built(&Affine3::identity());
    let read = |psi: &Psi, change: &dyn Fn(&mut Curved)| {
        let mut p = asked.presented(&surface);
        let Zero::Curve(_, c) = &mut p.zero else {
            panic!("a curved side");
        };
        change(c);
        departs(psi, &p, &boundary, band()).is_some()
    };
    assert!(read(&plane, &|_| ()), "the control");
    assert!(!read(&plane, &|c| c.past = Some(key(2))), "past a vertex");
    let run = RunOn {
        edge: key(9),
        end: End::Finish,
    };
    assert!(!read(&plane, &|c| c.run = Some(run)), "along the next edge");
    assert!(!read(&plane, &|c| c.along = along(9)), "another edge");
    let sphere = Psi::Carrier(Implicit::Sphere {
        c: Point3::new(at(0.5), at(0.5), at(1.0)),
        r: at(1.0),
    });
    assert!(!read(&sphere, &|_| ()), "a sphere");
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
