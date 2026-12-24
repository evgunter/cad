//! **A cup with leaning walls and rounded corners shells at any size**:
//! four drafted walls, their corners rounded, opened at the flat mouth.
//! Each round ends on the floor in an arc of an ellipse, and each wall
//! touches its rounds, so the corners the offset has to place are
//! touches, at every size of part.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_on};
use topo::{AtRestBody, EdgeKey, FaceKey};

/// A cup `long` long at the foot: `long / 1.5` wide and `long / 2` high,
/// its walls leaning out by `draft` (in for a negative one), its corners
/// rounded at `long / 15`, and its floor's edges with them where
/// `floored`.
#[derive(Clone, Copy, Debug)]
struct Cup {
    long: f64,
    draft: f64,
    floored: bool,
}

impl Cup {
    fn lean(self) -> f64 {
        self.draft.to_radians().tan()
    }

    fn high(self) -> f64 {
        self.long / 2.0
    }

    /// Half the foot, along `x` and `y`.
    fn half(self) -> [f64; 2] {
        [self.long / 2.0, self.long / 3.0]
    }

    fn round(self) -> f64 {
        self.long / 15.0
    }

    fn body(self, tol: Tol) -> AtRestBody<f64> {
        let ([a, b], h, lean) = (self.half(), self.high(), self.lean());
        let reach = 2.0 * self.long;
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
        let round = fillet_edges(&sharp, &corners, self.round(), tol).expect("the corners round");
        finished("the cup", topo::Body::clone(&round.body), tol)
    }

    /// The volume of the solid cup whose walls are moved in by `t`, over
    /// the heights `z0` to its top: the sharp frustum less what the four
    /// rounds take, each a constant section along its leaning edge.
    fn volume(self, t: f64, z0: f64) -> f64 {
        let lean = self.lean();
        let side = (1.0 + lean * lean).sqrt();
        let half = |foot: f64, z: f64| foot + z * lean - t * side;
        let area = |z: f64| 4.0 * half(self.half()[0], z) * half(self.half()[1], z);
        let (h, z1) = (self.high() - z0, self.high());
        // The two walls' outward normals are `(1, 0, -lean) / side` and
        // `(0, 1, -lean) / side`.
        let turn = (lean * lean / (side * side)).acos();
        let taken = (self.round() - t).powi(2) * ((turn / 2.0).tan() - turn / 2.0);
        let along = (1.0 + 2.0 * lean * lean).sqrt();
        h / 6.0 * (area(z0) + 4.0 * area(0.5 * (z0 + z1)) + area(z1)) - 4.0 * taken * along * h
    }
}

/// The flat face at the cup's top.
fn mouth(body: &topo::Body<f64>, high: f64) -> FaceKey {
    body.faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - high).abs() < 1e-6 * high && frame.axis().z.abs() > 0.999)
        })
        .expect("the mouth is flat")
}

/// Whether the cup shells open at its mouth, at a wall of `t` rounds;
/// where it does, valid at rest, meshing closed, and, with a sharp floor,
/// at its closed form's volume.
fn shells(cup: Cup, t: f64) -> Result<(), String> {
    let tol = Tol::witness();
    let t = t * cup.round();
    let body = cup.body(tol);
    let shelled = topo::shell_open(
        &body,
        t,
        &[mouth(&body, cup.high())],
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .map_err(|e| e.to_string())?
    .body;
    topo::validate_geometric(&shelled, tol).map_err(|e| format!("{e:?}"))?;
    let mesh = mesh::tessellate(&shelled, 1e-3 * cup.long, tol).map_err(|e| format!("{e:?}"))?;
    mesh::validate::check_mesh(&mesh).map_err(|e| format!("mesh: {e:?}"))?;
    if cup.floored {
        return Ok(());
    }
    let props = topo::mass_properties(&shelled, tol, topo::test_support::pinned_resolution(tol))
        .map_err(|e| format!("{e:?}"))?
        .enclosure;
    let want = cup.volume(0.0, 0.0) - cup.volume(t, t);
    let off = (props.volume - want).abs();
    if off > 1e-12 * cup.long.powi(3) + props.volume_pad {
        return Err(format!("volume {}, want {want}", props.volume));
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
        "{} refuse:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

#[test]
fn a_drafted_cup_with_rounded_corners_shells_at_every_size() {
    let floored = false;
    for long in [0.06, 0.6, 2.0, 20.0, 60.0] {
        all_shell([2.0, -5.0, 15.0].map(|draft| Cup {
            long,
            draft,
            floored,
        }));
    }
}

/// With its floor's edges rounded too, each corner of the floor is a ball.
#[test]
fn a_drafted_cup_with_a_rounded_floor_shells_at_every_size() {
    let floored = true;
    for long in [0.06, 2.0, 60.0] {
        all_shell([-5.0, 15.0].map(|draft| Cup {
            long,
            draft,
            floored,
        }));
    }
}
