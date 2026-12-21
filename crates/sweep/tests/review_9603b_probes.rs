//! Review probe (9603, second round): the virtual-apex class on poses the
//! first table did not hold. Prints one line per pose and op and always
//! ends red so the lines are shown.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_arguments,
    clippy::type_complexity
)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};

#[derive(Clone, Copy, Debug)]
struct Pose {
    alpha: f64,
    apex_y: f64,
    y: (f64, f64),
    w: f64,
    off: f64,
    bx: [(f64, f64); 3],
    posed: bool,
    /// whether the box covers the cone body on its side of the face
    big: bool,
}

fn std_pose(apex_y: f64, w: f64, off: f64) -> Pose {
    Pose {
        alpha: PI / 6.0,
        apex_y,
        y: (0.25, 1.0),
        w,
        off,
        bx: [(0.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
        posed: true,
        big: true,
    }
}

fn run(name: &str, poses: &[Pose]) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut lines = Vec::new();
    for q in poses {
        let pose = if q.posed {
            Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, 2.0, 3.0).normalize(),
                    0.3,
                )
        } else {
            Affine3::identity()
        };
        let t = q.alpha.tan();
        let (y0, y1) = q.y;
        let r = |y: f64| (y - q.apex_y).abs() * t;
        let mut pts = vec![Point2::new(0.0, y0)];
        if r(y0) > 0.0 {
            pts.push(Point2::new(r(y0), y0));
        }
        if r(y1) > 0.0 {
            pts.push(Point2::new(r(y1), y1));
        }
        pts.push(Point2::new(0.0, y1));
        let meridian = ProfileLoop::polygon(pts);
        let mut frustum = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
            .expect("the meridian revolves")
            .body
            .into_body();
        frustum.merge_coplanar_faces(tol).unwrap();
        let frustum =
            topo::transform_rigid(&frustum, &geom_core::test_support::rigid(&pose, tol)).unwrap();
        let apex = Point3::new(0.0, q.apex_y, 0.0);
        let theta = q.w - q.alpha;
        let turn = pose
            * Affine3::rotation_about_axis(apex, Vec3::new(0.0, 0.0, 1.0), theta)
            * Affine3::translation((apex - Point3::origin()) + Vec3::new(q.off * eps, 0.0, 0.0));
        let boxed = topo::transform_rigid(
            &brick(q.bx[0], q.bx[1], q.bx[2], tol),
            &geom_core::test_support::rigid(&turn, tol),
        )
        .unwrap();
        let frustum = finished("the frustum", frustum, tol);
        let boxed = finished("the box", boxed, tol);
        let s = if y0 + y1 > 2.0 * q.apex_y { 1.0 } else { -1.0 };
        let sf = Solid::Revolved {
            y0,
            y1,
            r0: r(y0),
            k: s * t,
            window: None,
        }
        .posed(pose);
        let sb = Solid::Brick(q.bx).posed(turn);
        let cube = ((y1 - q.apex_y).powi(3) - (y0 - q.apex_y).powi(3)).abs() / 3.0;
        let vf = PI * t * t * cube;
        let vb = q.bx.iter().map(|(a, b)| b - a).product::<f64>();
        // the half-space x_box >= 0 of the disc at each height: x >= c,
        // c / r constant on a nappe
        let rho = -s * theta.tan() / t;
        let frac = if rho >= 1.0 {
            0.0
        } else if rho <= -1.0 {
            PI
        } else {
            rho.acos() - rho * (1.0 - rho * rho).sqrt()
        };
        let mut vi = frac * t * t * cube;
        if q.bx[0].1 <= 0.0 {
            vi = vf - vi;
        }
        let rmax = r(y0).max(r(y1));
        let points: Vec<_> = solid_truth::grid(
            Point3::new(-rmax - 0.1, y0 - 0.05, -rmax - 0.1),
            Point3::new(rmax + 0.1, y1 + 0.05, rmax + 0.1),
            7,
        )
        .into_iter()
        .map(|g| pose.transform_point(g))
        .collect();
        let ops: [(&str, _, Op, &Solid, &Solid, f64); 6] = [
            (
                "f∪b",
                topo::union(&frustum, &boxed, tol),
                Op::Union,
                &sf,
                &sb,
                vf + vb - vi,
            ),
            (
                "b∪f",
                topo::union(&boxed, &frustum, tol),
                Op::Union,
                &sf,
                &sb,
                vf + vb - vi,
            ),
            (
                "f∩b",
                topo::intersect(&frustum, &boxed, tol),
                Op::Intersect,
                &sf,
                &sb,
                vi,
            ),
            (
                "b∩f",
                topo::intersect(&boxed, &frustum, tol),
                Op::Intersect,
                &sf,
                &sb,
                vi,
            ),
            (
                "f∖b",
                topo::subtract(&frustum, &boxed, tol),
                Op::Subtract,
                &sf,
                &sb,
                vf - vi,
            ),
            (
                "b∖f",
                topo::subtract(&boxed, &frustum, tol),
                Op::Subtract,
                &sb,
                &sf,
                vb - vi,
            ),
        ];
        for (op, got, truth, a, b, v) in ops {
            let verdict = match &got {
                Err(e) => {
                    let mut s = format!("{e:?}").replace('\n', " ");
                    s.truncate(900);
                    format!("REFUSED {s}")
                }
                Ok(_) => {
                    let (v, slack) = if q.big {
                        (
                            v,
                            1e-9 * v.max(1.0) + 4.0 * eps * (q.off != 0.0) as u8 as f64,
                        )
                    } else {
                        let g = solid_truth::grid_volume(
                            |g| truth.depth(a, b, pose.transform_point(g)),
                            Point3::new(-4.0, -4.0, -4.0),
                            Point3::new(4.0, 4.0, 4.0),
                            90,
                        );
                        (g, 0.05 * g + 0.02)
                    };
                    let checked = catch_unwind(AssertUnwindSafe(|| {
                        solid_truth::assert_is(
                            "probe",
                            &got,
                            Want::Body(v, slack),
                            &|g| truth.depth(a, b, g),
                            &[],
                            &points,
                        )
                    }));
                    match checked {
                        Ok(_) => "BUILT-OK".to_owned(),
                        Err(payload) => {
                            let mut m = payload
                                .downcast_ref::<String>()
                                .cloned()
                                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                                .unwrap_or_default()
                                .replace('\n', " ");
                            m.truncate(200);
                            format!("BUILT-BAD {m}")
                        }
                    }
                }
            };
            let line = format!(
                "R2|{name}|eps={eps:e}|a={:.4} apex={} y=({},{}) w={} off={} bx0=({},{}) bx1=({},{}) posed={}|{op}|{verdict}",
                q.alpha,
                q.apex_y,
                y0,
                y1,
                q.w,
                q.off,
                q.bx[0].0,
                q.bx[0].1,
                q.bx[1].0,
                q.bx[1].1,
                q.posed
            );
            eprintln!("{line}");
            lines.push(line);
        }
    }
    panic!("R2 probe {name}: {} lines", lines.len());
}

const OFFS: [f64; 9] = [0.0, 0.2, -0.2, 0.5, -0.5, 0.8, -0.8, 0.95, -0.95];

fn table(apex_y: f64, ws: &[f64]) -> Vec<Pose> {
    ws.iter()
        .flat_map(|&w| OFFS.iter().map(move |&off| std_pose(apex_y, w, off)))
        .collect()
}

#[test]
fn review_9603b_table_near_a() {
    run("near-a", &table(-0.3, &[0.03, 0.1, 0.3]));
}

#[test]
fn review_9603b_table_near_b() {
    let mut v = table(-0.3, &[0.5, 0.9]);
    v.push(std_pose(-0.3, 1e-6, 0.0));
    run("near-b", &v);
}

#[test]
fn review_9603b_table_far_a() {
    run("far-a", &table(-0.17, &[0.03, 0.1, 0.3]));
}

#[test]
fn review_9603b_table_far_b() {
    let mut v = table(-0.17, &[0.5, 0.9]);
    v.push(std_pose(-0.17, 1e-6, 0.0));
    run("far-b", &v);
}

#[test]
fn review_9603b_cone() {
    let mut v = Vec::new();
    for scale in [1.0, 100.0] {
        for w in [0.1, 0.5] {
            for off in [0.0, 0.5, -0.5, 3.0, -3.0, 30.0, -30.0] {
                let mut q = std_pose(-0.3, w, off);
                q.y = (-0.3, 1.0);
                q.bx = [
                    (0.0, 2.0 * scale),
                    (-2.0 * scale, 2.0 * scale),
                    (-2.0 * scale, 2.0 * scale),
                ];
                v.push(q);
            }
        }
    }
    run("cone", &v);
}

#[test]
fn review_9603b_other_side_flipped_small() {
    let mut v = Vec::new();
    for w in [0.1, 0.5] {
        for off in [0.0, 0.5, -0.5] {
            // the frustum below its apex
            let mut q = std_pose(1.5, w, off);
            v.push(q);
            // the face is the box's x-max face
            q = std_pose(-0.3, w, off);
            q.bx[0] = (-2.0, 0.0);
            v.push(q);
            // the face's own edges cross the cone wall
            q = std_pose(-0.3, w, off);
            q.bx[1] = (0.8, 1.2);
            q.big = false;
            v.push(q);
            // a narrow cone
            q = std_pose(-0.3, w.min(0.3), off);
            q.alpha = PI / 8.0;
            v.push(q);
            // a frustum starting just past its apex
            q = std_pose(-0.3, w, off);
            q.y = (-0.299, 1.0);
            v.push(q);
            // unposed
            q = std_pose(-0.3, w, off);
            q.posed = false;
            v.push(q);
            q = std_pose(-0.17, w, off);
            q.posed = false;
            v.push(q);
            // a huge box on a frustum: a wide region
            q = std_pose(-0.3, w, off);
            q.bx = [(0.0, 200.0), (-200.0, 200.0), (-200.0, 200.0)];
            v.push(q);
        }
    }
    run("other", &v);
}

fn tip(apex_y: f64) -> Vec<Pose> {
    let mut v = Vec::new();
    for d in [1e-2, 1e-3, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6] {
        for w in [0.1, 0.3, 0.5] {
            for off in [0.0, 0.5, -0.5, 0.9, -0.9] {
                // a frustum whose near rim stands `d` along the axis past its apex
                let mut q = std_pose(apex_y, w, off);
                q.y = (apex_y + d, 1.0);
                v.push(q);
            }
        }
    }
    v
}

#[test]
fn review_9603b_tip_a() {
    run("tip-a", &tip(-0.3));
}

#[test]
fn review_9603b_tip_b() {
    run("tip-b", &tip(-0.17));
}
