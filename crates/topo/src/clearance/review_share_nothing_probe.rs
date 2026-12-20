//! Review probe of PR 9629 (not for merge): a cylinder face whose one
//! loop closes and holds a curved (ellipse) image, read through
//! `window_of`. Every sampled point of the face must lie in the window.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]

use super::{Which, window_of};
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_tilted, set_sheet_sense};
use geom_core::{Point3, Tol};

const TURN: f64 = core::f64::consts::TAU;

/// The bottom rim's height at azimuth `u` (the plane through the rim's
/// ends tilted by `tilt`).
fn bottom(frame: &CylFrame, (u0, u1): (f64, f64), v0: f64, tilt: f64, u: f64) -> f64 {
    let (half, mid) = (0.5 * (u1 - u0), 0.5 * (u0 + u1));
    v0 + tilt * frame.radius * ((u - mid).cos() - half.cos())
}

macro_rules! probe {
    ($T:ty, $lane:expr, $out:ident) => {{
        type T = $T;
        let lane: &str = $lane;
        let tol = Tol::witness();
        let mid = |x: T| {
            let (lo, hi) =
                geom_core::CertifiedEnclosure::certified_bracket(x).expect("a certified frame");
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
        let spans = [
            (0.3, 1.9),
            (5.8, 6.9),
            (-0.4, 0.4),
            (4.5, TURN),
            (0.2, 3.2),
            (0.0, TURN - 1e-6),
            (1.0, 1.0 + TURN - 1e-6),
            (-3.0, 3.0),
            (6.0, 6.0 + 1e-5),
        ];
        for (fi, frame) in frames.into_iter().enumerate() {
            for us in spans {
                for tilt in [0.0, 0.3, -0.3, 2.0, -2.0] {
                    for mode in ["rev", "kept", "raw"] {
                        let what = format!("{lane} frame {fi} us={us:?} tilt={tilt} {mode}");
                        let vs = (-0.3, 6.5 * frame.radius + 0.8);
                        let built = std::panic::catch_unwind(|| {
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
                            crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
                            let body = match mode {
                                "rev" => {
                                    set_sheet_sense(
                                        &mut body,
                                        face,
                                        geom_brep::FaceSense::of_same_sense(false),
                                        tol,
                                    );
                                    body.revert().unwrap()
                                }
                                "kept" => {
                                    set_sheet_sense(
                                        &mut body,
                                        face,
                                        geom_brep::FaceSense::of_same_sense(true),
                                        tol,
                                    );
                                    body
                                }
                                _ => body,
                            };
                            (body, face)
                        });
                        let Ok((body, face)) = built else {
                            $out.push(format!("SKIP(fixture panics) {what}"));
                            continue;
                        };
                        let Ok(w) = window_of(&body, face, Which::First, None) else {
                            $out.push(format!("NOWINDOW {what}"));
                            continue;
                        };
                        // Is a curved image on the loop?
                        let curved = crate::cover::face_window_steps(&body, face)
                            .iter()
                            .flat_map(|l| l.steps.iter())
                            .flatten()
                            .any(|(_, image, _)| {
                                image.iso_line_form().is_none()
                                    && image.iso_arc_segment().is_none()
                                    && image.harmonic_rates().is_some_and(|(a, b, _)| {
                                        let nz = |x: T| mid(x) != 0.0;
                                        nz(a.x) || nz(a.y) || nz(b.x) || nz(b.y)
                                    })
                            });
                        let chart = match body.proven_face(face).surface() {
                            Ok(geom::Surface::Cylinder { frame, .. }) => *frame,
                            _ => panic!("a cylinder face"),
                        };
                        let (o, x, y, k) =
                            (chart.origin(), chart.u_ref(), chart.v_ref(), chart.axis());
                        let (o, x, y, k) = (o.map(mid), x.map(mid), y.map(mid), k.map(mid));
                        let mut missed = 0usize;
                        let mut worst = 0.0_f64;
                        let (nu, nv) = (257, 33);
                        for i in 0..=nu {
                            let u = us.0 + (us.1 - us.0) * (i as f64) / (nu as f64);
                            let vb = bottom(&frame, us, vs.0, tilt, u);
                            for j in 0..=nv {
                                let v = vb + (vs.1 - vb) * (j as f64) / (nv as f64);
                                let p: Point3<f64> = frame.at(u, v);
                                let d = p - o;
                                let az = geom_core::Real::atan2(d.dot(y), d.dot(x));
                                let lifted = az + ((w.u.0 - az) / TURN).ceil() * TURN;
                                let h = d.dot(k) / k.dot(k);
                                let off_u = (lifted - w.u.1).max(0.0);
                                let off_v = (w.v.0 - h).max(h - w.v.1).max(0.0);
                                if off_u > 0.0 || off_v > 0.0 {
                                    missed += 1;
                                    worst = worst.max(off_u).max(off_v);
                                }
                            }
                        }
                        let width = w.u.1 - w.u.0;
                        let full = width >= TURN;
                        $out.push(format!(
                            "{} {what}: curved={curved} width={width:.9} span={:.9} full={full} v={:?} missed={missed} worst={worst:e}",
                            if missed > 0 { "MISS" } else { "ok" },
                            us.1 - us.0,
                            w.v,
                        ));
                    }
                }
            }
        }
    }};
}

#[test]
fn rsn_probe_a_cylinder_window_holds_a_face_with_a_curved_rim() {
    let mut out: Vec<String> = Vec::new();
    probe!(f64, "f64", out);
    probe!(geom_core::interval::Interval, "Interval", out);
    let text = out.join("\n");
    if let Ok(path) = std::env::var("RSN_OUT") {
        std::fs::write(&path, &text).unwrap();
    }
    let misses: Vec<&String> = out.iter().filter(|l| l.starts_with("MISS")).collect();
    assert!(misses.is_empty(), "face points outside their window:\n{misses:#?}");
}
