//! **A cylinder face's walk window is decided from the face** ([`window_of`]):
//! a wall patch whose bottom rim is an ellipse (a curved chart image)
//! takes its loop's span where the face is its loop's bounded side, and
//! every point of the face lies in it; the same loop with the face on its
//! complement takes the whole turn.

use super::{Which, window_of};
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_tilted, set_sheet_sense};
use geom_core::{Point3, Tol};

const TURN: f64 = core::f64::consts::TAU;

/// The bottom rim's height at azimuth `u`: the plane through the rim's
/// ends tilted by `tilt` ([`cyl_wall_sheet_tilted`]).
fn bottom(frame: &CylFrame, (u0, u1): (f64, f64), v0: f64, tilt: f64, u: f64) -> f64 {
    let (half, mid) = (0.5 * (u1 - u0), 0.5 * (u0 + u1));
    v0 + tilt * frame.radius * ((u - mid).cos() - half.cos())
}

/// One case as `every_case!` hands it over: what it is, the wall's frame,
/// span and tilt, and whether the face is its loop's bounded side.
struct Case {
    what: String,
    frame: CylFrame,
    us: (f64, f64),
    vs: (f64, f64),
    tilt: f64,
    bounded: bool,
    /// The window's `u` and `v` ranges.
    u: (f64, f64),
    v: (f64, f64),
    /// The face's chart: origin, `u_ref`, `v_ref`, axis, each read at
    /// its bracket's middle.
    chart: [[f64; 3]; 4],
}

/// **Every case, on the face's bounded side or on its complement**, at
/// the scalar `$t`, each handed to `$check`. Its side is read apart from
/// the window door: the winding of the patch's middle about the loop's
/// chart images, sampled densely at `f64`, against the face's sense.
///
/// The faces are walls of three frames (one upright, one tilted and off
/// the origin, one thin with its axis across `z`), four spans (one
/// crossing the seam, one of nearly a turn, one of `1e4·ε` rad) and three
/// tilts of the bottom rim (`0`, a circle; `0.3` and `−2`, ellipses).
/// Each is built with its sense against the chart normal and reverted,
/// which puts it on the patch's side whatever its rim. With `$complement`
/// its sense bit alone is then flipped, which puts the face on the other
/// side of the same loop.
macro_rules! every_case {
    ($t:ty, $lane:expr, $complement:expr, $check:expr) => {{
        type T = $t;
        let lane: &str = $lane;
        let tol = Tol::witness();
        let mid = |x: T| {
            let (lo, hi) = geom_core::CertifiedEnclosure::certified_bracket(x)
                .expect("a certified coordinate");
            0.5 * (lo + hi)
        };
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
        // The short span is `1e4·ε` rad: `1e-5` at ε 1e-9, its arc `500·ε`
        // long on the thin frame.
        let short = 1e4 * tol.eps();
        let spans = [(0.3, 1.9), (5.8, 6.9), (-3.0, 3.0), (6.0, 6.0 + short)];
        for (fi, frame) in frames.into_iter().enumerate() {
            for us in spans {
                for tilt in [0.0, 0.3, -2.0] {
                    let what = format!("{lane} frame {fi} u {us:?} tilt {tilt}");
                    let vs = (-0.3, 6.5 * frame.radius + 0.8);
                    let mut body = crate::Body::<T>::new();
                    let (face, _) =
                        cyl_wall_sheet_tilted(&mut body, frame, CylKey::OnSeed, us, vs, tilt, tol);
                    crate::pcurves::mint_pcurves(&mut body, tol).expect("the sheet's rows mint");
                    set_sheet_sense(
                        &mut body,
                        face,
                        geom_brep::FaceSense::of_same_sense(false),
                        tol,
                    );
                    let mut body = body.revert().expect("the sheet reverts");
                    if $complement {
                        let sense = body.proven_face(face).sense();
                        body.set_face_sense(face, !sense)
                            .expect("the face's sense flips");
                    }
                    let steps = crate::cover::face_window_steps(&body, face);
                    let curved =
                        steps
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
                        tilt != 0.0,
                        "{what}: a tilted rim is a curved image"
                    );
                    // The loop's chart polygon, each image at 64 places.
                    let mut ring: Vec<(f64, f64)> = Vec::new();
                    for step in steps.iter().flat_map(|l| l.steps.iter()) {
                        let ((t0, t1), image, forward) =
                            step.as_ref().expect("every step has an image");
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
                    let inside = (0.5 * (lo + hi), 0.5 * (vs.0 + vs.1));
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
                    let w = window_of(&body, face, Which::First, None)
                        .unwrap_or_else(|e| panic!("{what}: a window: {e:?}"));
                    let Ok(geom::Surface::Cylinder { frame: c, .. }) =
                        body.proven_face(face).surface()
                    else {
                        panic!("{what}: a cylinder face");
                    };
                    let three = |p: geom_core::Vec3<T>| [mid(p.x), mid(p.y), mid(p.z)];
                    let o = c.origin();
                    $check(Case {
                        what,
                        frame,
                        us,
                        vs,
                        tilt,
                        bounded: (winding > 0.5) == along,
                        u: w.u,
                        v: w.v,
                        chart: [
                            [mid(o.x), mid(o.y), mid(o.z)],
                            three(c.u_ref()),
                            three(c.v_ref()),
                            three(c.axis()),
                        ],
                    });
                }
            }
        }
    }};
}

/// Every sampled point of the face lies in the window.
fn holds_every_point(c: &Case) {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let [o, x, y, k] = c.chart;
    let (nu, nv) = (64, 8);
    for i in 0..=nu {
        let u = c.us.0 + (c.us.1 - c.us.0) * f64::from(i) / f64::from(nu);
        let vb = bottom(&c.frame, c.us, c.vs.0, c.tilt, u);
        for j in 0..=nv {
            let v = vb + (c.vs.1 - vb) * f64::from(j) / f64::from(nv);
            let p: Point3<f64> = c.frame.at(u, v);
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
/// at `f64` and at `Interval`. Red if the window is cut short of the face
/// at either end or along the axis, or if a face whose loop holds an
/// ellipse image takes the whole turn (its side undecided).
#[test]
fn a_cylinder_window_holds_a_face_with_a_curved_rim() {
    let check = |c: Case| {
        assert!(c.bounded, "{}: the face is its loop's bounded side", c.what);
        assert!(
            c.u.1 - c.u.0 < TURN,
            "{}: the window is the loop's span, not the turn: {:?}",
            c.what,
            c.u
        );
        holds_every_point(&c);
    };
    every_case!(f64, "f64", false, check);
    every_case!(geom_core::Interval, "Interval", false, check);
}

/// **The same loops with each face on its complement take the whole
/// turn**, at `f64` and at `Interval`: the face's sense bit alone is
/// flipped, so the hull of the loop's images holds none of the face's
/// far side. Red if the window door presumes a face is its loop's bounded
/// side without reading it.
#[test]
fn a_cylinder_face_on_its_loops_complement_takes_the_whole_turn() {
    let check = |c: Case| {
        assert!(!c.bounded, "{}: the face is its loop's complement", c.what);
        assert!(
            c.u.1 - c.u.0 >= TURN,
            "{}: the complement takes the whole turn: {:?}",
            c.what,
            c.u
        );
    };
    every_case!(f64, "f64", true, check);
    every_case!(geom_core::Interval, "Interval", true, check);
}
