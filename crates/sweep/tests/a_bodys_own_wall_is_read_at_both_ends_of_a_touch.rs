//! **A touch along a line is read against the whole of each solid at both
//! its ends**, where one solid touches its own wall along that line. At an
//! end inside the wall the other's corner lies on the wall's face. At an end
//! on the wall's rim the wall is a face of another vertex at that point, and
//! it is the same material.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The prism over `outline` (a corner and its side's bulge) from `z.0` to
/// `z.1`.
fn upright(outline: &[(f64, f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let corners = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    finished(
        "a prism",
        prism_at(corners.collect(), z.0, z.1 - z.0, tol),
        tol,
    )
}

/// `got`'s body, checked against its closed-form volume and the census.
fn built(
    tag: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    want: Option<f64>,
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let Ok(BooleanResult::Body(built)) = got else {
        panic!("{tag}: builds a body, got {got:?}")
    };
    if let Some(want) = want {
        let volume = topo::test_support::pinned_volume(tag, &built.body, tol).volume;
        assert!(
            (volume - want).abs() <= 1e-9,
            "{tag}: volume {volume} against {want}"
        );
    }
    assert_eq!(
        topo::validate_pseudomanifold(&built.body, built.contacts(), tol),
        Ok(()),
        "{tag}: the census"
    );
    built.body.clone()
}

/// **A tool standing on the line where a body touches its own wall**, one of
/// its ends inside the wall and one on the wall's rim: a wedge outside the
/// box whose edge lies on the box's wall, tied to it by a bar, and a tool
/// inside the box with an edge on the same line. The union swallows the tool,
/// and the cut leaves a notch of the tool's volume.
#[test]
fn a_tool_on_the_line_where_a_body_touches_its_own_wall_unites_and_cuts() {
    let tol = Tol::witness();
    let wall = [
        (-3.0, 0.0, 0.0),
        (3.0, 0.0, 0.0),
        (3.0, 3.0, 0.0),
        (-3.0, 3.0, 0.0),
    ];
    let wedge = [(0.0, 0.0, 0.0), (-0.5, -2.0, 0.0), (0.5, -2.0, 0.0)];
    let bar = [
        (-1.0, -3.0, 0.0),
        (4.0, -3.0, 0.0),
        (4.0, 1.0, 0.0),
        (2.5, 1.0, 0.0),
        (2.5, -2.0, 0.0),
        (-1.0, -2.0, 0.0),
    ];
    let full = (0.0, 1.0);
    let body = topo::union(&upright(&wall, full), &upright(&wedge, full), tol);
    let body = built("the wall and the wedge", body, Some(19.0));
    let body = topo::union(&body, &upright(&bar, full), tol);
    let body = built("the body", body, Some(28.0));

    let (near, far) = (15f64.to_radians(), 45f64.to_radians());
    let tool = [
        (0.0, 0.0, 0.0),
        (0.9 * near.cos(), 0.9 * near.sin(), 0.0),
        (0.9 * far.cos(), 0.9 * far.sin(), 0.0),
    ];
    let area = 0.5 * 0.81 * 0.5;
    for z in [(0.4, 1.0), (0.0, 0.6)] {
        let tool = upright(&tool, z);
        built(
            &format!("body ∪ tool, z {z:?}"),
            topo::union(&body, &tool, tol),
            Some(28.0),
        );
        built(
            &format!("tool ∪ body, z {z:?}"),
            topo::union(&tool, &body, tol),
            Some(28.0),
        );
        built(
            &format!("body ∖ tool, z {z:?}"),
            topo::subtract(&body, &tool, tol),
            Some(28.0 - 0.6 * area),
        );
    }
}

/// **A post standing on the line where a body touches its own wall unites
/// with it**: a bar, a post, a slab and a block, whose fused body the first
/// post then meets at the slab's wall, in the order that met it so and in
/// another.
#[test]
fn a_post_on_a_slabs_wall_unites_in_either_order() {
    let tol = Tol::witness();
    let pieces = [
        upright(
            &[
                (-1.6, -2.0, 0.0),
                (1.4, -2.0, 0.0),
                (1.4, 0.0, 0.2),
                (0.0, 0.0, -0.2),
                (-1.6, 0.0, 0.0),
            ],
            (0.0, 1.0),
        ),
        upright(
            &[
                (0.0, 0.0, 0.3),
                (-0.5208064568450932, -0.09392751248036016, 0.2),
                (-0.44831743777334526, -0.2811996054062502, -0.15),
            ],
            (1.0, 1.4),
        ),
        upright(
            &[
                (0.0, 0.0, 0.0),
                (-0.1363798040859566, -0.3083524764549749, 0.0),
                (0.007528603658912176, -0.33708162338725434, 0.0),
            ],
            (1.0, 1.4),
        ),
        upright(
            &[
                (-1.2, -0.5, 0.0),
                (-0.7, -0.5, 0.0),
                (-0.7, 0.0, 0.0),
                (0.7, 0.0, 0.0),
                (0.7, 0.8, 0.0),
                (-1.2, 0.8, 0.0),
            ],
            (1.0, 1.2),
        ),
        upright(
            &[
                (-1.241499497316264, -1.2768687649941353, 0.0),
                (-0.29140693930923256, 0.11172805055460287, 0.0),
                (-0.4284079446767046, 0.20546558054287323, 0.0),
                (-1.378500502683736, -1.1831312350058647, 0.0),
            ],
            (0.47, 1.63),
        ),
    ];
    // Counted apart from the kernel, a layer of `z` at a time, from the
    // outlines' areas with each arc cut into chords, to its limit.
    let whole = 6.540_465_532_5;
    for order in [[4, 2, 3, 0, 1], [0, 3, 4, 2, 1]] {
        order[1..]
            .iter()
            .fold(pieces[order[0]].clone(), |body, &i| {
                let tag = format!("{order:?} at {i}");
                let want = (i == order[4]).then_some(whole);
                built(&tag, topo::union(&body, &pieces[i], tol), want)
            });
    }
}

/// **A tool flush with the slab a post stands against unites with the body
/// they make**: the post's edge lies on the slab's wall and crosses its rim,
/// and the tool, a wedge with a corner on that edge, reaches the rim from
/// below. Its top and the slab's become one face, which takes in part of the
/// rim that the post's edge crosses, and the edge passes that face's corner.
/// The wedge crosses the wall's plane, or lies flush with it.
#[test]
fn a_tool_flush_with_the_slab_that_a_post_stands_against_unites() {
    let tol = Tol::witness();
    let flat = |corners: &[(f64, f64)], z| {
        let corners: Vec<_> = corners.iter().map(|&(x, y)| (x, y, 0.0)).collect();
        upright(&corners, z)
    };
    let plate = flat(
        &[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)],
        (0.0, 1.0),
    );
    let slab = flat(
        &[(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)],
        (1.0, 1.2),
    );
    let post = flat(&[(0.0, 0.0), (-0.6, -1.0), (0.6, -1.0)], (1.0, 1.4));
    let body = topo::union(&plate, &slab, tol);
    let body = topo::union(&built("the slab", body, Some(16.4)), &post, tol);
    let body = built("the body", body, Some(16.64));
    for (from, to) in [
        (129.2_f64, 219.2_f64),
        (151.1, 181.5),
        (180.0, 210.0),
        (331.0, 360.0),
        (331.0, 400.0),
    ] {
        let corner = |angle: f64| {
            let (sin, cos) = angle.to_radians().sin_cos();
            (0.7 * cos, 0.7 * sin)
        };
        let ends = [corner(from), corner(to)];
        // What of the wedge is outside the slab: the triangle under y = 0.
        let [(ax, ay), (bx, by)] = ends;
        let foot = ax + (bx - ax) * ay / (ay - by);
        let low = ay.min(by);
        let beside = if ay.max(by) > 1e-9 {
            0.5 * foot.abs() * low.abs()
        } else {
            0.5 * (ax * by - ay * bx)
        };
        for z in [(1.0, 1.2), (0.5, 1.2)] {
            let tool = flat(&[(0.0, 0.0), ends[0], ends[1]], z);
            let want = Some(16.64 + 0.2 * beside);
            let tag = format!("{from} to {to}, z {z:?}");
            built(
                &format!("{tag}, body ∪ tool"),
                topo::union(&body, &tool, tol),
                want,
            );
            built(
                &format!("{tag}, tool ∪ body"),
                topo::union(&tool, &body, tol),
                want,
            );
        }
    }
}
