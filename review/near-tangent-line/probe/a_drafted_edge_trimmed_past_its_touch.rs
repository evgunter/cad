//! **A drafted edge tangent to a cylinder and trimmed just past the
//! touch**: a unit cylinder about `z`, and a block whose edge runs
//! through `(1, 0, 0)` leaned 1° off the axis in the tangent plane there.
//! The edge touches the cylinder's carrier at that point and ends where
//! it stands `0.8·ε` off it, so the touch is the end's own meeting
//! (`geom_brep::curve_face`'s end rule, and
//! `curve_face::pose_rows::a_near_tangent_line_trimmed_beside_its_touch_meets_the_wall_at_that_end`
//! for the reading alone).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::AtRestBody;

use crate::common::differential::{area, disc_clip_area, every_op_both_orders, outcome};

/// The edge's lean off the cylinder's axis, as its sine: 1°.
const LEAN: f64 = 0.0175;

/// The height of the cylinder the edge touches past the rim of.
const HEIGHT: f64 = 0.3;

/// The block's section, the leaned edge at `(1, 0)`: a re-entrant corner
/// opening away from the cylinder, so the block's two faces there run out
/// from the wall and the edge stands off it on both sides of the touch.
const SECTION: [(f64, f64); 5] = [(1.0, 0.0), (1.5, 0.5), (0.3, 0.6), (0.3, -0.6), (1.5, -0.5)];

fn tol() -> Tol {
    Tol::witness()
}

/// How far along the edge from the touch it stands `dist` off the wall:
/// the distance is `√(1 + (LEAN·t)²) − 1`.
fn along(dist: f64) -> f64 {
    (dist * (2.0 + dist)).sqrt() / LEAN
}

fn finished(b: topo::Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(b), tol()).unwrap()
}

/// How far from the touch along the edge it stands clear of the wall past
/// the band.
fn clear() -> f64 {
    along(3.0 * Band::linear(tol()).unwrap().escalate())
}

/// The unit cylinder from `foot` to `top`, its seams off the touch.
fn cylinder(foot: f64, top: f64) -> AtRestBody<f64> {
    let (s, c) = 0.9_f64.sin_cos();
    finished(sweep::test_support::prism_at(
        vec![(Point2::new(c, s), 1.0), (Point2::new(-c, -s), 1.0)],
        foot,
        top - foot,
        tol(),
    ))
}

/// The block along the leaned edge from `foot` to its trim, and its
/// volume.
fn block(foot: f64) -> (AtRestBody<f64>, f64) {
    let trim = along(0.8 * Band::linear(tol()).unwrap().zero());
    let verts = SECTION.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let upright = sweep::test_support::prism_at(verts, foot, trim - foot, tol());
    let lean = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -LEAN.asin(),
    );
    let lean = geom_core::test_support::rigid(&lean, tol());
    let leaned = topo::transform_rigid(&upright, &lean).unwrap();
    (finished(leaned), area(&SECTION) * (trim - foot))
}

/// The two solids' common volume where the block runs past both of the
/// cylinder's caps: at height `z` the block's section is [`SECTION`]
/// stretched in `y` and carried along the lean, and the disc clips it in
/// closed form. Simpson's rule over the height.
fn common_volume(top: f64) -> f64 {
    let c = (1.0 - LEAN * LEAN).sqrt();
    let at = |z: f64| {
        let slice = SECTION.map(|(x, y)| (x, (y + z * LEAN) / c));
        disc_clip_area(1.0, &slice)
    };
    let (n, foot) = (64, top - HEIGHT);
    let h = HEIGHT / f64::from(n);
    let sum: f64 = (0..=n)
        .map(|k| {
            let weight = match k {
                0 => 1.0,
                _ if k == n => 1.0,
                _ if k % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * at(foot + h * f64::from(k))
        })
        .sum();
    sum * h / 3.0
}

/// **With the touch past the cylinder's rim every op builds**, the union
/// and both cuts in either order, each its closed-form volume. The rim is
/// 2 cm under the touch, or at a coarse ε as far as the edge needs to
/// stand clear of it past the band.
#[test]
fn a_drafted_edge_touching_past_the_rim_builds_every_op() {
    let top = -clear().max(0.02);
    let a = cylinder(top - HEIGHT, top);
    let (b, vb) = block(top - HEIGHT - 0.1);
    let va = core::f64::consts::PI * HEIGHT;
    let vab = common_volume(top);
    assert!(vab > 0.05, "the solids overlap: {vab}");
    for (name, r, want) in every_op_both_orders(&a, &b, (va, vb, vab), tol()) {
        let line = outcome(r, want, tol());
        assert!(line.starts_with("OK SOUND"), "{name}: {line}");
    }
}

/// **With the touch on the wall every op refuses at that edge and wall.**
/// The end is the touch's, but the stretch of the edge within the band of
/// the wall lies on the face, and the curved lane takes no touch the face
/// holds with no declared cover
/// (`work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses.md`).
#[test]
fn a_drafted_edge_touching_on_the_wall_refuses_at_the_touch() {
    let half = clear().max(0.1);
    let a = cylinder(-half, half);
    let (b, _) = block(-half - 0.1);
    let touches = |face, wall_of: &AtRestBody<f64>, edge, edge_of: &AtRestBody<f64>| {
        let wall = wall_of.face_surface(face).unwrap().kind() == geom::SurfaceKind::Cylinder;
        let curve = edge_of.edge(edge).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        wall && ends.iter().all(|p| (p.x - 1.0).abs() < 1e-6)
    };
    let refuses = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>, x, y| {
        let Err(topo::BooleanError::CurvedPierceUnsupported {
            operand,
            face,
            edge,
            ..
        }) = r
        else {
            panic!("a typed frontier, got {r:?}");
        };
        let (edge_of, wall_of) = match operand {
            topo::Operand::A => (x, y),
            topo::Operand::B => (y, x),
        };
        assert!(touches(face, wall_of, edge, edge_of), "at the leaned edge");
    };
    for (x, y) in [(&a, &b), (&b, &a)] {
        refuses(topo::union(x, y, tol()), x, y);
        refuses(topo::subtract(x, y, tol()), x, y);
        refuses(topo::intersect(x, y, tol()), x, y);
    }
}

/// Reviewer's scratch: bodies whose leaned edge crosses or hugs the wall.
#[test]
fn zz_review_bodies() {
    let band = Band::linear(tol()).unwrap();
    let (eps, kk) = (band.zero(), band.escalate() / band.zero());
    let mut lines = Vec::new();
    for lean in [1e-4_f64, 1e-3, 1.75e-2, 0.1] {
        for delta in [0.0, 0.5 * eps, 11.0 * eps, 3.0 * kk * eps, 1e-6] {
            // Where the edge stands `h` over the wall.
            let at = |h: f64| {
                let x = (h + delta) * (2.0 + h - delta);
                if x > 0.0 { x.sqrt() / lean } else { 0.0 }
            };
            let cross = at(0.0);
            for (what, foot, trim) in [
                ("crossing..0.9e", cross, at(0.9 * eps)),
                ("crossing..0.3e", cross, at(0.3 * eps)),
                ("below..0.9e", cross - 0.05, at(0.9 * eps)),
                ("below..0.3e", cross - 0.05, at(0.3 * eps)),
                ("below..1.1e", cross - 0.05, at(1.1 * eps)),
                ("0.9e..far", at(0.9 * eps), at(0.9 * eps) + 0.05),
                ("-0.9e..0.9e", -at(0.9 * eps), at(0.9 * eps)),
            ] {
                if !(trim - foot > 1e-6) || (delta == 0.0 && what.starts_with("cross")) {
                    continue;
                }
                let mut section = SECTION;
                section[0].0 = 1.0 - delta;
                let verts = section.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
                let upright = sweep::test_support::prism_at(verts, foot, trim - foot, tol());
                let rot = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), -lean.asin());
                let rot = geom_core::test_support::rigid(&rot, tol());
                let leaned = topo::transform_rigid(&upright, &rot).unwrap();
                let Ok(b) = topo::finish(topo::Built::of(leaned), tol()) else {
                    lines.push(format!("lean {lean} delta/eps {:.3e} {what}: block not finished", delta / eps));
                    continue;
                };
                let a = cylinder(foot.min(-trim.abs()) - 0.5, trim.abs().max(foot.abs()) + 0.5);
                let mut got = Vec::new();
                for (x, y) in [(&a, &b), (&b, &a)] {
                    for r in [topo::union(x, y, tol()), topo::subtract(x, y, tol()), topo::intersect(x, y, tol())] {
                        got.push(match r {
                            Ok(_) => "OK".to_string(),
                            Err(e) => {
                                let s = format!("{e:?}");
                                s.split(['{', '(']).next().unwrap().trim().to_string()
                            }
                        });
                    }
                }
                lines.push(format!("lean {lean} delta/eps {:.3e} {what}: {}", delta / eps, got.join(" | ")));
            }
        }
    }
    let path = std::env::var("REVIEW_OUT").unwrap();
    std::fs::write(format!("{path}/bodies.txt"), lines.join("\n")).unwrap();
}
