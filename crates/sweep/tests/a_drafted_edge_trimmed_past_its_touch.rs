//! **A drafted edge tangent to a cylinder's wall, with no declared cover.**
//! A unit cylinder about `z`, and a block whose edge runs through
//! `(1, 0, 0)` leaned 1° off the axis in the tangent plane there, touching
//! the wall at that point and trimmed where it stands `0.8·ε` off it.
//!
//! It holds that the Boolean cuts the edge at such a touch and builds,
//! with the edge trimmed there. The end rule's own reading of that end does
//! not show here (`geom_brep`'s `curve_face::line_run_rows` holds it).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::AtRestBody;

/// The edge's lean off the cylinder's axis, as its sine: 1°.
const LEAN: f64 = 0.0175;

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

/// Where the leaned edge is trimmed past the touch: `0.8·ε` off the wall.
fn trim() -> f64 {
    along(0.8 * Band::linear(tol()).unwrap().zero())
}

/// The block along the leaned edge from `foot` to its trim.
fn block(foot: f64) -> AtRestBody<f64> {
    let trim = trim();
    let verts = SECTION.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let upright = sweep::test_support::prism_at(verts, foot, trim - foot, tol());
    let lean = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -LEAN.asin(),
    );
    let lean = geom_core::test_support::rigid(&lean, tol());
    let leaned = topo::transform_rigid(&upright, &lean).unwrap();
    finished(leaned)
}

/// The volume that the block along the leaned edge from `foot` to its trim
/// shares with the cylinder over `-half` to `half`: the integral, over the
/// block's own section across `x`, of the chord that the cylinder leaves in
/// it.
fn shared(foot: f64, half: f64) -> f64 {
    const ACROSS: u32 = 1200;
    const ALONG: u32 = 1200;
    let (sin, cos) = (-LEAN.asin()).sin_cos();
    let (wide, long) = (0.6 / f64::from(ACROSS), (trim() - foot) / f64::from(ALONG));
    let mut sum = 0.0;
    for k in 0..ACROSS {
        let y = (f64::from(k) + 0.5) * wide;
        // The section is its own mirror in `y`; so is not the leaned block.
        let far = if y < 0.5 {
            1.0 + y
        } else {
            1.5 - 12.0 * (y - 0.5)
        };
        for y in [y, -y] {
            for m in 0..ALONG {
                let z = foot + (f64::from(m) + 0.5) * long;
                let (y, z) = (y * cos - z * sin, y * sin + z * cos);
                if z.abs() < half {
                    let chord = (1.0 - y * y).max(0.0).sqrt();
                    sum += (far.min(chord) - 0.3).max(0.0);
                }
            }
        }
    }
    sum * wide * long
}

/// **With the touch on the wall every op builds at its volume**, the edge
/// trimmed beside the touch at one end. Trimmed so at both, the whole edge
/// stands within `ε` of the wall, which is no touch: it may lie on the wall,
/// and with no glue to say so every op refuses.
#[test]
fn a_drafted_edge_touching_on_the_wall_builds() {
    let half = clear().max(0.1);
    let a = cylinder(-half, half);
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a body", b, tol()).volume;
    let foot = -half - 0.1;
    let (b, both) = (block(foot), shared(foot, half));
    for (x, y) in [(&a, &b), (&b, &a)] {
        let (vx, vy) = (volume(x), volume(y));
        for (op, built, want) in [
            ("union", topo::union(x, y, tol()), vx + vy - both),
            ("subtract", topo::subtract(x, y, tol()), vx - both),
            ("intersect", topo::intersect(x, y, tol()), both),
        ] {
            let built = built.unwrap_or_else(|e| panic!("{op}: {e:?}"));
            let body = &built.body().unwrap().body;
            topo::validate_geometric(body, tol()).unwrap();
            let got = volume(body);
            // The integral counts the cylinder's foot by whole cells.
            assert!((got - want).abs() < 1e-5, "{op}: {got}, not {want}");
        }
    }
    let b = block(-trim());
    for (x, y) in [(&a, &b), (&b, &a)] {
        for (op, built) in [
            ("union", topo::union(x, y, tol())),
            ("subtract", topo::subtract(x, y, tol())),
            ("intersect", topo::intersect(x, y, tol())),
        ] {
            assert!(
                matches!(&built, Err(e) if e.kind() == topo::BooleanErrorKind::CurvedPierceUnsupported),
                "trimmed at both ends, {op}: {:?}",
                built.map(|_| "a body")
            );
        }
    }
}
