//! **A cup with leaning walls and four rounded corners shells from 60 mm
//! to 60 m**:
//! four drafted walls, their corners rounded, opened at the flat mouth.
//! Each round ends on the floor in an arc of an ellipse, and each wall
//! touches its rounds, so the corners the offset has to place are
//! touches, at every size of part.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_on};
use topo::{AtRestBody, EdgeKey};

use crate::shell_measured_common::{flat_top, shelled_volume, volume};

/// A cup of drafted walls.
#[derive(Clone, Copy, Debug)]
struct Cup {
    /// Half the foot, along `x` and `y`.
    half: [f64; 2],
    high: f64,
    /// How far the walls lean out, in degrees; in, for a negative one.
    draft: f64,
    /// The radius its corners are rounded at.
    round: f64,
    /// Whether its floor's edges are rounded with them.
    floored: bool,
}

impl Cup {
    /// The cup `long` long at the foot: `long / 1.5` wide and `long / 2`
    /// high, rounded at `long / 15`.
    fn sized(long: f64, draft: f64, floored: bool) -> Self {
        Self {
            half: [long / 2.0, long / 3.0],
            high: long / 2.0,
            draft,
            round: long / 15.0,
            floored,
        }
    }

    /// The cavity of this cup opened at its mouth, at a wall of `t`: the
    /// cup whose walls and floor are moved in by `t`, stood on `z = 0`.
    fn cavity(self, t: f64) -> Self {
        let lean = self.lean();
        let moved = t * lean - t * (1.0 + lean * lean).sqrt();
        Self {
            half: self.half.map(|foot| foot + moved),
            high: self.high - t,
            round: self.round - t,
            ..self
        }
    }

    fn lean(self) -> f64 {
        self.draft.to_radians().tan()
    }

    fn body(self, tol: Tol) -> AtRestBody<f64> {
        let ([a, b], h, lean) = (self.half, self.high, self.lean());
        let reach = 4.0 * a;
        // Each slab's section, `half` wide at the foot, in a plane that
        // holds `z`, as (across, up).
        let section = |half: f64| {
            let up = half + h * lean;
            [(-half, 0.0), (half, 0.0), (up, h), (-up, h)]
        };
        let slab = |section: Vec<[f64; 2]>, frame| {
            let section = section
                .iter()
                .map(|&[u, v]| (Point2::new(u, v), 0.0))
                .collect();
            let body = prism_on(SketchPlane::from_frame(frame), section, 2.0 * reach, tol);
            finished("a slab", body, tol)
        };
        let across = slab(
            section(b).map(|(y, z)| [y, z]).to_vec(),
            RigidMotion::axes_yz(Point3::new(-reach, 0.0, 0.0)),
        );
        let mut turned = section(a).map(|(x, z)| [z, x]).to_vec();
        turned.reverse();
        let along = slab(turned, RigidMotion::axes_zx(Point3::new(0.0, -reach, 0.0)));
        let topo::BooleanResult::Body(sharp) =
            topo::intersect(&across, &along, tol).expect("the slabs cross")
        else {
            panic!("the slabs share a solid")
        };
        let sharp = sharp.body;
        let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let corners: Vec<EdgeKey> = sharp
            .edges()
            .map(|(k, _)| k)
            .filter(|&e| {
                let (p, q) = sharp.edge_vertices(e).unwrap();
                let (low, high) = (at(p).z.min(at(q).z), at(p).z.max(at(q).z));
                let on_floor = high.abs() < 1e-9 * h;
                high - low > 0.5 * h || (self.floored && on_floor)
            })
            .collect();
        assert_eq!(corners.len(), if self.floored { 8 } else { 4 }, "{self:?}");
        let round = fillet_edges(&sharp, &corners, self.round, tol).expect("the corners round");
        finished("the cup", topo::Body::clone(&round.body), tol)
    }

    /// The solid cup's volume, its floor sharp: the sharp frustum less what
    /// the four rounds take, each a constant section along its leaning edge.
    fn volume(self) -> f64 {
        let (lean, h) = (self.lean(), self.high);
        let area = |z: f64| {
            self.half
                .map(|foot| 2.0 * (foot + z * lean))
                .iter()
                .product::<f64>()
        };
        // The two walls' outward normals are `(1, 0, -lean)` and
        // `(0, 1, -lean)`, over their length.
        let turn = (lean * lean / (1.0 + lean * lean)).acos();
        let taken = self.round.powi(2) * ((turn / 2.0).tan() - turn / 2.0);
        let along = (1.0 + 2.0 * lean * lean).sqrt();
        h / 6.0 * (area(0.0) + 4.0 * area(0.5 * h) + area(h)) - 4.0 * taken * along * h
    }
}

/// Whether the cup shells open at its mouth, at a wall of `t` rounds;
/// where it does, valid at rest, meshing closed, and of the volume between
/// the cup and its cavity: each a closed form with a sharp floor, and with
/// a rounded one the measure of the two built as solids, which no offset
/// placed.
fn shells(cup: Cup, t: f64) -> Result<(), String> {
    let tol = Tol::witness();
    let long = 2.0 * cup.half[0];
    let t = t * cup.round;
    let body = cup.body(tol);
    let (got, mut pad) =
        shelled_volume(&body, (t, &[flat_top(&body, cup.high)]), 1e-3 * long, tol)?;
    let cavity = cup.cavity(t);
    let want = if cup.floored {
        let (outer, inner) = (volume(&body, tol)?, volume(&cavity.body(tol), tol)?);
        pad += outer.1 + inner.1;
        outer.0 - inner.0
    } else {
        cup.volume() - cavity.volume()
    };
    if (got - want).abs() > 1e-12 * long.powi(3) + pad {
        return Err(format!("volume {got} (pad {pad}), want {want}"));
    }
    Ok(())
}

/// Every cup of `cups` shells at both walls.
fn all_shell(cups: impl IntoIterator<Item = Cup>) {
    let mut refused = Vec::new();
    for cup in cups {
        for t in [0.125, 0.5] {
            if let Err(why) = shells(cup, t) {
                refused.push(format!("{cup:?} at {t} rounds: {why}"));
            }
        }
    }
    assert!(
        refused.is_empty(),
        "{} fail:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

#[test]
fn a_drafted_cup_with_rounded_corners_shells_at_every_size() {
    for long in [0.06, 0.6, 2.0, 20.0, 60.0] {
        all_shell([2.0, -5.0, 15.0].map(|draft| Cup::sized(long, draft, false)));
    }
}

/// With its floor's edges rounded too, each corner of the floor is a ball.
#[test]
fn a_drafted_cup_with_a_rounded_floor_shells_at_every_size() {
    for long in [0.06, 2.0, 60.0] {
        all_shell([-5.0, 15.0].map(|draft| Cup::sized(long, draft, true)));
    }
}

/// The embedding question's answer for every face of `body`, and how many
/// pairs of cells it cut.
fn asked(body: &AtRestBody<f64>, tol: Tol) -> (topo::clearance::Embedding, usize) {
    let report = topo::clearance::embedded(
        &body.geometric(),
        body.faces().map(|(f, _)| f).collect(),
        geom_core::Band::linear(tol).unwrap(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    (report.verdict, report.receipt.splits)
}

/// **A cup with a rounded floor is embedded**, and the cup that is its cavity:
/// each corner of the floor is a ball that touches the two walls and the floor
/// at one vertex each, with no edge in common, and a wall that leans touches
/// it where its chart has no line.
#[test]
fn a_drafted_cup_with_a_rounded_floor_is_embedded() {
    let tol = Tol::witness();
    for long in [0.06, 2.0, 60.0] {
        for draft in [-5.0, 2.0, 15.0] {
            let cup = Cup::sized(long, draft, true);
            for cup in [cup, cup.cavity(0.5 * cup.round)] {
                let (got, splits) = asked(&cup.body(tol), tol);
                println!("{cup:?}: {splits} splits");
                assert!(
                    matches!(got, topo::clearance::Embedding::Embedded),
                    "{cup:?}: {got:?}"
                );
            }
        }
    }
}

/// **So is a cube whose flats are narrower than the circle that ε leaves a
/// ball on a plane**: a cube of balls and rounds of radius 1 between flats a
/// third as wide as `√(2rε)`, where all four balls about a flat come within ε
/// of its plane over all of it.
#[test]
fn a_ball_whose_neighbours_touch_within_its_own_circle_is_embedded() {
    let tol = Tol::witness();
    let flat = (2.0 * tol.eps()).sqrt() / 3.0;
    let side = 2.0 + flat;
    let block = finished(
        "the cube",
        sweep::test_support::brick::<f64>((0.0, side), (0.0, side), (0.0, side), tol),
        tol,
    );
    let edges: Vec<EdgeKey> = block.edges().map(|(e, _)| e).collect();
    let round = fillet_edges(&block, &edges, 1.0, tol).expect("every edge rounds");
    let round = finished("the round cube", topo::Body::clone(&round.body), tol);
    let (got, splits) = asked(&round, tol);
    println!("flats {flat:e}: {splits} splits, {got:?}");
    assert!(
        matches!(got, topo::clearance::Embedding::Embedded),
        "{got:?}"
    );
}

mod review_12391 {
    use super::*;
    use geom_core::{Band, Interval, Real as _, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }
    fn iv(x: f64) -> Interval {
        Interval::from_bounds(x, x)
    }
    fn p(x: f64, y: f64, z: f64) -> Point3<Interval> {
        Point3::new(iv(x), iv(y), iv(z))
    }
    fn v3(x: f64, y: f64, z: f64) -> Vec3<Interval> {
        Vec3::new(iv(x), iv(y), iv(z))
    }
    /// `z = 0`, ball sunk `d`, vertex `off` out, everything moved by `at`.
    fn ask(r: f64, d: f64, off: f64, at: f64, flip: bool) -> bool {
        let s = if flip { -1.0 } else { 1.0 };
        topo::probe_rests(
            p(at, at, at),
            v3(0.0, 0.0, 1.0),
            p(at, at, at + s * (r - d)),
            iv(r),
            p(at + off, at, at),
            band(),
        )
    }
    fn out_to(r: f64, rise: f64) -> f64 {
        (rise * (2.0 * r - rise)).max(0.0).sqrt()
    }

    #[test]
    fn arithmetic() {
        let eps = Tol::witness().eps();
        let mut wrong = 0;
        for at in [0.0, 1.0, 1e3, 1e5] {
            for r in [0.1 * eps, 0.45 * eps, 0.6 * eps, 2.0 * eps, 1e3 * eps, 0.002, 1.0, 40.0, 1e4] {
                let mut line = String::new();
                for (df, hf) in [
                    (0.0, 0.0), (0.4, 0.4), (0.6, 0.6), (0.99, 0.0), (1.01, 0.0), (0.0, 0.99),
                    (0.0, 1.01), (-0.6, 1.3), (-5.0, 0.0), (3.0, 0.0),
                ] {
                    for flip in [false, true] {
                        let (d, h) = (df * eps, hf * eps);
                        if h > r { line += "-"; continue; }
                        let got = ask(r, d, out_to(r, h), at, flip);
                        let truth = d.max(0.0) + h <= eps;
                        line += match (got, truth) { (true, true) => "Y", (false, false) => "n", (false, true) => "?", (true, false) => { wrong += 1; "X" } };
                    }
                    line += " ";
                }
                println!("at {at:e} r {r:e}: {line}");
            }
        }
        // the vertex at and past the equator, poison, straddles
        for (what, off, r) in [("equator", 1.0, 1.0), ("outside", 1.5, 1.0), ("nan", f64::NAN, 1.0), ("hair in", 1.0 - 1e-16, 1.0)] {
            println!("{what}: {}", ask(r, 0.0, off, 0.0, false));
        }
        let wide = |d: (f64, f64), h: f64| topo::probe_rests(
            p(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0),
            Point3::new(iv(0.0), iv(0.0), Interval::from_bounds(1.0 - d.1, 1.0 - d.0)),
            iv(1.0), p(out_to(1.0, h), 0.0, 0.0), band());
        println!("depth in [-.5,.5]eps: {}", wide((-0.5 * eps, 0.5 * eps), 0.0));
        println!("depth in [.5,1.5]eps: {}", wide((0.5 * eps, 1.5 * eps), 0.0));
        println!("depth in [-1,3]eps: {}", wide((-eps, 3.0 * eps), 0.0));
        println!("centre in [-1,1]: {}", wide((0.0, 2.0), 0.0));
        assert_eq!(wrong, 0);
    }

    fn turned(body: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
        let m = geom_core::test_support::rigid(
            &sweep::test_support::turn_about([3.7, -11.3, 2.9], [0.3, -0.5, 0.81], 0.7345),
            tol,
        );
        let b = topo::transform_rigid(body, &m).expect("moves");
        finished("the turned cup", b, tol)
    }

    #[test]
    fn cups() {
        let tol = Tol::witness();
        for long in [0.06, 2.0, 60.0] {
            for draft in [1e-6, 0.01, 0.5, 30.0, 45.0, -20.0] {
                let cup = Cup::sized(long, draft, true);
                let r = std::panic::catch_unwind(|| {
                    let b = cup.body(tol);
                    let t = std::time::Instant::now();
                    let here = asked(&b, tol);
                    let s = t.elapsed().as_secs_f64();
                    println!("CUP {long} {draft}: {here:?} {s:.1}s");
                    if let Ok(dir) = std::env::var("BOF_STEP") {
                        let text = step_export::step_string(&b, &step_export::StepOptions::default(), tol).expect("exports");
                        std::fs::write(format!("{dir}/cup_{long}_{draft}.step"), text).unwrap();
                    }
                    let b = turned(&b, tol);
                    println!("CUP {long} {draft} turned: {:?}", asked(&b, tol));
                });
                if let Err(e) = r {
                    println!("CUP {long} {draft} PANIC {:?}", e.downcast_ref::<String>());
                }
            }
        }
    }

    /// The solid between a floor and a ball that rests on it at the tip of a
    /// wedge: the ball's face and the floor cover the same ground from the
    /// one vertex they share.
    fn thorn(r: f64, sink: f64, tol: Tol) -> Result<topo::Body<f64>, String> {
        let sec = vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(0.5 * r, -0.2 * r), 0.0), (Point2::new(0.5 * r, 0.2 * r), 0.0)];
        let w = prism_on(SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, 0.0))), sec, 0.5 * r, tol);
        let w = finished("wedge", w, tol);
        let ball = sweep::test_support::ball_poled_z(r, geom_core::Vec3::new(0.0, 0.0, r - sink), tol);
        let ball = finished("ball", ball, tol);
        match topo::subtract(&w, &ball, tol) {
            Ok(topo::BooleanResult::Body(b)) => Ok(topo::Body::clone(&b.body)),
            Ok(_) => Err("not one body".into()),
            Err(e) => Err(format!("{e:?}")),
        }
    }

    #[test]
    fn thorns() {
        let tol = Tol::witness();
        for r in [0.01, 1.0, 40.0] {
            for sink in [0.0, 0.5 * tol.eps(), 2.0 * tol.eps(), -0.5 * tol.eps()] {
                match thorn(r, sink, tol) {
                    Ok(b) => match std::panic::catch_unwind(|| finished("thorn", b, tol)) {
                        Ok(b) => println!("THORN {r} {sink:e}: {:?}", asked(&b, tol)),
                        Err(e) => println!("THORN {r} {sink:e}: not at rest {:?}", e.downcast_ref::<String>()),
                    },
                    Err(e) => println!("THORN {r} {sink:e}: refused {}", &e[..e.len().min(300)]),
                }
            }
        }
    }
}
