//! **A cylinder face's walk window holds the face, whatever its rim's
//! shape** ([`window_of`]): a wall patch whose bottom rim is an ellipse
//! (a curved chart image) takes its loop's span, not the whole turn, and
//! every point of the face lies in it.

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

/// Every case's window, at the scalar `$t`: the faces whose rim is tilted
/// (an ellipse) and those whose rim is a circle, over three frames (one
/// upright, one tilted and off the origin, one thin with its axis across
/// `z`) and four spans (one crossing the seam, one of nearly a turn, one
/// of `1e4·ε` rad), each face read with its sense along the chart normal
/// and reverted.
macro_rules! read_every_case {
    ($t:ty, $lane:expr) => {{
        type T = $t;
        let lane: &str = $lane;
        let tol = Tol::witness();
        let mid = |x: T| {
            let (lo, hi) = geom_core::CertifiedEnclosure::certified_bracket(x)
                .expect("a certified frame coordinate");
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
                    for reverted in [false, true] {
                        let what =
                            format!("{lane} frame {fi} u {us:?} tilt {tilt} reverted {reverted}");
                        let vs = (-0.3, 6.5 * frame.radius + 0.8);
                        let mut body = crate::Body::<T>::new();
                        let (face, _) = cyl_wall_sheet_tilted(
                            &mut body,
                            frame,
                            CylKey::OnSeed,
                            us,
                            vs,
                            tilt,
                            tol,
                        );
                        crate::pcurves::mint_pcurves(&mut body, tol)
                            .expect("the sheet's rows mint");
                        set_sheet_sense(
                            &mut body,
                            face,
                            geom_brep::FaceSense::of_same_sense(!reverted),
                            tol,
                        );
                        let body = if reverted {
                            body.revert().expect("the sheet reverts")
                        } else {
                            body
                        };
                        let w = window_of(&body, face, Which::First, None)
                            .unwrap_or_else(|e| panic!("{what}: a window: {e:?}"));
                        let curved = crate::cover::face_window_steps(&body, face)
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
                        assert!(
                            w.u.1 - w.u.0 < TURN,
                            "{what}: the window is the loop's span, not the turn: {:?}",
                            w.u
                        );
                        let Ok(geom::Surface::Cylinder { frame: chart, .. }) =
                            body.proven_face(face).surface()
                        else {
                            panic!("{what}: a cylinder face");
                        };
                        let (o, x, y, k) = (
                            chart.origin().map(mid),
                            chart.u_ref().map(mid),
                            chart.v_ref().map(mid),
                            chart.axis().map(mid),
                        );
                        let (nu, nv) = (64, 8);
                        for i in 0..=nu {
                            let u = us.0 + (us.1 - us.0) * f64::from(i) / f64::from(nu);
                            let vb = bottom(&frame, us, vs.0, tilt, u);
                            for j in 0..=nv {
                                let v = vb + (vs.1 - vb) * f64::from(j) / f64::from(nv);
                                let d = frame.at::<f64>(u, v) - o;
                                let az = geom_core::Real::atan2(d.dot(y), d.dot(x));
                                let lifted = az + ((w.u.0 - az) / TURN).ceil() * TURN;
                                let h = d.dot(k) / k.dot(k);
                                assert!(
                                    lifted <= w.u.1 && w.v.0 <= h && h <= w.v.1,
                                    "{what}: the face's point at (u {u}, v {v}) reads (u {lifted}, \
                                 v {h}), outside the window {:?} × {:?}",
                                    w.u,
                                    w.v
                                );
                            }
                        }
                    }
                }
            }
        }
    }};
}

/// **Every point of a cylinder patch lies in its window, and a curved
/// rim keeps the window to the loop's span**, at `f64` and at
/// `Interval`. Red if the window is cut short of the face at either end
/// or along the axis, or if a face whose loop holds an ellipse image
/// takes the whole turn again (the area reading's guard for straight
/// images, applied on a cylinder).
#[test]
fn a_cylinder_window_holds_a_face_with_a_curved_rim() {
    read_every_case!(f64, "f64");
    read_every_case!(geom_core::Interval, "Interval");
}
