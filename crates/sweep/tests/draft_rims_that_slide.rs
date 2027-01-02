//! **`topo::draft_faces` on rims that move far for their size, and on ones
//! that hardly move** (`docs/DRAFT-DESIGN.md`).
//!
//! A turned wall moves a hole's rim by any amount: by nothing where the
//! pivot is at the hole, and past the rim's own width where the hole is
//! small and far from the pivot. Neither says anything about whether the
//! drafted solid is sound. The rows here ask a closed form for that.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use sweep::test_support::{ball_poled_y, extruded, sketch_at};
use test_utils::fuzz::Rng;
use topo::{Body, DraftError, FaceKey, NeighbourLimit, draft_faces};

use geom_core::{Point2, Vec3};

use super::draft_curved_neighbours::{along_x, bar, ends, volume_is, with};
use super::draft_plane_walls::keys;
use crate::common::draft_scene::{
    DEG, Done, Lane, at_rest, block, boxed, facing, from_level, less, rect, slab, tol,
};

/// A round tool of radius `r` in the block's `x = 4` wall: its axis meets
/// the wall at `(4, y, z)` and leans `(b, c)` for each 1 along `x`, and it
/// runs from `x = from` to `x = to`.
#[derive(Clone, Copy, Debug)]
struct Round {
    r: f64,
    at: (f64, f64),
    lean: (f64, f64),
    from: f64,
    to: f64,
}

impl Round {
    fn point(&self, x: f64) -> [f64; 3] {
        let along = x - 4.0;
        [
            x,
            self.at.0 + self.lean.0 * along,
            self.at.1 + self.lean.1 * along,
        ]
    }

    fn body<T: Lane>(&self) -> Body<T> {
        bar(self.point(self.from), self.point(self.to), self.r)
    }

    /// Where the axis meets the wall turned by `angle` about the level line
    /// at `z0`, as its `x`.
    fn meets(&self, z0: f64, angle: f64) -> f64 {
        // x − 4 = −(z − z0)·tan α, with z on the axis at x.
        let t = angle.tan();
        4.0 - (self.at.1 - z0) * t / (1.0 + self.lean.1 * t)
    }

    /// What the tool holds between `x = from` and that wall.
    fn holds(&self, z0: f64, angle: f64) -> f64 {
        let stride = (1.0 + self.lean.0.powi(2) + self.lean.1.powi(2)).sqrt();
        PI * self.r * self.r * (self.meets(z0, angle) - self.from) * stride
    }

    /// What it holds between that wall and `x = to`.
    fn stands_out(&self, z0: f64, angle: f64) -> f64 {
        let whole = Self {
            from: self.to,
            ..*self
        };
        -whole.holds(z0, angle)
    }

    /// Whether the rim on that wall stands `margin` inside it, and between
    /// the tool's two flat ends.
    fn sound(&self, z0: f64, angle: f64, margin: f64) -> bool {
        let t = angle.tan();
        let along = [1.0, self.lean.0, self.lean.1];
        let length = along.iter().map(|a| a * a).sum::<f64>().sqrt();
        let axis = along.map(|a| a / length);
        // Two directions across the axis.
        let u = {
            let k = (1.0 - axis[1] * axis[1]).sqrt();
            [
                -axis[0] * axis[1] / k,
                (1.0 - axis[1] * axis[1]) / k,
                -axis[2] * axis[1] / k,
            ]
        };
        let v = [
            axis[1] * u[2] - axis[2] * u[1],
            axis[2] * u[0] - axis[0] * u[2],
            axis[0] * u[1] - axis[1] * u[0],
        ];
        let ends = [self.point(self.from), self.point(self.to)];
        (0..90).all(|k| {
            let (s, c) = (TAU * f64::from(k) / 90.0).sin_cos();
            let q: [f64; 3] =
                core::array::from_fn(|i| self.point(4.0)[i] + self.r * (c * u[i] + s * v[i]));
            // Along the axis from `q` to (x − 4) + (z − z0)·t = 0.
            let off = (q[0] - 4.0) + (q[2] - z0) * t;
            let on = -off / (axis[0] + axis[2] * t);
            let p: [f64; 3] = core::array::from_fn(|i| q[i] + axis[i] * on);
            let past = |end: [f64; 3]| (0..3).map(|i| (p[i] - end[i]) * axis[i]).sum::<f64>();
            (margin..=3.0 - margin).contains(&p[1])
                && (margin..=2.0 - margin).contains(&p[2])
                && past(ends[0]) > margin
                && past(ends[1]) < -margin
        })
    }
}

/// What the block holds with that wall turned.
fn block_holds(z0: f64, angle: f64) -> f64 {
    24.0 - 3.0 * angle.tan() * (2.0 - 2.0 * z0)
}

/// Drafts the `x = 4` wall of `operand` and holds the result to `want`.
#[track_caller]
fn drafts<T: Lane>(operand: &Done<T>, z0: f64, degrees: f64, want: f64, what: &str) {
    let wall = ends(operand)[0];
    let out = draft_faces(operand, &[wall], from_level(z0, degrees * DEG), tol())
        .unwrap_or_else(|e| panic!("{what}, pivot {z0}, {degrees} degrees: {e}\n{e:?}"));
    volume_is::<T>(&out.body, want);
    assert_eq!(keys::<T>(operand), keys::<T>(&out.body));
}

/// **A small angle drafts a holed wall as a large one does**: a level hole
/// square to the wall, the pivot at its axis, near it and far from it.
fn small_angles<T: Lane>() {
    for r in [0.06, 0.5] {
        let hole = Round {
            r,
            at: (1.5, 1.0),
            lean: (0.0, 0.0),
            from: 0.0,
            to: 5.0,
        };
        let through = Round { from: -1.0, ..hole };
        let operand = at_rest::<T>(less(block(), through.body()));
        for (z0, degrees) in [
            (1.0, 0.01),
            (1.0, -0.5),
            (1.0, 2.0),
            (1.2, 0.05),
            (1.2, -1.0),
            (0.0, 0.01),
            (0.0, 0.3),
            (0.0, -2.0),
        ] {
            let angle = degrees * DEG;
            let want = block_holds(z0, angle) - hole.holds(z0, angle);
            drafts::<T>(&operand, z0, degrees, want, &format!("radius {r}"));
        }
    }
}

#[test]
fn a_small_angle_drafts_a_holed_wall() {
    small_angles::<f64>();
}

#[test]
fn a_small_angle_drafts_a_holed_wall_at_interval() {
    small_angles::<geom_core::Interval>();
}

/// **A turn as small as ε drafts a holed wall too.** The new edge's corner, or
/// its far side, is then within ε of the rim of the ball that its section was
/// read over, and which side of it is no question of the wall's.
fn angles_about_epsilon<T: Lane>(bores: &[(f64, [f64; 3], [f64; 3])]) {
    let cube = || boxed::<T>((0.0, 4.0), (0.0, 4.0), (0.0, 4.0));
    let eps = tol().eps();
    for &(r, from, to) in bores {
        let run = (0..3)
            .map(|k| (from[k] - to[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        // Every bore meets the wall at `z = 2`, 1 above the pivot.
        let mouth = PI * r * r * run / (from[0] - to[0]);
        let held = |angle: f64| 64.0 - mouth * 4.0 - (16.0 - mouth) * angle;
        let operand = at_rest::<T>(less(cube(), bar(from, to, r)));
        for turn in [0.5, 1.0, 2.0, 3.0, 5.0, 8.0] {
            for angle in [turn * eps, -turn * eps] {
                let what = format!("radius {r}, by {turn} ε");
                drafts::<T>(&operand, 1.0, angle / DEG, held(angle), &what);
            }
        }
    }
}

/// A wide bore square to the wall.
const WIDE: (f64, [f64; 3], [f64; 3]) = (0.7, [5.0, 2.0, 2.0], [-3.0, 2.0, 2.0]);
/// Thin ones that lean. The first has its corners at the far ends of its rim,
/// and the second has them beside the near sides, so that the far ends are
/// past them.
const THIN: [(f64, [f64; 3], [f64; 3]); 2] = [
    (0.01, [5.0, 2.0, 2.3], [-3.0, 2.0, -0.1]),
    (0.01, [5.0, 2.01, 2.3], [-3.0, 1.93, -0.1]),
];

#[test]
fn an_angle_about_epsilon_drafts_a_holed_wall() {
    angles_about_epsilon::<f64>(&[WIDE, THIN[0], THIN[1]]);
}

/// The thin ones' edges do not certify at the least ε, where their enclosure
/// is as wide as ε is.
#[test]
fn an_angle_about_epsilon_drafts_a_holed_wall_at_interval() {
    angles_about_epsilon::<geom_core::Interval>(&[WIDE]);
}

/// **A rim that moves past its own width keeps its sense**: small pockets
/// that lean aside, far from the pivot, one square to the wall, and a
/// boss.
#[test]
fn a_rim_that_slides_past_its_own_width_drafts() {
    for (r, lean) in [(0.06, 0.0), (0.06, 0.6), (0.06, -1.2), (0.1, 1.2)] {
        let pocket = Round {
            r,
            at: (1.5, 1.0),
            lean: (lean, 0.0),
            from: 3.3,
            to: 6.0,
        };
        let operand = at_rest::<f64>(less(block(), pocket.body()));
        for degrees in [-14.0, -8.0, -3.0, 3.0, 8.0, 14.0] {
            let angle = degrees * DEG;
            assert!(pocket.sound(0.0, angle, 0.01));
            let want = block_holds(0.0, angle) - pocket.holds(0.0, angle);
            let what = format!("radius {r}, lean {lean}");
            drafts::<f64>(&operand, 0.0, degrees, want, &what);
        }
    }
    let boss = Round {
        r: 0.06,
        at: (1.5, 1.0),
        lean: (0.9, 0.2),
        from: 3.0,
        to: 6.0,
    };
    let operand = at_rest::<f64>(with(block(), boss.body()));
    for degrees in [-14.0, 14.0] {
        let angle = degrees * DEG;
        let want = block_holds(0.0, angle) + boss.stands_out(0.0, angle);
        drafts::<f64>(&operand, 0.0, degrees, want, "the boss");
    }
}

/// **Drafts drawn from a seed, against the formula, and every one that it
/// calls sound is served.** A refusal of a sound draft fails the row, and
/// is not left out of a count, since a kernel that refuses all it is asked
/// makes no wrong body. The angles and the radii are drawn by their order
/// of size, so that small ones come up.
#[test]
fn drafts_drawn_from_a_seed_are_served_where_the_formula_is_sound() {
    let mut rng = Rng::from_seed(11527);
    let (mut sound, mut slid) = (0, 0);
    for case in 0..24 {
        let mut size = |lo: f64, hi: f64| (rng.range(lo.ln(), hi.ln())).exp();
        let (r, big) = (size(0.04, 0.4), size(0.01, 14.0));
        let round = Round {
            r,
            at: (rng.range(0.8, 2.2), rng.range(0.6, 1.4)),
            lean: (rng.range(-0.6, 0.6), rng.range(-0.3, 0.3)),
            from: rng.range(2.6, 3.6),
            to: 5.6,
        };
        let adds = rng.range(0.0, 1.0) > 0.7;
        let body = if adds {
            with(block(), round.body())
        } else {
            less(block(), round.body())
        };
        let operand = at_rest::<f64>(body);
        for (sign, near) in [(1.0, true), (-1.0, false)] {
            let z0 = if near {
                round.at.1
            } else {
                rng.range(0.0, 2.0)
            };
            let degrees = sign * big;
            let angle = degrees * DEG;
            if !round.sound(z0, angle, 0.03) {
                continue;
            }
            sound += 1;
            slid += usize::from((round.meets(z0, angle) - 4.0).abs() > r);
            let moved = if adds {
                round.stands_out(z0, angle)
            } else {
                -round.holds(z0, angle)
            };
            let want = block_holds(z0, angle) + moved;
            drafts::<f64>(
                &operand,
                z0,
                degrees,
                want,
                &format!("case {case}, {round:?}"),
            );
        }
    }
    assert!(sound >= 30 && slid >= 2, "{sound} sound, {slid} slid past");
}

fn refusal(operand: &Done<f64>, walls: &[FaceKey], z0: f64, degrees: f64) -> DraftError<f64> {
    draft_faces(operand, walls, from_level(z0, degrees * DEG), tol()).unwrap_err()
}

/// The faces of `body` that are not flat.
fn round_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| topo::face_normal::face_plane(body, f).is_none())
        .collect()
}

/// **Two rims that run into each other on the wall** are told as the two
/// holes that the wall carries into each other.
#[test]
fn two_rims_that_meet_are_told_as_the_two_holes() {
    let low = Round {
        r: 0.2,
        at: (1.5, 0.8),
        lean: (0.0, 0.0),
        from: 3.0,
        to: 5.2,
    };
    let falls = Round {
        at: (1.5, 1.5),
        lean: (0.0, -0.6),
        from: 3.4,
        to: 4.4,
        ..low
    };
    let operand = at_rest::<f64>(less(less(block(), low.body()), falls.body()));
    let wall = ends(&operand)[0];
    let round = round_faces(&operand);
    let error = refusal(&operand, &[wall], 0.0, -26.0);
    assert!(
        matches!(error, DraftError::Interfere { wall: w, moved, other }
            if w == wall && round.contains(&moved) && round.contains(&other)),
        "{error:?}"
    );
}

/// **Two pockets that cross in front of the old wall**: their rims meet at
/// one angle and stand apart again at a larger one, where the two holes
/// cross behind the wall. Every edge is clear there, and the pair of round
/// faces alone says so.
#[test]
fn two_pockets_that_cross_behind_their_rims_refuse() {
    let aside = |side: f64| Round {
        r: 0.06,
        at: (1.5 + side * 0.3, 1.0),
        lean: (-side * 1.2, 0.0),
        from: 3.3,
        to: 6.5,
    };
    let operand = at_rest::<f64>(less(less(block(), aside(1.0).body()), aside(-1.0).body()));
    let wall = ends(&operand)[0];
    let round = round_faces(&operand);
    draft_faces(&operand, &[wall], from_level(0.0, -3.0 * DEG), tol()).unwrap();
    let error = refusal(&operand, &[wall], 0.0, -30.0);
    assert!(
        matches!(error, DraftError::Interfere { wall: w, moved, other }
            if w == wall && round.contains(&moved) && round.contains(&other)),
        "{error:?}"
    );
}

/// **Two faces that hold can grow into each other.** A rod comes round the
/// block's side and in front of the wall, clear of both. The wall turns out
/// over its end whole, so the wall meets nothing, and the block's side,
/// which only grew with it, is what the rod now runs through.
#[test]
fn a_side_that_grows_into_a_rod_refuses() {
    let arm = with(
        slab::<f64>(&[&rect((0.0, 1.0), (-1.0, 0.5))], (0.5, 1.5)),
        slab(&[&rect((0.0, 4.6), (-1.5, -1.0))], (0.5, 1.5)),
    );
    let rod = bar([4.3, -1.2, 1.0], [4.3, 1.0, 1.0], 0.1);
    let operand = at_rest::<f64>(with(with(block(), arm), rod));
    let wall = ends(&operand)[0];
    let side = facing(&operand, [0.0, -1.0, 0.0], [3.0, 0.0, 1.0]);
    draft_faces(&operand, &[wall], from_level(0.0, -5.0 * DEG), tol()).unwrap();
    let error = refusal(&operand, &[wall], 0.0, -30.0);
    assert!(
        matches!(error, DraftError::Interfere { wall: w, moved, other }
            if w == wall && [moved, other].contains(&side)),
        "{error:?}"
    );
}

/// **A wall that all but runs smoothly into a round** is told as that, with
/// the way through that works, and not as one that a smaller angle would
/// serve.
#[test]
fn a_wall_nearly_smooth_with_a_round_is_told_so() {
    // A quarter's bulge, and a thousandth of a thousandth off it.
    let quarter = (PI / 8.0).tan() * (1.0 - 1e-6);
    let at = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    let outline = vec![
        at(0.0, 0.0, 0.0),
        at(4.0, 0.0, 0.0),
        at(4.0, 2.5, quarter),
        at(3.5, 3.0, 0.0),
        at(0.0, 3.0, 0.0),
    ];
    let operand = at_rest::<f64>(extruded(
        sketch_at(0.0),
        vec![profile::test_support::bulge_loop(outline)],
        2.0,
        tol(),
    ));
    let wall = ends(&operand)[0];
    for degrees in [2.0, -2.0, 0.01] {
        let error = refusal(&operand, &[wall], 0.0, degrees);
        let said = error.to_string();
        assert!(
            matches!(
                error,
                DraftError::LeavesNeighbour { shallow: true, .. }
                    | DraftError::NeighbourTangent { .. }
            ) && said.contains("smoothly into")
                && said.contains("draft the wall first"),
            "{degrees}: {said}\n{error:?}"
        );
    }
}

/// **A rim that runs across a ball's seam**, or a corner that goes past
/// one, is told as the ball's limit, and not as two walls that run into each
/// other; the way through that it gives works.
#[test]
fn a_rim_across_a_balls_seam_is_told_as_the_seam() {
    let ball = ball_poled_y(0.53, Vec3::zero(), tol());
    let ball = along_x(&ball, [4.02, 2.85, 0.8]);
    let operand = at_rest::<f64>(less(block(), ball.clone()));
    let side = |body: &Body<f64>| facing(body, [0.0, 1.0, 0.0], [0.5, 3.0, 0.5]);
    let drafted_first = |degrees: f64| {
        let plain = at_rest::<f64>(block());
        let walls = [side(&plain)];
        let first = draft_faces(&plain, &walls, from_level(1.63, degrees * DEG), tol());
        let first: &Body<f64> = &first.unwrap().body;
        at_rest::<f64>(less(first.clone(), ball.clone()))
    };
    // Outward, the rim stops short of the seam.
    let out = draft_faces(
        &operand,
        &[side(&operand)],
        from_level(1.63, 12.0 * DEG),
        tol(),
    );
    let measured = |body: &Done<f64>| {
        topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure
            .closed
            .volume
    };
    volume_is::<f64>(&out.unwrap().body, measured(&drafted_first(12.0)));
    // Inward, it would run over it.
    let degrees = -12.0;
    let error = refusal(&operand, &[side(&operand)], 1.63, degrees);
    assert!(
        matches!(error, DraftError::NeighbourUnserved {
            wall,
            kind: geom::SurfaceKind::Sphere,
            why: NeighbourLimit::AcrossSeam,
            ..
        } if wall == side(&operand)),
        "{degrees}: {error:?}"
    );
    assert!(error.to_string().contains("draft the wall first"));
    drafted_first(degrees);
    // The wall comes in beside the bump's seam, and still crosses the ball.
    let ball = along_x(&ball_poled_y(0.32, Vec3::zero(), tol()), [4.05, 1.49, 0.92]);
    let operand = at_rest::<f64>(with(block(), ball));
    let wall = ends(&operand)[0];
    let error = refusal(&operand, &[wall], 1.65, -21.0);
    assert!(
        matches!(
            error,
            DraftError::NeighbourUnserved {
                why: NeighbourLimit::AcrossSeam,
                ..
            }
        ),
        "{error:?}"
    );
}
