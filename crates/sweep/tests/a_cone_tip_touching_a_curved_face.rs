//! **A cone's tip touching a curved face at its apex alone builds.** The
//! cone of height 1 about `y`, apex at `(0, 1, 0)`, base radius `tan α` on
//! `y = 0`, against a partner whose surface runs through the apex with its
//! tangent plane there clear of the cone: the pair's section lists the apex
//! as an isolated touch (C5, the cone's form definite on that plane), beside
//! the far nappe's part of it. Every ruling leaves the apex on one side of
//! the partner, so the pierce there mints no germ, and the pair's
//! certificate reads the touch as the vertex the cone's face holds
//! (`topo::boolean::section_cert`).
//!
//! - *Resting*: the partner stands past the tip, a ball, a rod and a second
//!   cone, the touch inside its curved face or on the seam of the rod's, so
//!   the two solids meet at the point alone.
//! - *Reaching*: the cone stands in a block's material, its tip on the wall
//!   of a bore: the cone less the block is empty, and the block less the
//!   cone has a pit whose apex is on the bore.
//!
//! Each op, either way round, holds the closed form its operands' volumes
//! give, passes tier 3, and places a lattice of points as the operands'
//! regions do. The apex stands `k·ε` off the partner's surface for `k` up to
//! nearly 1 either way: the contact is read on the pose's own distance.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cavity::{brick, cut, rod};
use crate::common::membership::{self, Region};
use crate::common::wrap_tip::NORTH;
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::RawLoop;
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult, intersect, subtract, union};

fn tol() -> Tol {
    Tol::witness()
}

/// The partner's radius at the touch.
const R: f64 = 0.4;

/// How much of its turn a cone holds.
#[derive(Clone, Copy, Debug)]
enum Turn {
    /// The whole cone, its apex reached by its one wrap edge.
    Whole,
    /// `5.5` radians of it: the apex is a corner of the cone's face and of
    /// the two planar faces the revolve leaves.
    Wedge,
}

impl Turn {
    /// The window in radians.
    fn window(self) -> f64 {
        match self {
            Self::Whole => 2.0 * PI,
            Self::Wedge => 5.5,
        }
    }
}

/// The cone of half-angle `alpha` (degrees), height 1, apex at `NORTH`.
fn cone(alpha: f64, turn: Turn) -> AtRestBody<f64> {
    let r = alpha.to_radians().tan();
    let body = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        match turn {
            Turn::Whole => Revolution::Full,
            Turn::Wedge => Revolution::Partial(turn.window()),
        },
        tol(),
    );
    finished("the cone", body, tol())
}

/// Its volume.
fn cone_volume(alpha: f64, turn: Turn) -> f64 {
    alpha.to_radians().tan().powi(2) * turn.window() / 6.0
}

/// Its region. The revolve sweeps from `+x` toward `−z`; past a half turn
/// the wedge is the union of the half-spaces its two sides bound.
fn the_cone(alpha: f64, turn: Turn) -> Region {
    let r = alpha.to_radians().tan();
    let whole = move |p: Point3<f64>| (r * (1.0 - p.y) - p.x.hypot(p.z)).min(p.y);
    match turn {
        Turn::Whole => Box::new(whole),
        Turn::Wedge => {
            let (sin, cos) = turn.window().sin_cos();
            Box::new(move |p| whole(p).min((-p.z).max(sin * p.x + cos * p.z)))
        }
    }
}

/// A body moved by `m`.
fn moved(what: &str, body: &topo::Body<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    let at_rest = finished(what, body.clone(), tol());
    let m = geom_core::test_support::rigid(m, tol());
    finished(what, topo::transform_rigid(&at_rest, &m).unwrap(), tol())
}

/// The second cone's name.
const SECOND: &str = "a second cone";

/// The rod's name where the touch is on its wall edge.
const ON_EDGE: &str = "a rod on its wall edge";

/// A partner of the cone: its name, its body, its volume and its region.
struct Partner {
    name: String,
    body: AtRestBody<f64>,
    volume: f64,
    region: Region,
}

/// The unit direction in the `xy` plane `tilt` off `+y`, the way the
/// partner's spine stands from the apex.
fn toward(tilt: f64) -> Vec3<f64> {
    Vec3::new(tilt.sin(), tilt.cos(), 0.0)
}

/// The partners resting on the tip, each surface `off` past the apex along
/// [`toward`]`(tilt)`.
fn resting(tilt: f64, off: f64) -> Vec<Partner> {
    let m = toward(tilt);
    let c = NORTH + m * (R + off);
    let across = move |p: Point3<f64>| (p.x - c.x).hypot(p.y - c.y);
    let the_rod = move || -> Region { Box::new(move |p| (R - across(p)).min(1.0 - p.z.abs())) };
    let ball = Partner {
        name: "a ball".to_owned(),
        body: finished(
            "the ball",
            ball_poled_z(R, c - Point3::origin(), tol()),
            tol(),
        ),
        volume: 4.0 * PI * R.powi(3) / 3.0,
        region: Box::new(move |p| R - (p - c).norm()),
    };
    // The rod's wall edges stand on `±x` of its axis: as built the touch is
    // inside a wall face; turned a quarter and the tilt back, it is on one.
    let as_built = rod(Point2::new(c.x, c.y), R, -1.0, 1.0);
    let turn = Affine3::rotation_about_axis(c, Vec3::unit_z(), -PI / 2.0 - tilt);
    let rods = [("a rod", Affine3::identity()), (ON_EDGE, turn)].map(|(name, m)| Partner {
        name: name.to_owned(),
        body: moved(name, &as_built, &m),
        volume: PI * R * R * 2.0,
        region: the_rod(),
    });
    // The second cone, of height 2 and base radius 1 about `y`: its side's
    // point at height 1 and azimuth 2, clear of its wrap edge, laid on the
    // apex, its outward normal there along `−m`.
    let k = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(0.0, 2.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    let radial = Vec3::new(2.0f64.cos(), 0.0, 2.0f64.sin());
    let side = Point3::new(0.0, 1.0, 0.0) + radial * 0.5;
    let out = (radial + Vec3::unit_y() * 0.5).normalize();
    let axis = out.cross(-m).normalize();
    let angle = out.dot(-m).acos();
    let to = NORTH + m * off;
    let lay = Affine3::translation(to - side) * Affine3::rotation_about_axis(side, axis, angle);
    let back = Affine3::rotation_about_axis(side, axis, -angle) * Affine3::translation(side - to);
    let second = Partner {
        name: SECOND.to_owned(),
        body: moved("the second cone", &k, &lay),
        volume: 2.0 * PI / 3.0,
        region: Box::new(move |p| {
            let q = back.transform_point(p);
            (0.5 * (2.0 - q.y) - q.x.hypot(q.z)).min(q.y)
        }),
    };
    let [face, edge] = rods;
    vec![ball, face, edge, second]
}

/// One op: its name, its result, and the volume and region it owes.
type Run<'a> = (
    &'a str,
    Result<BooleanResult<f64>, BooleanError>,
    f64,
    &'a dyn Fn(Point3<f64>) -> f64,
);

/// Holds the six ops of the cone of `alpha` and `turn` with `h`, whose
/// common part holds `common`.
fn six(what: &str, (alpha, turn): (f64, Turn), h: &Partner, common: f64) {
    let c = Partner {
        name: "the cone".to_owned(),
        body: cone(alpha, turn),
        volume: cone_volume(alpha, turn),
        region: the_cone(alpha, turn),
    };
    six_of(what, &c, h, common);
}

/// Holds the six ops of `c` with `h`, whose common part holds `common`.
fn six_of(what: &str, c: &Partner, h: &Partner, common: f64) {
    let (cone, vc, vh) = (&c.region, c.volume, h.volume);
    let c = &c.body;
    let lattice = (Point3::new(-1.3, -0.3, -1.3), Point3::new(1.3, 2.1, 1.3));
    let partner = &h.region;
    let both = |p| cone(p).min(partner(p));
    let either = |p| cone(p).max(partner(p));
    let c_less = |p| cone(p).min(-partner(p));
    let h_less = |p| partner(p).min(-cone(p));
    let runs: [Run<'_>; 6] = [
        ("c ∩ h", intersect(c, &h.body, tol()), common, &both),
        ("h ∩ c", intersect(&h.body, c, tol()), common, &both),
        ("c ∪ h", union(c, &h.body, tol()), vc + vh - common, &either),
        ("h ∪ c", union(&h.body, c, tol()), vc + vh - common, &either),
        ("c ∖ h", subtract(c, &h.body, tol()), vc - common, &c_less),
        ("h ∖ c", subtract(&h.body, c, tol()), vh - common, &h_less),
    ];
    for (op, result, want, region) in runs {
        let what = format!("{what}, {}, {op}", h.name);
        match result {
            Ok(BooleanResult::Body(b)) => {
                membership::holds_short_of_tier_3_prime(&what, &b.body, want, region, lattice, 6);
            }
            Ok(BooleanResult::Empty) => assert!(want.abs() < 1e-12, "{what}: empty, not {want}"),
            Err(e) => panic!("{what}: {e:?}"),
        }
    }
}

/// **A cone's tip resting on a curved face keeps both solids whole**: the
/// 45° cone and a wedge of the 30° one, under each partner of [`resting`],
/// standing straight above the tip and leaned `0.5`, where the partner's
/// tangent plane at the apex is within 17° of the 45° cone's side.
#[test]
fn a_cone_tip_resting_on_a_curved_face_keeps_both_whole() {
    for (alpha, turn) in [(45.0, Turn::Whole), (30.0, Turn::Wedge)] {
        for tilt in [0.0, 0.5] {
            for partner in resting(tilt, 0.0) {
                // A wedge's corner and an edge through it are a vertex pair
                // the cone's fan does not read (`VertexPairAtConeApex`).
                if matches!(turn, Turn::Wedge) && partner.name == ON_EDGE {
                    continue;
                }
                let what = format!("{alpha}°, {turn:?}, tilt {tilt}");
                six(&what, (alpha, turn), &partner, 0.0);
            }
        }
    }
}

/// **Two tips on one curved face, in one operation**: the 30° cone and its
/// image half round the partner's spine, one operand of two solids, against
/// the ball and the rod between them.
#[test]
fn two_cone_tips_resting_on_one_curved_face_keep_all_whole() {
    let alpha = 30.0;
    for tilt in [0.0, 0.5] {
        for partner in resting(tilt, 0.0).into_iter().take(2) {
            let c = NORTH + toward(tilt) * R;
            let half = Affine3::rotation_about_axis(c, Vec3::unit_z(), PI);
            let one = cone(alpha, Turn::Whole);
            let two = moved("the far cone", &one, &half);
            let both = union(&one, &two, tol()).unwrap();
            let near = the_cone(alpha, Turn::Whole);
            let far = the_cone(alpha, Turn::Whole);
            let pair = Partner {
                name: "two cones".to_owned(),
                body: both.body().unwrap().body.clone(),
                volume: 2.0 * cone_volume(alpha, Turn::Whole),
                region: Box::new(move |p| near(p).max(far(half.transform_point(p)))),
            };
            six_of(&format!("two tips, tilt {tilt}"), &pair, &partner, 0.0);
        }
    }
}

/// **A touch at an apex no face holds is out of the face**: the 45° cone cut
/// off at height 0.9, each partner's surface through the tip that is no
/// longer there.
#[test]
fn a_frustum_under_a_surface_through_its_missing_tip_keeps_both_whole() {
    let alpha = 45.0;
    let top = brick(Point3::new(-3.0, 0.9, -3.0), Point3::new(3.0, 3.0, 3.0));
    let whole = the_cone(alpha, Turn::Whole);
    let frustum = Partner {
        name: "a frustum".to_owned(),
        body: finished(
            "the frustum",
            cut("top", &cone(alpha, Turn::Whole), &top),
            tol(),
        ),
        volume: cone_volume(alpha, Turn::Whole) * (1.0 - 1e-3),
        region: Box::new(move |p| whole(p).min(0.9 - p.y)),
    };
    for partner in resting(0.3, 0.0).into_iter().take(2) {
        six_of("a missing tip", &frustum, &partner, 0.0);
    }
}

/// **The contact is the pose's distance, not its square.** A partner
/// `0.9ε` off the tip, either way, touches it. At ε 1e-6 one
/// `(1 − 6·10⁻⁷)ε` off touches it too, where the residual the sweep reads a
/// vertex by on a wall of radius `R`, `d + d²/2R` at a distance `d`, stands
/// past ε: read by it the ball and the rod refused in band. At a smaller ε
/// that excess is below the coordinates' rounding, and is not asked.
#[test]
fn a_cone_tip_within_the_band_of_a_curved_face_rests_on_it() {
    let eps = tol().eps();
    let mut offs = vec![0.9, -0.9];
    if eps >= 1e-6 {
        offs.push(1.0 - 6e-7);
    } else {
        test_utils::vacuity::clause_not_asked(
            "a_cone_tip_within_the_band_of_a_curved_face_rests_on_it",
            "the tip a part in 10⁶ short of the band's edge",
            "the residual's excess there is below rounding at this ε",
        );
    }
    for k in offs {
        // Off the second cone the wrap edge's roots at the tip do not settle.
        for partner in resting(0.3, k * eps)
            .into_iter()
            .filter(|p| p.name != SECOND)
        {
            let what = format!("{k}ε off");
            six(&what, (45.0, Turn::Whole), &partner, 0.0);
        }
    }
}

/// **A pit whose apex is on a bore**: the 30° cone standing in a block's
/// material with its tip on the wall of the block's bore, straight under
/// the bore's axis and leaned, whole and a wedge. It lies wholly in the
/// block.
#[test]
fn a_cone_tip_reaching_a_bore_from_the_material_builds_every_op() {
    let alpha = 30.0;
    for tilt in [0.0, 0.5] {
        let o = NORTH + toward(tilt) * R;
        let block = brick(Point3::new(-1.5, -0.5, -1.5), Point3::new(1.5, 2.5, 1.5));
        let bore = rod(Point2::new(o.x, o.y), R, -2.0, 2.0);
        let bored = Partner {
            name: "a bored block".to_owned(),
            body: finished("the bored block", cut("bore", &block, &bore), tol()),
            volume: 27.0 - PI * R * R * 3.0,
            region: Box::new(move |p: Point3<f64>| {
                (1.5 - p.x.abs())
                    .min(1.5 - (p.y - 1.0).abs())
                    .min(1.5 - p.z.abs())
                    .min((p.x - o.x).hypot(p.y - o.y) - R)
            }),
        };
        for turn in [Turn::Whole, Turn::Wedge] {
            let what = format!("tilt {tilt}, {turn:?}");
            six(&what, (alpha, turn), &bored, cone_volume(alpha, turn));
        }
    }
}

/// **A tip on a spline wall still refuses by name**, whatever the op: the
/// pierce holds a spline face's normal on the value channel, so it hands
/// the cone's corner no plane to be subdivided by and reads no side of the
/// rulings between its bounds
/// (`work/splitdoor/a-cones-tip-touching-a-spline-wall-refuses-for-want-of-a-tangent-plane-datum.md`).
/// The wall is flat: the square loft's side `y = 1`, the cone wholly under
/// it.
#[test]
fn a_cone_tip_on_a_spline_wall_refuses_naming_the_wall() {
    let square = || {
        profile::ProfileLoop::polygon(
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .into_iter()
                .map(|(x, y)| Point2::new(x, y)),
        )
    };
    let loft = sweep::loft_body::<f64>(
        &[vec![square()], vec![square()], vec![square()]],
        &sweep::test_support::stacked_at(&[-1.0, 0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft skins")
    .body
    .into_body();
    let up = Affine3::translation(Vec3::new(0.0, 2.0, 0.0));
    let wall = moved("the loft", &loft, &up);
    let c = cone(45.0, Turn::Whole);
    for (op, r) in [
        ("c ∪ w", union(&c, &wall, tol())),
        ("c ∩ w", intersect(&c, &wall, tol())),
        ("c ∖ w", subtract(&c, &wall, tol())),
        ("w ∖ c", subtract(&wall, &c, tol())),
    ] {
        assert!(
            matches!(
                r,
                Err(BooleanError::CurvedBooleanUnsupported {
                    kind: geom::SurfaceKind::Nurbs,
                    ..
                })
            ),
            "{op}: {r:?}"
        );
    }
}
