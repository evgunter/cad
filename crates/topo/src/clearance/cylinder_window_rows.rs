//! **A cylinder face's walk window is decided from the face** ([`window_of`]):
//! a wall patch whose bottom rim is an ellipse (a curved chart image)
//! takes its loop's span where the face is its loop's bounded side, and
//! every point of the face lies in it; the same loop with the face on its
//! complement takes the whole turn, under either sense and far up the
//! axis.

use super::{Which, window_of};
use crate::injective::TURN;
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_tilted, set_sheet_sense};
use geom_core::{Point3, Tol};

/// The bottom rim's height at azimuth `u`: the plane through the rim's
/// ends tilted by `tilt`, as [`cyl_wall_sheet_tilted`] documents it. It is
/// spelled from that statement, not from the body, so the points it gives
/// are the face's by construction and not by the door's own images.
fn bottom(frame: &CylFrame, (u0, u1): (f64, f64), v0: f64, tilt: f64, u: f64) -> f64 {
    let (half, mid) = (0.5 * (u1 - u0), 0.5 * (u0 + u1));
    v0 + tilt * frame.radius * ((u - mid).cos() - half.cos())
}

/// A wall to build: its frame, span, heights and rim tilt.
#[derive(Clone, Copy)]
struct Wall {
    frame: CylFrame,
    us: (f64, f64),
    vs: (f64, f64),
    tilt: f64,
}

/// The walls whose window is their span: three frames (one upright, one
/// tilted and off the origin, one thin with its axis across `z`), four
/// spans (one crossing the seam, one of nearly a turn, one of `1e4·ε`
/// rad, its arc `500·ε` long on the thin frame) and three rim tilts (`0`,
/// a circle; `0.3` and `−2`, ellipses); and one rim rising nearly to the
/// top, which the curved reading decides only at its pieces' count.
fn walls(eps: f64) -> Vec<Wall> {
    let frames = [
        CylFrame::canonical(0.7),
        CylFrame {
            origin: Point3::new(0.3, -1.2, 0.5),
            ..CylFrame::tilted(0.7, 0.9)
        },
        CylFrame {
            origin: Point3::new(-2.0, 0.1, 0.0),
            ..CylFrame::tilted(0.05, core::f64::consts::FRAC_PI_2)
        },
    ];
    let spans = [(0.3, 1.9), (5.8, 6.9), (-3.0, 3.0), (6.0, 6.0 + 1e4 * eps)];
    let mut out = Vec::new();
    for frame in frames {
        for us in spans {
            for tilt in [0.0, 0.3, -2.0] {
                let vs = (-0.3, 6.5 * frame.radius + 0.8);
                out.push(Wall {
                    frame,
                    us,
                    vs,
                    tilt,
                });
            }
        }
    }
    // A rim that rises to within `0.21` of the wall's top (`3` high) at
    // its middle: its area is near its chords' slack, and it decides at `cover`'s 16
    // pieces (`PIECES`) and not at 4.
    out.push(Wall {
        frame: CylFrame::canonical(0.7),
        us: (-3.0, 3.0),
        vs: (-0.3, 2.7),
        tilt: 2.0,
    });
    out
}

/// Thin walls far up the axis, where the loop's area is small beside
/// its corners' distance from the chart's origin: radius 50, 100 and 940
/// up (a rim's centre with its radius inside the session box, as the
/// session-box door reads it at the least ε), a span of `30·ε` rad (an arc of `1500·ε`) and a height of `100·ε`,
/// the rim straight or tilted `0.3`. At ε 1e-9 that is the second
/// review's wall, `3e-8` rad by `1e-7` m.
fn far_thin_walls(eps: f64) -> Vec<Wall> {
    let mut out = Vec::new();
    for far in [100.0, 940.0] {
        for tilt in [0.0, 0.3] {
            out.push(Wall {
                frame: CylFrame::canonical(50.0),
                us: (3.0, 3.0 + 30.0 * eps),
                vs: (far, far + 100.0 * eps),
                tilt,
            });
        }
    }
    out
}

/// One case as `case!` reads it: the wall, whether the face is its loop's
/// bounded side, the window, and the face's chart.
struct Case {
    what: String,
    wall: Wall,
    bounded: bool,
    /// The window's `u` and `v` ranges.
    u: (f64, f64),
    v: (f64, f64),
    /// The face's chart: origin, `u_ref`, `v_ref`, axis, each read at
    /// its bracket's middle.
    chart: [[f64; 3]; 4],
}

/// **One wall at the scalar `$t`**, its face on the patch's side of its
/// loop or, with `$complement`, on the other. It is built with its sense
/// against the chart normal, which is the patch's side whatever its rim,
/// and with `$revert` reverted, which keeps the side and turns the sense;
/// with `$complement` its sense bit alone is then flipped. So the patch's
/// side and the complement each come with either sense.
///
/// Its side is read apart from the window door: the winding of the
/// patch's middle about the loop's chart images, sampled at `f64`,
/// against the face's sense. A macro over the two scalars rather than a
/// function generic in one: a function would carry the window door's
/// bound on its scalar, a compound one the bounds gate holds to a ruling.
macro_rules! case {
    ($t:ty, $lane:expr, $wall:expr, $complement:expr, $revert:expr) => {{
        type T = $t;
        let (wall, complement, revert): (Wall, bool, bool) = ($wall, $complement, $revert);
        let tol = Tol::witness();
        let mid = |x: T| {
            let (lo, hi) = geom_core::CertifiedEnclosure::certified_bracket(x)
                .expect("a certified coordinate")
                .pair();
            0.5 * (lo + hi)
        };
        let what = format!(
            "{} r {} u {:?} v {:?} tilt {} complement {complement} revert {revert}",
            $lane, wall.frame.radius, wall.us, wall.vs, wall.tilt
        );
        let mut body = crate::Body::<T>::new();
        let (face, _) = cyl_wall_sheet_tilted(
            &mut body,
            wall.frame,
            CylKey::OnSeed,
            wall.us,
            wall.vs,
            wall.tilt,
            tol,
        );
        crate::pcurves::mint_pcurves(&mut body, tol).expect("the sheet's rows mint");
        set_sheet_sense(
            &mut body,
            face,
            geom_brep::FaceSense::of_same_sense(false),
            tol,
        );
        let mut body = if revert {
            body.revert().expect("the sheet reverts")
        } else {
            body
        };
        if complement {
            let sense = body.proven_face(face).sense();
            body.set_face_sense(face, !sense)
                .expect("the face's sense flips");
        }
        let steps = crate::cover::face_window_steps(&body, face);
        let curved = steps
            .iter()
            .flat_map(|l| l.steps.iter())
            .flatten()
            .any(|(_, image, _)| {
                image.iso_line_form().is_none()
                    && image.iso_arc_segment().is_none()
                    && image.harmonic_rates().is_some_and(|(a, b, _)| {
                        [a.x, a.y, b.x, b.y].into_iter().any(|x| mid(x) != 0.0)
                    })
            });
        assert_eq!(
            curved,
            wall.tilt != 0.0,
            "{what}: a tilted rim is a curved image"
        );
        // The loop's chart polygon, each image at 64 places, about a
        // point inside the patch.
        let mut ring: Vec<(f64, f64)> = Vec::new();
        for step in steps.iter().flat_map(|l| l.steps.iter()) {
            let ((t0, t1), image, forward) = step.as_ref().expect("every step has an image");
            let mut at: Vec<(f64, f64)> = (0..=64)
                .map(|k| {
                    let t = *t0
                        + (*t1 - *t0) * <T as geom_core::Real>::integer(k)
                            / <T as geom_core::Real>::integer(64);
                    let p = image.eval(t);
                    (mid(p.x), mid(p.y))
                })
                .collect();
            if !forward {
                at.reverse();
            }
            ring.extend(at);
        }
        let (lo, hi) = ring
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p.0), h.max(p.0)));
        // Halfway up from the rim at the span's middle: inside the patch
        // whatever its rim's tilt.
        let middle = 0.5 * (wall.us.0 + wall.us.1);
        let rim = bottom(&wall.frame, wall.us, wall.vs.0, wall.tilt, middle);
        let inside = (0.5 * (lo + hi), 0.5 * (rim + wall.vs.1));
        let winding = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(p, q)| {
                let a = (p.0 - inside.0, p.1 - inside.1);
                let b = (q.0 - inside.0, q.1 - inside.1);
                (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1)
            })
            .sum::<f64>()
            / TURN;
        let along = body.proven_face(face).sense().same_sense();
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap_or_else(|e| panic!("{what}: a window: {e:?}"));
        let Ok(geom::Surface::Cylinder { frame: c, .. }) = body.proven_face(face).surface() else {
            panic!("{what}: a cylinder face");
        };
        let three = |p: geom_core::Vec3<T>| [mid(p.x), mid(p.y), mid(p.z)];
        let o = c.origin();
        Case {
            what,
            wall,
            bounded: (winding > 0.5) == along,
            u: w.u,
            v: w.v,
            chart: [
                [mid(o.x), mid(o.y), mid(o.z)],
                three(c.u_ref()),
                three(c.v_ref()),
                three(c.axis()),
            ],
        }
    }};
}

/// Every case of `walls`, both senses, at `f64` and at `Interval`.
macro_rules! every_case {
    ($walls:expr, $complement:expr) => {{
        let mut out = Vec::new();
        for wall in $walls {
            for revert in [true, false] {
                out.push(case!(f64, "f64", wall, $complement, revert));
                out.push(case!(
                    geom_core::Interval,
                    "Interval",
                    wall,
                    $complement,
                    revert
                ));
            }
        }
        out
    }};
}

/// Every sampled point of the face lies in the window.
fn holds_every_point(c: &Case) {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let [o, x, y, k] = c.chart;
    let Wall {
        frame,
        us,
        vs,
        tilt,
    } = c.wall;
    let (nu, nv) = (64, 8);
    for i in 0..=nu {
        let u = us.0 + (us.1 - us.0) * f64::from(i) / f64::from(nu);
        let vb = bottom(&frame, us, vs.0, tilt, u);
        for j in 0..=nv {
            let v = vb + (vs.1 - vb) * f64::from(j) / f64::from(nv);
            let p: Point3<f64> = frame.at(u, v);
            let d = [p.x - o[0], p.y - o[1], p.z - o[2]];
            let az = dot(d, y).atan2(dot(d, x));
            let lifted = az + ((c.u.0 - az) / TURN).ceil() * TURN;
            let h = dot(d, k) / dot(k, k);
            assert!(
                lifted <= c.u.1 && c.v.0 <= h && h <= c.v.1,
                "{}: the face's point at (u {u}, v {v}) reads (u {lifted}, v {h}), outside \
                 the window {:?} × {:?}",
                c.what,
                c.u,
                c.v
            );
        }
    }
}

/// **Every point of a cylinder patch on its loop's bounded side lies in
/// its window, and a curved rim keeps the window to the loop's span**,
/// at `f64` and at `Interval`, under either sense. Red if the window is
/// cut short of the face at either end or along the axis, or if a face
/// whose loop holds an ellipse image takes the whole turn (its side
/// undecided), with its sense along the chart normal or against it.
/// Slow (about 0.26 s); the thin-wall row below is its fast witness.
#[test]
fn a_cylinder_window_holds_a_face_with_a_curved_rim() {
    let tol = Tol::witness();
    for c in every_case!(walls(tol.eps()), false) {
        assert!(c.bounded, "{}: the face is its loop's bounded side", c.what);
        assert!(
            c.u.1 - c.u.0 < TURN,
            "{}: the window is the loop's span, not the turn: {:?}",
            c.what,
            c.u
        );
        holds_every_point(&c);
    }
}

/// **The same loops with each face on its complement take the whole
/// turn**, at `f64` and at `Interval`, under either sense: the face's
/// sense bit alone is flipped, so the hull of the loop's images holds
/// none of the face's far side. Red if the window door presumes a face
/// is its loop's bounded side without reading it. Slow (about 0.29 s);
/// the thin-wall row below is its fast witness.
#[test]
fn a_cylinder_face_on_its_loops_complement_takes_the_whole_turn() {
    let tol = Tol::witness();
    for c in every_case!(walls(tol.eps()), true) {
        complement_takes_the_turn(&c);
    }
}

fn complement_takes_the_turn(c: &Case) {
    assert!(!c.bounded, "{}: the face is its loop's complement", c.what);
    assert!(
        c.u.1 - c.u.0 >= TURN,
        "{}: the complement takes the whole turn: {:?}",
        c.what,
        c.u
    );
}

/// **A thin wall far up the axis on its loop's bounded side lies in its
/// window, a narrow one, and on its complement takes the whole turn**,
/// at `f64` and at `Interval`, under either sense. Red if the window
/// door reads the loop's area about the chart's origin (a thin
/// complement wall 100 m up then reads as bounded at `f64`), trusts a
/// sense without the area, or reads no side for a sense against the
/// chart normal.
#[test]
fn a_thin_wall_far_up_the_axis_lies_in_its_window() {
    let tol = Tol::witness();
    for c in every_case!(far_thin_walls(tol.eps()), false) {
        assert!(c.bounded, "{}: the face is its loop's bounded side", c.what);
        assert!(
            c.u.1 - c.u.0 < TURN,
            "{}: the window is the loop's span, not the turn: {:?}",
            c.what,
            c.u
        );
        holds_every_point(&c);
    }
    for c in every_case!(far_thin_walls(tol.eps()), true) {
        complement_takes_the_turn(&c);
    }
}
