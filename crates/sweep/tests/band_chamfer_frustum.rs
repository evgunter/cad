//! **The chamfer over a plane–cylinder rim is a cone frustum.** A circle
//! where a cylinder meets a plane square to its axis, chamfered at equal
//! setbacks `s`, is replaced by the cone coaxial with the cylinder through
//! the circle of radius `R ± s` on the plane and the circle `s` along the
//! axis on the cylinder. The section it removes (convex) or fills
//! (concave) is the right triangle of legs `s`, area `s²/2`, whose
//! centroid lies a third of a leg from the rim corner along each leg. So
//! by Pappus the rim moves the volume by `∓π·s²·ρ̄`, `ρ̄` the centroid's
//! distance from the axis:
//!
//! - `ρ̄ = R + s/3` where the plane runs OUTWARD from the rim: a bore's
//!   mouth (convex, removes), a boss's foot (concave, adds);
//! - `ρ̄ = R − s/3` where it runs INWARD to the axis: a boss's top
//!   (convex, removes), a counterbore's step meeting its wide wall
//!   (concave, adds).
//!
//! The band carves through the fillet's closed-rim walks — the ladder
//! (a ring of the plane), the seam-split annulus (the plane's outer
//! cycle) and the one-edge annulus (a full revolve's walls) — with only
//! its surface, its slit and its trims' description its own.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Real, Tol};
use sweep::blend::BlendError;
use sweep::chamfer::{Chamfered, chamfer_edges};
use sweep::test_support::{
    Cap, RevolvedBody, assert_naming_totality, at_rest, corners, cube, cylinder_of_arcs_at, keyed,
    prism_at, realized,
};
use topo::boolean::BooleanOp;
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The frustum ring's Pappus volume: the triangle `s²/2` carried round
/// the circle of radius `centroid`.
fn ring(s: f64, centroid: f64) -> f64 {
    PI * centroid * s * s
}

fn volume<T: CertifiedBounds + topo::CertifiedPolicy>(body: &Body<T>) -> T {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

fn chamfer<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    edges: &[EdgeKey],
    s: f64,
) -> Result<Chamfered<T>, BlendError> {
    chamfer_edges(&at_rest(body, tol()), edges, T::from_f64(s), tol()).map_err(|r| r.error)
}

/// The request, chamfered: tier-3 valid, `bands` closed-rim bands, the
/// volume moved by `want` — at `f64` to 1e-12, at `Interval` bracketed
/// within a nanometre cubed — and the birth records total over
/// `blended`, the request less any smooth seam it carries.
fn built<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &Body<T>,
    (edges, blended): (&[EdgeKey], &[EdgeKey]),
    s: f64,
    bands: usize,
    want: f64,
) -> Chamfered<T> {
    let out = chamfer(body, edges, s).unwrap_or_else(|e| panic!("{what}: builds, got {e:?}"));
    assert_eq!(out.band_faces.len(), bands, "{what}: one frustum per rim");
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier-3, {e:?}"));
    let (v0, v1) = (volume(body), volume(&out.body));
    assert!(
        v0.hi() - v0.lo() < 1e-12,
        "{what}: the source's own enclosure is a point"
    );
    let truth = v0.lo() + want;
    assert!(
        v1.lo() - 1e-12 <= truth && truth <= v1.hi() + 1e-12 && v1.hi() - v1.lo() < 1e-9,
        "{what}: V₁ = [{}, {}] against V₀ + ΔV = {truth} (ΔV = {want})",
        v1.lo(),
        v1.hi()
    );
    for f in &out.band_faces {
        let surface = out.body.face_surface(*f).expect("a band face's surface");
        assert!(
            matches!(surface, geom::Surface::Cone { .. }),
            "{what}: a frustum band is a cone, got {surface:?}"
        );
    }
    assert_naming_totality(body, &out, blended, what);
    out
}

/// A full revolve about `y` of a closed profile `(x = radius, y =
/// height)` that stays off the axis, so every wall is ONE face and
/// every latitude rim ONE closed edge — the one-edge annulus shape.
fn revolved<T: Decide + topo::AtRestPolicy>(profile: &[(f64, f64)]) -> RevolvedBody<T> {
    keyed::revolved_about_y_at(
        profile
            .iter()
            .map(|&(x, y)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero()))
            .collect(),
        sweep::Revolution::Full,
        tol(),
    )
}

/// **One-edge annulus rims at both scalars, on both material sides.** A
/// revolved washer's top face carries its bore's mouth as a ring and its
/// outer top edge as its outer cycle (a boss's top), both convex, in one
/// call; a revolved counterbore's step carries its wide wall's foot
/// (concave) and its narrow bore's mouth (convex), in one call.
fn one_edge_annuli<T: Decide + CertifiedBounds + topo::CertifiedPolicy>() {
    let s = 0.1;
    let washer = revolved::<T>(&[(0.3, 0.0), (1.0, 0.0), (1.0, 0.5), (0.3, 0.5)]);
    // The washer's vertices `(0.3, 0.5)` and `(1, 0.5)`: its bore's mouth
    // and its top edge.
    let (mouth, top_edge) = (3, 2);
    let rims = [washer.rim(0, mouth), washer.rim(0, top_edge)].concat();
    let washer = washer.body;
    assert_eq!(rims.len(), 2, "the washer's two top rims, one edge each");
    built(
        "the washer's mouth and top edge",
        &washer,
        (&rims, &rims),
        s,
        2,
        -ring(s, 0.3 + s / 3.0) - ring(s, 1.0 - s / 3.0),
    );

    let counterbore = revolved::<T>(&[
        (0.3, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.6, 1.0),
        (0.6, 0.5),
        (0.3, 0.5),
    ]);
    // The counterbore's vertices `(0.6, 0.5)` and `(0.3, 0.5)`: its wide
    // wall's foot and its narrow bore's mouth, both in the step.
    let (wide_foot, narrow_mouth) = (4, 5);
    let step = [
        counterbore.rim(0, wide_foot),
        counterbore.rim(0, narrow_mouth),
    ]
    .concat();
    let counterbore = counterbore.body;
    assert_eq!(step.len(), 2, "the step's two rims, one edge each");
    built(
        "the counterbore's step, concave and convex",
        &counterbore,
        (&step, &step),
        s,
        2,
        ring(s, 0.6 - s / 3.0) - ring(s, 0.3 + s / 3.0),
    );
}

#[test]
fn one_edge_annulus_rims_chamfer_at_their_frustum_rings() {
    one_edge_annuli::<f64>();
}

#[test]
fn one_edge_annulus_rims_chamfer_at_their_frustum_rings_at_the_certified_scalar() {
    one_edge_annuli::<Interval>();
}

/// **A blend's trim circle minted at the session box's face.** A washer
/// of outer radius 1000 m, revolved about `y`, touches the box at
/// `x = ±1000` and `z = ±1000`; its outer top edge is one closed edge
/// with one vertex, at `(1000, 0.5, 0)`. The chamfer there trims the
/// wall on the whole circle of radius 1000 from that vertex round to
/// itself, which reaches the box's faces and stays inside them, and the
/// body builds and comes to rest. At ε 1e-12 the washer itself does not
/// revolve, on a kernel limit at its outer wall
/// (`work/tesslane/a-large-right-cone-does-not-revolve-at-fine-eps-and-its-volume-is-unread-at-the-default.md`),
/// and the row stands down there.
#[test]
fn a_one_edge_rim_on_the_session_boxs_face_chamfers() {
    if Tol::witness().eps() < 1e-10 {
        test_utils::vacuity::stood_down(
            "a_one_edge_rim_on_the_session_boxs_face_chamfers",
            "at ε 1e-12 the 1000 m washer stops on a kernel limit at its outer wall before the chamfer",
        );
        return;
    }
    let washer = revolved::<f64>(&[(999.0, 0.0), (1000.0, 0.0), (1000.0, 0.5), (999.0, 0.5)]);
    let top_edge = washer.rim(0, 2);
    let body = washer.body;
    assert_eq!(top_edge.len(), 1, "the washer's top edge is one edge");
    let out = chamfer(&body, &top_edge, 0.1).unwrap_or_else(|e| panic!("builds, got {e:?}"));
    assert_eq!(out.band_faces.len(), 1, "one frustum");
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("tier-3, {e:?}"));
}

/// **The ladder and the seam-split annulus, both material sides.** A
/// bore through a block (a ring of each cap, the wall cut into `n` arcs
/// by its seams): its mouth alone, then both rims in one call; a post's
/// top (the cap's outer cycle, a seam-split annulus); a boss's foot on a
/// block (a ring of the block's top, concave).
#[test]
fn ladder_and_seam_split_rims_chamfer_at_their_frustum_rings() {
    let (r, s) = (0.5, 0.1);
    for n in 2..=4 {
        let block = keyed::bored_block_of_arcs(n, 2.0, 1.0, r, tol());
        let (mouth, exit) = (block.cap_rim(1, Cap::Top), block.cap_rim(1, Cap::Bottom));
        let body = block.body;
        let what = format!("the {n}-arc bore's mouth");
        built(&what, &body, (&mouth, &mouth), s, 1, -ring(s, r + s / 3.0));
        let both = [exit, mouth].concat();
        let what = format!("both rims of the {n}-arc bore");
        built(
            &what,
            &body,
            (&both, &both),
            s,
            2,
            -2.0 * ring(s, r + s / 3.0),
        );
    }
    let post = keyed::cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), 0.0, 1.0, tol());
    let top = post.cap_rim(0, Cap::Top);
    let post = post.body;
    built(
        "a post's top",
        &post,
        (&top, &top),
        s,
        1,
        -ring(s, r - s / 3.0),
    );

    let r = 0.4;
    let boss = keyed::boss_of_arcs(2, 2.0, r, 1.0, 2.0, tol());
    let foot = boss.foot();
    let boss = boss.into_body();
    built(
        "a boss's foot",
        &boss,
        (&foot, &foot),
        s,
        1,
        ring(s, r + s / 3.0),
    );
}

/// **A counterbore through a block, in sequence.** Its step is ONE plane
/// face whose outer cycle is the wide wall's foot (an annulus rim,
/// concave) and whose ring is the narrow bore's mouth (a ladder rim,
/// convex). The two share their host, which the closed-rim walks carve
/// in sequential calls, as the fillet's do: in one call the request
/// refuses saying so, and in sequence it builds at both rings.
#[test]
fn a_counterbores_step_chamfers_both_rings_in_sequence() {
    let (r1, r2, s) = (0.6, 0.3, 0.1);
    let wide = keyed::cylinder_of_arcs_at(2, r1, Point2::new(1.0, 1.0), 1.5, 1.0, tol());
    let narrow = cylinder_of_arcs_at(2, r2, Point2::new(1.0, 1.0), -0.5, 3.0, tol());
    // The step is the wide tool's floor: its outer rim is that floor's
    // rim, carried through both cuts, and its inner rim the narrow
    // cut's seam in that same face.
    let first = keyed::realized(BooleanOp::Subtract, &cube(2.0, tol()), &wide.body, tol());
    let outer = first.b_rim(&wide.cap_edges(0, Cap::Bottom));
    let step = first
        .b_face(wide.cap(Cap::Bottom))
        .expect("the wide tool's floor is the step");
    let second = keyed::realized(BooleanOp::Subtract, &first.body, &narrow, tol());
    let inner = second.seam_rim_in(second.a_face(step).expect("the step survives the bore"));
    let body = second.body;
    assert_eq!(
        topo::query::rim_of(&body, outer[0]).unwrap(),
        outer,
        "the step's outer rim survives the bore whole"
    );
    let one_call = chamfer(&body, &[inner.clone(), outer.clone()].concat(), s);
    assert!(
        matches!(one_call, Err(BlendError::UnsupportedChain { .. })),
        "the step's two rims share their host and ask for two calls, got {one_call:?}"
    );
    let mid = built(
        "the narrow bore's mouth",
        &body,
        (&inner, &inner),
        s,
        1,
        -ring(s, r2 + s / 3.0),
    )
    .body;
    let outer = topo::query::rim_of(&mid, outer[0]).expect("the chamfer keeps the foot's key");
    built(
        "then the wide wall's foot",
        &mid,
        (&outer, &outer),
        s,
        1,
        ring(s, r1 - s / 3.0),
    );
}

/// The 6 × 4 × 0.5 plate, less a two-arc drill at each `(x, y, r)`.
fn plate_with_holes(holes: &[(f64, f64, f64)]) -> Body<f64> {
    plate_with_mouths(holes).0
}

/// [`plate_with_holes`] and the first hole's mouth: its drill's seam in
/// the plate's top cap.
fn plate_with_mouths(holes: &[(f64, f64, f64)]) -> (Body<f64>, Vec<EdgeKey>) {
    let plate = keyed::prism_at(
        corners(&[(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)]),
        0.0,
        0.5,
        tol(),
    );
    let top_face = plate.cap(Cap::Top);
    let mut body = plate.into_body();
    let mut mouth: Option<Vec<EdgeKey>> = None;
    for &(x, y, r) in holes {
        let drill = cylinder_of_arcs_at(2, r, Point2::new(x, y), -0.5, 1.5, tol());
        let made = keyed::realized(BooleanOp::Subtract, &body, &drill, tol());
        let top = made
            .a_face(top_face)
            .expect("the plate's top survives each drill");
        mouth.get_or_insert_with(|| made.seam_rim_in(top));
        body = made.body;
    }
    (body, mouth.expect("a hole was drilled"))
}

/// Every edge of a body bored once by a two-arc drill, the "select all
/// edges" request, and the same less the bore wall's two smooth seams
/// (one surface on both sides), which the blend leaves as they are and
/// records no row for.
fn every_and_sharp_edges(body: &Body<f64>) -> (Vec<EdgeKey>, Vec<EdgeKey>) {
    let mut all = topo::query::all_edges(body);
    all.sort_unstable();
    let sharp: Vec<EdgeKey> = all
        .iter()
        .copied()
        .filter(|&e| {
            let (a, b) = topo::readback::edge_sides(body, e).unwrap().surfaces();
            a != b
        })
        .collect();
    assert_eq!(all.len() - sharp.len(), 2, "the bore wall's two seams");
    (all, sharp)
}

/// **A bored plate chamfered all round.** Each of the box's twelve edges
/// removes the prism `s²/2` along its length; at each corner the three
/// prisms' ends overlap in the cube of side `s` there, of which the patch
/// keeps the tetrahedron `s³/6` beyond it, so the corner removes `5s³/6`
/// in place of the prisms' `3s³/2` there. Over `ΣL = 42` that is
/// `21s² − 16s³/3`, and the bore's two rims remove a frustum ring each.
/// The request is every edge, the bore wall's two smooth seams among
/// them, which the blend leaves as they are.
#[test]
fn a_bored_plate_chamfers_all_round() {
    let (r, s) = (0.3, 0.05);
    let body = plate_with_holes(&[(3.0, 2.0, r)]);
    let (all, sharp) = every_and_sharp_edges(&body);
    let want = -21.0 * s * s + 16.0 / 3.0 * s.powi(3) - 2.0 * ring(s, r + s / 3.0);
    built(
        "the bored plate all round",
        &body,
        (&all, &sharp),
        s,
        2,
        want,
    );
}

/// **The bracket, chamfered all round.** Every edge, its bore's two rims
/// among them: the bore-less bracket's `−24s² + 8s³`
/// (`band_mixed_corner::the_bracket_without_its_bore_chamfers_all_round_at_its_closed_form`)
/// and a frustum ring at each of the bore's rims. The request is every
/// edge, the bore wall's two smooth seams among them, which the blend
/// leaves as they are.
#[test]
fn the_bracket_with_its_bore_chamfers_all_round_at_its_closed_form() {
    let s = 0.05;
    let plate = prism_at(
        corners(&[(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)]),
        0.0,
        0.5,
        tol(),
    );
    let boss = prism_at(
        corners(&[(0.0, 0.5), (0.5, 0.5), (0.5, 3.5), (0.0, 3.5)]),
        0.25,
        1.75,
        tol(),
    );
    let bore = cylinder_of_arcs_at(2, 0.3, Point2::new(3.0, 2.0), -0.5, 1.5, tol());
    let bracket = realized(
        BooleanOp::Subtract,
        &realized(BooleanOp::Union, &plate, &boss, tol()),
        &bore,
        tol(),
    );
    let (all, sharp) = every_and_sharp_edges(&bracket);
    let want = -24.0 * s * s + 8.0 * s.powi(3) - 2.0 * ring(s, 0.3 + s / 3.0);
    built(
        "the bracket all round",
        &bracket,
        (&all, &sharp),
        s,
        2,
        want,
    );
}

/// **A second hole walked toward the mouth's trim.** The frustum's trim
/// on the plate is the circle `R + s` about the bore; a hole of radius
/// `r₂` whose centre stands `d` off the bore's clears it by
/// `d − r₂ − (R + s)`. The clearance meter reads that margin — the hole
/// is not refused for being there — so the chamfer builds while it is
/// positive and refuses with it as its reading once it is negative.
#[test]
fn a_neighbour_hole_clears_the_mouths_trim_until_its_margin_turns() {
    let (r, r2, s) = (0.3, 0.2, 0.1);
    let at = |d: f64| {
        let (body, mouth) = plate_with_mouths(&[(3.0, 2.0, r), (3.0 + d, 2.0, r2)]);
        let rim = topo::query::rim_of(&body, mouth[0]).expect("the second drill keeps the mouth");
        assert_eq!(rim.len(), mouth.len(), "and keeps it whole");
        (body, rim)
    };
    for d in [0.75, 0.61, 0.601] {
        let (body, rim) = at(d);
        let what = format!("a neighbour {d} off");
        built(&what, &body, (&rim, &rim), s, 1, -ring(s, r + s / 3.0));
    }
    for d in [0.599, 0.59, 0.55] {
        let (body, rim) = at(d);
        let margin = d - r2 - (r + s);
        match chamfer(&body, &rim, s) {
            Err(BlendError::FaceClearanceUncertified { margin: read, .. }) => {
                let reading = read
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .expect("a value");
                assert!(
                    (reading - margin).abs() < 1e-12,
                    "a neighbour {d} off: the meter reads {reading} against the margin {margin}"
                );
            }
            other => panic!("a neighbour {d} off refuses at its clearance, got {other:?}"),
        }
    }
}

/// **An arc inside a chain of lines and arcs chamfers as one band.** A
/// rounded outline's top edges — two lines, a quarter arc of radius 1
/// about `(1, 1)`, two lines — turn square at three corners, so the chain
/// breaks there into the run line, arc, line (its strip and frustum
/// meeting along the generator at each junction) and two single lines,
/// the strips mitred at each turn. Each strip removes the triangle `s²/2`
/// along its centroid line, `s/3` shorter at each mitred end (a square
/// turn's mitre at `cot 45° = 1`), and the arc the triangle about its
/// centroid at `1 − s/3` from the axis over a quarter turn.
#[test]
fn an_arc_between_lines_chamfers_with_its_lines() {
    let q = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    let body = prism_at(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(2.0, 1.0), q),
            (Point2::new(1.0, 2.0), 0.0),
            (Point2::new(0.0, 2.0), 0.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let top: Vec<EdgeKey> = topo::query::all_edges(&body)
        .into_iter()
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            let z = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap().z;
            z(a) > 0.5 && z(b) > 0.5
        })
        .collect();
    assert_eq!(top.len(), 5, "the outline's four top lines and its arc");
    let s = 0.1;
    let lines = 2.0 * (2.0 - 2.0 * s / 3.0) + 2.0 * (1.0 - s / 3.0);
    let want = 0.5 * s * s * (lines + core::f64::consts::FRAC_PI_2 * (1.0 - s / 3.0));
    let out = chamfer(&body, &top, s).unwrap_or_else(|e| panic!("the top chamfers, got {e:?}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("tier-3, {e:?}"));
    assert_naming_totality(&body, &out, &top, "the rounded outline's top");
    let rec = &out.naming;
    assert_eq!(rec.sections.len(), 2, "a section at each junction");
    let (v0, v1) = (volume(&body), volume(&out.body));
    assert!(
        (v0 - v1 - want).abs() < 1e-12,
        "ΔV = {} against {want}",
        v0 - v1
    );
}

/// **A post's top chamfered past its radius refuses before any band is
/// minted.** The plane trim of a top runs inward to radius `R − s`, so
/// the cap is too narrow for the setback once `s ≥ R`: the screen reads
/// that margin (`sweep::blend::BlendDecision::FaceClearance`) and refuses typed, its reading
/// `R − s`; just below `R` the frustum builds at its ring.
#[test]
fn a_posts_top_past_its_radius_refuses_at_the_screen() {
    let r = 0.5;
    let post = keyed::cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), 0.0, 1.0, tol());
    let top = post.cap_rim(0, Cap::Top);
    let post = post.body;
    let s = 0.49;
    built(
        "a post's top just inside its radius",
        &post,
        (&top, &top),
        s,
        1,
        -ring(s, r - s / 3.0),
    );
    // The post's top: the planar face beside its rim.
    let (a, b) = topo::readback::edge_sides(&post, top[0]).unwrap().faces();
    let plane = |f| {
        post.face_surface(f)
            .is_ok_and(|s| s.kind() == geom::SurfaceKind::Plane)
    };
    let cap = if plane(a) { a } else { b };
    assert!(plane(cap), "the rim's other face is the post's planar top");
    for s in [r, 0.6] {
        match chamfer(&post, &top, s) {
            Err(BlendError::FaceClearanceUncertified { face, margin, .. }) => {
                assert_eq!(face, cap, "s = {s}: the screen names the post's top");
                let reading = margin
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .expect("a value");
                assert!(
                    (reading - (r - s)).abs() < 1e-12,
                    "s = {s}: the screen reads {reading} against R − s = {}",
                    r - s
                );
            }
            other => panic!(
                "s = {s}: a top too narrow for its setback refuses at the screen, got {other:?}"
            ),
        }
    }
}
