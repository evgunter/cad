//! The loft and the sweep — the tour's DEFINITIONAL stop (M5 PR 10;
//! frontier closed at M6-3), narration **and, since the montage
//! refresh, the skin scenes**.
//!
//! The narration stays beside the scenes ([`stops`]): it is the
//! *geometry* layer (`loft_geometry` / `sweep_geometry` — control
//! nets, weights, the MEASURED interpolation claim, the not-ruled
//! claim), which no render can show.
//!
//! # The scenes and the corpus (montage-v3 curation)
//!
//! - `lofts` — ONE cell carrying the lofts of one section stack, side
//!   by side, since the montage-v3 curation (Ev, 2026-08-30). Two
//!   adjacent cells were not showing a minimal pair:
//!   `compose_montage.py` trims and scales every cell independently,
//!   so the panels arrived at two different scales and the silhouette
//!   comparison was distorted by the composer. One frame gives them
//!   one camera AND one scale. Each body keeps its own name, export
//!   and narration line.
//! - `twisted_loft` — the third thing a loft reads from its author:
//!   `loft_prism`'s sections at its placements, the top square's
//!   corners listed from the second. The loft pairs corners by where
//!   each loop starts, so the walls twist a quarter turn by
//!   correspondence alone. The kernel's door and the document's
//!   `Node::Loft` read the start the same way (the section's own
//!   vertex order), so the cell spells it where its siblings are
//!   spelled, at `loft_body`. Rendered `2 · LOFT_PAIR_GAP` along +x.
//! - `loft_prism` — the same BODY as the corpus fixture
//!   `step-export/tests/common/mod.rs::loft_prism()` (recipe-layer
//!   twin: `editor-core/tests/corpus/loft_prism.rs`; acceptance + the
//!   derived V = 9 m³ bracket: `sweep/tests/m6_loft_body.rs`). Same
//!   sections, same placements, same degree — re-authored here rather
//!   than shared, and pinned by the volume its derivation produces
//!   (see [`stops`]), which is what the cross-link is actually for.
//! - `nonuniform_loft` — since montage-v2 the scene LEADS the corpus
//!   (as the lily does): the corpus fixture
//!   (`common/mod.rs::nonuniform_loft()`, #210/#207) keeps its
//!   z = 0/1/3 spacing, but at that spacing the pair's silhouettes
//!   are nearly indistinguishable — bulge peak at 49.4% vs 50% of
//!   height, peak half-width 1.419 vs 1.375. The SCENE
//!   re-places the same
//!   sections at z = 0/0.15/2 — same sections, same total height,
//!   ONLY the middle placement moves — driving the bulge to
//!   half-width 1.853 at 38.5% of height: silhouette-obvious. Rendered
//!   `LOFT_PAIR_GAP` along +x of its twin by `transform_rigid` on the
//!   BUILT body — the walls are described NURBS nets, which the rigid
//!   map carries by their control points.
//! - `s_duct` — a square swept along two opposed quarter arcs, written
//!   as a document: the profile, the path drawn as its own two arcs
//!   (`Node::Path`) and `Node::Sweep`. An arc leg is a partial revolve
//!   of the section, so every wall is a plane or a cylinder, and the
//!   volume and area are Pappus's exactly. Standalone (Ev, #218
//!   follow-up): two glued partial revolves make the same solid.
//! - `twisted_duct` — the FITTED sweep (`sweep_body`): the profile is
//!   carried to stations along a spline and the walls are skinned
//!   through them, which is what a path that is no chain of lines and
//!   arcs takes. Its spine is the twisted
//!   cubic (At, Bt², Ct³), the class NO assembly of revolves
//!   reaches — its torsion is nowhere zero (τ = 12ABC/|r′×r″|²,
//!   constant numerator), while a revolve's spine is a planar
//!   circular arc and gluing revolves only concatenates planar arcs.
//!   Two shadow-proof standalone renders ride beside it
//!   (`twisted_duct_shadow_{z,y}`, the silhouette3 pattern): the
//!   z-shadow is a parabola (no inflection), the y-shadow a cubic S
//!   (one inflection) — parallel projections of a PLANAR curve are
//!   all affine images of one another, and affine maps preserve
//!   inflection count, so no planar spine casts both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::authoring::{p2, polygon};
use pncad::document::{
    CancelToken, Doc, EvalOptions, Evaluation, Formula, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, Recording, evaluate,
};
use pncad::geom_core::{Point2, Point3, RigidMotion, UnitVec3, Vec3};
use pncad::prelude::{Bulge, End, Open, Start, Via};
use pncad::profile::SketchPlane;
use pncad::profile::{ConstructedLoop, ConstructedSegment};
use pncad::sweep::skin::{Section, loft_geometry, loft_parameters, sweep_geometry};
use pncad::sweep::{SketchSegment, segment_curve, sweep_places};
use pncad::topo::readback::euler_counts;

use crate::scalar::frame_across;
use crate::{SceneBody, TourStop, View};
use pncad::geom_core::Tol;

/// A square-with-an-arc section, scaled by `s` (LIB-U3 profile
/// vocabulary: one loop, the arc as vertex 1's bulge).
fn chain(s: f64, tol: Tol) -> Section<ConstructedLoop<f64>> {
    // Lattice-authored since LIB-RETTAIL (raw `ProfileLoop` construction
    // is no longer presented surface, Ev's ruling on #413). The one
    // curved leg was a bulge of 0.25 on the vertex at (2, 0); the same
    // arc, said through the lattice, is `arc_to(Via { .. })` through the
    // apex the bulge implies. INVARIANT (why the point is exactly this):
    // for chord A->B of length L, apex = midpoint - n_hat * (L*b/2) with
    // n_hat the left normal, so b = 0.25 on the chord (2,0)->(2,1) puts
    // the apex at x = 2 + 0.125, y = 0.5 — and bulge_from_via returns
    // 0.25 back from it.
    let p = |x: f64, y: f64| Point2::new(x * s, y * s);
    let loop_ = Open
        .at(p(0.0, 0.0))
        .line_to(p(2.0, 0.0), tol)
        .and_then(|t| {
            t.arc_to(
                Via {
                    q: p(2.125, 0.5),
                    p: p(2.0, 1.0),
                },
                tol,
            )
        })
        .and_then(|t| t.line_to(p(0.0, 1.0), tol))
        .and_then(|t| t.line_to(Start, tol))
        .expect("the arc-and-lines section authors");
    vec![loop_.into()]
}

/// The tour's loft + sweep stop.
pub fn narration(tol: Tol) {
    println!("\n-- the loft and the sweep (M5 PR 10: definitional NURBS walls) --");

    // ---- The loft: three sections, the middle one scaled. ----
    let places = [0.0, 1.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let sections = [chain(1.0, tol), chain(1.6, tol), chain(1.0, tol)];
    let params = loft_parameters(
        &sections,
        &places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the three sections skin");
    let loft = loft_geometry(
        &sections,
        &places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        &params,
        tol,
    )
    .expect("the three-section loft skins");
    println!(
        "== loft: 3 sections (1.0 / 1.6 / 1.0 scale) x 1 loop x {} segments ==",
        loft.walls[0].len()
    );
    for (j, wall) in loft.walls[0].iter().enumerate() {
        let (nu, nv) = wall.control_counts();
        println!(
            "   wall {j}: degree {}x{} NURBS, {nu}x{nv} control points, weights {}",
            wall.knots_u_f64_interim().degree(),
            wall.knots_v_f64_interim().degree(),
            if wall.constant_weight().is_some() {
                "one constant (integral)"
            } else {
                "rational (the arc is exact)"
            }
        );
    }

    // The interpolation claim, MEASURED (not asserted): the surface
    // reproduces each section at its own v-parameter.
    let mut worst = 0.0f64;
    for (j, wall) in loft.walls[0].iter().enumerate() {
        for (k, v) in loft.section_params.iter().enumerate() {
            let section = &loft.sections[0][j][k];
            let n = 8 * section.control().len();
            for i in 0..=n {
                #[allow(clippy::cast_precision_loss)]
                let u = i as f64 / n as f64;
                worst = worst.max(wall.eval(u, *v).distance(section.eval(u)));
            }
        }
    }
    println!(
        "   interpolation verified by EVALUATION at every section parameter: \
         worst deviation {worst:.3e} m (eps = {:.0e})",
        tol.eps()
    );

    // The middle is not the average of the ends: no wall is ruled.
    let wall = &loft.walls[0][0];
    let mid = wall.eval(0.5, loft.section_params[1]);
    let (a, b) = (wall.eval(0.5, 0.0), wall.eval(0.5, 1.0));
    let ruled = Point3::new(
        0.5f64.mul_add(b.x - a.x, a.x),
        0.5f64.mul_add(b.y - a.y, a.y),
        0.5f64.mul_add(b.z - a.z, a.z),
    );
    println!(
        "   the loft is NOT ruled: wall 0 bulges {:.4} m off the section-0/2 chord \
         at mid-height",
        mid.distance(ruled)
    );

    // ---- The sweep: the same profile carried along an arc path. ----
    // The path is the arc from (0, 0) to (3, 3) with bulge 0.4.
    // GAP (work/pydoor/a-sweep-path-is-borrowed-from-a-closed-loop.md):
    // the chain is an `OpenPath`, but `sweep_geometry` takes a curve and
    // no public door makes one of a chain, so the caller takes its one
    // leg out and converts that (`segment_curve`).
    let arc_path = Open
        .at(Point2::new(0.0, 0.0))
        .arc_to(
            Bulge {
                p: Point2::new(3.0, 3.0),
                b: 0.4,
            },
            tol,
        )
        .and_then(|t| t.end(tol))
        .expect("the arc authors")
        .chain;
    let leg = arc_path.legs().next().expect("the chain's one leg");
    let ConstructedSegment::Arc { arc, .. } = leg.segment else {
        unreachable!("a bulge of 0.4 lowers to an arc");
    };
    let (a, b) = (leg.from, leg.to);
    let path = segment_curve(SketchSegment::Arc { a, b, arc }).expect("the path converts");
    // The starting placement is the world frame at the path's start,
    // turned onto its start tangent by the least turn.
    // `sweep_geometry` carries that frame along the path from there.
    let (t0, _) = path.domain();
    let (p, tau) = path.ders1(t0);
    let place = SketchPlane::from_frame(frame_across(p, tau, tol));
    let swept =
        sweep_geometry(&chain(1.0, tol), place, &path, 5, 3, tol).expect("the arc sweep skins");
    println!(
        "== sweep: 1 profile carried along an arc path at {} stations, v-degree 3 ==",
        swept.section_params.len()
    );
    println!(
        "   the START placement is the kernel's, not this caller's: \
         RigidMotion::axes_xy(start point).turned_onto(start tangent) is the world \
         frame turned by the least turn so its local +Z is that tangent, REFUSING \
         typed across the band around the world -z, where the least turn is not \
         decided (at -z itself there is no one least turn). A different \
         roll is a rotation composed about the tangent, not a second door (the \
         twisted_tube scene below is that caller)"
    );
    println!(
        "   {} walls; the frame is path-FOLLOWING (the start frame carried station to \
         station by the rotation-minimizing frame, which turns about no tangent); a \
         path that turns a half turn between two stations refuses typed, and more \
         stations sweep it",
        swept.walls[0].len()
    );

    println!(
        "   the loft/sweep BODIES are scenes now (frontier fully retired): \
         lofts (loft_prism + nonuniform_loft + twisted_loft in one cell), \
         twisted_duct — see the stops below"
    );
}

// ---- The scene constructions -------------------------------------
//
// THE CORPUS SHAPES ARE COPIED HERE, DELIBERATELY, AND NOTHING LINKS
// THE COPIES. Their other home is `step-export/tests/common/mod.rs`
// (and, for the elbow, `sweep::test_support`, which that fixture and
// the tessellation suites all delegate to), which is another crate's
// TEST-SUPPORT module: gated behind a dev-only feature, not
// published, and not something a user of this library could import. A
// demo exists to show the library the way a user would meet it, so
// reaching into a test module would make this file worse evidence,
// not better — and there is no public door that hands out corpus
// fixtures.
//
// What that costs is exactly one thing: these numbers can drift apart
// from the corpus's silently. So the cross-link is pinned where it is
// load-bearing rather than asserted in prose — `stops` checks the
// prism body against the volume `sweep/tests/m6_loft_body.rs` DERIVES
// for the fixture, and `loft_parameters` is ASKED rather than
// re-derived.

/// A closed four-line quad section (one loop) — the plainest
/// INTEGRAL profile: unit weights, no arc anywhere.
///
/// The same section as `common/mod.rs::quad`, by value; not the same
/// code. That one is a test fixture and spells its vertex table
/// directly, behind the door that exists for fixtures; this one goes
/// through the façade's polygon door, which classifies every corner at
/// authoring — the spelling this tour is here to show, and the only one
/// a consumer has.
fn quad(pts: [(f64, f64); 4], tol: Tol) -> Section<ConstructedLoop<f64>> {
    vec![polygon(&pts, tol).expect("the quad section")]
}

/// The prism's end sections.
///
/// **A stated copy of the kernel's corpus sections, and it stays one.**
/// The kernel spells them once, in `sweep::test_support`, behind a
/// dev-only feature; this is a `src/` binary linking the façade as an
/// ordinary dependency, so it cannot reach that door — and should not
/// want to. The tour is evidence about the public API from an outside
/// consumer's seat (`memories/demo-purpose.md`), and a scene that
/// reached into a test fixture would stop being evidence about the
/// library. Nothing reddens if these numbers and the kernel's diverge,
/// so they are a copy in the full sense; what they are checked against
/// is this scene's own arithmetic ([`LOFT_PAIR_GAP`] is spaced off the
/// flare below) and the rendered frame.
const PRISM_SQUARE: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
/// Its middle section: the NON-AFFINE trapezoid whose two bottom
/// corners flare by ±d, d = 0.375.
const PRISM_TRAPEZOID: [(f64, f64); 4] = [(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// How far along +x the non-uniform loft renders from its twin. The
/// prism reaches half-width 1.375 (its trapezoid) and the non-uniform
/// skin overshoots to 1.853, so 4 m leaves 4 − 1.375 − 1.853 ≈ 0.77 m
/// of clear air between the two silhouettes at the shared camera —
/// separated without either shrinking to make room. The twisted loft
/// stands at twice the gap; its turning walls reach 1.38 m toward the
/// pair (MEASURED off its mesh), leaving ≈ 0.77 m.
const LOFT_PAIR_GAP: f64 = 4.0;

/// The S-duct's arc radius.
const S_R: f64 = 2.0;
/// The profile half-width. The same value as `sweep::test_support`'s
/// `ELBOW_H`, copied — that home is behind a dev-only feature this
/// binary cannot turn on, so the two are not linked and nothing would
/// notice if one moved.
const ELBOW_H: f64 = 0.25;

/// The twisted tube's stations. Six is enough for a degree-3 skin to
/// follow the spine and few enough that every one of them is a
/// number the note can print.
pub const TUBE_STATIONS: usize = 6;
/// The tube's outer half-width at the base: twice the neighbouring
/// sweep's [`ELBOW_H`], so that at montage scale the HOLE and the
/// taper are both legible on a 4.4 m spine. What the two cells share
/// is the spine, not the section.
const TUBE_OUT: f64 = 2.0 * ELBOW_H;
/// The inner half-width at the base. `TUBE_IN / TUBE_OUT` is 3/5, so
/// the hollow ratio `1 − λ²` is 16/25 — exact in binary, which is what
/// lets the volume oracle be an equality rather than a bracket.
const TUBE_IN: f64 = 0.3;
/// What the section tapers TO, as a fraction of the base.
const TUBE_TAPER_END: f64 = 0.5;
/// The authored roll, radians over the whole spine. Deliberately not a
/// multiple of a quarter turn: a square's axis is only defined mod
/// π/2, so a quarter-turn roll would be indistinguishable from none.
pub const TUBE_ROLL: f64 = 1.0;

/// The section's scale at station `i` — linear from 1 to
/// [`TUBE_TAPER_END`].
fn tube_taper(i: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let u = i as f64 / (TUBE_STATIONS - 1) as f64;
    (TUBE_TAPER_END - 1.0).mul_add(u, 1.0)
}

/// The twisted cubic `r(t) = (At, Bt², Ct³)` on `t ∈ [−1, 1]`, the
/// degree-3 interpolant through 33 exact points — the spine the
/// `twisted_duct` sweep cell and the `twisted_tube` loft cell share.
/// Its torsion `τ = 12ABC/|r′×r″|²` has a constant numerator, so no
/// point of it has an osculating plane the curve stays in.
pub fn cubic_spine() -> pncad::geom::NurbsCurve3<f64> {
    let points: Vec<Point3<f64>> = (0..=32)
        .map(|k| {
            let t = 2.0f64.mul_add(f64::from(k) / 32.0, -1.0);
            Point3::new(TC_A * t, TC_B * t * t, TC_C * t * t * t)
        })
        .collect();
    pncad::geom::NurbsCurve3::interpolate(&points, 3).expect("the cubic interpolates")
}

/// The twisted cubic's coefficients `(A, B, C)`: the spine's shape,
/// and the torsion figure the `twisted_duct` note prints.
const TC_A: f64 = 2.2;
const TC_B: f64 = 1.3;
const TC_C: f64 = 1.5;

/// A centred square LOOP of half-width `h` — one loop, so an annular
/// section is two of them.
fn square(h: f64, tol: Tol) -> pncad::profile::ConstructedLoop<f64> {
    polygon(&[(-h, -h), (h, -h), (h, h), (-h, h)], tol).expect("the square loop")
}

/// The twisted tube's station placements on `path`: the world frame at
/// its start turned onto its start tangent ([`frame_across`]), carried
/// to each of [`TUBE_STATIONS`] uniform shares of its parameter by the
/// sweep's own carry (`sweep_places`), then rolled `roll · u` about
/// the tangent at station `u`.
///
/// Roll is a composition, not a second door: it turns the AXES about
/// each frame's own +Z and leaves the origin on the spine, where a
/// world rotation about the tangent line would rebuild the station
/// point as `R·q + (I − R)·q` and move it off by a few ulps.
pub fn tube_places(
    path: &pncad::geom::NurbsCurve3<f64>,
    roll: f64,
    tol: Tol,
) -> Vec<SketchPlane<f64>> {
    let (lo, _) = path.domain();
    let (start, tangent) = path.ders1(lo);
    let carried = sweep_places(
        SketchPlane::from_frame(frame_across(start, tangent, tol)),
        path,
        TUBE_STATIONS,
        tol,
    )
    .expect("the spine carries its start frame to every station");
    carried
        .into_iter()
        .enumerate()
        .map(|(i, plane)| {
            #[allow(clippy::cast_precision_loss)]
            let u = i as f64 / (TUBE_STATIONS - 1) as f64;
            let roll = RigidMotion::rotation(UnitVec3::exact_z(), roll * u).expect("a finite roll");
            SketchPlane::from_frame(plane.frame().compose(roll).expect("a finite station"))
        })
        .collect()
}

/// The widths of a body's two END CAPS — the largest distance between
/// two vertices of one cap face, which for a square annulus is the
/// outer square's diagonal.
///
/// The caps are the two faces carrying a RING: a loft's walls have one
/// loop each and only an annular section's caps have two.
fn cap_widths(body: &pncad::topo::Body<f64>) -> (f64, f64) {
    let mut widths: Vec<f64> = body
        .faces()
        .filter(|(_, f)| f.rings.len() == 1)
        .map(|(k, _)| face_span(body, k))
        .collect();
    assert_eq!(
        widths.len(),
        2,
        "an annular loft has exactly two ringed caps"
    );
    widths.sort_by(|x, y| y.partial_cmp(x).expect("spans are finite"));
    (widths[0], widths[1])
}

/// The largest distance between two vertices of one face.
fn face_span(body: &pncad::topo::Body<f64>, face: pncad::topo::FaceKey) -> f64 {
    let ps = face_points(body, face);
    let mut best = 0.0f64;
    for (i, p) in ps.iter().enumerate() {
        for q in &ps[i + 1..] {
            best = best.max((*p - *q).norm());
        }
    }
    best
}

/// Every vertex position on a face, through its loops' cycles.
fn face_points(body: &pncad::topo::Body<f64>, face: pncad::topo::FaceKey) -> Vec<Point3<f64>> {
    let mut out = Vec::new();
    let f = body.face(face).expect("the face resolves");
    for (_, l, _) in f.loops() {
        let pncad::topo::LoopBoundary::Cycle { first } = l.boundary else {
            continue;
        };
        for he in body.loop_cycle(first).expect("the cycle walks") {
            let hed = body.get_half_edge(he).expect("the half-edge resolves");
            let v = body.get_vertex(hed.start).expect("the vertex resolves");
            out.push(*body.get_point(v.point).expect("the point resolves"));
        }
    }
    out
}

/// The NARROW cap's own in-plane axis: the direction of its longest
/// vertex pair, sign-normalised so two frames a roll apart compare.
fn tip_axis(body: &pncad::topo::Body<f64>) -> Vec3<f64> {
    let (_, tip) = cap_widths(body);
    let face = body
        .faces()
        .filter(|(_, f)| f.rings.len() == 1)
        .find(|(k, _)| (face_span(body, *k) - tip).abs() < 1e-12)
        .expect("the narrow cap is one of the two")
        .0;
    let ps = face_points(body, face);
    let mut best = (0.0f64, Vec3::new(1.0, 0.0, 0.0));
    for (i, p) in ps.iter().enumerate() {
        for q in &ps[i + 1..] {
            let d = *p - *q;
            if d.norm() > best.0 {
                best = (d.norm(), d.normalize());
            }
        }
    }
    let v = best.1;
    if v.x < 0.0 { v * -1.0 } else { v }
}

/// Section placements: pure translations up the world z-axis (also
/// `common/mod.rs::lofted_at_z`).
fn lofted_at_z(zs: &[f64]) -> Vec<SketchPlane<f64>> {
    zs.iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect()
}

/// The square/trapezoid/square section stack both loft scenes share —
/// the minimal pair's shared half.
/// The middle section's v-parameter at the montage spacing
/// (z = 0/0.15/2), `(3√29/(3√29 + √5701) + 3/40)/2` — the pin the
/// stop's note narrates, checked against `loft_parameters` at build
/// time.
// The kernel's answer, one ulp below the closed form evaluated in f64
// (0.12562684454950906): the mean over eight rows rounds differently.
const NONUNIFORM_T: f64 = 0.12562684454950904;

fn prism_sections(tol: Tol) -> Vec<Section<ConstructedLoop<f64>>> {
    vec![
        quad(PRISM_SQUARE, tol),
        quad(PRISM_TRAPEZOID, tol),
        quad(PRISM_SQUARE, tol),
    ]
}

/// The prism's sections with the TOP square authored from its second
/// corner: the same four points, so the same section, but a loft pairs
/// corners by where each loop starts, so every bottom corner `c_k` now
/// runs to the top's `c_{k+1}` — a quarter turn the author wrote.
fn twisted_sections(tol: Tol) -> Vec<Section<ConstructedLoop<f64>>> {
    let mut top = PRISM_SQUARE;
    top.rotate_left(1);
    vec![
        quad(PRISM_SQUARE, tol),
        quad(PRISM_TRAPEZOID, tol),
        quad(top, tol),
    ]
}

/// Every edge from the bottom cap (z = 0) to the top cap (z = 2), as
/// the plan positions of its (bottom, top) ends, sorted.
fn struts(body: &pncad::topo::Body<f64>) -> Vec<[f64; 4]> {
    let at = |v| pncad::topo::readback::vertex_point(body, v).expect("a live vertex");
    let mut out: Vec<[f64; 4]> = body
        .edges()
        .filter_map(|(k, _)| {
            let (a, b) = body.edge_vertices(k).expect("a live edge");
            let (p, q) = (at(a), at(b));
            let (lo, hi) = if p.z < q.z { (p, q) } else { (q, p) };
            (lo.z == 0.0 && hi.z == 2.0).then_some([lo.x, lo.y, hi.x, hi.y])
        })
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite corners"));
    out
}

/// Every vertex point of `body`, sorted — what its placements put
/// where.
fn corner_points(body: &pncad::topo::Body<f64>) -> Vec<[f64; 3]> {
    let mut out: Vec<[f64; 3]> = body.vertex_points().map(|(_, p)| [p.x, p.y, p.z]).collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite corners"));
    out
}

/// The S-duct as a document, and its sweep: a square carried along a
/// quarter arc to the left and one to the right.
fn s_duct_document(tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    let drawn = |loop_: LoopProgram<Formula>| ProfileProgram {
        loops: vec![loop_],
        ids: Vec::new(),
        on: None,
    };
    let square =
        LoopProgram::rectangle(0.0, 0.0, 2.0 * ELBOW_H, 2.0 * ELBOW_H).expect("a finite square");
    let s = Open
        .at(p2(0.0, 0.0))
        .toward(1.0, 0.0, tol)
        .and_then(|t| t.arc_to(End { p: p2(S_R, S_R) }, tol))
        .and_then(|t| {
            t.tangent().arc_to(
                End {
                    p: p2(2.0 * S_R, 2.0 * S_R),
                },
                tol,
            )
        })
        .and_then(|t| t.end(tol))
        .expect("the S is two tangent quarter arcs");
    let s = LoopProgram::from_recorded(&s.program).expect("a recording lifts");

    let blank = Doc::empty_derived("s_duct", tol);
    let mut doc = Recording::start(&blank, tol);
    let square = doc
        .insert(Node::Profile(drawn(square)))
        .expect("the section");
    let path = doc.insert(Node::Path(drawn(s))).expect("the path");
    let duct = doc
        .insert(Node::Sweep {
            profile: square.into(),
            path: path.into(),
            // The path's left is the section's +y, so the S bends that
            // way first.
            heading: Formula::turn_over(4).expect("a quarter turn"),
        })
        .expect("the sweep");
    (doc.finish().expect("every edit applied").doc, duct)
}

/// The S-duct's recipe, as a document the GUI can open: the duct placed
/// in the world.
pub fn s_duct_gallery_document(tol: Tol) -> ProfileDoc {
    let (doc, duct) = s_duct_document(tol);
    let placed = crate::world::place_in_world(&doc, duct, tol);
    crate::world::set_product(&placed.doc, &[Operand::Node(placed.placement)], tol)
}

/// **The S-duct's stop, held to Pappus.** The path lies in a plane and
/// carries the section's centre, so a leg sweeps the section's area, and
/// its outline, through the leg's own length: `V = (2h)²·L` and
/// `A = 8h·L + 2·(2h)²`, with `L = πR` for two quarter turns.
fn s_duct_stop(tol: Tol) -> TourStop {
    let (doc, duct) = s_duct_document(tol);
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    let value = ev.value(duct).expect("the duct evaluated");
    let Some(Some(body)) = value.payload.one_body() else {
        panic!("a sweep is one body, got {:?}", value.payload)
    };
    let body = pncad::topo::Body::clone(&crate::world::in_its_space(body, tol));

    let side = 2.0 * ELBOW_H;
    let length = PI * S_R;
    let (volume, area) = (
        side * side * length,
        4.0 * side * length + 2.0 * side * side,
    );
    let got =
        pncad::topo::mass_properties(&crate::booleans::at_rest(&body, tol), tol, crate::printed())
            .expect("the S-duct has a volume")
            .enclosure;
    assert!(
        (got.volume - volume).abs() <= got.volume_pad + 1e-12 * volume
            && (got.surface_area - area).abs() <= got.area_pad + 1e-12 * area,
        "the S-duct's V = {} ± {} and A = {} ± {} against Pappus's {volume} and {area}",
        got.volume,
        got.volume_pad,
        got.surface_area,
        got.area_pad,
    );

    TourStop {
        name: "s_duct",
        caption: "s_duct (an S path in ONE sweep op)".to_string(),
        // Standalone (Ev, #218 follow-up): two glued partial revolves
        // make this solid too, so the montage's not-a-revolve cell is
        // the twisted cubic's.
        montage: false,
        story: "a 0.5 m square swept through an S: two OPPOSED quarter arcs of radius 2, \
                drawn as a path of two arc legs. A leg is the section turned about the \
                arc's own axis, so nothing is sampled and nothing is fitted: the outer \
                and inner walls are cylinders, and each side wall is one plane, running \
                on across the joint where the bend changes hands. On a planar path the \
                section turns only about the plane's normal, so the square never rolls",
        ops: "a document: Node::Profile (the square) + Node::Path (arc_to(End), tangent, \
              arc_to(End)) -> Node::Sweep (heading a quarter turn)",
        delta: 5e-3,
        note: Some(format!(
            "V = (2h)^2 * pi*R = {volume:.9} m^3 and A = 8h * pi*R + 2(2h)^2 = {area:.9} m^2 \
             by Pappus, exactly: the path is planar and carries the section's centre"
        )),
        // The S lives in the world x = 0 plane, so the camera sits
        // near the +x axis: the double bend is the OUTLINE, not a
        // shading gradient (#218 review — same acceptance as the
        // loft pair). 15°/12° off pure profile keep the near cap
        // and one side wall lit for depth; cos 15° ≈ 0.97, the S
        // stays essentially unforeshortened.
        view: View {
            elev: 12.0,
            azim: 15.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain("s_duct", [0.72, 0.45, 0.30], body)
                .named(&ev, duct)
                .of_node(&ev, duct, tol),
        ],
    }
}

/// The skin scenes, in tour order: the three lofts of one section
/// stack in one cell (the corpus's minimal pair — only the spacing
/// differs — and the twist, where only the correspondence differs),
/// then the sweeps.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    // Both lofts are 2 m tall columns flaring in x at one height, so
    // the story-bearing silhouette is the xz PROFILE: a near-face-on
    // ±y camera puts the ±x walls edge-on and the flare becomes a
    // bulge in the outline itself — the prism's symmetric peak
    // (half-width 1.375) at mid-height, the non-uniform's fatter peak
    // (half-width 1.853, wider than ANY authored section) at 38.5%
    // with its long upper taper — rather than a shading difference
    // (#218 review: the pair must be distinct in profile, not
    // shading). 10° of azimuth and elevation keep a sliver of side
    // wall and top for depth; cos 10° ≈ 0.985, so the profile stays
    // essentially unforeshortened. Shared by the pair on purpose (the
    // minimal-pair principle: same camera makes the difference
    // attributable to the geometry).
    let loft_view = || View {
        elev: 10.0,
        azim: -80.0,
        up: 'z',
    };

    let prism = pncad::sweep::loft_body::<f64>(
        &prism_sections(tol),
        &lofted_at_z(&[0.0, 1.0, 2.0]),
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("shape (iii) loft builds")
    .body;
    // THE STOP'S OWN NARRATION, PINNED AGAINST THE KERNEL — the same
    // move `loft_parameters` gets twenty lines below, and the same
    // scope. **What this does NOT check, stated:** agreement with
    // `step-export/tests/common/mod.rs::loft_prism()`. Nothing here
    // reads that file, this demo cannot (it is another crate's
    // test-support module — see the copy note above), and two
    // different prisms can share a volume anyway. A section drifting
    // in the CORPUS leaves this green, and that gap is the price of
    // the copy, recorded rather than papered over.
    //
    // What it does check is the note's arithmetic against the kernel's
    // answer, with the note's number DERIVED from the sections rather
    // than typed: each slice is a trapezoid of area 4 + 2·d·λ(v) with
    // λ = 4v(1−v) and z = 2v exactly, so V = 8 + 8d/3, d being the
    // trapezoid's flare. Typing `9.0` would have let a section here
    // drift while the pin stayed green on a number that no longer
    // followed from it.
    let flare = PRISM_TRAPEZOID[1].0 - PRISM_SQUARE[1].0;
    let narrated = 8.0 + 8.0 * flare / 3.0;
    assert_eq!(
        narrated, 9.0,
        "the stop's note narrates V = 9 m³ exactly; these sections (flare d = {flare}) \
         now give {narrated}, so the note is wrong before the kernel is asked"
    );
    // The pad bound below is a claim about the kernel's precision: a
    // half-width of 1e-9 m³ over the prism's ~25 m² is a mean
    // displacement under ε, so it asks for the finest width offered, ε,
    // and the bound reads where the faces' own floor falls.
    let finest = pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(tol.eps()))
        .within(crate::BUDGET);
    let prism_props =
        pncad::topo::mass_properties(&crate::booleans::at_rest(&prism, tol), tol, finest)
            .expect("the prism has a volume");
    // The enclosure is asked to BRACKET the derivation — and is
    // bounded from above first, because `volume_pad` is the props
    // door's own certified half-width with nothing constraining it:
    // `|V − v| ≤ pad` alone gets EASIER as the enclosure degrades, and
    // a bracket wide enough to swallow any answer proves nothing. The
    // door reports ~1e-13 on this body at this δ; 1e-9 leaves four
    // orders of headroom and still fails long before the quadrature
    // has stopped saying anything about a 9 m³ solid.
    const PRISM_PAD_MAX: f64 = 1e-9;
    assert!(
        prism_props.enclosure.volume_pad <= PRISM_PAD_MAX,
        "loft_prism's certified volume enclosure widened to ± {} (> {PRISM_PAD_MAX:e}): \
         the bracket check below stops meaning anything at that width",
        prism_props.enclosure.volume_pad
    );
    assert!(
        (prism_props.enclosure.volume - narrated).abs() <= prism_props.enclosure.volume_pad,
        "the skin changed: loft_prism's V = {} ± {} no longer brackets the {narrated} m³ \
         its own sections derive (the derivation is this stop's note, and \
         sweep/tests/m6_loft_body.rs derives the same number for the corpus fixture)",
        prism_props.enclosure.volume,
        prism_props.enclosure.volume_pad
    );
    // Montage-v2 spacing: z = 0/0.15/2, not the corpus fixture's
    // 0/1/3. Measured on the #218 sheet, 0/1/3 was invisible as a
    // pair member: its bulge peaks at 48.8% of height with half-width
    // 1.415 vs the prism's 50%/1.375 — the same silhouette, scaled.
    // Same sections at 0/0.15/2 keep the pair TRULY minimal (same
    // sections, same height, only the middle placement moves) and
    // the chord-length parameterization makes the skin overshoot
    // dramatically (numbers in the stop's note). The corpus fixture
    // keeps 0/1/3 — this scene now LEADS the corpus, as the lily does.
    let nonuniform_places = lofted_at_z(&[0.0, 0.15, 2.0]);
    // The middle section's v-parameter, ASKED (LIB-U5 deliverable 1)
    // rather than re-derived: the note below narrates
    // t = (3√29/(3√29 + √5701) + 3/40)/2 and every number downstream
    // of it, so the derivation is pinned against the kernel's own
    // answer here — the pinned constant exactly, the closed form to
    // within the rounding of a mean over eight rows.
    let params = pncad::sweep::loft_parameters(
        &prism_sections(tol),
        &nonuniform_places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the non-uniform sections skin");
    assert_eq!(
        params,
        vec![0.0, NONUNIFORM_T, 1.0],
        "the narrated v-parameterization is no longer what the skin chose"
    );
    let nonuniform_t = {
        let (a, b) = (3.0 * 29f64.sqrt(), 5701f64.sqrt());
        0.5 * (a / (a + b) + 3.0 / 40.0)
    };
    assert!(
        (NONUNIFORM_T - nonuniform_t).abs() <= 4.0 * f64::EPSILON,
        "the narrated closed form t = {nonuniform_t} is no longer the kernel's {NONUNIFORM_T}"
    );
    let nonuniform_at_origin = pncad::sweep::loft_body::<f64>(
        &prism_sections(tol),
        &nonuniform_places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the non-uniform loft builds")
    .body;
    // The pair is placed the way a user places anything: BUILD the
    // body where its sections are authored, then MOVE it. The walls
    // are described NURBS nets and `transform_rigid` maps them by
    // their control points, so the rendered solid is the exact image
    // of the one every derivation below is stated about — the
    // placement is not part of the shape.
    let nonuniform = pncad::topo::transform_rigid(
        &nonuniform_at_origin,
        &pncad::geom_core::RigidMotion::translation(Vec3::new(LOFT_PAIR_GAP, 0.0, 0.0))
            .expect("a finite translation"),
    )
    .expect("the non-uniform loft is placed beside its twin");
    // The third body: the prism's sections at the prism's placements,
    // the top square authored from its second corner
    // ([`twisted_sections`]). Every slice is still planar at
    // z(v) = L1 + 2·L2 (Lagrange basis on the nodes 0, t, 1), and its
    // corners are Q_k = (1 − L2)·c_k + L2·R·c_k + d·L1·e_k, R the
    // quarter turn (R·c_k = c_{k+1}) and e_k the flare's direction at
    // the two bottom corners. (1 − L2)I + L2·R is a similarity of
    // determinant (1 − L2)² + L2², and the flare's mixed shoelace term
    // is 2(1 − L2), so the slice's area is
    // 4((1 − L2)² + L2²) + 2d·L1·(1 − L2). Integrating it against z′:
    // V = 16/3 + (8t + d(1 + 12t − 10t²)) / (30t²(1 − t)²).
    // t is the chord average over every corner (`loft_parameters`):
    // the two flared corners step √73/8 to the trapezoid, then 5√17/8
    // and √329/8 to the top corner they are now paired with; the two
    // others step 1, then √5.
    let twist_t = {
        let (a, b, c) = (73f64.sqrt(), 5.0 * 17f64.sqrt(), 329f64.sqrt());
        0.25 * (a / (a + b) + a / (a + c) + 2.0 / (1.0 + 5f64.sqrt()))
    };
    let twisted_places = lofted_at_z(&[0.0, 1.0, 2.0]);
    let twist_params = pncad::sweep::loft_parameters(
        &twisted_sections(tol),
        &twisted_places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the twisted sections skin");
    assert!(
        twist_params.len() == 3
            && twist_params[0] == 0.0
            && twist_params[2] == 1.0
            && (twist_params[1] - twist_t).abs() <= 4.0 * f64::EPSILON,
        "the narrated chord average t = {twist_t} is no longer what the twisted skin chose: \
         {twist_params:?}"
    );
    let twist_narrated = 16.0 / 3.0
        + (8.0 * twist_t + flare * (1.0 + 12.0 * twist_t - 10.0 * twist_t * twist_t))
            / (30.0 * twist_t * twist_t * (1.0 - twist_t) * (1.0 - twist_t));
    let twisted_at_origin = pncad::sweep::loft_body::<f64>(
        &twisted_sections(tol),
        &twisted_places,
        &pncad::sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the twisted loft builds")
    .body;
    assert_eq!(
        corner_points(&twisted_at_origin),
        corner_points(&prism),
        "the twisted loft's corners left the prism's: its sections and placements are the \
         prism's, so only which corners are joined may differ"
    );
    let corners = PRISM_SQUARE.map(|(x, y)| [x, y]);
    let paired = |shift: usize| {
        let mut want: Vec<[f64; 4]> = (0..4)
            .map(|k| {
                let (a, b) = (corners[k], corners[(k + shift) % 4]);
                [a[0], a[1], b[0], b[1]]
            })
            .collect();
        want.sort_by(|a, b| a.partial_cmp(b).expect("finite corners"));
        want
    };
    assert_eq!(
        struts(&prism),
        paired(0),
        "the prism's struts rise straight"
    );
    assert_eq!(
        struts(&twisted_at_origin),
        paired(1),
        "each twisted strut runs from c_k to c_(k+1): the top square starts one corner on"
    );
    let twist_props = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&twisted_at_origin, tol),
        tol,
        finest,
    )
    .expect("the twisted loft has a volume");
    assert!(
        twist_props.enclosure.volume_pad <= PRISM_PAD_MAX
            && (twist_props.enclosure.volume - twist_narrated).abs()
                <= twist_props.enclosure.volume_pad,
        "twisted_loft's V = {} ± {} does not bracket the {twist_narrated} m³ its \
         correspondence derives",
        twist_props.enclosure.volume,
        twist_props.enclosure.volume_pad
    );
    let twisted = pncad::topo::transform_rigid(
        &twisted_at_origin,
        &pncad::geom_core::RigidMotion::translation(Vec3::new(2.0 * LOFT_PAIR_GAP, 0.0, 0.0))
            .expect("a finite translation"),
    )
    .expect("the twisted loft is placed beside the pair");
    // ONE CELL, BOTH BODIES (montage-v3 curation, Ev 2026-08-30).
    // Two adjacent cells were not showing the pair the pair claims to
    // be: `compose_montage.py` trims and scales EVERY cell
    // independently, so the two panels arrived at two different scales
    // and the silhouette comparison — the whole content of a minimal
    // pair — was distorted by the composer. Side by side in ONE frame
    // they share a camera AND a scale, which is what "only the middle
    // placement moved" needs a reader to be able to see.

    let mut stops = vec![
        TourStop {
            name: "lofts",
            caption: "three lofts of one section stack (spacing, then correspondence, moves)"
                .to_string(),
            montage: true,
            story: "R5 shape (iii) and its TRUE minimal pair, in one frame. Three \
                    polyline quad sections — squares at the ends, a trapezoid between \
                    — skinned at v-degree 2. The middle section is NOT an affine image \
                    of the squares (affine maps preserve parallelism; the trapezoid has \
                    a non-parallel pair), so the four walls are genuinely curved NURBS \
                    patches, not ruled strips. LEFT: placements z = 0/1/2. RIGHT: the \
                    SAME sections, the SAME 2 m height, and ONLY the middle placement \
                    moved, to z = 0/0.15/2 — the degree-2 skin interpolates through the \
                    crowded spacing and OVERSHOOTS, bulging to half-width 1.853, wider \
                    than any authored section (the trapezoid stops at 1.375), peaking \
                    at 38.5% of the height with a long taper above. FAR RIGHT: the SAME \
                    sections at the SAME z = 0/1/2 as the left, with ONE change: the top \
                    square is authored from its second corner. Same four points, so the \
                    same section — but a loft joins corners by where each loop starts, so \
                    every bottom corner now rises to its neighbour's place on top, and the \
                    walls become ruled twists: a straight line across every height, \
                    turning a quarter turn as it climbs",
            ops: "sweep::loft_body(square, trapezoid, square, v_degree 2) twice — \
                  @ z = 0/1/2, and @ z = 0/0.15/2; then the same @ z = 0/1/2 with the top \
                  square's corners listed from the second -> topo::transform_rigid for \
                  each body's +x offset",
            delta: 6e-3,
            note: Some(format!(
                "[loft_prism] the corpus fixture's body, section for section \
                 (step-export/tests/common/mod.rs::loft_prism, \
                 editor-core/tests/corpus/loft_prism.rs, sweep/tests/m6_loft_body.rs — \
                 and the volume below is checked against it); volume is DERIVED, not \
                 measured: the degree-2 skin through sections at (0, 1/2, 1) is the \
                 quadratic Lagrange interpolant, corner paths S + lambda(v)*D with \
                 lambda = 4v(1-v), z = 2v exactly, each slice a trapezoid of area \
                 4 + 2*d*lambda (d = 0.375) -> V = 8 + 8d/3 = 9 m^3 exactly; the walls \
                 RENDER through the trimmed-face NURBS tessellation lane (the M6-3 \
                 frontier's second half).\n   \
                 [nonuniform_loft] the scene LEADS the corpus since montage-v2 (as \
                 the lily does) — the corpus fixture keeps z = 0/1/3 \
                 (step-export/tests/common/mod.rs::nonuniform_loft, #210/#207), whose \
                 bulge (peak 49.4% of height, half-width 1.419) is visually the \
                 prism's silhouette rescaled. Derivation at 0/0.15/2: \
                 loft_parameters averages cumulative CHORD lengths over every \
                 control row of every wall — the two flared corners share \
                 3*sqrt(29)/(3*sqrt(29) + sqrt(5701)), the two others 0.15/2 — so \
                 t = (3*sqrt(29)/(3*sqrt(29) + sqrt(5701)) + 3/40)/2 = \
                 {NONUNIFORM_T} — which the scene ASKS the kernel for \
                 (sweep::loft_parameters) and pins this derivation against, rather \
                 than re-deriving it in prose; the corner flare is the quadratic \
                 Lagrange bump lambda(v) = v(1-v)/(t(1-t)), slice area 4 + 2d*lambda \
                 (d = 0.375), z(v) the quadratic through (0,0),(t,0.15),(1,2), and \
                 int v(1-v) z'(v) dv = H/6 for ANY quadratic z, so \
                 V = 4H + dH/(3t(1-t)) = 8 + 0.25/(t(1-t)) = 10.275939648198 m^3 \
                 (quadrature agrees at pad ~1e-13). Peak half-width \
                 1 + d/(4t(1-t)) = 1.8535 at z(1/2) = 0.7696 = 38.5% of height. A \
                 naive z-proportional parameterization (t = 0.075) would say \
                 11.604 m^3 — 13% off: the chord-length choice is load-bearing. \
                 Same skin-fit lane whose synthesized weight channel used to land an \
                 ulp off 1.0 on non-uniform spacings and refuse at assembly (#207); \
                 BUILT at the origin like its twin and then MOVED {LOFT_PAIR_GAP} m \
                 along +x by transform_rigid, which maps the described NURBS walls by \
                 their control points (knots and weights untouched), so the rendered \
                 solid is the exact image of the body every number above is stated \
                 about.\n   \
                 [twisted_loft] the prism's sections at the prism's placements (the \
                 scene checks every vertex is bitwise one of the prism's), the top \
                 square authored from (1, -1): the loft takes each loop's start as \
                 authored, so strut k runs c_k -> c_(k+1) (checked, against the \
                 prism's c_k -> c_k) — a quarter turn, which is what shifting a \
                 square's start one vertex IS. Derivation: v is the chord average \
                 over every corner, the flared two stepping sqrt(73)/8 to the \
                 trapezoid and then 5*sqrt(17)/8 and sqrt(329)/8 to their new top \
                 corners, the other two stepping 1 and then sqrt(5), so \
                 t = (sqrt(73)/(sqrt(73)+5*sqrt(17)) + \
                 sqrt(73)/(sqrt(73)+sqrt(329)) + 2/(1+sqrt(5)))/4 = {twist_t} (asked of \
                 sweep::loft_parameters and pinned) — the twist moved the middle \
                 section's parameter off the prism's 1/2. Each slice is planar at \
                 z(v) = L1 + 2*L2 (Lagrange basis on 0, t, 1) with corners \
                 (1-L2)*c_k + L2*R*c_k + d*L1*e_k, R the quarter turn; (1-L2)I + L2*R \
                 is a similarity of determinant (1-L2)^2 + L2^2 and the flare's mixed \
                 shoelace term is 2(1-L2), so the slice area is \
                 4((1-L2)^2 + L2^2) + 2d*L1*(1-L2), and integrating against z' gives \
                 V = 16/3 + (8t + d(1 + 12t - 10t^2))/(30t^2(1-t)^2) = \
                 {twist_narrated:.10} m^3 (quadrature agrees inside its certified pad; \
                 at t = 1/2 the same formula reads 112/15 + 12d/5). Placed \
                 {twist_gap} m along +x by transform_rigid",
                twist_gap = 2.0 * LOFT_PAIR_GAP
            )),
            view: loft_view(),
            bodies: vec![
                SceneBody::plain("loft_prism", [0.55, 0.72, 0.52], prism.into_body()),
                SceneBody::plain("nonuniform_loft", [0.45, 0.62, 0.78], nonuniform),
                SceneBody::plain("twisted_loft", [0.80, 0.62, 0.42], twisted),
            ],
        },
        s_duct_stop(tol),
    ];

    // ---- The twisted duct: the sweep cell (montage-v2) ----------
    //
    // The twisted cubic r(t) = (At, Bt², Ct³), t ∈ [−1, 1] — THE
    // canonical nonzero-torsion curve. τ = 12ABC/|r′×r″|² has a
    // CONSTANT numerator, so the spine is nowhere-planar: no point
    // has an osculating plane the curve stays in, and its curvature
    // varies continuously too (no arc segment anywhere — the path is
    // the degree-3 interpolant through 33 exact points). A revolve's
    // spine is a planar circular arc; gluing revolves concatenates
    // planar arcs — nothing glued from revolves has a spine with
    // nonzero torsion. The twisted cubic is THIS cell because it is
    // the mathematically definitive nonzero-torsion demonstration.
    let cubic_path = cubic_spine();
    // Profile plane normal to the start tangent — the same door the
    // narration opens with. An interpolant's start tangent is no axis
    // of the world, so an identity placement would draw the square in
    // another plane than the one the sweep carries.
    let (tc_t0, _) = cubic_path.domain();
    let (tc_p, tc_tau) = cubic_path.ders1(tc_t0);
    let place = SketchPlane::from_frame(frame_across(tc_p, tc_tau, tol));
    let twisted = pncad::sweep::sweep_body::<f64>(
        &quad(
            [
                (-ELBOW_H, -ELBOW_H),
                (ELBOW_H, -ELBOW_H),
                (ELBOW_H, ELBOW_H),
                (-ELBOW_H, ELBOW_H),
            ],
            tol,
        ),
        place,
        &cubic_path,
        17,
        3,
        tol,
    )
    .expect("the twisted-cubic sweep body builds")
    .body;

    // Continuum volume expectation A·L for ANY normal-section frame
    // of a centered symmetric profile (the curvature moment cancels
    // by symmetry and roll about the tangent drops out of the
    // Jacobian): L here is the interpolant's arc length, computed by
    // composite Simpson on ‖dC/dt‖ — no elementary closed form for
    // ∫√(A² + 4B²t² + 9C²t⁴) dt.
    let interp_len = {
        let (lo, hi) = cubic_path.domain();
        let n = 4096;
        let f = |t: f64| cubic_path.deriv(t).norm();
        let mut s = f(lo) + f(hi);
        for i in 1..n {
            let w = if i % 2 == 1 { 4.0 } else { 2.0 };
            #[allow(clippy::cast_precision_loss)]
            let t = ((hi - lo) / n as f64).mul_add(i as f64, lo);
            s += w * f(t);
        }
        #[allow(clippy::cast_precision_loss)]
        let h = (hi - lo) / n as f64;
        s * h / 3.0
    };
    let tc_al = (2.0 * ELBOW_H) * (2.0 * ELBOW_H) * interp_len;
    let tau0 = 3.0 * TC_C / (TC_A * TC_B);

    let twisted_color = [0.58, 0.42, 0.66];
    let shadow = |name: &'static str, caption: String, elev: f64, azim: f64| TourStop {
        name,
        caption,
        montage: false,
        story: "shadow proof: the twisted duct viewed straight down one axis — \
                parallel projections of a PLANAR curve are all affine images of one \
                another, and affine maps preserve inflection count, so a parabola \
                (no inflection) down z and a cubic S (one inflection) down y prove \
                the spine is planar in NO plane",
        ops: "same body as twisted_duct; axis view",
        delta: 1e-2,
        note: None,
        view: View {
            elev,
            azim,
            up: 'z',
        },
        bodies: vec![SceneBody::plain(
            name,
            twisted_color,
            twisted.clone().into_body(),
        )],
    };

    // ---- The twisted TUBE: the same spine, said as a LOFT --------
    //
    // `sweep_body` above takes ONE profile and derives its own frame,
    // so there is no argument in which a taper or a roll could be
    // asked for. `loft_body` takes the sections and the placements as
    // TWO lists, so both are sayable — and a section may carry a HOLE,
    // which is the third thing this body has and its neighbour cannot.
    //
    // Sharing `cubic_path` is the point. The spine's nowhere-zero
    // torsion is asserted next door and is not re-derived here; what
    // this body adds on top of it is taper, roll and an annulus, none
    // of which any extrude or revolve reaches either. A prism has one
    // section; a solid of revolution has one axis, and a section whose
    // size varies along the spine has none.
    let unrolled_places = tube_places(&cubic_path, 0.0, tol);
    let tube_places = tube_places(&cubic_path, TUBE_ROLL, tol);
    let tube_sections: Vec<Section<ConstructedLoop<f64>>> = (0..TUBE_STATIONS)
        .map(|i| {
            let k = tube_taper(i);
            vec![square(TUBE_OUT * k, tol), square(TUBE_IN * k, tol)]
        })
        .collect();
    // The same stations with the hole left out: the volume oracle's
    // other operand, and nothing else.
    let solid_sections: Vec<Section<ConstructedLoop<f64>>> = (0..TUBE_STATIONS)
        .map(|i| vec![square(TUBE_OUT * tube_taper(i), tol)])
        .collect();

    let twisted_tube = pncad::sweep::loft_body::<f64>(
        &tube_sections,
        &tube_places,
        &pncad::sweep::LoftMatch::InOrder,
        3,
        tol,
    )
    .expect("the annular sections skin along the twisted cubic")
    .body;
    let twisted_solid = pncad::sweep::loft_body::<f64>(
        &solid_sections,
        &tube_places,
        &pncad::sweep::LoftMatch::InOrder,
        3,
        tol,
    )
    .expect("the same stations without the hole skin too")
    .body;
    let unrolled_tube = pncad::sweep::loft_body::<f64>(
        &tube_sections,
        &unrolled_places,
        &pncad::sweep::LoftMatch::InOrder,
        3,
        tol,
    )
    .expect("the roll-free twin skins")
    .body;

    // **The hole is real**, and the census is where that is legible: a
    // capped tube is an annulus swept along an interval, so it is a
    // solid torus and its genus is 1. The solid twin over the same
    // stations is genus 0.
    assert_eq!(
        euler_counts(&twisted_tube).h(),
        Ok(1),
        "a capped tube is a solid torus"
    );
    assert_eq!(
        euler_counts(&twisted_solid).h(),
        Ok(0),
        "…and the hole is what makes it one"
    );
    assert_eq!(
        pncad::topo::validate_geometric(&twisted_tube, tol),
        Ok(()),
        "the twisted tube: tier 3"
    );

    // **The volume, in closed form against the solid twin.** Both
    // sections are centred and symmetric, so each one's curvature
    // moment vanishes and each body's volume is ∫A ds along the spine
    // (the same argument the neighbouring cell states for its own
    // A·L). Both loops taper by the SAME factor at every station, so
    // the ratio of the areas is constant along the spine and comes
    // straight out of the integral: 1 − (TUBE_IN/TUBE_OUT)² = 16/25,
    // whatever the spine does.
    let v_tube = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&twisted_tube, tol),
        tol,
        crate::printed(),
    )
    .expect("the tube has a volume")
    .enclosure
    .volume;
    let v_solid = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&twisted_solid, tol),
        tol,
        crate::printed(),
    )
    .expect("the solid twin has a volume")
    .enclosure
    .volume;
    let hollow_ratio = 1.0 - (TUBE_IN / TUBE_OUT) * (TUBE_IN / TUBE_OUT);
    assert!(
        ((v_tube - hollow_ratio * v_solid) / v_tube).abs() < 1e-12,
        "V_tube = {v_tube} against (1 − λ²)·V_solid = {}",
        hollow_ratio * v_solid
    );

    // **The taper, measured on the stored body.** The two end caps'
    // widths are their outer squares' diagonals, and a sweep could
    // produce neither from the other: one profile goes down the path.
    let (base_w, tip_w) = cap_widths(&twisted_tube);
    let want_base = TUBE_OUT * 2.0 * std::f64::consts::SQRT_2;
    let want_tip = want_base * TUBE_TAPER_END;
    assert!(
        (base_w - want_base).abs() < 1e-9 && (tip_w - want_tip).abs() < 1e-9,
        "cap widths {base_w} / {tip_w} against {want_base} / {want_tip}"
    );

    // **The roll, ISOLATED.** Comparing this body's own two ends mixes
    // the authored roll with the spine's own turn, so the comparison
    // is against the SAME body built with the roll set to zero:
    // identical spine, identical stations, identical sections, so the
    // two tip caps are coplanar and their frames differ by the roll
    // and nothing else. (The instrument is lily's, on a body whose
    // spine has torsion.)
    let rolled = tip_axis(&twisted_tube);
    let unrolled = tip_axis(&unrolled_tube);
    let measured_roll = rolled.dot(unrolled).clamp(-1.0, 1.0).acos();
    let quarter = std::f64::consts::FRAC_PI_2;
    let folded = (measured_roll % quarter).min(quarter - measured_roll % quarter);
    let want = (TUBE_ROLL % quarter).min(quarter - TUBE_ROLL % quarter);
    assert!(
        (folded - want).abs() < 1e-6,
        "the tip caps differ by {measured_roll} rad, folded to {folded} against the \
         authored {TUBE_ROLL} folded to {want} — a square's axis is only defined mod \
         a quarter turn, which is why both sides fold"
    );

    stops.push(TourStop {
        name: "twisted_tube",
        caption: "THE SAME SPINE, HOLLOW AND TAPERING (a loft, not a sweep)".to_string(),
        montage: true,
        story: "the twisted cubic again — the spine whose torsion is nowhere zero, so \
                no assembly of revolves reaches it — but said as a LOFT rather than a \
                sweep. `sweep_body` takes ONE profile and derives its own frame, so \
                neither a taper nor a roll is sayable to it; `loft_body` takes the \
                sections and the placements as two lists, so the square shrinks to \
                half its width down the spine and turns 1 rad about it on the way. \
                And a section may carry a HOLE: this is a capped tube, genus 1, whose \
                volume is the solid twin's times 1 − (3/5)^2 = 16/25 exactly. Nothing \
                extruded reaches it (a prism has one section) and nothing revolved \
                does either (a section whose size varies along the spine has no axis)",
        ops: "NurbsCurve3::interpolate(33 points of (2.2t, 1.3t^2, 1.5t^3), degree 3) \
              -> 6 ANNULAR square sections tapering 1 -> 1/2, placed normal to the \
              spine and rolled 1 rad -> sweep::loft_body(v_degree 3). The roll is \
              measured against the SAME body built roll-free, so the spine's own turn \
              is differenced out",
        delta: 1e-2,
        note: Some(format!(
            "genus 1 (a capped tube is a solid torus; the solid twin over the same \
             stations is genus 0). V = {v_tube:.9} against the twin's {v_solid:.9} \
             times 16/25 — an equality, because both loops taper by the same factor \
             at every station, so the area ratio is constant along the spine and the \
             curvature moment of each centred symmetric section vanishes. Cap widths \
             {base_w:.6} -> {tip_w:.6} m (the outer squares' diagonals), the taper \
             read off the stored body. The tip caps of the rolled and roll-free twins \
             differ by {measured_roll:.6} rad, folded to {folded:.6} against the \
             authored {TUBE_ROLL} folded to {want:.6} — a square's axis is defined \
             only mod a quarter turn, so both sides fold"
        )),
        // Looking into the NARROW end, roughly down its own tangent:
        // the hole reads at the near cap, the section widens as the
        // body recedes, and the spine's S still crosses the frame.
        view: View {
            elev: 38.0,
            azim: 40.0,
            up: 'z',
        },
        bodies: vec![SceneBody::plain(
            "twisted_tube",
            [0.44, 0.55, 0.68],
            twisted_tube.into_body(),
        )],
    });

    stops.push(TourStop {
        name: "twisted_duct",
        caption: "twisted_duct (nowhere-zero torsion)".to_string(),
        // Montage cell RETIRED in favour of `twisted_tube` next door,
        // which is this body's spine with three things added that no
        // extrude or revolve reaches either — a taper, a roll and a
        // hole — and none of which a SWEEP can be asked for. The
        // torsion claim is not lost with the cell: it is this scene's,
        // it is asserted here, and `twisted_tube`'s story cites it
        // rather than re-deriving it. Standalone render and both
        // shadow proofs are untouched, which is where the spine's
        // non-planarity is looked at.
        montage: false,
        story: "a 0.5 m square swept along the TWISTED CUBIC (2.2t, 1.3t², 1.5t³), \
                17 stations, v-degree 3 — a spine with nowhere-zero TORSION and \
                continuously varying curvature, no arc anywhere. A revolve's spine \
                is a planar circular arc, and gluing revolves only concatenates \
                planar arcs, so NO assembly of revolves reaches this body — unlike \
                the planar S (s_duct), whose path is two arcs and is swept along \
                them exactly. This spine is no chain of lines and arcs, so the walls \
                are SKINNED through the stations. The square visibly rolls as the \
                bend plane turns: the path-following frame carries it through the \
                spine's torsion (the start frame, carried station to station by the \
                rotation-minimizing frame, which turns about no tangent)",
        ops: "sweep::sweep_body(square(h = 0.25), twisted cubic (At, Bt^2, Ct^3), \
              A/B/C = 2.2/1.3/1.5, degree-3 interpolant through 33 exact points, \
              17 stations, v_degree 3)",
        delta: 5e-3,
        note: Some(format!(
            "torsion tau = 12ABC/|r' x r''|^2 — CONSTANT numerator 12ABC = \
             {:.2}, so tau > 0 everywhere (peak tau(0) = 3C/(AB) = {tau0:.4} \
             m^-1) — and curvature varies continuously with it; the shadow pair \
             (twisted_duct_shadow_z: a parabola; twisted_duct_shadow_y: a cubic S) \
             is the planarity REFUTATION, since parallel projections of a planar \
             curve are affine images of each other and cannot differ in inflection \
             count. Volume expectation A*L = {tc_al:.9} m^3 (L by quadrature over \
             the interpolant; centered symmetric section, so the curvature moment \
             cancels and frame roll drops out), approached through two \
             discretizations, the 17 stations and the path interpolant, not \
             equalled",
            12.0 * TC_A * TC_B * TC_C
        )),
        // The spine's biggest excursion is the cubic S in the xz
        // plane (down −y) with the parabolic bow in y adding depth;
        // 25° of azimuth off −y and a low elevation keep BOTH visible
        // as outline: the S reads directly, and the near end's roll
        // (the square's ridge lines turning) reads against it.
        view: View {
            elev: 14.0,
            azim: -65.0,
            up: 'z',
        },
        bodies: vec![SceneBody::plain(
            "twisted_duct",
            twisted_color,
            twisted.clone().into_body(),
        )],
    });
    stops.push(shadow(
        "twisted_duct_shadow_z",
        "z-shadow: a parabola (no inflection)".to_string(),
        90.0,
        -90.0,
    ));
    stops.push(shadow(
        "twisted_duct_shadow_y",
        "y-shadow: a cubic S (one inflection)".to_string(),
        0.0,
        -90.0,
    ));
    stops
}
