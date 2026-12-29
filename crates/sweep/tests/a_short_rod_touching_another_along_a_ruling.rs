//! **Two round posts that touch along a ruling combine, however short one
//! is.** Both have an edge on the touch. The short one's ends meet the long
//! one's wall inside it, where the wall is divided at a place the kernel picks,
//! so the two walls' sectors there can overlap off the touch alone, each
//! reaching its line by the opposite ray. An edge along either ray is not on
//! the other's wall, and none of it is a crossing. Below a height of about
//! `√(2rε)` the wall leaves its tangent plane by less than `ε` over the whole
//! height, and a side read against it ties.
//!
//! The interiors are disjoint, so `∪` is the two volumes summed, `∩` is empty
//! and each difference is its minuend.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{extruded, finished, sketch_at};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A post of radius `r` about `(cx, 2.5)` over `z`, its two seams at `phase` and
/// half a turn on.
fn post(cx: f64, r: f64, phase: f64, z: [f64; 2]) -> AtRestBody<f64> {
    let at = |t: f64| Point2::new(cx + r * t.cos(), 2.5 + r * t.sin());
    let circle = bulge_loop(vec![(at(phase), 1.0), (at(phase + PI), 1.0)]);
    finished(
        "a post",
        extruded(sketch_at(z[0]), vec![circle], z[1] - z[0], tol()),
        tol(),
    )
}

/// Every op of `a` and `b`, which only touch, in both orders, against their
/// volumes, each body's to its own.
fn touch(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, volumes: [f64; 2]) {
    combine(what, a, b, volumes, 0.0);
}

/// [`touch`] of two parts that share `both` of their volumes.
fn combine(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, [va, vb]: [f64; 2], both: f64) {
    let ops = [
        ("A ∪ B", BooleanOp::Union, a, b, va + vb - both),
        ("B ∪ A", BooleanOp::Union, b, a, va + vb - both),
        ("A ∖ B", BooleanOp::Subtract, a, b, va - both),
        ("B ∖ A", BooleanOp::Subtract, b, a, vb - both),
        ("A ∩ B", BooleanOp::Intersect, a, b, both),
        ("B ∩ A", BooleanOp::Intersect, b, a, both),
    ];
    for (op, how, x, y, want) in ops {
        let out = topo::boolean_op_with(how, x, y, topo::SweepStrategy::Realized, tol());
        let body = match out {
            Ok(BooleanResult::Empty) => {
                assert!(want == 0.0, "{what}, {op}: empty, want {want}");
                continue;
            }
            Ok(BooleanResult::Body(body)) => body,
            Err(e) => panic!("{what}, {op}: refused {e:?}"),
        };
        let got = topo::test_support::pinned_volume("the answer", &body.body, tol()).volume;
        assert!(
            (got - want).abs() <= 1e-9 * want,
            "{what}, {op}: {got}, want {want}"
        );
        let apart = how == BooleanOp::Union && both == 0.0;
        let solids = if apart { 2 } else { 1 };
        assert_eq!(body.body.solids().count(), solids, "{what}, {op}");
    }
}

/// Heights about `√(2rε)`, where a wall of radius `r` starts to leave its
/// tangent plane by `ε`, each a power of two, which places both ends exactly.
/// Between the first two the least `ε` has heights at which a division of the
/// long wall is refused in band, its new edge's description left undecided by
/// its rounding.
fn heights(r: f64) -> [f64; 4] {
    [30.0, 1.0, 0.3, 0.08].map(|k| (k * (2.0 * r * tol().eps()).sqrt()).log2().round().exp2())
}

/// **Two posts** of radius `r`, one a unit up from the other's foot and `down`
/// below it, the other `h` tall, their seams at these phases.
fn posts(r: f64, h: f64, down: f64, [pa, pb]: [f64; 2]) {
    let long = post(1.0 - r, r, pa, [-down, 1.0]);
    let short = post(1.0 + r, r, pb, [0.0, h]);
    let area = PI * r * r;
    let what = format!("r {r}, {h:e} high, the long one {down} below, seams {pa}, {pb}");
    touch(&what, &long, &short, [area * (1.0 + down), area * h]);
}

/// The pose of [`a_short_post_beside_a_long_one_combines_at_every_height`] whose
/// walls bend by about `ε` over the short one, both seams on the touch.
#[test]
fn a_short_post_beside_a_long_one_combines() {
    posts(0.5, heights(0.5)[1], 0.0, [0.0, 0.0]);
}

/// **The short one at the long one's foot and part way up it**, both seams on
/// the touch, or one. Red where a pair of sectors speaks for a ray that the
/// other does not hold: an odd count of crossings, where both are on it.
#[test]
fn a_short_post_beside_a_long_one_combines_at_every_height() {
    for r in [0.5, 0.0625] {
        for h in heights(r) {
            for down in [0.0, 1.0] {
                for seams in [[0.0, 0.0], [0.0, FRAC_PI_2], [FRAC_PI_2, 0.0]] {
                    posts(r, h, down, seams);
                }
            }
        }
    }
}

/// The part of `whole` over the plane `z = slope·(y − 2.5) + rise`, or under it.
fn beside_a_slant(
    whole: &AtRestBody<f64>,
    (slope, rise): (f64, f64),
    over: bool,
) -> AtRestBody<f64> {
    let at = |y: f64| slope * (y - 2.5) + rise;
    let far = if over { -9.0 } else { 9.0 };
    let mut off = [(0.5, far), (4.5, far), (4.5, at(4.5)), (0.5, at(0.5))];
    if !over {
        off.reverse();
    }
    let off = ProfileLoop::polygon(off.map(|(y, z)| Point2::new(y, z)));
    let side = SketchPlane::yz();
    let cut = finished("a cut", extruded(side, vec![off], 4.0, tol()), tol());
    let Ok(BooleanResult::Body(left)) = topo::subtract(whole, &cut, tol()) else {
        panic!("the slant cut");
    };
    left.body
}

/// The half of `whole` over the plane `z = slope·(y − 2.5)`.
fn over_a_slant(whole: &AtRestBody<f64>, slope: f64) -> AtRestBody<f64> {
    beside_a_slant(whole, (slope, 0.0), true)
}

/// **A post whose foot is cut on a slant**, over one that ends where the slant
/// crosses the touch: the slanted edge is the bound inside the other's corner,
/// and no divider is.
#[test]
fn a_post_cut_on_a_slant_over_another_combines() {
    for slope in [1.0, -1.0, 0.3] {
        for (pa, pb) in [(0.0, 0.0), (FRAC_PI_2, 0.0)] {
            // The plane passes the post's axis at `z = 0`, so half of it is left.
            let over = over_a_slant(&post(1.0, 0.5, pa, [-3.0, 3.0]), slope);
            let area = PI * 0.25;
            for (z, height) in [([-1.0, 0.0], 1.0), ([0.0, 1.0], 1.0)] {
                let what = format!("slope {slope}, seams {pa}, {pb}, the other over {z:?}");
                let other = post(2.0, 0.5, pb, z);
                touch(&what, &over, &other, [area * 3.0, area * height]);
            }
        }
    }
}

/// A height so far under `√(2rε)` that a rod of it ends each slanted edge
/// within `ε` of its wall's tangent plane.
fn stub() -> f64 {
    (0.1 * tol().eps().sqrt()).log2().round().exp2()
}

/// A block over `z` with a round bore of radius 0.6 about `(0.9, 2.5)`, one wall
/// of it at `x = 1.5`, its seams at `phase`, and its volume.
fn bored(phase: f64, z: [f64; 2]) -> (AtRestBody<f64>, f64) {
    let at = |t: f64| Point2::new(0.9 + 0.6 * t.cos(), 2.5 + 0.6 * t.sin());
    let bore = bulge_loop(vec![(at(phase), 1.0), (at(phase + PI), 1.0)]);
    let outer = [(0.0, 1.0), (3.0, 1.0), (3.0, 4.0), (0.0, 4.0)];
    let outer = RawLoop::polygon(outer.map(|(x, y)| Point2::new(x, y)));
    let height = z[1] - z[0];
    let block = extruded(sketch_at(z[0]), vec![outer, bore], height, tol());
    (
        finished("a block", block, tol()),
        height * (9.0 - PI * 0.36),
    )
}

/// **A post cut on a slant beside a stub that ends where the slant crosses the
/// touch**, a bore so cut about the same stub, and such a post inside a ring as
/// thin as the stub: the wall that is read lies outside the other's carrier in
/// the first two, and inside it in the third.
/// The slanted edge is cut where the stub's wall ends, and over the piece
/// neither wall leaves the other's tangent plane by `ε`: the side is the one
/// that the glue recorded. With the piece lumped on its senses there is an odd
/// count of crossings; with the pair of sectors on the touch throughout kept,
/// where both posts have a seam there, a record on the face survives.
#[test]
fn a_slant_beside_a_stub_combines() {
    slant_beside_a_stub(-1.0, [0.0, 0.0]);
    slant_in_a_bore_about_a_stub(1.0, FRAC_PI_2);
    slant_inside_a_thin_ring(1.0, [FRAC_PI_2, FRAC_PI_2]);
}

/// [`a_slant_beside_a_stub_combines`] at more slopes and seams.
#[test]
fn a_slant_beside_a_stub_combines_at_every_slope() {
    for slope in [-0.3, -1.0, -2.0] {
        slant_beside_a_stub(slope, [0.0, 0.0]);
    }
    for slope in [1.0, -1.0, 0.3, 2.0] {
        for pa in [0.0, FRAC_PI_2] {
            slant_beside_a_stub(slope, [pa, FRAC_PI_2]);
            slant_in_a_bore_about_a_stub(slope, pa);
            slant_inside_a_thin_ring(slope, [pa, FRAC_PI_2]);
        }
    }
}

/// The two posts' seams are at `[pa, pb]`.
fn slant_beside_a_stub(slope: f64, [pa, pb]: [f64; 2]) {
    let (h, area) = (stub(), PI * 0.25);
    let long = over_a_slant(&post(1.0, 0.5, pa, [-3.0, 3.0]), slope);
    let beside = post(2.0, 0.5, pb, [-h, 0.0]);
    let what = format!("slope {slope}, seams {pa}, {pb}, a stub of {h:e}");
    touch(&what, &long, &beside, [area * 3.0, area * h]);
}

/// **A post cut on a slant and a stub of another radius**, beside it and inside
/// it: the slanted edge between the two walls runs within `ε` of the stub's, and
/// its ellipse is the post's own section alone. Read over its turn it is off the
/// stub's wall, and a union with that edge is refused as a fault of the kernel's.
#[test]
fn a_slant_beside_a_stub_of_another_radius_combines() {
    for slope in [1.0, -2.0] {
        slant_and_a_stub_of_radius(0.35, false, slope, [0.7, 0.0]);
        slant_and_a_stub_of_radius(0.35, true, slope, [0.7, FRAC_PI_2]);
    }
}

/// [`a_slant_beside_a_stub_of_another_radius_combines`] at more radii, slopes
/// and seams.
#[test]
fn a_slant_beside_a_stub_of_another_radius_combines_at_every_slope() {
    for (r, inside) in [(0.35, false), (0.35, true), (0.175, true), (1.0, false)] {
        for slope in [1.0, 2.0, -2.0, 0.3] {
            for seams in [[0.7, FRAC_PI_2], [FRAC_PI_2, 0.0]] {
                slant_and_a_stub_of_radius(r, inside, slope, seams);
            }
        }
    }
}

/// The post's radius is 0.7 and the stub's `r`, its seams at `pb`.
fn slant_and_a_stub_of_radius(r: f64, inside: bool, slope: f64, [pa, pb]: [f64; 2]) {
    let h = stub();
    let long = over_a_slant(&post(0.8, 0.7, pa, [-3.0, 3.0]), slope);
    let centre = if inside { 1.5 - r } else { 1.5 + r };
    let stub = post(centre, r, pb, [-h, 0.0]);
    // Under `z = 0` the plane leaves less than half of the stub, by a wedge
    // `h/|slope|` across at its foot.
    let half = PI * r * r * h / 2.0 - r * h * h / slope.abs();
    let what = format!("slope {slope}, seams {pa}, {pb}, a stub of radius {r}, inside {inside}");
    let volumes = [PI * 0.49 * 3.0, PI * r * r * h];
    combine(
        &what,
        &long,
        &stub,
        volumes,
        if inside { half } else { 0.0 },
    );
}

/// The bore's seams are at `pa`.
fn slant_in_a_bore_about_a_stub(slope: f64, pa: f64) {
    let h = stub();
    let (block, volume) = bored(pa, [-3.0, 3.0]);
    let bore = over_a_slant(&block, slope);
    let inside = post(1.0, 0.5, FRAC_PI_2, [-h, 0.0]);
    let what = format!("slope {slope}, a bore with seams {pa} about a stub of {h:e}");
    // The plane passes the block's middle at `z = 0`, so half of it is left.
    touch(&what, &bore, &inside, [volume / 2.0, PI * 0.25 * h]);
}

/// A post cut on a slant inside a ring as thin as the stub, the seams of the
/// ring's bore at `pb`.
fn slant_inside_a_thin_ring(slope: f64, [pa, pb]: [f64; 2]) {
    let h = stub();
    let long = over_a_slant(&post(1.0, 0.5, pa, [-3.0, 3.0]), slope);
    let (ring, volume) = bored(pb, [-h, 0.0]);
    let what = format!("slope {slope}, seams {pa}, {pb}, in a ring {h:e} thin");
    touch(&what, &long, &ring, [PI * 0.25 * 3.0, volume]);
}

/// The part of `whole` over (or under) two planes that meet on `y = 2.5` at
/// `z = at`, each rising from there at `slope`.
fn beside_a_valley(
    whole: &AtRestBody<f64>,
    (slope, at): (f64, f64),
    over: bool,
) -> AtRestBody<f64> {
    let end = at + 2.0 * slope;
    let far = if over { -20.0 } else { 20.0 };
    let mut off = vec![(0.5, far), (4.5, far), (4.5, end), (2.5, at), (0.5, end)];
    if !over {
        off.reverse();
    }
    let off = off
        .into_iter()
        .map(|(y, z)| Point2::new(y, z))
        .collect::<Vec<_>>();
    let off = extruded(SketchPlane::yz(), vec![RawLoop::polygon(off)], 6.0, tol());
    let Ok(BooleanResult::Body(left)) =
        topo::subtract(whole, &finished("a cut", off, tol()), tol())
    else {
        panic!("the valley cut");
    };
    left.body
}

/// The refusal names a round wall of each part, `a`'s first.
fn refused_beside_an_edge(
    out: &Result<BooleanResult<f64>, BooleanError>,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) {
    let Err(BooleanError::TouchEndsBesideEdge { faces: [fa, fb] }) = *out else {
        panic!("{out:?}");
    };
    for (body, face) in [(a, fa), (b, fb)] {
        let surface = body.face_surface(face).expect("a face of the part");
        assert!(
            matches!(surface, geom::Surface::Cylinder { .. }),
            "{surface:?}"
        );
    }
}

/// **Two touches that end beside an edge at one vertex**: a post whose foot
/// rises both ways from the touch, beside a thin slice of another that falls
/// both ways from it. Two crossings that are not there leave an even count at
/// the vertex, and the join is left with ends that pair with none: refused by
/// the touch's name there too.
#[test]
fn two_touches_that_end_at_one_vertex_are_refused_by_that_name() {
    let h = stub();
    let long = beside_a_valley(&post(1.0, 0.5, 0.0, [-4.0, 4.0]), (1.0, 0.0), true);
    let thin = beside_a_valley(&post(2.0, 0.5, 0.0, [-4.0, 4.0]), (-1.0, -h), true);
    let thin = beside_a_valley(&thin, (-1.0, 2.0 * h), false);
    for (a, b) in [(&long, &thin), (&thin, &long)] {
        let out = topo::union(a, b, tol());
        refused_beside_an_edge(&out, a, b);
        assert!(matches!(
            topo::intersect(a, b, tol()),
            Ok(BooleanResult::Empty)
        ));
    }
}

/// **A stub about the height where the slant crosses the touch** ends beside
/// an edge that only one of the two walls runs on beside. Its union is refused
/// by that name, never as a fault of the kernel's; the other ops are the touch's.
#[test]
fn a_slant_beside_a_stub_about_it_is_refused_where_the_touch_ends() {
    let h = stub();
    let long = over_a_slant(&post(1.0, 0.5, 0.0, [-4.0, 4.0]), -1.0);
    let about = post(2.0, 0.5, 0.0, [-h, 2.0 * h]);
    for (a, b) in [(&long, &about), (&about, &long)] {
        let out = topo::union(a, b, tol());
        refused_beside_an_edge(&out, a, b);
        assert!(matches!(
            topo::intersect(a, b, tol()),
            Ok(BooleanResult::Empty)
        ));
        let Ok(BooleanResult::Body(left)) = topo::subtract(a, b, tol()) else {
            panic!("the difference");
        };
        let volume =
            |b: &AtRestBody<f64>| topo::test_support::pinned_volume("the answer", b, tol()).volume;
        let (got, want) = (volume(&left.body), volume(a));
        assert!((got - want).abs() <= 1e-9 * want, "{got}, want {want}");
    }
}

/// **An edge read in the other part's face, which ends on the touch**: a post
/// cut on a slant a stub's height below another's seam, beside a slice of that
/// one as thin, cut on a slant of its own. The edge that pierces the wall there
/// takes the recorded side too; lumped on its senses the union is left with ends
/// that pair with none.
#[test]
fn an_edge_that_pierces_beside_the_touch_takes_the_recorded_side() {
    let (h, area) = (stub(), PI * 0.0625);
    let under = beside_a_slant(&post(1.25, 0.25, FRAC_PI_2, [-3.0, 3.0]), (-0.3, -h), false);
    let slice = beside_a_slant(&post(1.75, 0.25, 0.0, [-2.0 * h, h]), (-1.0, 0.0), true);
    // The slice's plane passes its axis a third of the way down it.
    let volumes = [area * (3.0 - h), area * 1.5 * h - 0.75 * h * h];
    touch(&format!("a slice of {h:e}"), &under, &slice, volumes);
}

/// The union of two parts, which builds.
fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(both)) => both.body,
        other => panic!("two parts whose union builds: {other:?}"),
    }
}

/// **The ends are loose at another record than the touch's**: a post cut on a
/// slant with a block on it that reaches past the touch, beside a stub about the
/// height where the slant crosses it. The ends of the touch's own vertex pair all
/// pair up, and the loose ones are where the block's edges end in the stub's caps,
/// on the wall that the touch did not decide a bound against.
#[test]
fn a_touch_is_named_for_ends_left_loose_at_another_record() {
    let h = tol().eps().sqrt().log2().round().exp2();
    let long = over_a_slant(&post(1.0, 0.5, FRAC_PI_2, [-3.0, 3.0]), 0.3);
    let block = topo::test_support::brick::<f64>((1.4, 1.9), (2.3, 2.5), (0.0, 1.0), tol());
    let long = united(&long, &finished("a block", block, tol()));
    let about = post(2.0, 0.5, 0.7, [-h, h]);
    for (a, b) in [(&long, &about), (&about, &long)] {
        refused_beside_an_edge(&topo::union(a, b, tol()), a, b);
    }
}

/// A saddle and the half-space of its tangent plane at the origin, both within
/// `x` and `z` of 1.5 and 4 there: their cut leaves its node's four ends unpaired.
fn saddle_and_its_half() -> [AtRestBody<f64>; 2] {
    let section = |s: f64| {
        let corners = [(-1.0, -2.0), (1.0, -2.0), (1.0, s), (-1.0, -s)];
        vec![bulge_loop(
            corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        )]
    };
    let saddle = sweep::loft_body(
        &[section(-1.0), section(1.0)],
        &sweep::test_support::stacked_at(&[-1.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the saddle lofts");
    let half = topo::test_support::brick::<f64>((-1.5, 1.5), (0.0, 4.0), (-4.0, 4.0), tol());
    [
        finished("the saddle", saddle.body, tol()),
        finished("the half-space", half, tol()),
    ]
}

/// The refusal is the kernel's own, of `ends` loose ends.
fn refused_as_loose(out: &Result<BooleanResult<f64>, BooleanError>, ends: usize) {
    let Err(BooleanError::Join(join)) = out else {
        panic!("{out:?}");
    };
    assert!(
        matches!(join.error(), topo::JoinError::UnpairedLooseEnds { count } if *count == ends),
        "{out:?}"
    );
}

/// **A fault elsewhere is not laid to a touch that has no part in it**: a saddle
/// cut by its tangent plane leaves its node's four ends unpaired. Two posts clear
/// of it, one joined to each part, touch from inside along their seams, and cross
/// at the vertex where the inner one's slanted foot meets the outer one's end.
/// Their touch does not decide a bound there, and all of that vertex's ends pair.
#[test]
fn a_touch_away_from_the_loose_ends_is_not_named_for_them() {
    let [saddle, half] = saddle_and_its_half();
    let outer = post(3.0, 1.0, 0.0, [0.0, 0.25]);
    let inner = over_a_slant(&post(2.5, 0.5, 0.0, [-3.0, 3.0]), 1.0);
    united(&outer, &inner);
    let out = topo::union(&united(&saddle, &outer), &united(&half, &inner), tol());
    refused_as_loose(&out, 4);
}

/// **Nor is it where the touch leaves loose ends of its own**: the saddle beside
/// two touches that end at one vertex. The touch does not account for the saddle's
/// four ends, so the fault is not hidden behind its name.
#[test]
fn a_touch_with_loose_ends_does_not_hide_a_fault_elsewhere() {
    let [saddle, half] = saddle_and_its_half();
    let h = stub();
    let long = beside_a_valley(&post(2.5, 0.5, 0.0, [-4.0, 4.0]), (1.0, 0.0), true);
    let thin = beside_a_valley(&post(3.5, 0.5, 0.0, [-4.0, 4.0]), (-1.0, -h), true);
    let thin = beside_a_valley(&thin, (-1.0, 2.0 * h), false);
    refused_beside_an_edge(&topo::union(&long, &thin, tol()), &long, &thin);
    let out = topo::union(&united(&saddle, &long), &united(&half, &thin), tol());
    refused_as_loose(&out, 8);
}
