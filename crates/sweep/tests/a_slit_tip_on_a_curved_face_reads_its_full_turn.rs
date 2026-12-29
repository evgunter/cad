//! **A slit's tip inside a cylinder face, on the plane, reads the face's
//! full turn.** The block `[0, 4] × [−2, 2] × [0, 4]` with a half-bore
//! of radius 1 about the z axis in its `x = 0` face, less the V-trench
//! over the triangle `(1, 0)`, `(3, ±1)` above `z = 2`: its keel lies on
//! the bore's ruling through `(1, 0)`, and the material either side of
//! it is two wedges, bore | wall a and wall b | bore
//! (`crates/topo/README.md`, tier 3). So the bore's face carries the
//! keel as a slit, two coincident edges from the top to its tip at
//! `(1, 0, 2)`, inside the face, and between them at the tip the face
//! wraps a full turn.
//!
//! The body is built as the union of the block's two sides of the
//! trench, each the block cut by a prism, the lower one holding the V
//! below `z = 2`. (`block ∖ trench` does not build this body: it
//! cannot carry a keel inside the bore's face,
//! `work/splitdoor/a-keel-on-a-cylinders-ruling-subtracts-with-the-bore-through-its-wedge.md`.)
//!
//! Through the tip, the plane `z = 2` and one tilted about y: the split,
//! under either normal, and the Boolean against a slab whose top is the
//! plane, both read the vertex against the sections the plane ends there
//! (`topo::vertex_section`), where the bore's sector at the tip is the
//! full turn. A box whose bottom holds the tip and the slit's edges, on
//! the bore's block and on its planar twin (the bore a square slot),
//! cuts the full turn into strut runs of its quarters
//! (`boolean::vtxfac`). Each result holds its closed form, either way
//! round, and passes tiers 3 and 3′.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::test_support::{extruded, finished, revolved_about_y, sketch_from_axes};
use sweep::{Extrusion, Revolution, extrude};
use topo::{
    AtRestBody, BooleanResult, SplitPart, intersect, split, subtract, union, validate_geometric,
    validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

fn polygon(pts: &[(f64, f64)]) -> profile::ProfileLoop<f64> {
    bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect())
}

/// A prism over `pts`, from `z0` up `h`.
fn prism(pts: &[(f64, f64)], z0: f64, h: f64) -> AtRestBody<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    finished(
        "a prism",
        extruded(plane, vec![polygon(pts)], h, tol()),
        tol(),
    )
}

fn body_of(r: Result<BooleanResult<f64>, topo::BooleanError>, what: &str) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The grooved block less the trench, its keel a slit of the bore.
fn slit_block() -> AtRestBody<f64> {
    sides_of(finished(
        "the grooved block",
        extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, -2.0), 0.0),
                (Point2::new(4.0, -2.0), 0.0),
                (Point2::new(4.0, 2.0), 0.0),
                (Point2::new(0.0, 2.0), 0.0),
                (Point2::new(0.0, 1.0), -1.0),
                (Point2::new(0.0, -1.0), 0.0),
            ])],
            4.0,
            tol(),
        ),
        tol(),
    ))
}

/// `block` less the trench, built as the union of its two sides.
fn sides_of(block: AtRestBody<f64>) -> AtRestBody<f64> {
    // Wall a runs from the keel to (3, 1), wall b to (3, −1); the
    // upper side holds the block past the trench's end, `x ≥ 3`, and the
    // lower one the V below `z = 2`.
    let upper = prism(
        &[
            (1.0, 0.0),
            (3.0, 1.0),
            (3.0, -5.0),
            (5.0, -5.0),
            (5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 0.0),
        ],
        -1.0,
        6.0,
    );
    let lower = body_of(
        union(
            &prism(
                &[
                    (1.0, 0.0),
                    (-5.0, 0.0),
                    (-5.0, -5.0),
                    (3.0, -5.0),
                    (3.0, -1.0),
                ],
                -1.0,
                6.0,
            ),
            &prism(&[(1.0, 0.0), (3.0, -1.0), (3.0, 1.0)], -1.0, 3.0),
            tol(),
        ),
        "the lower tool",
    );
    body_of(
        union(
            &body_of(intersect(&block, &upper, tol()), "the upper side"),
            &body_of(intersect(&block, &lower, tol()), "the lower side"),
            tol(),
        ),
        "the two sides",
    )
}

const TIP: Point3<f64> = Point3::new(1.0, 0.0, 2.0);

/// The block's cross-section less the half-bore: its area and its
/// first moment about `x = 0`.
fn section() -> (f64, f64) {
    (16.0 - PI / 2.0, 32.0 - 2.0 / 3.0)
}

/// The trench's triangle, `(1, 0)`, `(3, ±1)`: its area and its first
/// moment about `x = 1`.
const TRENCH: (f64, f64) = (2.0, 2.0 * 4.0 / 3.0);

/// Each plane through the tip, `z = 2 + s·(x − 1)`, and the volume of
/// the body below it: the section under the plane's height, less the
/// trench under the plane above `z = 2`.
fn planes() -> [(f64, f64); 2] {
    let (area, moment) = section();
    [0.0, 0.25].map(|s| (s, 2.0 * area + s * (moment - area) - s * TRENCH.1))
}

fn whole() -> f64 {
    4.0 * section().0 - 2.0 * TRENCH.0
}

fn holds(what: &str, b: &AtRestBody<f64>, want: f64) {
    let mp = topo::test_support::pinned_volume(what, b, tol());
    let rounding = 64.0 * f64::EPSILON * want;
    assert!(
        (mp.volume - want).abs() <= mp.volume_pad + rounding,
        "{what}: holds {} ± {:e}, not {want}",
        mp.volume,
        mp.volume_pad
    );
    assert_eq!(validate_geometric(b, tol()), Ok(()), "{what}: tier 3");
    assert_eq!(
        validate_pseudomanifold(b, b.records(), tol()),
        Ok(()),
        "{what}: tier 3′"
    );
}

/// A box whose top face is the plane through `TIP` along `n`.
fn slab(n: Vec3<f64>) -> AtRestBody<f64> {
    let n = n / n.norm();
    let u = Vec3::new(0.0, 1.0, 0.0);
    let v = n.cross(u);
    let plane = sketch_from_axes(TIP - n * 20.0, u, v, tol());
    let square = polygon(&[(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)]);
    finished(
        "the slab",
        extruded(plane, vec![square], 20.0, tol()),
        tol(),
    )
}

/// **The body is the slit form**: one cylinder face carries two
/// coincident line edges ending at the tip, and the body holds its
/// closed form and passes tiers 3 and 3′.
#[test]
fn the_block_carries_the_keel_as_a_slit_of_the_bore() {
    let body = slit_block();
    holds("the slit block", &body, whole());
    let at = |v: topo::VertexKey| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let bores: Vec<_> = body
        .edges()
        .filter(|&(k, _)| {
            let (a, b) = body.edge_vertices(k).unwrap();
            (at(a).distance(TIP) < 1e-12 || at(b).distance(TIP) < 1e-12)
                && (at(a) - at(b)).cross(Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-12
        })
        .flat_map(|(_, e)| {
            [Some(e.he_plus), body.mate(e.he_plus)]
                .into_iter()
                .flatten()
                .filter_map(|h| body.face_of_half_edge(h))
                .filter(|&f| {
                    topo::query::face_surface_kind(&body, f) == Some(geom::SurfaceKind::Cylinder)
                })
        })
        .collect();
    assert_eq!(
        bores.len(),
        2,
        "two keel edges at the tip, each on the bore: {bores:?}"
    );
    assert_eq!(bores[0], bores[1], "both keel edges bound one bore face");
}

/// **The keel's two coincident edges at the tip are no tie, and the
/// embedding question reads on past them.** Tier 3 passes two straight
/// sides along one ray as coincident, the census's to read, and keeps no
/// tie at the tip; so no solid refuses `SecondOrder` naming it. Red if
/// two coincident lines are kept as a tie, or the question reads a tie
/// from anything but a kept one.
///
/// What the 12-face keel solid reads is not pinned here. Its two slit
/// faces share the tip alone and touch across the slit. Distance read
/// that touch as `Crosses(Coincidence)`; since a pair of faces that share
/// a vertex is the certificate's (PR 9557), it is split to the pair budget
/// and refused `Budget { Pairs }`, which costs this row about 37 s
/// (`work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`).
#[test]
fn the_keel_at_the_tip_keeps_no_tie_and_refuses_nothing_there() {
    let body = slit_block();
    let tip: Vec<_> = body
        .vertices()
        .filter(|(_, v)| body.get_point(v.point).unwrap().distance(TIP) < 1e-12)
        .map(|(k, _)| k)
        .collect();
    assert_eq!(tip.len(), 1, "one vertex at the tip");
    let of = body.geometric();
    assert!(of.facts().ties(tip[0]).is_empty(), "no tie kept at the tip");
    for (solid, _) in body.solids() {
        let got = topo::clearance::embedded(
            &of,
            body.faces_of_solid(solid).unwrap(),
            geom_core::Band::linear(tol()).unwrap(),
            topo::clearance::Budgets {
                max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            },
        )
        .verdict;
        assert!(
            !matches!(
                got,
                topo::clearance::Embedding::Refused(topo::clearance::EngineRefusal::Uncertified {
                    arm: topo::clearance::CertificateArm::SecondOrder,
                    ..
                })
            ),
            "{solid:?}: {got:?}"
        );
    }
}

/// **Split through the tip**, under either normal: each side holds its
/// closed form.
#[test]
fn a_split_through_the_slits_tip_on_the_bore_builds() {
    let body = slit_block();
    for (s, below) in planes() {
        for up in [1.0, -1.0] {
            let n = Vec3::new(-s, 0.0, 1.0) * up;
            let plane = topo::test_support::split_plane(TIP, n / n.norm(), tol());
            let what = format!("the split along z = 2 + {s}·(x − 1), normal {n:?}");
            let r = split(&body, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let (above, below) = if up > 0.0 {
                (whole() - below, below)
            } else {
                (below, whole() - below)
            };
            for (side, part, want) in [("above", &r.above, above), ("below", &r.below, below)] {
                let SplitPart::Body(b) = part else {
                    panic!("{what}: nothing {side}");
                };
                holds(&format!("{what}, {side}"), b, want);
            }
        }
    }
}

/// **The Boolean against a slab whose top runs through the tip**, the
/// slit's edges above it: each op, either way round, holds its closed
/// form.
#[test]
fn a_slab_topped_through_the_slits_tip_on_the_bore_cuts_it() {
    let body = slit_block();
    for (s, below) in planes() {
        cuts(
            &format!("the slab under z = 2 + {s}·(x − 1)"),
            &body,
            &slab(Vec3::new(-s, 0.0, 1.0)),
            whole(),
            below,
        );
    }
}

/// A box `[−5, 5] × y × z`, `y` and `z` its spans.
fn box_over((y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    prism(&[(-5.0, y0), (5.0, y0), (5.0, y1), (-5.0, y1)], z0, z1 - z0)
}

/// The planar twin: the bore a square slot `x ∈ [0, 1]`, `|y| ≤ 1`, its
/// wall `x = 1` holding the keel, less the same trench.
fn slotted_block() -> AtRestBody<f64> {
    sides_of(prism(
        &[
            (0.0, -2.0),
            (4.0, -2.0),
            (4.0, 2.0),
            (0.0, 2.0),
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (0.0, -1.0),
        ],
        0.0,
        4.0,
    ))
}

/// The slot's cross-section area.
const SLOTTED: f64 = 14.0;

/// Holds each of `body ∩ tool`, `tool ∩ body` and `body ∖ tool` to its
/// closed form, `inside` the volume they share.
fn cuts(what: &str, body: &AtRestBody<f64>, tool: &AtRestBody<f64>, whole: f64, inside: f64) {
    for (op, r, want) in [
        ("body ∩ tool", intersect(body, tool, tol()), inside),
        ("tool ∩ body", intersect(tool, body, tol()), inside),
        ("body ∖ tool", subtract(body, tool, tol()), whole - inside),
    ] {
        let what = format!("{what}, {op}");
        holds(&what, &body_of(r, &what), want);
    }
}

/// The box over `z ∈ [2, z1]`, its bottom face holding the tip and the
/// slit's edges inside it, the slab rows' tool on the plane's other
/// side, against `body` of cross-section `area`: to `z = 3` it crosses
/// both keel edges, to `z = 5` it holds them whole. The plane cuts the
/// full turn at the tip into strut runs of its quarters
/// (`boolean::vtxfac`).
fn box_on_the_tip(what: &str, body: &AtRestBody<f64>, area: f64) {
    let whole = 4.0 * area - 2.0 * TRENCH.0;
    for z1 in [3.0_f64, 5.0] {
        cuts(
            &format!("{what}, the box z ∈ [2, {z1}]"),
            body,
            &box_over((-5.0, 5.0), (2.0, z1)),
            whole,
            (z1.min(4.0) - 2.0) * (area - TRENCH.0),
        );
    }
}

/// **A box whose bottom holds the tip cuts the bore's block.**
#[test]
fn a_box_whose_bottom_holds_the_slits_tip_cuts_the_bore() {
    box_on_the_tip("the bore's block", &slit_block(), section().0);
}

/// **A box whose bottom holds the tip cuts the planar twin**, the slot's
/// wall `x = 1` holding the keel.
#[test]
fn a_box_whose_bottom_holds_the_slits_tip_cuts_the_slot() {
    box_on_the_tip("the slotted block", &slotted_block(), SLOTTED);
}

/// **A tool whose face holds the slit's edges.** The box `y ≤ 0, z ≥ 2`:
/// its face `y = 0` holds the keel, its bottom the tip.
#[test]
fn a_box_whose_face_holds_the_slit_cuts_it() {
    cuts(
        "the half box",
        &slit_block(),
        &box_over((-5.0, 0.0), (2.0, 5.0)),
        whole(),
        section().0 - TRENCH.0,
    );
}

/// **A box from below the tip to above it** (`z ∈ [1, 3]`): the tip
/// inside the tool, no face through it.
#[test]
fn a_box_round_the_slits_tip_cuts_it() {
    cuts(
        "the box z ∈ [1, 3]",
        &slit_block(),
        &box_over((-5.0, 5.0), (1.0, 3.0)),
        whole(),
        2.0 * section().0 - TRENCH.0,
    );
}

/// **The box less the block refuses typed**: it keeps the trench's V
/// and the bore's (or slot's) space, which meet along the keel, four
/// sheets on one line, a pairing the Boolean does not build
/// (`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`).
/// It refuses by name, on the keel.
#[test]
fn the_box_less_the_block_refuses_the_four_sheets_at_the_keel() {
    for (what, body) in [
        ("the bore's block", slit_block()),
        ("the slotted block", slotted_block()),
    ] {
        for (z0, z1) in [(2.0, 3.0), (1.0, 3.0)] {
            let what = format!("the box z ∈ [{z0}, {z1}] less {what}");
            match subtract(&box_over((-5.0, 5.0), (z0, z1)), &body, tol()) {
                Err(topo::BooleanError::CoincidentWedges {
                    run: topo::WedgeRun::Line { from, to },
                    ..
                }) => {
                    for end in [from, to] {
                        assert!(
                            end.starts_with("(1.0, ")
                                && (end.ends_with(", 2.0)") || end.ends_with(", 3.0)")),
                            "{what}: refuses on the keel, not at {end}"
                        );
                    }
                }
                other => panic!("{what}: {other:?}"),
            }
        }
    }
}

/// The plane `z = 2 + s·y` through the tip, and the tool on either side
/// of it (`up`: above, the box rows' side). In the bore's tangent plane
/// `x = 1` the plane's line turns with `s`, so the side below holds two
/// of the full turn's quarters, a bisector-only strut run of two where
/// the tool is above. The section and trench are symmetric in `y`, so
/// the body below holds `2·area − |s|/3` (the trench's half on the
/// plane's raised side has first moment ⅓).
fn slab_about_x(s: f64, up: bool) -> AtRestBody<f64> {
    let n = Vec3::new(0.0, -s, 1.0);
    let n = n / n.norm();
    let u = Vec3::new(1.0, 0.0, 0.0);
    let v = n.cross(u);
    let origin = if up { TIP } else { TIP - n * 20.0 };
    let plane = sketch_from_axes(origin, u, v, tol());
    let square = polygon(&[(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)]);
    finished(
        "the slab about x",
        extruded(plane, vec![square], 20.0, tol()),
        tol(),
    )
}

/// **A slab tilted about x through the tip cuts both blocks**, the tool
/// under the plane and over it.
#[test]
fn a_slab_tilted_about_x_through_the_tip_cuts_both_blocks() {
    for (what, body, area) in [
        ("the bore's block", slit_block(), section().0),
        ("the slotted block", slotted_block(), SLOTTED),
    ] {
        let whole = 4.0 * area - 2.0 * TRENCH.0;
        for up in [true, false] {
            for s in [0.0_f64, 0.25, -0.25, 0.75, -0.75] {
                let below = 2.0 * area - s.abs() / 3.0;
                cuts(
                    &format!(
                        "{what}, the slab {} z = 2 + {s}·y",
                        if up { "over" } else { "under" }
                    ),
                    &body,
                    &slab_about_x(s, up),
                    whole,
                    if up { whole - below } else { below },
                );
            }
        }
    }
}

/// **The slit block meshes**: the bore's face passes the slit's top at
/// two vertices on one point, which routes it to the chart lane, and the
/// mesh closes and holds the body's volume.
#[test]
fn the_slit_block_meshes() {
    let body = slit_block();
    let delta = 5e-3;
    let m = mesh::tessellate(&body, delta, tol()).expect("the slit block meshes");
    mesh::validate::check_mesh(&m).expect("the mesh closes");
    let props = topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the slit block's props");
    mesh::validate::check_volume(&m, whole(), props.enclosure.surface_area, delta)
        .expect("the mesh holds the body's volume");
}

/// **A slit run the full height of a full bore meshes.** The block
/// `[−2, 4] × [−2, 2] × [0, 4]` with a full bore of radius 1 about z, as
/// the union of its two sides of a slit along the bore's ruling through
/// `(1, 0)`: the bore is one full-turn wall whose seam is the slit's two
/// edges, its loop passing each end of the slit at two vertices on one
/// point record. It has no tip, and its domain is an iso rectangle; the
/// pinch alone routes it to the chart lane.
#[test]
fn a_full_height_slit_in_a_full_bore_meshes() {
    let block = finished(
        "the bored block",
        extruded(
            SketchPlane::xy(),
            vec![
                polygon(&[(-2.0, -2.0), (4.0, -2.0), (4.0, 2.0), (-2.0, 2.0)]),
                bulge_loop(vec![
                    (Point2::new(-1.0, 0.0), 1.0),
                    (Point2::new(1.0, 0.0), 1.0),
                ]),
            ],
            4.0,
            tol(),
        ),
        tol(),
    );
    let upper = prism(
        &[
            (1.0, 0.0),
            (3.0, 1.0),
            (3.0, -5.0),
            (5.0, -5.0),
            (5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 0.0),
        ],
        -1.0,
        6.0,
    );
    let lower = prism(
        &[
            (1.0, 0.0),
            (-5.0, 0.0),
            (-5.0, -5.0),
            (3.0, -5.0),
            (3.0, -1.0),
        ],
        -1.0,
        6.0,
    );
    let body = body_of(
        union(
            &body_of(intersect(&block, &upper, tol()), "the upper side"),
            &body_of(intersect(&block, &lower, tol()), "the lower side"),
            tol(),
        ),
        "the two sides",
    );
    let delta = 5e-3;
    let m = mesh::tessellate(&body, delta, tol()).expect("the full-height slit meshes");
    mesh::validate::check_mesh(&m).expect("the mesh closes");
    let props = topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the bored block's props");
    mesh::validate::check_volume(
        &m,
        96.0 - 4.0 * PI - 8.0,
        props.enclosure.surface_area,
        delta,
    )
    .expect("the mesh holds the body's volume");
}

/// The slit block with its trench closed above `z = 3` as well: the
/// lower tool holds the V over `z ∈ [3, 6]` too, so the keel runs
/// `(1, 0, 2)`–`(1, 0, 3)` on the bore's ruling, two coincident line
/// edges between one vertex pair with the bore's two faces either side.
fn keel_closed_at_both_ends() -> AtRestBody<f64> {
    let [upper, lower] = sides_of_a_keel_closed_at_both_ends();
    body_of(union(&upper, &lower, tol()), "the two sides")
}

/// The two sides that [`keel_closed_at_both_ends`] unites.
fn sides_of_a_keel_closed_at_both_ends() -> [AtRestBody<f64>; 2] {
    let v = [(1.0, 0.0), (3.0, -1.0), (3.0, 1.0)];
    let block = finished(
        "the grooved block",
        extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, -2.0), 0.0),
                (Point2::new(4.0, -2.0), 0.0),
                (Point2::new(4.0, 2.0), 0.0),
                (Point2::new(0.0, 2.0), 0.0),
                (Point2::new(0.0, 1.0), -1.0),
                (Point2::new(0.0, -1.0), 0.0),
            ])],
            4.0,
            tol(),
        ),
        tol(),
    );
    let upper = prism(
        &[
            (1.0, 0.0),
            (3.0, 1.0),
            (3.0, -5.0),
            (5.0, -5.0),
            (5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 0.0),
        ],
        -1.0,
        6.0,
    );
    let lower = body_of(
        union(
            &body_of(
                union(
                    &prism(
                        &[
                            (1.0, 0.0),
                            (-5.0, 0.0),
                            (-5.0, -5.0),
                            (3.0, -5.0),
                            (3.0, -1.0),
                        ],
                        -1.0,
                        6.0,
                    ),
                    &prism(&v, -1.0, 3.0),
                    tol(),
                ),
                "the lower tool below",
            ),
            &prism(&v, 3.0, 3.0),
            tol(),
        ),
        "the lower tool",
    );
    [
        body_of(intersect(&block, &upper, tol()), "the upper side"),
        body_of(intersect(&block, &lower, tol()), "the lower side"),
    ]
}

/// **A slit closed at both ends keeps the bore in its two sides' pieces**,
/// whichever side is listed first. The bore does not wind, and one face of
/// it would have the slit as a hole of no width, which no reader takes
/// (`crates/topo/README.md`, `[topo.seams]`, *Not yet*).
///
/// Red if the merge glues the bore whole: the union then refuses
/// `VolumeUncomputable { DegenerateFace }`.
#[test]
fn a_slit_closed_at_both_ends_keeps_the_bore_in_two_faces_in_either_order() {
    let [upper, lower] = sides_of_a_keel_closed_at_both_ends();
    let want = 4.0 * section().0 - TRENCH.0;
    for (what, sum) in [
        ("upper ∪ lower", union(&upper, &lower, tol())),
        ("lower ∪ upper", union(&lower, &upper, tol())),
    ] {
        let body = body_of(sum, what);
        holds(what, &body, want);
        let bore = body
            .faces()
            .filter(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(geom::Surface::Cylinder { .. })
                )
            })
            .count();
        assert_eq!(bore, 2, "{what}: the bore's faces");
    }
}

/// **A keel closed at both ends meshes as two edges.** The keel's two
/// coincident line edges between one vertex pair each chord to their own
/// ids, so the mesh holds no edge of four triangles: `check_mesh` passes
/// and the mesh's volume is the body's to the chordal tolerance.
#[test]
fn a_keel_closed_at_both_ends_on_the_bore_meshes_as_two_edges() {
    let body = keel_closed_at_both_ends();
    let want = 4.0 * section().0 - TRENCH.0;
    holds("the closed keel", &body, want);
    for delta in [0.1, 5e-3] {
        let mesh = mesh::tessellate(&body, delta, tol())
            .unwrap_or_else(|e| panic!("δ {delta}: tessellate: {e:?}"));
        assert_eq!(
            mesh::validate::check_mesh(&mesh),
            Ok(()),
            "δ {delta}: the mesh of the solid"
        );
        let v = mesh::validate::signed_volume(&mesh);
        // The bore's wall is the only curved face, its chords inside the
        // bore, within δ of it over its area (at most π·1·4): the mesh
        // gains at most that.
        assert!(
            v >= want - 1e-9 && v - want <= delta * PI * 4.0,
            "δ {delta}: mesh volume {v} against {want}"
        );
    }
}

/// **Filling the trench closes the bore across the slit.** The union with a
/// prism over the trench's triangle leaves the bore's one face on both sides
/// of the keel, whose edge dangles there with its free end at the tip: the
/// output stage deletes the two (`boolean::slit::close_struts`), either way
/// round. The prism fills the trench, starts below its floor, or stands past
/// its top.
///
/// Red where a dangling edge on a curved face is refused for the face's
/// kind.
#[test]
fn a_prism_filling_the_trench_closes_the_bore_across_the_slit() {
    let block = slit_block();
    let triangle = [(1.0, 0.0), (3.0, -1.0), (3.0, 1.0)];
    let grooved = 4.0 * section().0;
    for (z0, h, over, faces) in [(2.0, 2.0, 0.0, 8), (1.0, 3.0, 0.0, 8), (2.0, 3.0, 1.0, 12)] {
        let prism = prism(&triangle, z0, h);
        for (way, sum) in [
            ("block ∪ prism", union(&block, &prism, tol())),
            ("prism ∪ block", union(&prism, &block, tol())),
        ] {
            let what = format!("{way}, from {z0} up {h}");
            let sum = body_of(sum, &what);
            holds(&what, &sum, grooved + over * TRENCH.0);
            assert_eq!(sum.faces().count(), faces, "{what}");
            let slit = sum.edges().filter(|&(k, _)| {
                let (a, b) = sum.edge_vertices(k).unwrap();
                [a, b].into_iter().any(|v| {
                    let at = sum.get_point(sum.get_vertex(v).unwrap().point).unwrap();
                    at.distance(TIP) < 1e-12
                })
            });
            assert_eq!(slit.count(), 0, "{what}: nothing is left at the tip");
        }
    }
}

// ------------------------------------------- slits by level, on a bore
// about y: a cylinder, or a cone whose radius grows by a quarter of y

/// The trench's triangle, its keel at the origin of the section plane.
const V: [(f64, f64); 3] = [(0.0, 0.0), (2.0, -1.0), (2.0, 1.0)];

/// The section plane at `y`, its axes `+x` and `−z`.
fn across_y(y: f64) -> SketchPlane<f64> {
    sketch_from_axes(
        Point3::new(0.0, y, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        tol(),
    )
}

/// A prism over `pts` from `y0` up `h`, its origin running along the
/// bore's ruling `x = 1 + slope·y`.
fn along_the_ruling(pts: &[(f64, f64)], slope: f64, (y0, h): (f64, f64)) -> AtRestBody<f64> {
    let at: Vec<_> = pts
        .iter()
        .map(|&(x, w)| (x + 1.0 + slope * y0, w))
        .collect();
    let profile = profile::Profile::new(across_y(y0), vec![polygon(&at)])
        .validate(tol())
        .unwrap();
    let up = Extrusion::Vector(Vec3::new(slope * h, h, 0.0));
    let body = extrude(&profile, up, tol()).unwrap().body;
    finished("a prism along the ruling", body, tol())
}

/// The block `[0, 8] × [0, 4] × [−4, 4]` less the bore of radius
/// `1 + slope·y`, in its two sides of a trench whose keel is the ruling
/// `z = 0`, open over the levels `slits`.
fn sides_by_level(slope: f64, slits: &[(f64, f64)]) -> [AtRestBody<f64>; 2] {
    let square = polygon(&[(0.0, -4.0), (8.0, -4.0), (8.0, 4.0), (0.0, 4.0)]);
    let block = finished(
        "a block",
        extruded(across_y(0.0), vec![square], 4.0, tol()),
        tol(),
    );
    let r = |y: f64| 1.0 + slope * y;
    let bore = [(0.0, -1.0), (r(-1.0), -1.0), (r(5.0), 5.0), (0.0, 5.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0));
    // Turned, so that the seam it is revolved from is not the keel.
    let bore = topo::transform_rigid(
        &revolved_about_y(bore.to_vec(), Revolution::Full, tol()),
        &RigidMotion::rotation(UnitVec3::exact_y(), 2.0).unwrap(),
    )
    .unwrap();
    let block = body_of(
        subtract(&block, &finished("a bore", bore, tol()), tol()),
        "the bored block",
    );
    let upper = [
        (0.0, 0.0),
        (2.0, 1.0),
        (2.0, -9.0),
        (12.0, -9.0),
        (12.0, 9.0),
        (-9.0, 9.0),
        (-9.0, 0.0),
    ];
    let lower = [
        (0.0, 0.0),
        (-9.0, 0.0),
        (-9.0, -9.0),
        (2.0, -9.0),
        (2.0, -1.0),
    ];
    let mut tool = along_the_ruling(&lower, slope, (-1.0, 6.0));
    let mut from = -1.0;
    for &(bottom, top) in slits.iter().chain([&(5.0, 5.0)]) {
        if bottom > from {
            let filled = along_the_ruling(&V, slope, (from, bottom - from));
            tool = body_of(union(&tool, &filled, tol()), "the lower tool");
        }
        from = top;
    }
    let upper = along_the_ruling(&upper, slope, (-1.0, 6.0));
    [(upper, "the upper side"), (tool, "the lower side")]
        .map(|(tool, what)| body_of(intersect(&block, &tool, tol()), what))
}

/// The volume of [`sides_by_level`]'s sides united, `open` the length of
/// the keel that the trench leaves open.
fn by_level(slope: f64, open: f64) -> f64 {
    // `∫ (1 + slope·y)² dy` over `[0, 4]`, times half a disc.
    let bore = 4.0 + 16.0 * slope + 64.0 / 3.0 * slope * slope;
    256.0 - PI / 2.0 * bore - TRENCH.0 * open
}

/// The faces of `body` that are not flat.
fn walls(body: &AtRestBody<f64>) -> usize {
    body.faces()
        .filter(|(_, f)| !matches!(body.get_surface(f.surface), Ok(geom::Surface::Plane { .. })))
        .count()
}

/// `body` is sound, meshes shut, and has `faces` faces, `round` of them
/// not flat.
fn stands(what: &str, body: &AtRestBody<f64>, want: f64, (faces, round): (usize, usize)) {
    holds(what, body, want);
    assert_eq!(
        (body.faces().count(), walls(body)),
        (faces, round),
        "{what}: its faces, and those of the bore"
    );
    let mesh = mesh::tessellate(body, 0.05, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: its mesh"
    );
}

/// **A bore with a slit closed at both ends stands in its two sides'
/// pieces**, on a cylinder and on a cone, either side listed first: one
/// such slit, two, one beside a slit that is open at the top, and one that
/// the last union closes. A slit that is open at one end leaves a
/// cylinder's bore one face.
///
/// Red if the merge glues a wall whose slit would be a hole of no width
/// (`[topo.seams]`, *Not yet*): the union then refuses.
#[test]
fn a_bore_with_a_closed_slit_stands_in_two_faces_on_a_cylinder_and_a_cone() {
    /// Its name, the slits along the keel, the length of the keel that they
    /// leave open ([`by_level`]), and the faces of the body and of its bore.
    type Slits = (&'static str, &'static [(f64, f64)], f64, (usize, usize));
    let slits: [Slits; 4] = [
        ("open at the top", &[(2.0, 5.0)], 2.0, (12, 1)),
        ("closed", &[(2.0, 3.0)], 1.0, (14, 2)),
        ("two closed", &[(1.0, 1.5), (2.5, 3.0)], 1.0, (19, 2)),
        (
            "one closed, one open",
            &[(1.0, 2.0), (3.0, 5.0)],
            2.0,
            (18, 2),
        ),
    ];
    for slope in [0.0, 0.25] {
        for (name, slits, open, faces) in slits {
            let [upper, lower] = sides_by_level(slope, slits);
            let what = |order: &str| format!("slope {slope}, {name}, {order}");
            if name == "open at the top" {
                // The plug closes the slit from above, in the last union.
                let plug = along_the_ruling(&V, slope, (3.0, 1.0));
                for (first, last, order) in [
                    (&upper, &lower, "the upper side plugged"),
                    (&lower, &upper, "the lower side plugged"),
                ] {
                    let what = what(order);
                    let plugged = body_of(union(first, &plug, tol()), &what);
                    for sum in [union(&plugged, last, tol()), union(last, &plugged, tol())] {
                        stands(&what, &body_of(sum, &what), by_level(slope, 1.0), (14, 2));
                    }
                }
                if slope != 0.0 {
                    // A cone's face with an open slit is not read.
                    continue;
                }
            }
            for (sum, order) in [
                (union(&upper, &lower, tol()), "upper first"),
                (union(&lower, &upper, tol()), "lower first"),
            ] {
                let what = what(order);
                stands(&what, &body_of(sum, &what), by_level(slope, open), faces);
            }
        }
    }
}
