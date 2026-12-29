//! **All three edges of a corner with a round rim** (the crate README,
//! "Where a band ends, and where it turns"): the fillet's ball comes to
//! rest between a flat face and two walls square to it, one of them round
//! at least, and a patch of it closes the corner.
//!
//! # The oracle
//!
//! What stays of a prism whose every edge is rounded at `r` is the ball of
//! radius `r` moved about inside it: the prism's points `r` deep, grown by
//! `r`. The section `r` deep is the outline with each side moved in by `r`,
//! of area `A` and length `P`, whose corners turn outward and round it
//! turns once, so grown by `s` it holds `A + P·s + π·s²` (Steiner). Summed
//! over the ball's height that is `A·r + P·π·r²/4 + 2π·r³/3` for a rounded
//! end and `A + P·r + π·r²` a unit between two. A pocket is what it takes
//! away, the same prism. [`inset`] reads `A` and `P` off the outline's
//! lines and circles alone, and knows nothing of tori or spheres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_round_turn.rs",
];

use core::f64::consts::{FRAC_PI_4, PI};

use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point3, Vec3};
use sweep::blend::{BlendError, Blended, UnbuiltEnd};
use sweep::test_support::{assert_naming_totality, at_rest, sketch_from_axes};
use topo::{Body, EdgeKey, validate_geometric};

use super::band_round_turn::{
    Outline,
    Verb::{Chamfer, Fillet},
    arc, at_height, edges_where, inset, mirrored, moves_by, outline, point, prism, size_for, tol,
    volume,
};

/// The volume of the prism over `o`, `h` high, its uprights and `ends` of
/// its two ends' rims rounded at `r`.
fn rounded(o: &Outline, h: f64, r: f64, ends: u32) -> f64 {
    let (a, p) = inset(o, &|_| true, r);
    let end = a * r + p * FRAC_PI_4 * r * r + 2.0 * PI / 3.0 * r.powi(3);
    let ends = f64::from(ends);
    ends * end + (a + p * r + PI * r * r) * (h - ends * r)
}

/// Round `edges` at `r`, and hold the result: valid at rest, every entity
/// named, a band an edge, a patch at each of `patches` corners, no seam,
/// and the volume `truth`.
fn holds<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &T::Finished,
    edges: &[EdgeKey],
    (r, patches): (f64, usize),
    truth: f64,
) {
    let out = Fillet
        .apply::<T>(body, edges, T::from_f64(r))
        .unwrap_or_else(|e| panic!("{what}, {r}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}, {r}: {e:?}"));
    assert_naming_totality(body, &out, edges, what);
    assert_eq!(out.naming.blends.len(), edges.len(), "{what}: bands");
    assert_eq!(out.naming.corners.len(), patches, "{what}: patches");
    assert_eq!(out.naming.mitres.len(), 0, "{what}: seams");
    let (v, w) = volume::<T>(&out.body);
    assert!(
        w < 2e-6 + 100.0 * tol().eps(),
        "{what}: the enclosure claims ±{w}"
    );
    assert!(
        (v - truth).abs() <= w + 1e-10,
        "{what}, {r}: {v}, the ball moved about inside says {truth} (±{w})"
    );
}

/// Every edge of a plate, and all but those under it, in either order.
fn a_plate<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(names: &[&str]) {
    for name in names {
        let (o, r) = (outline(name), size_for(name));
        let body = at_rest(&prism::<T>(&o, at_height(0.0), 1.0), tol());
        for ends in [2, 1] {
            let under = |e: &EdgeKey| edges_where(&body, |p| p.z < 0.5).contains(e);
            let mut edges = edges_where(&body, |_| true);
            edges.retain(|e| ends == 2 || !under(e));
            let patches = o.len() * ends as usize;
            for _ in 0..2 {
                edges.reverse();
                let truth = rounded(&o, 1.0, r, ends);
                holds::<T>(name, &body, &edges, (r, patches), truth);
            }
        }
    }
}

#[test]
fn every_edge_of_a_plate_of_a_line_and_an_arc() {
    a_plate::<f64>(&["half disc", "short segment", "long segment"]);
}

#[test]
fn every_edge_of_a_pie_slice_has_a_corner_of_two_lines() {
    a_plate::<f64>(&["pie slice"]);
}

#[test]
fn every_edge_of_a_plate_of_two_arcs() {
    a_plate::<f64>(&["lens", "uneven lens", "crescent"]);
}

#[test]
fn every_edge_at_interval() {
    if tol().eps() < 1e-11 {
        test_utils::vacuity::stood_down(
            "a round corner's patch at Interval at the finest ε",
            "its enclosures are wider than the band there",
        );
        return;
    }
    a_plate::<Interval>(&["half disc", "lens"]);
}

/// **Neither a turn of the body in space nor a mirror changes what
/// stays.**
#[test]
fn a_turned_and_a_mirrored_plate_give_the_same_patches() {
    let n = Vec3::new(1.0, -2.0, 0.5).normalize();
    let (u, v) = n.orthonormal_basis();
    for name in ["half disc", "uneven lens", "crescent"] {
        let (o, r) = (outline(name), size_for(name));
        for (pose, o) in [("turned", o.clone()), ("turned in a mirror", mirrored(&o))] {
            let plane = sketch_from_axes(Point3::new(3.0, -0.2, 0.7), u, v, tol());
            let body = at_rest(&prism::<f64>(&o, plane, 1.0), tol());
            let edges = edges_where(&body, |_| true);
            let what = format!("{name}, {pose}");
            let truth = rounded(&o, 1.0, r, 2);
            holds::<f64>(&what, &body, &edges, (r, 2 * o.len()), truth);
        }
    }
}

/// **Where the blend fills**: a pocket, its floor's rim and its upright
/// edges, and its mouth left sharp.
#[test]
fn a_pockets_floor_and_uprights_fill() {
    let block = vec![
        (-4.0, -4.0, 0.0),
        (4.0, -4.0, 0.0),
        (4.0, 4.0, 0.0),
        (-4.0, 4.0, 0.0),
    ];
    for name in ["half disc", "pie slice", "lens", "crescent"] {
        let (o, r) = (outline(name), size_for(name));
        let slab = at_rest(&prism::<f64>(&block, at_height(0.0), 1.0), tol());
        let tool = at_rest(&prism::<f64>(&o, at_height(0.5), 1.0), tol());
        let made = topo::boolean::subtract(&slab, &tool, tol()).unwrap();
        let body = at_rest(&made.body().expect("a body").body, tol());
        let mut edges = edges_where(&body, |p| p.x.abs() < 3.9 && p.y.abs() < 3.9);
        let mouth = edges_where(&body, |p| p.z > 0.75);
        edges.retain(|e| !mouth.contains(e));
        assert_eq!(edges.len(), 2 * o.len(), "{name}: the floor and uprights");
        let truth = 64.0 - rounded(&o, 0.5, r, 1);
        holds::<f64>(name, &body, &edges, (r, o.len()), truth);
    }
}

/// Every edge of a plate over `o`, `h` high.
fn whole(o: &Outline, h: f64) -> (Body<f64>, Vec<EdgeKey>) {
    let body = prism::<f64>(o, at_height(0.0), h);
    let edges = edges_where(&body, |_| true);
    (body, edges)
}

/// **Up to the largest size.** The half disc of radius 1 holds a ball of ½
/// at most, and a plate `h` high one of `h/2`. Toward ½ the two uprights'
/// bands close in on each other on the round wall, and past 0.464 the
/// clearance screen, which reads that wall's room by chords, refuses, as it
/// does with the uprights alone
/// (`work/band/a-round-walls-clearance-is-read-by-chords.md`).
#[test]
fn a_patch_builds_up_to_the_largest_size() {
    let o = outline("half disc");
    for (h, limit) in [(2.0, 0.5), (0.3, 0.15)] {
        let (body, edges) = whole(&o, h);
        let body = at_rest(&body, tol());
        for share in [0.01, 0.5, 0.9, 0.92, 0.98] {
            let r = limit * share;
            if h == 2.0 && share == 0.98 {
                let got = Fillet.apply::<f64>(&body, &edges, r);
                assert!(
                    matches!(got, Err(BlendError::FaceClearanceUncertified { .. })),
                    "{got:?}"
                );
                continue;
            }
            holds::<f64>("half disc", &body, &edges, (r, 4), rounded(&o, h, r, 2));
        }
        for share in [1.0, 1.02, 1.6] {
            let got = Fillet.apply::<f64>(&body, &edges, limit * share);
            assert!(got.is_err(), "{h}, {share}: built");
        }
    }
}

/// **A sharp corner's patch and a flat one's**: a segment of a disc whose
/// chord and arc meet at an angle from 10° up, and round to 170°.
#[test]
fn a_patch_builds_at_a_sharp_corner_and_a_flat_one() {
    for degrees in [20.0_f64, 60.0, 300.0, 340.0, 350.0, 358.0] {
        // The arc turns `degrees`, so it leaves its chord at half that.
        let half = 0.5 * degrees.to_radians();
        let o = vec![(-half.sin(), 0.0, 0.0), (half.sin(), 0.0, arc(degrees))];
        let room = 0.5 * (1.0 - half.cos());
        let (body, edges) = whole(&o, 1.0);
        let body = at_rest(&body, tol());
        for share in [0.1, 0.5, 0.9] {
            let r = share * room.min(0.5);
            let what = format!("a segment of {degrees}°");
            holds::<f64>(&what, &body, &edges, (r, 4), rounded(&o, 1.0, r, 2));
        }
    }
}

/// **One corner patched and the other turned**: a plate's top rim with one
/// of its two uprights. The outlines are alike at both corners, so what
/// stays is midway between both uprights rounded and neither.
#[test]
fn one_corner_takes_a_patch_and_the_other_a_seam() {
    let r = 0.1;
    for name in ["half disc", "lens"] {
        let o = outline(name);
        let (body, _) = whole(&o, 1.0);
        let body = at_rest(&body, tol());
        let neither = inset(&o, &|_| true, 0.0).0 - Fillet.moves(&o, r, 1.0);
        let truth = f64::midpoint(neither, rounded(&o, 1.0, r, 1));
        for upright in uprights(&body, |_| true) {
            let mut edges = edges_where(&body, |p| p.z > 0.5);
            edges.push(upright);
            let out = Fillet
                .apply::<f64>(&body, &edges, r)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert_naming_totality(&body, &out, &edges, name);
            assert_eq!(out.naming.corners.len(), 1, "{name}: a patch");
            assert_eq!(out.naming.mitres.len(), 1, "{name}: a seam");
            let (v, w) = volume::<f64>(&out.body);
            assert!((v - truth).abs() <= w + 1e-10, "{name}: {v}, not {truth}");
        }
    }
}

/// **A rim whose one corner is the patch's**: a teardrop's top, two lines
/// tangent to the arc between them, with the upright at its tip. Its bands
/// run from the tip round to the tip, an open chain whose two ends are one
/// vertex.
#[test]
fn a_teardrops_top_and_tip_run_from_the_tip_to_the_tip() {
    let (d, h) = (0.1, 1.0);
    // Tangent from (1, 0) to a circle of radius ½ about the origin, so the
    // tip opens 30° each side of the axis.
    let y = 0.25 * 3.0_f64.sqrt();
    let o = vec![(1.0, 0.0, 0.0), (0.25, y, arc(240.0)), (0.25, -y, 0.0)];
    let (body, _) = whole(&o, h);
    let body = at_rest(&body, tol());
    let mut edges = edges_where(&body, |p| p.z > 0.5);
    edges.extend(uprights(&body, |p| p.x > 0.9));
    assert_eq!(edges.len(), 4, "FIXTURE: the top and the tip");
    holds::<f64>("teardrop", &body, &edges, (d, 1), rounded(&o, h, d, 1));

    // The bevel's patch is flat, through the trims' crossing on the top face
    // and each wall's own crossing, `d` along and `d` down. So `t` down it
    // cuts the tip square to the axis, at a distance from the tip that runs
    // straight between those two; and lower the upright's strip alone does.
    let (sin, cos) = (0.5, 0.75_f64.sqrt());
    let cut = |t: f64| {
        let at = d / sin + (d * cos - d / sin) * (t / d);
        (at - (d - t) / sin).powi(2) * sin / cos
    };
    // A square of a line in `t`, which Simpson's rule sums exactly.
    let patch = (cut(0.0) + 4.0 * cut(0.5 * d) + cut(d)) * d / 6.0;
    let whole = inset(&o, &|_| true, 0.0).0 * h;
    let truth = whole - Chamfer.moves(&o, d, 1.0) - patch - cut(d) * (h - d);
    let out = Chamfer.apply::<f64>(&body, &edges, d).expect("the bevel");
    validate_geometric(&out.body, tol()).expect("the bevel at rest");
    let (v, w) = volume::<f64>(&out.body);
    assert!((v - truth).abs() <= w + 1e-10, "bevel: {v}, not {truth}");
}

/// **One corner of a pie, and nothing else**: the arc, one straight side of
/// the top and the upright between them, each cut off flat at its far end.
/// What the ball leaves at the corner beside the two rims is half of what it
/// leaves at a half disc's two, whose corners are the same.
#[test]
fn one_corners_three_edges_are_cut_off_at_their_far_ends() {
    let r = 0.1;
    let left = |o: &Outline| inset(o, &|_| true, 0.0).0;
    let half = outline("half disc");
    let corner = 0.5 * (left(&half) - Fillet.moves(&half, r, 1.0) - rounded(&half, 1.0, r, 1));
    let o = outline("pie slice");
    let (body, _) = whole(&o, 1.0);
    let body = at_rest(&body, tol());
    // Its first side runs from the tip to the corner, and its second is the
    // arc.
    let at = Point3::new(1.0, 0.0, 1.0);
    let mut edges = topo::query::all_edges(&body);
    edges.retain(|&e| {
        let (s, t) = body.edge_vertices(e).unwrap();
        [s, t].iter().any(|&v| point(&body, v).distance(at) < 1e-9)
    });
    assert_eq!(edges.len(), 3, "FIXTURE: a corner");
    let truth = left(&o) - Fillet.moves_along(&o, &|i| i < 2, r, 1.0) - corner;
    for _ in 0..2 {
        edges.reverse();
        holds::<f64>("a pie's corner", &body, &edges, (r, 1), truth);
    }
}

/// The upright edges that stand where `keep` admits.
fn uprights(body: &Body<f64>, keep: impl Fn(Point3<f64>) -> bool) -> Vec<EdgeKey> {
    let mut found = edges_where(body, keep);
    found.retain(|&e| {
        let (a, b) = body.edge_vertices(e).unwrap();
        (point(body, a).z - point(body, b).z).abs() > 0.25
    });
    found
}

/// **Nearly tangent, the patch builds as far as the upright alone does.**
/// The two rims' bands meet the ball and not each other, so no seam has to
/// be read between them; a degree off, and a twentieth of one, where the
/// same rims without the upright build or refuse for their seam.
#[test]
fn a_nearly_tangent_corner_takes_a_patch() {
    for off in [2e-2, 1e-3] {
        if off * off < 100.0 * tol().eps() {
            test_utils::vacuity::stood_down(
                "a twentieth of a degree off tangent at a coarse ε",
                "the outline itself is not read there",
            );
            continue;
        }
        let q = ((2.0 * FRAC_PI_4 - off) / 4.0).tan();
        let o = vec![
            (0.0, 0.0, 0.0),
            (1.6, 0.0, q),
            (2.0, 0.4, 0.0),
            (2.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ];
        let (body, edges) = whole(&o, 0.5);
        let body = at_rest(&body, tol());
        for r in [0.1, 0.01] {
            let what = format!("{off} off tangent");
            holds::<f64>(&what, &body, &edges, (r, 10), rounded(&o, 0.5, r, 2));
            let top = edges_where(&body, |p| p.z > 0.4);
            match Fillet.apply::<f64>(&body, &top, r) {
                Ok(out) => {
                    validate_geometric(&out.body, tol())
                        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    moves_by::<f64>(&what, &body, &out, Fillet.moves(&o, r, 1.0));
                }
                Err(e) => assert!(
                    matches!(e, BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. })),
                    "{what}: {e:?}"
                ),
            }
        }
    }
}

/// A cube of half-side `h` about `at`.
fn cube([x, y, z]: [f64; 3], h: f64) -> topo::AtRestBody<f64> {
    let square = vec![
        (x - h, y - h, 0.0),
        (x + h, y - h, 0.0),
        (x + h, y + h, 0.0),
        (x - h, y + h, 0.0),
    ];
    at_rest(&prism::<f64>(&square, at_height(z - h), 2.0 * h), tol())
}

/// Whether a blend refused for what its reach met.
fn met(got: &Result<Blended<f64>, BlendError>) -> bool {
    matches!(
        got,
        Err(BlendError::FaceClearance { .. }
            | BlendError::FaceClearanceUncertified { .. }
            | BlendError::WhollyInside { .. })
    )
}

/// **A void near the patch is met before anything is carved**: one in what
/// the ball leaves at the corner refuses, and one that it covers, a
/// centimetre in, is carried through. The outlines' walls curve toward
/// each other, apart, and round after one another, so the reach is read
/// from each side of the ball.
#[test]
fn a_void_at_a_patch_is_read() {
    const H: f64 = 0.004;
    let s3 = 0.75_f64.sqrt();
    for (name, r, gone, stays) in [
        // The vertex, and beside it, toward the ball's centre and past it.
        ("half disc", 0.2, [0.9, 0.05, 0.95], [0.85, 0.12, 0.88]),
        ("lens", 0.2, [0.0, s3 - 0.1, 0.95], [0.27, 0.6, 0.85]),
        ("crescent", 0.2, [0.1, 0.87, 0.95], [0.35, 0.85, 0.87]),
        (
            "long segment",
            0.3,
            [0.85, -0.45, 0.95],
            [0.86, -0.12, 0.93],
        ),
    ] {
        let o = outline(name);
        for ([x, y, z], clear) in [(gone, false), (stays, true)] {
            let (plate, _) = whole(&o, 1.0);
            let hollow =
                topo::boolean::subtract(&at_rest(&plate, tol()), &cube([x, y, z], H), tol())
                    .unwrap();
            let body = at_rest(&hollow.body().expect("a body").body, tol());
            assert_eq!(
                topo::query::all_edges(&body).len(),
                12 + 6,
                "{name}: a void"
            );
            let mut edges = edges_where(&body, |_| true);
            let near = |p: Point3<f64>| {
                (p.x - x).abs() < 2.0 * H && (p.y - y).abs() < 2.0 * H && (p.z - z).abs() < 2.0 * H
            };
            let voids = edges_where(&body, near);
            edges.retain(|e| !voids.contains(e));
            if clear {
                let truth = rounded(&o, 1.0, r, 2) - (2.0 * H).powi(3);
                holds::<f64>(name, &body, &edges, (r, 4), truth);
                continue;
            }
            let got = Fillet.apply::<f64>(&body, &edges, r);
            assert!(met(&got), "{name}: {got:?}");
        }
    }
}

/// **A corner whose upright rounds unlike its rims refuses, and says which
/// edge to leave out**, and the rest builds: a block with a half disc
/// standing on its side, whose two uprights between them are hollow under a
/// rim that is not, and a boss's foot, which is hollow round uprights that
/// are not.
#[test]
fn a_mixed_corner_with_a_round_rim_says_so() {
    let bump = outline("bump");
    let (bump, _) = whole(&bump, 1.0);
    let bump = at_rest(&bump, tol());
    let top = edges_where(&bump, |p| p.z > 0.5);
    let hollow = uprights(&bump, |p| p.x.abs() < 0.6 && p.y.abs() < 1e-9);

    let block = vec![
        (-4.0, -4.0, 0.0),
        (4.0, -4.0, 0.0),
        (4.0, 4.0, 0.0),
        (-4.0, 4.0, 0.0),
    ];
    let slab = at_rest(&prism::<f64>(&block, at_height(0.0), 0.5), tol());
    let tool = at_rest(
        &prism::<f64>(&outline("half disc"), at_height(0.2), 1.0),
        tol(),
    );
    let boss = topo::boolean::union(&slab, &tool, tol()).unwrap();
    let boss = at_rest(&boss.body().expect("a body").body, tol());
    let on_the_boss = |p: Point3<f64>| p.x.abs() < 3.9 && p.y.abs() < 3.9;
    let foot = edges_where(&boss, |p| on_the_boss(p) && (p.z - 0.5).abs() < 1e-9);
    let sharp = uprights(&boss, on_the_boss);

    for (what, body, rim, odds) in [("bump", bump, top, hollow), ("boss", boss, foot, sharp)] {
        assert_eq!(odds.len(), 2, "FIXTURE: the odd uprights");
        let all = [rim.clone(), odds.clone()].concat();
        let got = Fillet.apply::<f64>(&body, &all, 0.1);
        let Err(BlendError::UnbuiltEnd(end @ UnbuiltEnd::RoundMixedCorner { odd, .. })) = got
        else {
            panic!("{what}: {got:?}");
        };
        assert!(odds.contains(&odd.edge), "{what}: {odd:?}");
        assert!(end.recourse().contains("leave out"), "{end:?}");
        Fillet
            .apply::<f64>(&body, &rim, 0.1)
            .unwrap_or_else(|e| panic!("{what}, the rim alone: {e}"));
        Fillet
            .apply::<f64>(&body, &odds, 0.1)
            .unwrap_or_else(|e| panic!("{what}, the uprights alone: {e}"));
    }
}

/// **A patch between walls that curve hard past it**: a horn, whose tip
/// lies between a circle of radius 1 and one of 0.4 that bites into it, cut
/// off flat half a turn on. From the patch's centre the outer wall's foot
/// stands behind the tip, and the chord to the tip runs through the bite.
/// So a void in what goes just beside that foot, and one between the walls,
/// are each read there or nowhere, and both refuse; the plate without them
/// builds.
#[test]
fn a_void_at_a_horns_tip_is_read() {
    let r = 0.45;
    // The circles stand about the origin and about (0.65, 0).
    let x: f64 = (1.0 - 0.16 + 0.65 * 0.65) / 1.3;
    let y = (1.0 - x * x).sqrt();
    let cut = 200.0_f64;
    let o = vec![
        (x, y, arc(cut - y.atan2(x).to_degrees())),
        (cut.to_radians().cos(), cut.to_radians().sin(), 0.0),
        (1.3 - x, -y, -arc(180.0)),
    ];
    let (plate, _) = whole(&o, 1.0);
    let plate = at_rest(&plate, tol());
    let asked = |body: &Body<f64>| {
        let mut edges = edges_where(body, |p| (p.z - 1.0).abs() < 1e-9);
        edges.extend(uprights(body, |p| p.x > 0.9));
        assert_eq!(edges.len(), 4, "FIXTURE: the top and the tip");
        edges
    };
    let out = Fillet
        .apply::<f64>(&plate, &asked(&plate), r)
        .expect("the plate alone");
    validate_geometric(&out.body, tol()).expect("the plate at rest");
    assert_eq!(out.naming.corners.len(), 1, "a patch at the tip");

    for (what, at, h) in [
        ("beside the foot", [0.1181, 0.9893, 0.5576], 0.0015),
        ("between the walls", [0.58, 0.575, 0.695], 0.01),
    ] {
        let hollow = topo::boolean::subtract(&plate, &cube(at, h), tol()).unwrap();
        let body = at_rest(&hollow.body().expect("a body").body, tol());
        let got = Fillet.apply::<f64>(&body, &asked(&body), r);
        assert!(met(&got), "{what}: {got:?}");
    }
}

/// **A small ball on a large plate, turned in space**: 2 mm on a radius of
/// 20 m. A round rim's band ends on the ball in a circle that is a row of
/// both their charts, and stated so it is read at the finest `ε` too, where
/// a nearest crossing of the two surfaces is not.
#[test]
fn a_small_ball_on_a_large_turned_plate_takes_a_patch() {
    let (u, v) = Vec3::new(1.0, -2.0, 0.5).normalize().orthonormal_basis();
    for name in ["half disc", "lens"] {
        let o: Outline = (outline(name).into_iter())
            .map(|(x, y, q)| (20.0 * x, 20.0 * y, q))
            .collect();
        let plane = sketch_from_axes(Point3::new(3.0, -0.2, 0.7), u, v, tol());
        let body = at_rest(&prism::<f64>(&o, plane, 20.0), tol());
        let edges = edges_where(&body, |_| true);
        let out = Fillet
            .apply::<f64>(&body, &edges, 0.002)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(out.naming.corners.len(), 4, "{name}: patches");
    }
}

/// **A hole through the round wall is not carried through unread**: the
/// corner's upright takes a strip of that wall, and nothing reads the wall's
/// own holes against it yet, so the request refuses for the hole, near the
/// strip or far off
/// (`work/band/a-hole-through-a-round-wall-stops-the-fillet-of-its-upright-edges.md`).
/// The top alone, whose band on that wall is read, builds past it.
#[test]
fn a_hole_through_the_round_wall_refuses_with_its_uprights() {
    let (body, _) = whole(&outline("half disc"), 1.0);
    let plate = at_rest(&body, tol());
    // Along y, through the straight wall and the round one.
    for x in [0.0, 0.7] {
        let square = [(-0.02, -0.02), (0.02, -0.02), (0.02, 0.02), (-0.02, 0.02)];
        let square = square.map(|(u, v)| (x + u, 0.5 + v, 0.0)).to_vec();
        let across = sketch_from_axes(
            Point3::new(0.0, 3.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            tol(),
        );
        let tool = at_rest(&prism::<f64>(&square, across, 6.0), tol());
        let made = topo::boolean::subtract(&plate, &tool, tol()).unwrap();
        let body = at_rest(&made.body().expect("a body").body, tol());
        let top = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        let ends = uprights(&body, |p| p.x.abs() > 0.99 && (p.z - 0.5).abs() > 0.4);
        assert_eq!((top.len(), ends.len()), (2, 2), "FIXTURE: the corner edges");
        let built = Fillet
            .apply::<f64>(&body, &top, 0.1)
            .unwrap_or_else(|e| panic!("a hole at {x}, the top alone: {e}"));
        validate_geometric(&built.body, tol()).unwrap_or_else(|e| panic!("{x}: {e:?}"));
        let got = Fillet.apply::<f64>(&body, &[top, ends].concat(), 0.1);
        assert!(
            matches!(got, Err(BlendError::UnsupportedChain { detail, .. }) if detail.contains("carries a ring")),
            "a hole at {x}: {got:?}"
        );
    }
}

/// **A band that ends at a patch stops at the other wall too**: two plates
/// that mirror one another across a gap of a tenth, in one body, each with a
/// sharp corner of a straight side and an arc on it, their tops and uprights
/// rounded at 0.191 in a turned pose. Square to its edge alone a band at such
/// a corner goes through the air to the other plate
/// (`band_turn_bits::a_boss_beside_a_corner_that_points_out_is_clear`, without
/// the uprights).
#[test]
fn a_plate_beside_a_patched_corner_is_clear() {
    let plate: Outline = vec![
        (0.148332, 0.86992, 0.0),
        (-0.636582, 0.278065, 0.399182),
        (0.639445, -0.702153, -0.404746),
    ];
    let twin: Outline = mirrored(&plate)
        .into_iter()
        .map(|(x, y, q)| (x + 1.384992, y, q))
        .collect();
    let (u, v) = (
        Vec3::new(-0.038_059, 0.624_291, -0.780_264).normalize(),
        Vec3::new(-0.620_599, 0.597_226, 0.508_112).normalize(),
    );
    let n = u.cross(v).normalize();
    let foot = Point3::new(0.484_23, -0.176_078, -0.283_809);
    let slab = |o: &Outline| {
        let plane = sketch_from_axes(foot, u, v, tol());
        at_rest(&prism::<f64>(o, plane, 1.0), tol())
    };
    let rounded = |body: &topo::AtRestBody<f64>| {
        let high = |v| (point(body, v) - foot).dot(n) > 0.5;
        let mut edges = topo::query::all_edges(body);
        edges.retain(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            high(s) || high(t)
        });
        let out = match Fillet.apply::<f64>(body, &edges, 0.191) {
            Ok(out) => out,
            Err(e) => panic!("{} edges: {e}", edges.len()),
        };
        validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{e:?}"));
        let ((v0, w0), (v1, w1)) = (volume::<f64>(body), volume::<f64>(&out.body));
        (v0 - v1, w0 + w1)
    };
    let one = slab(&plate);
    let made = topo::boolean::union(&one, &slab(&twin), tol()).unwrap();
    let both = at_rest(&made.body().expect("a body").body, tol());
    let ((single, w), (pair, u)) = (rounded(&one), rounded(&both));
    assert!(
        (pair - 2.0 * single).abs() <= 2.0 * w + u + 1e-9,
        "{pair}, not twice {single}"
    );
}
