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
