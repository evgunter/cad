//! **The curved pierce RING lane**: what happens when a straight edge
//! definitely crosses a cylinder WALL rather than a cap.
//!
//! Until this unit the crossing layer had one plane-only assumption
//! left — the pierced face's oriented datum — and the whole family
//! stopped at one typed door, `CurvedPierceUnsupported`, whatever the
//! configuration behind it. The rows here are what the ring lane
//! actually buys, measured rather than asserted:
//!
//! - a box driven through a wall has its crossings FOUND: both operands
//!   split, the pierce ring inserts, and every boolean builds to the
//!   closed form, whether the section runs seam to seam or closes inside
//!   one wall face;
//! - a box definitely clear of the wall still answers, bit for bit;
//! - a box that GRAZES the wall keeps the pierce door, because a
//!   tangency is not a crossing at any order this lane sees;
//! - a cone wall keeps its own door, which is a different one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::Point3;
use sweep::ExtrudeSide;

use geom_core::{Affine3, Point2, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{brick, finished};
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, BooleanError};

/// A cylinder about the z axis, `r = 1`, `z ∈ [−2, 2]` — the wall every
/// row below pierces.
fn pipe() -> AtRestBody<f64> {
    pipe_at((0.0, 0.0))
}

/// [`pipe`] with its axis through `(cx, cy)`.
fn pipe_at((cx, cy): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(cx, cy), 1.0, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0));
    let profile = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let pipe = extrude(
        &profile,
        Extrusion::Distance {
            depth: 4.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    finished("the pipe", pipe, tol)
}

fn union_err(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanError {
    topo::union(a, b, Tol::witness()).expect_err("this pair has no join arm yet")
}

/// `∫ √(1 − y²) dy`.
fn half_chord_integral(y: f64) -> f64 {
    0.5 * (y * (1.0 - y * y).sqrt() + y.asin())
}

/// The area the rectangle `x ∈ [x0, x1]`, `y ∈ [y0, y1]` shares with the
/// unit disc, for the two shapes these rows drive: a rectangle spanning
/// every chord it crosses (`x0 ≤ −1`, `x1 ≥ 1`), or one starting at
/// `x0 > 0` inside the disc and leaving it (`x1 ≥ 1`), so every chord
/// it meets runs from `x0` to the circle.
fn rect_disc_area((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> f64 {
    assert!(
        x1 >= 1.0,
        "the rows' rectangles all leave the disc on the right"
    );
    let half = half_chord_integral(y1) - half_chord_integral(y0);
    if x0 <= -1.0 {
        2.0 * half
    } else {
        half - x0 * (y1 - y0)
    }
}

/// A body's `(solids, vertices, edges, faces, loops)`.
type Census = (usize, usize, usize, usize, usize);

fn census(body: &topo::Body<f64>) -> Census {
    (
        body.solids().count(),
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
        body.loops().count(),
    )
}

/// `a` and `b` under ∪ and ∩ in both member orders and under both ∖,
/// each held to every validation tier, tier 3′ included, and to its
/// closed form, from the operands' volumes and the volume they share.
/// The two member orders of ∪ and of ∩ must agree on the census;
/// returns the census of ∪, ∩, `a ∖ b` and `b ∖ a`.
fn assert_every_op(
    label: &str,
    (a, v_a): (&AtRestBody<f64>, f64),
    (b, v_b): (&AtRestBody<f64>, f64),
    shared: f64,
) -> [Census; 4] {
    let tol = Tol::witness();
    let run = |op: &str, out: Result<topo::BooleanResult<f64>, BooleanError>, truth: f64| {
        let label = format!("{label}, {op}");
        let out = out.unwrap_or_else(|e| panic!("{label}: refused {e:?}"));
        let topo::BooleanResult::Body(out) = out else {
            panic!("{label}: came back empty");
        };
        assert_eq!(topo::validate(&out.body), Ok(()), "{label}: validate");
        assert_eq!(topo::validate_closed(&out.body), Ok(()), "{label}: closed");
        assert_eq!(
            topo::validate_geometric(&out.body, tol),
            Ok(()),
            "{label}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
            Ok(()),
            "{label}: tier 3′"
        );
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap_or_else(|e| panic!("{label}: mass properties {e:?}"));
        assert_eq!(
            m.enclosure.volume_pad, 0.0,
            "{label}: closed-form faces only"
        );
        assert!(
            (m.enclosure.volume - truth).abs() <= 1e-12 * truth.max(1.0),
            "{label}: volume {} against the closed form {truth}",
            m.enclosure.volume
        );
        census(&out.body)
    };
    let union = run("a ∪ b", topo::union(a, b, tol), v_a + v_b - shared);
    let meet = run("a ∩ b", topo::intersect(a, b, tol), shared);
    assert_eq!(
        run("b ∪ a", topo::union(b, a, tol), v_a + v_b - shared),
        union,
        "{label}: ∪ census in both member orders"
    );
    assert_eq!(
        run("b ∩ a", topo::intersect(b, a, tol), shared),
        meet,
        "{label}: ∩ census in both member orders"
    );
    [
        union,
        meet,
        run("a ∖ b", topo::subtract(a, b, tol), v_a - shared),
        run("b ∖ a", topo::subtract(b, a, tol), v_b - shared),
    ]
}

/// The pipe and a bar through its wall under ∪, ∩ and both ∖ (
/// [`assert_every_op`]): the shared volume is the bar's height times
/// [`rect_disc_area`].
fn assert_bar_through_the_pipe(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> [Census; 4] {
    assert_bar_through_the_pipe_at((0.0, 0.0), x, y, z)
}

/// [`assert_bar_through_the_pipe`] with the pipe's axis through `c`
/// and the bar moved with it, so the volumes are the same.
fn assert_bar_through_the_pipe_at(
    c: (f64, f64),
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> [Census; 4] {
    let bar = finished(
        "the bar",
        brick::<f64>(
            (x.0 + c.0, x.1 + c.0),
            (y.0 + c.1, y.1 + c.1),
            z,
            Tol::witness(),
        ),
        Tol::witness(),
    );
    let shared = (z.1 - z.0) * rect_disc_area(x, y);
    let v_bar = (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0);
    assert_every_op(
        &format!("pipe at {c:?}, bar {x:?} × {y:?} × {z:?}"),
        (&pipe_at(c), PI * 4.0),
        (&bar, v_bar),
        shared,
    )
}

/// A block `[cx ± 2] × [cy ± 2] × [−1, 1]` bored through by [`pipe_at`]
/// `c`, built by the boolean itself: its bore is a cylinder wall whose
/// material lies OUTSIDE the cylinder, a face of reversed sense.
fn bored_block_at(c: (f64, f64)) -> (AtRestBody<f64>, f64) {
    let tol = Tol::witness();
    let block = finished(
        "the block",
        brick::<f64>(
            (c.0 - 2.0, c.0 + 2.0),
            (c.1 - 2.0, c.1 + 2.0),
            (-1.0, 1.0),
            tol,
        ),
        tol,
    );
    let topo::BooleanResult::Body(out) =
        topo::subtract(&block, &pipe_at(c), tol).expect("the block bores")
    else {
        panic!("the bored block came back empty");
    };
    (out.body, 32.0 - 2.0 * PI)
}

/// The bored block and a bar crossing its bore under every op: the bar
/// shares all of itself with the block's material but the part in the
/// bore, its height times [`rect_disc_area`].
fn assert_bar_across_the_bore_at(
    c: (f64, f64),
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> [Census; 4] {
    let (bored, v_bored) = bored_block_at(c);
    let bar = finished(
        "the bar",
        brick::<f64>(
            (x.0 + c.0, x.1 + c.0),
            (y.0 + c.1, y.1 + c.1),
            z,
            Tol::witness(),
        ),
        Tol::witness(),
    );
    let v_bar = (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0);
    let shared = v_bar - (z.1 - z.0) * rect_disc_area(x, y);
    assert_every_op(
        &format!("bore at {c:?}, bar {x:?} × {y:?} × {z:?}"),
        (&bored, v_bored),
        (&bar, v_bar),
        shared,
    )
}

/// **The row the ring lane exists for.** A bar driven straight through
/// the pipe crosses the wall in eight places — four box edges, twice
/// each — and every one of them is strictly inside a wall face, on no
/// boundary of either operand. Each half-wall's section runs seam to
/// seam, through the pierce rings, and every op builds.
#[test]
fn a_bar_driven_through_a_wall_builds() {
    assert_bar_through_the_pipe((-1.1, 1.1), (-0.3, 0.3), (-0.3, 0.3));
}

/// The one-sided pose: the bar starts INSIDE the pipe and leaves
/// through the wall once. Its endpoint sides are `(Negative, Positive)`
/// rather than `(Positive, Positive)`, so it enters the lane through
/// the straddle arm instead of the belly arm — a different route to the
/// same roots, and worth its own row because the two arms are argued
/// differently.
#[test]
fn a_bar_leaving_through_one_side_of_a_wall_builds() {
    assert_bar_through_the_pipe((0.5, 1.1), (-0.3, 0.3), (-0.3, 0.3));
}

/// **The asymmetric pose.** The pipe's wall is two faces split at the
/// seam rulings `(±1, 0, z)`, and the bars above straddle both, so each
/// half-wall's section runs seam to seam. Lifted to `y ∈ [0.15, 0.7]`
/// the bar's section on each side closes INSIDE one wall face —
/// azimuths 8.6° to 44.4°, clear of every seam — so the wall is left
/// with a hole: the section's chords join ring to ring, the island's
/// role order is wound on the wall's chart, and the ringed wall
/// measures.
#[test]
fn a_bar_whose_section_closes_inside_one_wall_face_builds() {
    assert_bar_through_the_pipe((-1.1, 1.1), (0.15, 0.7), (-0.4, 0.1));
}

/// **In-face rings pair along the wall, whatever each ring's arc
/// against the gap between them.** A bar `y ∈ [y0, y1]`, `0 < y0 < y1 <
/// 1`, leaves two rings in one half-wall, at azimuths `[asin y0, asin
/// y1]` and its mirror about `x = 0`. Each loose end has two candidate
/// partners, one on its own ring and one across the gap, and once a
/// ring's arc is wider than the gap (`asin y1 − asin y0 > π − 2·asin
/// y1`) the nearer of them by chord is the one across it. Pairing has to
/// read the wall's germ line along its section, not the chord, on both
/// sides of that inequality: `WIDE` lies past it, `NARROW` short of it,
/// and `y1 = 0.9` with `y0` either side of `0.2149` straddles it. Every
/// pose holds the family's census, which no pose's arc or gap moves:
///
/// - **pipe ∪ bar**: the pipe with two stubs; the ringed half-wall has
///   two inner loops, each stub five faces — `(1, 20, 30, 14, 16)`;
/// - **pipe ∩ bar**: a box-shaped piece, two of its faces wall
///   patches — `(1, 8, 12, 6, 6)`;
/// - **pipe ∖ bar**: the pipe tunnelled, genus 1 — `(1, 12, 18, 8, 10)`;
/// - **bar ∖ pipe**: the two stubs, six faces each — `(2, 16, 24, 12, 12)`.
///
/// The bored block mirrors it (bore ∪ bar plugs the bore, genus 2;
/// bore ∖ bar leaves two blind pockets in the bore's walls), at the
/// origin and off it, and so does a bar off centre in `x`.
#[test]
fn in_face_rings_pair_along_the_wall_whatever_the_arc_and_the_gap() {
    const PIPE: [Census; 4] = [
        (1, 20, 30, 14, 16),
        (1, 8, 12, 6, 6),
        (1, 12, 18, 8, 10),
        (2, 16, 24, 12, 12),
    ];
    const BORE: [Census; 4] = [
        (1, 20, 30, 12, 16),
        (2, 16, 24, 12, 12),
        (1, 28, 42, 18, 22),
        (1, 8, 12, 6, 6),
    ];
    const WIDE: [(f64, f64); 5] = [
        (0.1, 0.9),
        (0.15, 0.95),
        (0.2, 0.9),
        (0.5, 0.95),
        (0.3, 0.99),
    ];
    const NARROW: [(f64, f64); 5] = [
        (0.15, 0.7),
        (0.23, 0.9),
        (0.3, 0.8),
        (0.4, 0.6),
        (0.02, 0.6),
    ];
    let z = (-0.4, 0.1);
    for y in WIDE.into_iter().chain(NARROW) {
        for x in [(-1.1, 1.1), (-1.4, 1.2)] {
            for c in [(0.0, 0.0), (3.0, -2.0)] {
                let pose = format!("y {y:?}, x {x:?}, axis at {c:?}");
                assert_eq!(
                    assert_bar_through_the_pipe_at(c, x, y, z),
                    PIPE,
                    "{pose}: the pipe's census (∪, ∩, pipe ∖ bar, bar ∖ pipe)"
                );
                assert_eq!(
                    assert_bar_across_the_bore_at(c, x, y, z),
                    BORE,
                    "{pose}: the bore's census (∪, ∩, bore ∖ bar, bar ∖ bore)"
                );
            }
        }
    }
}

/// **The rows above, with the pipe's axis off the world origin.** A
/// cylinder face's flux is `R²·A + origin·A⃗` summed over every loop,
/// rings included; with the axis through the origin a ring's
/// `origin·A⃗` is `(0, 0, −2)·A⃗`, and a ring on a wall bounds no
/// axial vector area, so dropping that term moved no row. At
/// `(3, −2)` it carries the ring's whole offset: drop it and `rod ∖ bar`
/// measured 11.8951 against 12.0782 with every tier green.
#[test]
fn the_ringed_wall_rows_hold_off_the_origin() {
    let c = (3.0, -2.0);
    assert_bar_through_the_pipe_at(c, (-1.1, 1.1), (-0.3, 0.3), (-0.3, 0.3));
    assert_bar_through_the_pipe_at(c, (0.5, 1.1), (-0.3, 0.3), (-0.3, 0.3));
    assert_bar_through_the_pipe_at(c, (-1.1, 1.1), (0.15, 0.7), (-0.4, 0.1));
}

/// **A thin bar turned about two axes gets through the join — and needs
/// the exact closure to.** The bar `x ∈ [0.3, 3]`, `y ∈ [0.2, 0.8]`,
/// 1 mm thick, turned 0.3 rad about `x` and then 0.5 rad about `y`: its
/// section on the wall is a sinusoid on the chart, and the island the
/// ring lane winds hugs it. Closing that island with a straight chart
/// segment instead of the exact section reverses its sign (the delta
/// review's MI3) and the union refuses `SeamOrientation` at the zip.
/// With the exact closure the ∩ and bar ∖ pipe build, pass every tier
/// and balance against the bar; the ∪ and pipe ∖ bar, whose wall
/// carries a ring trimmed by ellipse arcs, balance against the pipe and
/// the bar less that ∩.
#[test]
fn a_thin_bar_turned_about_two_axes_gets_through_the_join() {
    let tol = Tol::witness();
    let t = 0.001;
    let bar = brick((0.3, 3.0), (0.2, 0.8), (-t / 2.0, t / 2.0), tol);
    let o = geom_core::Point3::origin();
    let turned = topo::transform_rigid(
        &bar,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(o, Vec3::new(1.0, 0.0, 0.0), 0.3),
            tol,
        ),
    )
    .expect("a rigid pose");
    let bar = topo::transform_rigid(
        &turned,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(o, Vec3::new(0.0, 1.0, 0.0), 0.5),
            tol,
        ),
    )
    .expect("a rigid pose");
    let bar = finished("the turned bar", bar, tol);
    let pipe = pipe();
    let measure = |op: &str, out: Result<topo::BooleanResult<f64>, BooleanError>| {
        let out = out.unwrap_or_else(|e| panic!("turned thin bar, {op}: refused {e:?}"));
        let topo::BooleanResult::Body(out) = out else {
            panic!("turned thin bar, {op}: came back empty");
        };
        assert_eq!(
            topo::validate_geometric(&out.body, tol),
            Ok(()),
            "turned thin bar, {op}: tier 3"
        );
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap_or_else(|e| panic!("turned thin bar, {op}: mass properties {e:?}"));
        (m.enclosure.volume, m.enclosure.volume_pad)
    };
    let (vi, pi) = measure("∩", topo::intersect(&pipe, &bar, tol));
    let (vd, pd) = measure("bar ∖ pipe", topo::subtract(&bar, &pipe, tol));
    let v_bar = 2.7 * 0.6 * t;
    assert!(
        vi > 0.0 && vd > 0.0 && (vi + vd - v_bar).abs() <= pi + pd + 1e-12 * v_bar,
        "∩ {vi} + bar ∖ pipe {vd} against the bar {v_bar}"
    );
    let v_pipe = 4.0 * PI;
    let (vu, pu) = measure("∪", topo::union(&pipe, &bar, tol));
    let (vp, pp) = measure("pipe ∖ bar", topo::subtract(&pipe, &bar, tol));
    assert!(
        (vu - (v_pipe + v_bar - vi)).abs() <= pu + pi + 1e-12 * v_pipe,
        "∪ {vu} against the pipe and the bar less ∩ {vi}"
    );
    assert!(
        (vp - (v_pipe - vi)).abs() <= pp + pi + 1e-12 * v_pipe,
        "pipe ∖ bar {vp} against the pipe less ∩ {vi}"
    );
}

/// **A wall's sense bit is checked against its boundary even when the
/// wall is notched or ringed.** Tier 3's check 6 reads a cylinder
/// face's side off every loop's chart area; flipping the bit of a
/// notched wall (the bar driven seam to seam) or of a ringed one (the
/// bar whose section closes inside one wall face) must refuse
/// `CurvedSenseInverted` on that face.
#[test]
fn a_notched_or_ringed_walls_flipped_sense_refuses() {
    let tol = Tol::witness();
    for (what, y, z, ringed) in [
        ("notched", (-0.3, 0.3), (-0.3, 0.3), false),
        ("ringed", (0.15, 0.7), (-0.4, 0.1), true),
    ] {
        let bar = finished("the bar", brick::<f64>((-1.1, 1.1), y, z, tol), tol);
        let topo::BooleanResult::Body(out) = topo::union(&pipe(), &bar, tol).expect("builds")
        else {
            panic!("{what}: empty");
        };
        let body = out.body;
        let wall = body
            .faces()
            .find(|(fk, f)| {
                let cylinder = matches!(body.face_surface(*fk), Ok(topo::Surface::Cylinder { .. }));
                let outer_edges = match body.get_loop(f.outer).map(|l| l.boundary) {
                    Some(topo::LoopBoundary::Cycle { first }) => {
                        body.loop_cycle(first).map_or(0, |c| c.len())
                    }
                    _ => 0,
                };
                cylinder
                    && if ringed {
                        !f.rings.is_empty()
                    } else {
                        f.rings.is_empty() && outer_edges > 4
                    }
            })
            .map(|(k, _)| k)
            .unwrap_or_else(|| panic!("{what}: the union has such a wall"));
        assert_eq!(
            topo::validate_geometric(&body, tol),
            Ok(()),
            "{what}: as built"
        );
        let flipped = body
            .flipped_face_sense_for_tests(wall, geom_core::Tol::witness())
            .expect("live face key");
        let errs = topo::validate_geometric(&flipped, tol)
            .expect_err(&format!("{what}: a flipped wall must refuse"));
        assert!(
            errs.iter().any(
                |e| matches!(e, topo::ValidationError::CurvedSenseInverted { face } if *face == wall)
            ),
            "{what}: expected CurvedSenseInverted on the flipped wall, got {errs:?}"
        );
    }
}

/// **A ring on a wall of reversed sense.** The bore of a bored block is
/// a cylinder face whose outward normal is `−r̂`: the island the ring
/// lane winds on its chart turns the other way about the outward
/// normal, and the role order reads the face's sense bit to say so.
/// Every pose, at the origin and off it.
#[test]
fn a_bar_across_a_bore_builds() {
    for c in [(0.0, 0.0), (3.0, -2.0)] {
        assert_bar_across_the_bore_at(c, (-1.1, 1.1), (-0.3, 0.3), (-0.3, 0.3));
        assert_bar_across_the_bore_at(c, (0.5, 1.1), (-0.3, 0.3), (-0.3, 0.3));
        assert_bar_across_the_bore_at(c, (-1.1, 1.1), (0.15, 0.7), (-0.4, 0.1));
    }
}

/// The OUT direction of the same reach, metered: a bar definitely clear
/// of the wall still answers, and answers with a volume. The operands'
/// padded extents overlap, so the pair is examined by the sweep rather
/// than pruned — the clearance is decided, not avoided.
#[test]
fn a_bar_clear_of_the_wall_still_answers() {
    let tol = Tol::witness();
    let topo::BooleanResult::Body(out) = topo::union(
        &pipe(),
        &finished(
            "the bar",
            brick::<f64>((1.5, 2.5), (-0.3, 0.3), (-0.3, 0.3), tol),
            tol,
        ),
        tol,
    )
    .expect("no crossing to route") else {
        panic!("two clear solids union into a two-shell body");
    };
    assert_eq!(out.body.shells().count(), 2);
    assert_eq!(topo::validate_geometric(&out.body, tol), Ok(()), "tier 3");
    let v = topo::test_support::pinned_volume("the measured body", &out.body, tol).volume;
    let truth = PI * 4.0 + 1.0 * 0.6 * 0.6;
    assert!((v - truth).abs() < 1e-12, "{v} vs {truth}");
}

/// The bar `x ∈ [−3, 3]`, `y ∈ [−1, 1]`, `z ∈ [−0.3, 0.3]`, turned
/// `turn` about its long edge at `y = 1`, `z = 0.3`, which stays tangent
/// to [`pipe`]'s wall at `(0, 1, 0.3)`.
fn bar_on_the_wall(turn: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let about = Affine3::translation(Vec3::new(0.0, 1.0, 0.3))
        * Affine3::rotation_about_axis(geom_core::Point3::origin(), Vec3::unit_x(), turn)
        * Affine3::translation(Vec3::new(0.0, -1.0, -0.3));
    let bar = brick::<f64>((-3.0, 3.0), (-1.0, 1.0), (-0.3, 0.3), tol);
    finished(
        "the bar",
        topo::transform_rigid(&bar, &geom_core::test_support::rigid(&about, tol)).unwrap(),
        tol,
    )
}

/// **A planted red for the lane's fence.** The bar widened until its
/// long edge at `y = 1`, `z = 0.3` is TANGENT to the wall, then turned
/// about that edge so neither face beside it is: the edge stands at
/// distance exactly `r` from the axis at one point, so the certified
/// discriminant is zero and there is no crossing to find, and no glued
/// tangency decides the touch. A tangency ties every first-order datum
/// the pierce machinery reads, so the lane must refuse it rather than
/// pick a side — the pierce door, unchanged. (Unturned, the bar's face
/// is tangent to the wall along a ruling, and the glue decides the
/// touch: [`a_bar_tangent_to_the_wall_answers_at_its_closed_forms`].)
#[test]
fn a_bar_grazing_the_wall_keeps_the_pierce_door() {
    let (pipe, bar) = (pipe(), bar_on_the_wall(0.2));
    let err = union_err(&pipe, &bar);
    let BooleanError::CurvedPierceUnsupported { operand, edge, .. } = err else {
        panic!("a tangency is not a crossing: {err:?}");
    };
    // **The variant alone would not pin this row.** Any other frontier
    // of the same kind would satisfy it, so the refusing edge's CARRIER
    // is asserted too: the tangency this row plants is the bar's long
    // straight edge at `y = ±1`, and a Circle or a sphere face reaching
    // the same variant would be a different finding wearing this row's
    // name.
    let owner = match operand {
        topo::Operand::A => &pipe,
        topo::Operand::B => &bar,
    };
    let Some(topo::CurveGeom::Certified(c)) = owner
        .get_edge(edge)
        .and_then(|e| owner.get_curve_geom(e.curve))
    else {
        panic!("the named edge has no certified curve");
    };
    assert!(
        matches!(c.carrier(), topo::Curve3::Line(_)),
        "the grazing red must refuse on the tangent LINE: {:?}",
        c.carrier()
    );
}

/// **A bar tangent to the wall along a ruling answers at its closed
/// forms.** The unturned bar's faces `y = ±1` are tangent to the pipe's
/// wall along the rulings through `(0, ±1)`, which the glue decides; its
/// long edges cross those rulings with no vertex there. The pipe less
/// the bar, their union and their common part build; the bar less the
/// pipe leaves the crescents between face and wall material, which owe
/// two coincident cusp edges no arm builds
/// (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`),
/// and refuses typed.
#[test]
fn a_bar_tangent_to_the_wall_answers_at_its_closed_forms() {
    let tol = Tol::witness();
    let (pipe, bar) = (pipe(), bar_on_the_wall(0.0));
    let (common, vpipe, vbar) = (0.6 * PI, 4.0 * PI, 6.0 * 2.0 * 0.6);
    for (what, got, want) in [
        (
            "pipe ∪ bar",
            topo::union(&pipe, &bar, tol),
            vpipe + vbar - common,
        ),
        (
            "bar ∪ pipe",
            topo::union(&bar, &pipe, tol),
            vpipe + vbar - common,
        ),
        ("pipe ∩ bar", topo::intersect(&pipe, &bar, tol), common),
        ("bar ∩ pipe", topo::intersect(&bar, &pipe, tol), common),
        (
            "pipe ∖ bar",
            topo::subtract(&pipe, &bar, tol),
            vpipe - common,
        ),
    ] {
        let Ok(topo::BooleanResult::Body(out)) = got else {
            panic!("{what}: a body, got {got:?}");
        };
        assert_eq!(
            topo::validate_geometric(&out.body, tol),
            Ok(()),
            "{what}: tier 3"
        );
        let v = topo::test_support::pinned_volume("the measured body", &out.body, tol).volume;
        assert!(
            (v - want).abs() < 1e-9 * want,
            "{what}: volume {v} vs {want}"
        );
        // One sheet bounds the result along each ruling and the other runs
        // through it, so nothing is recorded there (C7).
        assert_eq!(
            topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
            Ok(()),
            "{what}: tier 3′"
        );
        assert!(
            out.contacts().is_empty(),
            "{what}: no record, got {:?}",
            out.contacts()
        );
    }
    let got = topo::subtract(&bar, &pipe, tol);
    assert!(
        matches!(&got, Err(BooleanError::CarryRefused { .. })),
        "bar ∖ pipe: the material crescent's refusal, got {got:?}"
    );
}

/// **The bar's length does not move the outcome.** The same bar made
/// LONG: at `x = ±3` against a wall of radius 1 the pierce vertex's
/// shorter edge fragment is 1.9 m, nearly twice the radius, so the
/// edge re-crosses nothing but runs far past where the wall's sagitta
/// outgrows its first-order departure. The sector side is a statement
/// about the bound near the vertex, and the curvature charge certifies
/// it at the distance where it is largest (`slope·r/2`), so the long
/// bar builds as the short one does.
#[test]
fn a_long_armed_bar_builds() {
    assert_bar_through_the_pipe((-3.0, 3.0), (-0.3, 0.3), (-0.3, 0.3));
}

/// **A cone wall cut along its axis refuses, naming the conic.** The
/// bar's side planes `z = 0.25` and `z = 0.35` run parallel to the
/// frustum's axis, so each meets the cone wall in a HYPERBOLA, whose
/// arcs are rational-quadratic NURBS carriers (`geom_brep`'s C1) the
/// Boolean has no crossing layer for. The cone is on the operand roster, so the pair passes the gate
/// and the crossing layer, and the join's section frame names the conic:
/// `GermSectionOpenConic`, never a missing arm and never a body.
#[test]
fn a_cone_wall_cut_along_its_axis_names_the_hyperbola() {
    let tol = Tol::witness();
    let frustum = {
        let lp = bulge_loop(
            [(0.2, 0.0), (0.6, 0.0), (0.4, 0.6), (0.2, 0.6)]
                .into_iter()
                .map(|(r, y)| (Point2::new(r, y), 0.0))
                .collect(),
        );
        let profile = Profile::new(SketchPlane::xy(), vec![lp])
            .validate(tol)
            .unwrap();
        revolve(
            &profile,
            RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            Revolution::Full,
            tol,
        )
        .unwrap()
        .body
    };
    let err = union_err(
        &finished("the frustum", frustum, tol),
        &finished(
            "the bar",
            brick::<f64>((-1.0, 1.0), (-0.05, 0.05), (0.25, 0.35), tol),
            tol,
        ),
    );
    assert!(
        matches!(
            err,
            BooleanError::GermSectionOpenConic {
                conic: geom_brep::OpenConic::Hyperbola,
                a_kind: geom::SurfaceKind::Cone,
                b_kind: geom::SurfaceKind::Plane,
                ..
            }
        ),
        "the hyperbola's refusal: {err:?}"
    );
}

/// `∫∫ f(a, b) da db` over `[a0, a1] × [b0, b1]` by a 20-point
/// Gauss–Legendre rule per axis on 8 panels each — far below every
/// tolerance below for the smooth integrands the rows hand it.
fn gauss_2d(f: impl Fn(f64, f64) -> f64, (a0, a1): (f64, f64), (b0, b1): (f64, f64)) -> f64 {
    // Nodes and weights on [−1, 1], by Newton on P₂₀.
    let n = 20;
    let mut nodes = Vec::with_capacity(n);
    for i in 0..n {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 0.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let k = k as f64;
                (p0, p1) = (p1, ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k);
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let step = p1 / dp;
            x -= step;
            if step.abs() < 1e-16 {
                break;
            }
        }
        nodes.push((x, 2.0 / ((1.0 - x * x) * dp * dp)));
    }
    let panels = 8;
    let axis = |lo: f64, hi: f64| -> Vec<(f64, f64)> {
        let h = (hi - lo) / panels as f64;
        (0..panels)
            .flat_map(|p| {
                let c = lo + h * (p as f64 + 0.5);
                nodes
                    .iter()
                    .map(move |&(x, w)| (c + 0.5 * h * x, 0.5 * h * w))
            })
            .collect()
    };
    let bs = axis(b0, b1);
    axis(a0, a1)
        .into_iter()
        .map(|(a, wa)| bs.iter().map(|&(b, wb)| wa * wb * f(a, b)).sum::<f64>())
        .sum()
}

/// The brick `x ∈ (cx − 1.1, cx + 1.1)`, `y ∈ (cy + 0.2, cy + 0.7)`,
/// `z ∈ (−0.15, 0.15)` turned by `theta` about the x axis through
/// `(cx, cy + 0.45, 0)`, against [`pipe_at`] `(cx, cy)`: each of `ops`
/// builds, passes tier 3 and meets its exact volume. ∩ is
/// `∬ 2·√(1 − y²)` over the turned section (each chord of the section
/// crosses the disc whole, since `|x − cx| ≤ 1.1` and `|y − cy| < 1`),
/// and `∪ = pipe + bar − ∩`, `pipe ∖ bar = pipe − ∩`, `bar ∖ pipe = bar − ∩`.
fn assert_turned_bar_through_the_pipe(theta: f64, (cx, cy): (f64, f64), ops: &[&str]) {
    let tol = Tol::witness();
    let v_pipe = 4.0 * PI;
    let v_bar = 2.2 * 0.5 * 0.3;
    let pipe = pipe_at((cx, cy));
    let bar = brick(
        (cx - 1.1, cx + 1.1),
        (cy + 0.2, cy + 0.7),
        (-0.15, 0.15),
        tol,
    );
    let bar = topo::transform_rigid(
        &bar,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                geom_core::Point3::new(cx, cy + 0.45, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                theta,
            ),
            tol,
        ),
    )
    .expect("a rigid pose");
    let bar = finished("the turned bar", bar, tol);
    let (c, s) = (theta.cos(), theta.sin());
    let v_cap = gauss_2d(
        |a, b| {
            let y = 0.45 + a * c - b * s;
            2.0 * (1.0 - y * y).sqrt()
        },
        (-0.25, 0.25),
        (-0.15, 0.15),
    );
    for &op in ops {
        let (out, exact) = match op {
            "∩" => (topo::intersect(&pipe, &bar, tol), v_cap),
            "∪" => (topo::union(&pipe, &bar, tol), v_pipe + v_bar - v_cap),
            "pipe ∖ bar" => (topo::subtract(&pipe, &bar, tol), v_pipe - v_cap),
            "bar ∖ pipe" => (topo::subtract(&bar, &pipe, tol), v_bar - v_cap),
            other => panic!("no such op {other}"),
        };
        let pose = format!("θ = {theta}, axis at ({cx}, {cy}), {op}");
        let topo::BooleanResult::Body(out) =
            out.unwrap_or_else(|e| panic!("{pose}: refused {e:?}"))
        else {
            panic!("{pose}: came back empty");
        };
        assert_eq!(
            topo::validate_geometric(&out.body, tol),
            Ok(()),
            "{pose}: tier 3"
        );
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap_or_else(|e| panic!("{pose}: mass properties {e:?}"));
        assert!(
            (m.enclosure.volume - exact).abs() <= m.enclosure.volume_pad + 1e-9 * exact,
            "{pose}: volume {} ± {} against the exact {exact}",
            m.enclosure.volume,
            m.enclosure.volume_pad
        );
    }
}

/// **A wall ringed by ellipse arcs measures**, at every tilt the item
/// names and in every op ([`assert_turned_bar_through_the_pipe`]): the
/// brick turned about the x axis crosses the pipe's wall in two rings
/// of ellipse arcs, one each side of the axis, which the ∪ and
/// pipe ∖ bar walls carry and the cylinder's quadrature reads as loops
/// of their own.
#[test]
fn a_wall_ringed_by_ellipse_arcs_measures() {
    for theta in [0.3, 0.7, 1.0, 1.3] {
        assert_turned_bar_through_the_pipe(
            theta,
            (0.0, 0.0),
            &["∩", "∪", "pipe ∖ bar", "bar ∖ pipe"],
        );
    }
}

/// **The ringed wall off the axis**: with the pipe's axis at `(3, −2)`
/// a ring's share of the wall's `origin·A⃗` is not zero, so the ∪ and
/// pipe ∖ bar walls miss their volumes by the ring's share unless the
/// quadrature sums every loop's vector area. (At the origin a ring on
/// a wall bounds no axial vector area and the term drops out.)
#[test]
fn a_ringed_wall_off_the_origin_counts_its_rings_position() {
    assert_turned_bar_through_the_pipe(0.7, (3.0, -2.0), &["∪", "pipe ∖ bar"]);
}

/// MEASUREMENT ONLY (review probe): the door's verdict on each op's body of
/// the bar tangent to the wall, asked on main with no gate.
#[test]
fn zz_review_probe_the_bar_tangent_to_the_wall_asked_at_the_door() {
    let tol = Tol::witness();
    let (pipe, bar) = (pipe(), bar_on_the_wall(0.0));
    let mut lines = Vec::new();
    for (what, got) in [
        ("pipe ∪ bar", topo::union(&pipe, &bar, tol)),
        ("bar ∪ pipe", topo::union(&bar, &pipe, tol)),
        ("pipe ∩ bar", topo::intersect(&pipe, &bar, tol)),
        ("bar ∩ pipe", topo::intersect(&bar, &pipe, tol)),
        ("pipe ∖ bar", topo::subtract(&pipe, &bar, tol)),
    ] {
        let Ok(topo::BooleanResult::Body(out)) = got else {
            lines.push(format!("REVIEWPROBE {what}: no body"));
            continue;
        };
        let body = &out.body;
        let verdict = match topo::geometric(body, tol) {
            Err(e) => format!("not geometric: {e:?}"),
            Ok(of) => format!(
                "{:?}",
                topo::clearance::embedded(
                    &of,
                    body.faces().map(|(k, _)| k).collect(),
                    geom_core::Band::linear(tol).unwrap(),
                    topo::clearance::Budgets {
                        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                    },
                )
                .verdict
            ),
        };
        lines.push(format!("REVIEWPROBE {what}: {verdict}"));
    }
    panic!("\n{}", lines.join("\n"));
}

/// MEASUREMENT ONLY (review probe): the door's verdict on the two unions of
/// the bar tangent to the wall, in the program's five poses.
#[test]
fn zz_review_probe_the_bar_tangent_to_the_wall_in_five_poses() {
    let tol = Tol::witness();
    let (pipe, bar) = (pipe(), bar_on_the_wall(0.0));
    let ask = |body: &topo::Body<f64>| match topo::geometric(body, tol) {
        Err(e) => format!("not geometric: {e:?}"),
        Ok(of) => format!(
            "{:?}",
            topo::clearance::embedded(
                &of,
                body.faces().map(|(k, _)| k).collect(),
                geom_core::Band::linear(tol).unwrap(),
                topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            )
            .verdict
        ),
    };
    let moved = |b: &AtRestBody<f64>, m: &Affine3<f64>| {
        finished(
            "moved",
            topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol)).unwrap(),
            tol,
        )
    };
    let mut lines = Vec::new();
    for (what, got) in [
        ("pipe ∪ bar", topo::union(&pipe, &bar, tol)),
        ("bar ∪ pipe", topo::union(&bar, &pipe, tol)),
    ] {
        let Ok(topo::BooleanResult::Body(out)) = got else {
            lines.push(format!("REVIEWPOSE {what}: no body"));
            continue;
        };
        let body: AtRestBody<f64> = out.body;
        let turn = Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            0.7,
        );
        let across =
            topo::Reflection::across(Point3::new(0.1, -0.2, 0.4), Vec3::new(1.0, 2.0, 3.0), tol)
                .unwrap();
        let mirrored =
            topo::test_support::completed(topo::mirror_body(&body, &across).unwrap(), tol)
                .expect("the mirror image's rows complete");
        let poses: Vec<(&str, topo::Body<f64>)> = vec![
            ("as built", body.clone().into_body()),
            ("turned", moved(&body, &turn).into_body()),
            (
                "a hundred units out",
                moved(&body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))).into_body(),
            ),
            (
                "non-dyadic",
                moved(&body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))).into_body(),
            ),
            ("mirrored", mirrored),
        ];
        for (pose, b) in &poses {
            lines.push(format!("REVIEWPOSE {what}, {pose}: {}", ask(b)));
        }
    }
    panic!("\n{}", lines.join("\n"));
}
