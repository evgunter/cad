//! **A partial revolve's open rim blends as the full revolve's closed
//! rim does**, cut off at each end in the revolve's cut face, which
//! holds the rim's axis.
//!
//! The oracle is the full revolve: every section of a body of revolution
//! by a half-plane through its axis is the one meridian, blended or not,
//! so a revolve through `θ` holds `θ/2π` of the full volume. The full
//! rim is carved by the closed annulus, which shares no end with the
//! open carve. Rows whose supports are a plane and a cylinder are read
//! against Pappus too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

use crate::band_closed_mixed_chain_shapes::Tightest;
use crate::band_open_mixed_chain::{
    R, chamfer_row, edges_at, outline, run_row, section, tol, volume,
};
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2};
use sweep::Revolution;
use sweep::blend::{BlendError, Blended, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{RevolvedBody, assert_naming_totality, at_rest, keyed};
use topo::{Body, EdgeKey, validate_geometric};

/// The scalars a row runs at.
pub(crate) trait Scalar: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy {}
impl<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy> Scalar for T {}

/// A meridian outline's `(radius, height, bulge)` vertices.
type Meridian<'a> = &'a [(f64, f64, f64)];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Verb {
    Fillet,
    Chamfer,
}

fn revolved<T: Scalar>(m: Meridian<'_>, rev: Revolution<T>) -> RevolvedBody<T> {
    keyed::revolved_about_y_at(
        m.iter()
            .map(|&(x, y, q)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(q)))
            .collect(),
        rev,
        tol(),
    )
}

fn blend<T: Scalar>(
    verb: Verb,
    body: &Body<T>,
    edges: &[EdgeKey],
    size: f64,
) -> Result<Blended<T>, BlendError> {
    let (body, size) = (at_rest(body, tol()), T::from_f64(size));
    match verb {
        Verb::Fillet => fillet_edges(&body, edges, size, tol()),
        Verb::Chamfer => chamfer_edges(&body, edges, size, tol()),
    }
    .map_err(|r| r.error)
}

/// Vertices, edges and faces.
fn census<T: Scalar>(body: &Body<T>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        topo::query::all_edges(body).len(),
        body.faces().count(),
    )
}

/// Blend `edges` of `body` and hold the carve to tier 3, to its record
/// and to its census: each rim is replaced by a band face, two trims and
/// two sections, and each of its two ends by the band's two feet there.
fn carved<T: Scalar>(
    what: &str,
    verb: Verb,
    body: &Body<T>,
    edges: &[EdgeKey],
    size: f64,
) -> Blended<T> {
    let out =
        blend(verb, body, edges, size).unwrap_or_else(|e| panic!("{what}: builds, got {e:?}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    assert_naming_totality(body, &out, edges, what);
    assert_eq!(out.naming.blends.len(), edges.len(), "{what}: a band a rim");
    let ((v0, e0, f0), n) = (census(body), edges.len());
    assert_eq!(
        census(&out.body),
        (v0 + 2 * n, e0 + 3 * n, f0 + n),
        "{what}: the census"
    );
    out
}

/// The rims through `corners` of the meridian `m`, blended on the full
/// revolve and on the partial one through each angle of `sweeps`: the
/// partial holds its share of the full.
pub(crate) fn row<T: Scalar>(
    what: &str,
    verb: Verb,
    m: Meridian<'_>,
    corners: &[usize],
    size: f64,
    sweeps: &[f64],
) {
    let full = revolved::<T>(m, Revolution::Full);
    let rims: Vec<EdgeKey> = corners.iter().map(|&v| full.one_edge_rim(0, v)).collect();
    let whole = blend(verb, &full.body, &rims, size)
        .unwrap_or_else(|e| panic!("{what}: the closed rim builds, got {e:?}"));
    let (before, _) = volume(&full.body);
    let (v, w) = volume(&whole.body);
    assert!(
        (v - before).abs() > 1e-4,
        "{what}: the blend moves a volume the row can read"
    );
    for &sweep in sweeps {
        let what = format!("{what}, {verb:?} {size} through {sweep}");
        let part = revolved::<T>(m, Revolution::Partial(T::from_f64(sweep)));
        let arcs: Vec<EdgeKey> = corners.iter().map(|&v| part.rim_seed(0, v)).collect();
        let out = carved(&what, verb, &part.body, &arcs, size);
        let (got, pad) = volume(&out.body);
        let share = sweep.abs() / TAU;
        assert!(pad + w < 1e-6, "{what}: the enclosure is a claim: ±{pad}");
        assert!(
            (got - v * share).abs() <= pad + w * share + 1e-11,
            "{what}: V = {got}, the full revolve's share {} (±{pad})",
            v * share
        );
    }
}

/// Under and over a half turn, either way round, and nearly a whole one.
const SWEEPS: [f64; 3] = [1.0, -4.0, 6.0];

/// A neck (cylinder) opening into a flare (cone) below it, closed by
/// planes: `NECK` is concave, `LIP` convex between cone and plane, `TOP`
/// convex between cylinder and plane, `BORE` the bore's mouth.
const FLARED: Meridian<'static> = &[
    (0.2, 0.0, 0.0),
    (1.5, 0.0, 0.0),
    (1.0, 0.6, 0.0),
    (1.0, 1.2, 0.0),
    (0.2, 1.2, 0.0),
];
const LIP: usize = 1;
const NECK: usize = 2;
const TOP: usize = 3;
const BORE: usize = 4;

/// A barrel tapering to a plane top: `SHOULDER` is convex between
/// cylinder and cone. It reaches its axis, so its cut faces share an
/// edge there.
const BULLET: Meridian<'static> = &[
    (0.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (1.0, 0.6, 0.0),
    (0.5, 1.2, 0.0),
    (0.0, 1.2, 0.0),
];
const SHOULDER: usize = 2;

/// A boss on a plate: `ROOT` is concave between plane and cylinder.
const BOSS: Meridian<'static> = &[
    (0.2, 0.0, 0.0),
    (2.0, 0.0, 0.0),
    (2.0, 0.5, 0.0),
    (1.0, 0.5, 0.0),
    (1.0, 1.0, 0.0),
    (0.2, 1.0, 0.0),
];
const ROOT: usize = 3;

/// Two cones meeting at a waist (concave) and at a belt (convex).
const CONES: Meridian<'static> = &[
    (0.2, 0.0, 0.0),
    (1.4, 0.0, 0.0),
    (0.9, 0.7, 0.0),
    (1.3, 1.4, 0.0),
    (0.8, 2.1, 0.0),
    (0.2, 2.1, 0.0),
];
const WAIST: usize = 2;
const BELT: usize = 3;

/// A quarter ball on its equator plane.
const DOME: Meridian<'static> = &[
    (0.2, 0.0, 0.0),
    (1.0, 0.0, 0.35639395869260065),
    (0.2, 0.9797958971132712, 0.0),
];
const EQUATOR: usize = 1;

/// A drum under a dome: `BROW` is convex between cylinder and sphere.
const DRUM: Meridian<'static> = &[
    (0.2, 0.0, 0.0),
    (0.8, 0.0, 0.0),
    (0.8, 0.6, 0.183503419072274),
    (0.2, 0.9797958971132712, 0.0),
];
const BROW: usize = 2;

/// A ball with a stem: `COLLAR` is concave between sphere and cylinder.
const STEMMED: Meridian<'static> = &[
    (0.2, -0.9797958971132712, 0.7324581443993798),
    (0.4, 0.916515138991168, 0.0),
    (0.4, 2.0, 0.0),
    (0.2, 2.0, 0.0),
];
const COLLAR: usize = 1;

/// A ball under a cone: `THROAT` is concave between them.
const FUNNELED: Meridian<'static> = &[
    (0.2, -0.9797958971132712, 0.6468865743941347),
    (0.6, 0.8, 0.0),
    (0.4, 2.0, 0.0),
    (0.2, 2.0, 0.0),
];
const THROAT: usize = 1;

/// Two balls: `NAPE` is concave between them.
const SNOWMAN: Meridian<'static> = &[
    (0.2, -0.9797958971132712, 0.550510257216822),
    (0.8, 0.6, 0.550510257216822),
    (0.2, 2.179795897113271, 0.0),
];
const NAPE: usize = 1;

fn kinds<T: Scalar>(sweeps: &[f64]) {
    let fillet = |what: &str, m, v, r| row::<T>(what, Verb::Fillet, m, &[v], r, sweeps);
    fillet("the neck, cone and cylinder, concave", FLARED, NECK, 0.1);
    fillet(
        "the shoulder, cylinder and cone, convex",
        BULLET,
        SHOULDER,
        0.1,
    );
    fillet("the lip, cone and plane, convex", FLARED, LIP, 0.1);
    fillet("the top, cylinder and plane, convex", FLARED, TOP, 0.1);
    fillet("the bore's mouth", FLARED, BORE, 0.1);
    fillet(
        "the boss's root, plane and cylinder, concave",
        BOSS,
        ROOT,
        0.1,
    );
    fillet("the waist, two cones, concave", CONES, WAIST, 0.1);
    fillet("the belt, two cones, convex", CONES, BELT, 0.1);
    fillet("the dome's equator, sphere and plane", DOME, EQUATOR, 0.1);
    fillet("the brow, cylinder and sphere, convex", DRUM, BROW, 0.1);
    fillet(
        "the collar, sphere and cylinder, concave",
        STEMMED,
        COLLAR,
        0.1,
    );
    fillet(
        "the throat, sphere and cone, concave",
        FUNNELED,
        THROAT,
        0.1,
    );
    fillet("the nape, two spheres, concave", SNOWMAN, NAPE, 0.1);
}

/// **Every arm about an axis, convex and concave, through every
/// sweep.**
#[test]
fn a_partial_revolves_rim_fillets_to_its_share_of_the_full_revolve() {
    kinds::<f64>(&SWEEPS);
}

/// The same rims at the certified scalar.
#[test]
fn a_partial_revolves_rim_fillets_at_interval() {
    kinds::<Interval>(&[4.0]);
}

/// **The chamfer's frustum**, whose section by the cut face is a
/// generator.
#[test]
fn a_partial_revolves_rim_chamfers_to_its_share_of_the_full_revolve() {
    for (what, m, v) in [
        ("the top", FLARED, TOP),
        ("the bore's mouth", FLARED, BORE),
        ("the boss's root", BOSS, ROOT),
    ] {
        row::<f64>(what, Verb::Chamfer, m, &[v], 0.1, &SWEEPS);
    }
}

/// **Half a revolve**: its two cut faces lie in one plane, which the
/// band's wedge ends in twice.
#[test]
fn half_a_revolves_rims_blend_with_both_cut_faces_in_one_plane() {
    row::<f64>("the neck", Verb::Fillet, FLARED, &[NECK], 0.1, &[PI]);
    row::<f64>(
        "the shoulder",
        Verb::Fillet,
        BULLET,
        &[SHOULDER],
        0.1,
        &[PI],
    );
    row::<f64>("the root", Verb::Fillet, BOSS, &[ROOT], 0.1, &[PI]);
    row::<f64>("the top", Verb::Chamfer, FLARED, &[TOP], 0.1, &[PI]);
}

/// **Several rims in one call**, whose bands share supports and whose
/// ends share cut faces.
#[test]
fn a_partial_revolves_rims_fillet_together() {
    row::<f64>(
        "the flared body",
        Verb::Fillet,
        FLARED,
        &[LIP, NECK, TOP, BORE],
        0.1,
        &SWEEPS,
    );
    row::<f64>(
        "the cones",
        Verb::Fillet,
        CONES,
        &[WAIST, BELT],
        0.1,
        &SWEEPS,
    );
}

/// **Against Pappus**: the round at the top removes, and the root's
/// adds, the section `r²(1 − π/4)` along its centroid's arc.
#[test]
fn a_partial_revolves_plane_and_cylinder_rims_move_pappuss_volume() {
    for (what, m, v, sign) in [("top", FLARED, TOP, -1.0), ("root", BOSS, ROOT, 1.0)] {
        for sweep in SWEEPS {
            let what = format!("the {what} through {sweep}");
            let part = revolved::<f64>(m, Revolution::Partial(sweep));
            let out = carved(&what, Verb::Fillet, &part.body, &[part.rim_seed(0, v)], 0.1);
            let ((v0, w0), (v1, w1)) = (volume(&part.body), volume(&out.body));
            let (a, d) = section(0.1);
            let truth = sign * a * sweep.abs() * (1.0 + sign * d);
            assert!(
                (v1 - v0 - truth).abs() <= w0 + w1 + 1e-12,
                "{what}: moved {}, Pappus {truth}",
                v1 - v0
            );
        }
    }
}

/// **A half-disc plate's arc**, whose cut face is a wall of an
/// extrusion: any plane face that holds the axis cuts the band off.
#[test]
fn a_half_discs_arc_blends_cut_off_in_its_diameters_wall() {
    let body = outline::<f64>(&[(1.0, 0.0, 1.0), (-1.0, 0.0, 0.0)], 0.0, 0.5);
    let arc = edges_at(&body, 0.5, |x, y| x.abs() < 0.1 && y > -0.1);
    let arc: Vec<EdgeKey> = arc
        .into_iter()
        .filter(|&e| {
            body.get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(|g| g.certified())
                .is_some_and(|c| c.carrier().as_circle().is_some())
        })
        .collect();
    assert_eq!(arc.len(), 1, "the half-disc's arc");
    let (a, d) = section(0.1);
    for (verb, area, inset) in [
        (Verb::Fillet, a, d),
        (Verb::Chamfer, 0.5 * 0.1 * 0.1, 0.1 / 3.0),
    ] {
        let what = format!("the half-disc, {verb:?}");
        let out = carved(&what, verb, &body, &arc, 0.1);
        let ((v0, w0), (v1, w1)) = (volume(&body), volume(&out.body));
        let truth = -area * PI * (1.0 - inset);
        assert!(
            (v1 - v0 - truth).abs() <= w0 + w1 + 1e-12,
            "{what}: moved {}, Pappus {truth}",
            v1 - v0
        );
    }
}

/// **An end face that does not hold the rim's axis refuses, naming
/// itself**: a disc's arc closed by two walls that meet below its
/// centre, each cutting the torus in a spiric.
#[test]
fn an_arc_ending_at_a_wall_off_its_axis_refuses_the_oblique_end_face() {
    let body = outline::<f64>(
        &[(1.0, 0.0, 1.0), (-1.0, 0.0, 0.0), (0.0, -1.0, 0.0)],
        0.0,
        0.5,
    );
    let arc = edges_at(&body, 0.5, |x, y| x.abs() < 0.1 && y > -0.1);
    assert_eq!(arc.len(), 1, "the D's arc");
    let (from, to) = body.edge_vertices(arc[0]).unwrap();
    for verb in [Verb::Fillet, Verb::Chamfer] {
        let got = blend(verb, &body, &arc, 0.1);
        assert!(
            matches!(&got, Err(BlendError::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace { vertex, .. }))
                if [from, to].contains(vertex)),
            "{verb:?}: got {got:?}"
        );
    }
}

/// `block` less `tool`.
fn less(block: Body<f64>, tool: Body<f64>) -> Body<f64> {
    use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
    boolean_op_with(
        BooleanOp::Subtract,
        &sweep::test_support::finished("the block", block, tol()),
        &sweep::test_support::finished("the tool", tool, tol()),
        SweepStrategy::Realized,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the cut builds: {e:?}"))
    .body()
    .expect("the cut is a body")
    .body
    .clone()
    .into_body()
}

/// An axis-aligned box.
fn cuboid(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    sweep::test_support::brick(x, y, z, tol())
}

/// **A pie-shaped pocket**, a third of a drum sunk in a block, whose
/// floor's arc is concave between two concave corners: the band runs
/// into the walls that cut it off. The mouth's arc alone refuses as a
/// box pocket's mouth edge does, its foot on the block's top past the
/// corner and on no rim.
#[test]
fn a_pie_pockets_floor_arc_blends_into_its_walls() {
    let sweep = 2.0;
    let pie: Meridian<'static> = &[
        (0.0, 0.5, 0.0),
        (1.0, 0.5, 0.0),
        (1.0, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ];
    let body = less(
        cuboid((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0)),
        revolved::<f64>(pie, Revolution::Partial(sweep)).body,
    );
    let arc_at = |y: f64| {
        let arcs: Vec<EdgeKey> = topo::query::all_edges(&body)
            .into_iter()
            .filter(|&e| {
                body.get_curve_geom(body.get_edge(e).unwrap().curve)
                    .and_then(|g| g.certified())
                    .and_then(|c| c.carrier().as_circle().map(|c| c.frame().origin().y))
                    .is_some_and(|at| (at - y).abs() < 1e-9)
            })
            .collect();
        assert_eq!(arcs.len(), 1, "one arc at y = {y}");
        arcs[0]
    };
    let (a, d) = section(0.1);
    for (verb, area, inset) in [
        (Verb::Fillet, a, d),
        (Verb::Chamfer, 0.5 * 0.1 * 0.1, 0.1 / 3.0),
    ] {
        let what = format!("the pocket's floor, {verb:?}");
        let out = carved(&what, verb, &body, &[arc_at(0.5)], 0.1);
        let ((v0, w0), (v1, w1)) = (volume(&body), volume(&out.body));
        let truth = area * sweep * (1.0 - inset);
        assert!(
            (v1 - v0 - truth).abs() <= w0 + w1 + 1e-12,
            "{what}: moved {}, Pappus {truth}",
            v1 - v0
        );
        let mouth = blend(verb, &body, &[arc_at(1.0)], 0.1);
        assert!(
            matches!(
                mouth,
                Err(BlendError::UnbuiltEnd(UnbuiltEnd::FootInsideAFace { .. }))
            ),
            "{verb:?}: got {mouth:?}"
        );
    }
}

/// **A feature in the cut face is metered against the section the band
/// takes of it**: a pocket sunk where the band runs out refuses, and one
/// behind the ball's centre stands clear.
#[test]
fn a_pocket_in_the_cut_face_refuses_only_where_the_band_runs_out() {
    // The sketch plane's cut face: the material lies on `z < 0`.
    let pocketed = |x: f64, y: f64| {
        let part = revolved::<f64>(FLARED, Revolution::Partial(1.0)).body;
        less(part, cuboid((x, x + 0.01), (y, y + 0.01), (-0.03, 0.1)))
    };
    let top = |body: &Body<f64>| {
        let rim: Vec<EdgeKey> = topo::query::all_edges(body)
            .into_iter()
            .filter(|&e| {
                body.get_curve_geom(body.get_edge(e).unwrap().curve)
                    .and_then(|g| g.certified())
                    .and_then(|c| c.carrier().as_circle())
                    .is_some_and(|c| (c.frame().origin().y - 1.2).abs() < 1e-9 && c.radius() > 0.9)
            })
            .collect();
        assert_eq!(rim.len(), 1, "the top's outer rim");
        rim
    };
    let struck = pocketed(0.975, 1.175);
    for verb in [Verb::Fillet, Verb::Chamfer] {
        let got = blend(verb, &struck, &top(&struck), 0.1);
        assert!(
            matches!(
                &got,
                Err(BlendError::FaceClearance { .. }
                    | BlendError::FaceClearanceUncertified { .. }
                    | BlendError::RingClearance { .. })
            ),
            "{verb:?}: a pocket in the band refuses, got {got:?}"
        );
    }
    let clear = pocketed(0.8, 1.0);
    for verb in [Verb::Fillet, Verb::Chamfer] {
        carved(
            "a pocket clear of the band",
            verb,
            &clear,
            &top(&clear),
            0.1,
        );
    }
}

/// **An octant of a ball**: each of its three arcs ends at two flat
/// faces that hold that arc's own axis, so each rolls alone to a quarter
/// of what the hemisphere's whole rim loses.
#[test]
fn each_arc_of_an_octant_rolls_alone() {
    let quarter = (PI / 8.0).tan();
    let ball: Meridian = Box::leak(Box::new([
        (0.0, 0.0, 0.0),
        (1.0, 0.0, quarter),
        (0.0, 1.0, 0.0),
    ]));
    let half = revolved::<f64>(ball, Revolution::Full);
    let rim = half.one_edge_rim(0, 1);
    let whole = blend(Verb::Fillet, &half.body, &[rim], 0.1).expect("the hemisphere's rim rolls");
    let lost = (volume(&half.body).0 - volume(&whole.body).0) / 4.0;
    let octant = revolved::<f64>(ball, Revolution::Partial(PI / 2.0)).body;
    let round: Vec<EdgeKey> = topo::query::all_edges(&octant)
        .into_iter()
        .filter(|&e| {
            topo::query::edge_adjacent_matches(
                &octant,
                e,
                topo::query::SurfaceKindSet::just(geom::SurfaceKind::Plane),
                topo::query::SurfaceKindSet::just(geom::SurfaceKind::Sphere),
            )
        })
        .collect();
    assert_eq!(round.len(), 3, "an octant's three arcs");
    for arc in round {
        let out = carved("an octant's arc", Verb::Fillet, &octant, &[arc], 0.1);
        let ((v0, w0), (v1, w1)) = (volume(&octant), volume(&out.body));
        assert!(
            (v0 - v1 - lost).abs() <= w0 + w1 + 1e-9,
            "an octant's arc: lost {}, a quarter of the hemisphere's {lost}",
            v0 - v1
        );
    }
}

/// **A run that ends on its arc**: a line, then the quarter arc tangent
/// to it, which stops at the wall through its centre. The arc's band
/// takes one end at the junction's section and the other at the wall.
#[test]
fn a_run_ending_on_an_arc_is_cut_off_through_the_arcs_axis() {
    let bulge = (PI / 8.0).tan();
    let body = outline::<f64>(
        &[
            (0.0, 0.0, 0.0),
            (1.0, 0.0, bulge),
            (1.0 + R, R, 0.0),
            (0.0, R, 0.0),
        ],
        0.0,
        0.5,
    );
    let run = edges_at(&body, 0.5, |x, y| y < R - 1e-9 && x > 1e-9);
    assert_eq!(run.len(), 2, "the line and the arc");
    let (a, d) = section(0.1);
    let along = |inset: f64| 1.0 + PI / 2.0 * (R - inset);
    let truth = a * along(d);
    run_row(
        "a run ending on an arc",
        &body,
        &run,
        0.1,
        (2, 1),
        (-1.0, truth),
        Tightest::Builds,
    );
    let truth = 0.5 * 0.1 * 0.1 * along(0.1 / 3.0);
    chamfer_row(
        "a run ending on an arc",
        &body,
        (&run, &run),
        0.1,
        (2, 1),
        -truth,
    );
}

/// **An end face off the axis is decided once, by how far it moves the
/// section**: a quarter disc's arc ends at a wall turned about the arc's
/// end. A turn that moves the section by less than the tolerance builds a
/// body that finishes, however far the arc's axis stands from the wall;
/// one in band escalates naming the reading, and one past the band
/// refuses. The rows cross the band's zero edge, where the wall misses
/// the axis by many tolerances and the section stands within one.
#[test]
fn a_wall_a_hair_off_the_axis_decides_by_what_it_moves() {
    use sweep::blend::BlendDecision;
    let eps = tol().eps();
    let rows = [
        (0.1, "builds"),
        (0.5, "builds"),
        (0.95, "builds"),
        (1.05, "escalates"),
        (4.0, "escalates"),
        (100.0, "refuses"),
    ];
    let mut wrong = Vec::new();
    for (verb, r) in [Verb::Fillet, Verb::Chamfer]
        .into_iter()
        .flat_map(|v| [0.1, 0.01].map(|r| (v, r)))
    {
        // How far the section reaches from the arc's end.
        let reach = match verb {
            Verb::Fillet => r * (SQRT_2 + 1.0),
            Verb::Chamfer => r * SQRT_2,
        };
        for (moved, verdict) in rows.into_iter().flat_map(|(m, v)| [(m, v), (-m, v)]) {
            let h = moved * eps / reach;
            let body = outline::<f64>(
                &[
                    (1.0, 0.0, (PI / 8.0).tan()),
                    (0.0, 1.0, 0.0),
                    (0.0, -h, 0.0),
                ],
                0.0,
                0.5,
            );
            let arc = edges_at(&body, 0.5, |x, y| x > 0.1 && y > 0.1);
            assert_eq!(arc.len(), 1, "the quarter disc's arc");
            let got = blend(verb, &body, &arc, r);
            let read = match &got {
                Ok(_) => "builds",
                Err(BlendError::Escalated {
                    decision: BlendDecision::CapTransverse,
                    ..
                }) => "escalates",
                Err(BlendError::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace { .. })) => "refuses",
                Err(_) => "another refusal",
            };
            if read != verdict {
                wrong.push(format!("{verb:?} {r}, {moved} eps: {got:?}\n"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.concat());
}

/// **A straight edge's end face is decided at the ball's radius where the
/// edge is shorter than that**: on a slip of plate a tenth as long as the
/// ball is wide, a lean that moves the section's circle by less than the
/// tolerance builds, one in band escalates naming the reading, and one
/// past the band ends in the ellipse. The chamfer's chord builds at any.
#[test]
fn a_short_edges_leaning_end_decides_at_the_balls_radius() {
    use sweep::blend::BlendDecision;
    let (eps, long, r) = (tol().eps(), 0.01, 0.1);
    let mut wrong = Vec::new();
    for (moved, in_band) in [
        (0.5, false),
        (0.95, false),
        (1.05, true),
        (9.0, true),
        (12.0, false),
    ] {
        for verb in [Verb::Fillet, Verb::Chamfer] {
            let body = outline::<f64>(
                &[
                    (0.0, 0.0, 0.0),
                    (long, 0.0, 0.0),
                    (long + moved * eps / r, 1.0, 0.0),
                    (0.0, 1.0, 0.0),
                ],
                0.0,
                0.5,
            );
            let edge = edges_at(&body, 0.5, |_, y| y < 0.1);
            assert_eq!(edge.len(), 1, "the short edge");
            let got = blend(verb, &body, &edge, r);
            let held = match (&got, verb) {
                (
                    Err(BlendError::Escalated {
                        decision: BlendDecision::CapTransverse,
                        ..
                    }),
                    Verb::Fillet,
                ) => in_band,
                (Ok(_), Verb::Fillet) => !in_band,
                (got, Verb::Chamfer) => got.is_ok(),
                _ => false,
            };
            if !held {
                wrong.push(format!("{verb:?}, {moved} eps: {got:?}\n"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.concat());
}

/// What a blend of size `r` along the convex arc of radius 1 through
/// `angle` removes (Pappus).
fn removes(verb: Verb, r: f64, angle: f64) -> f64 {
    let (area, inset) = match verb {
        Verb::Fillet => section(r),
        Verb::Chamfer => (0.5 * r * r, r / 3.0),
    };
    area * angle * (1.0 - inset)
}

/// Blend the one arc `arc` of radius 1 of `body` as [`carved`] does, and
/// hold what it removes to Pappus's.
fn carved_by_pappus(what: &str, verbs: &[Verb], body: &Body<f64>, arc: &[EdgeKey], angle: f64) {
    assert_eq!(arc.len(), 1, "{what}: the arc");
    for &verb in verbs {
        let what = format!("{what}, {verb:?}");
        let out = carved(&what, verb, body, arc, 0.1);
        let ((v0, w0), (v1, w1)) = (volume(body), volume(&out.body));
        assert!(w0 + w1 < 1e-6, "{what}: the enclosure is a claim");
        assert!(
            (v0 - v1 - removes(verb, 0.1, angle)).abs() <= w0 + w1 + 1e-11,
            "{what}: removed {}",
            v0 - v1
        );
    }
}

/// The annular sector `r0 ≤ r ≤ r1` between two angles, from `z0` up `h`;
/// at `r0 = 0`, the pie.
fn sector((r0, r1): (f64, f64), (a, b): (f64, f64), z0: f64, h: f64) -> Body<f64> {
    let q = ((b - a) / 4.0).tan();
    let at = |r: f64, t: f64, q: f64| (r * t.cos(), r * t.sin(), q);
    let outer = [at(r1, a, q), at(r1, b, 0.0)];
    let inner: &[(f64, f64, f64)] = if r0 > 0.0 {
        &[at(r0, b, -q), at(r0, a, 0.0)]
    } else {
        &[(0.0, 0.0, 0.0)]
    };
    outline(&[&outer, inner].concat(), z0, h)
}

/// The arcs of radius `r` about the z axis at height `z`.
fn arcs(body: &Body<f64>, z: f64, r: f64) -> Vec<EdgeKey> {
    topo::query::all_edges(body)
        .into_iter()
        .filter(|&e| {
            body.get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(|g| g.certified())
                .and_then(|c| c.carrier().as_circle())
                .is_some_and(|c| {
                    let o = c.frame().origin();
                    o.x.hypot(o.y) < 1e-6 && (o.z - z).abs() < 1e-9 && (c.radius() - r).abs() < 1e-6
                })
        })
        .collect()
}

/// **Every piece of a long arc is metered**: an arc of 4.5 radians is
/// read in two wedges, and a void in the band under either refuses. The
/// void touches no support, so only the reach sees it.
#[test]
fn a_void_under_either_half_of_a_long_arc_refuses() {
    let pie = sector((0.0, 1.0), (0.0, 4.5), 0.0, 0.5);
    let side = (0.98, 0.99);
    let high = (0.48, 0.49);
    let low = (-0.005, 0.005);
    for (what, x, y) in [
        ("in the first piece", low, side),
        ("in the second piece", (-side.1, -side.0), low),
    ] {
        let body = less(pie.clone(), cuboid(x, y, high));
        let arc = arcs(&body, 0.5, 1.0);
        assert_eq!(arc.len(), 1, "{what}: the arc");
        for verb in [Verb::Fillet, Verb::Chamfer] {
            let got = blend(verb, &body, &arc, 0.1).map(|_| ());
            assert!(
                matches!(
                    got,
                    Err(BlendError::FaceClearance { .. } | BlendError::WhollyInside { .. })
                ),
                "{what}, {verb:?}: got {got:?}"
            );
        }
    }
}

/// **An arc on a hole's rim**: a tongue of plate standing in a hole, its
/// round tip between two walls through the tip's axis. The edges at the
/// arc's ends lie on a ring of the plate's top, not its outer cycle.
#[test]
fn a_tongues_round_tip_in_a_hole_blends() {
    use topo::boolean::BooleanOp;
    let block = cuboid((-2.0, 2.0), (-2.0, 2.0), (0.0, 0.5));
    let hole = sector((0.5, 1.5), (0.0, 3.0), -0.5, 1.5);
    let tongue = sector((0.4, 1.0), (0.5, 2.5), 0.0, 0.5);
    let body = keyed::realized(BooleanOp::Union, &less(block, hole), &tongue, tol())
        .body
        .clone();
    carved_by_pappus(
        "the tongue's tip",
        &[Verb::Fillet, Verb::Chamfer],
        &body,
        &arcs(&body, 0.5, 1.0),
        2.0,
    );
}

/// **A sound body is never called unsound**: every edge of a pie-shaped
/// plate, and the three edges at one end of its arc, take a fillet
/// (`band_round_patch` holds what it leaves), and are requests that a
/// chamfer does not build
/// (`work/band/chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip.md`),
/// where the refusal is of the request.
#[test]
fn a_pies_every_edge_fillets_and_its_chamfer_refuses_the_request() {
    let body = sector((0.0, 1.0), (0.0, FRAC_PI_2), 0.0, 0.5);
    let (at, _) = body.edge_vertices(arcs(&body, 0.5, 1.0)[0]).unwrap();
    let every = topo::query::all_edges(&body);
    let fan: Vec<EdgeKey> = every
        .iter()
        .copied()
        .filter(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            s == at || t == at
        })
        .collect();
    assert_eq!(fan.len(), 3, "the arc's end is a corner of three edges");
    for (what, edges) in [("every edge", every), ("one corner", fan)] {
        blend(Verb::Fillet, &body, &edges, 0.05).unwrap_or_else(|e| panic!("{what}: {e}"));
        let got = blend(Verb::Chamfer, &body, &edges, 0.05).map(|_| ());
        assert!(
            matches!(got, Err(BlendError::ChamferArmUnsupported { .. })),
            "{what}: got {got:?}"
        );
    }
}

/// **A corner typed to a few decimals ends its fillet**: rounded
/// coordinates put the wall some nanometres off the arc's axis, which the
/// section does not feel. Where the tolerance is finer than the typing,
/// the refusal is the end face's, and not a kernel defect at the finish.
#[test]
#[allow(clippy::approx_constant, clippy::unreadable_literal)] // the typed decimals are the case.
fn a_corner_typed_to_a_few_decimals_is_decided_at_its_end_face() {
    use sweep::blend::BlendDecision;
    let eighth = (PI / 16.0).tan();
    for (what, scale, (x, y), bulge) in [
        (
            "a 20 mm pie to a micron of its radius",
            0.01,
            (0.707107, 0.707107),
            eighth,
        ),
        ("an eighth of a disc", 1.0, (0.70710678, 0.70710678), eighth),
        ("a quarter disc's bulge", 1.0, (0.0, 1.0), 0.41421356),
        (
            "a sixth of a disc",
            1.0,
            (0.5, 0.8660254),
            (PI / 12.0).tan(),
        ),
    ] {
        let body = outline::<f64>(
            &[
                (0.0, 0.0, 0.0),
                (scale, 0.0, bulge),
                (x * scale, y * scale, 0.0),
            ],
            0.0,
            0.5 * scale,
        );
        let arc = edges_at(&body, 0.5 * scale, |x, y| x.hypot(y) > 0.6 * scale);
        assert_eq!(arc.len(), 1, "{what}: the arc");
        for verb in [Verb::Fillet, Verb::Chamfer] {
            let got = blend(verb, &body, &arc, 0.1 * scale).map(|_| ());
            let held = match &got {
                Ok(()) => true,
                Err(BlendError::Escalated { decision, .. }) => {
                    tol().eps() < 1e-9 && *decision == BlendDecision::CapTransverse
                }
                Err(BlendError::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace { .. })) => {
                    tol().eps() < 1e-9
                }
                Err(_) => false,
            };
            assert!(held, "{what}, {verb:?}: got {got:?}");
        }
    }
}

/// **A hole in a curved support stays on it**: a half-round boss with a
/// slot through its wall. A slot clear of the strip blends to Pappus's
/// volume, and one reaching `0.02` into it refuses at a clearance meter.
#[test]
fn a_half_round_boss_with_a_slot_in_its_wall_blends() {
    for (z, clear) in [(0.78, true), (0.82, false)] {
        let body = less(
            half_round(),
            cuboid((-0.1, 0.1), (0.5, 1.5), (z - 0.1, z + 0.1)),
        );
        let arc = arcs(&body, 1.0, 1.0);
        if clear {
            carved_by_pappus(
                "the slotted boss",
                &[Verb::Fillet, Verb::Chamfer],
                &body,
                &arc,
                PI,
            );
            continue;
        }
        for verb in [Verb::Fillet, Verb::Chamfer] {
            let got = blend(verb, &body, &arc, 0.1).map(|_| ());
            assert!(
                matches!(
                    got,
                    Err(BlendError::FaceClearance { .. }
                        | BlendError::FaceClearanceUncertified { .. }
                        | BlendError::RingClearance { .. })
                ),
                "{verb:?}: got {got:?}"
            );
        }
    }
}

/// **A drilled boss**: the hole's ring on the wall is a curve and no line
/// or circle.
#[test]
fn a_half_round_boss_with_a_drilled_wall_blends() {
    use geom_core::{Point3, RigidMotion};
    use profile::{SketchPlane, test_support::bulge_loop};
    let plane = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(0.0, 0.5, 0.0)));
    let circle = bulge_loop(vec![
        (Point2::new(0.4, 0.0), 1.0),
        (Point2::new(0.6, 0.0), 1.0),
    ]);
    let drill = sweep::test_support::extruded(plane, vec![circle], 1.0, tol());
    let body = less(half_round(), drill);
    carved_by_pappus(
        "the drilled boss",
        &[Verb::Fillet],
        &body,
        &arcs(&body, 1.0, 1.0),
        PI,
    );
}

/// **A slot in a ball's wall**, above the ball's rim with a plane.
#[test]
fn a_slotted_domes_equator_fillets() {
    let part = revolved::<f64>(DOME, Revolution::Partial(-2.0));
    let slotted = less(part.body, cuboid((-0.1, 0.1), (0.4, 0.5), (0.5, 2.0)));
    let rims = |body: &Body<f64>| -> Vec<EdgeKey> {
        topo::query::all_edges(body)
            .into_iter()
            .filter(|&e| {
                body.get_curve_geom(body.get_edge(e).unwrap().curve)
                    .and_then(|g| g.certified())
                    .and_then(|c| c.carrier().as_circle())
                    .is_some_and(|c| c.radius() > 0.95 && c.axis().y.abs() > 0.9)
            })
            .collect()
    };
    let plain = revolved::<f64>(DOME, Revolution::Partial(-2.0)).body;
    let taken = |body: &Body<f64>| {
        let rim = rims(body);
        assert_eq!(rim.len(), 1, "the equator");
        let out = carved("the slotted dome", Verb::Fillet, body, &rim, 0.1);
        let ((v0, w0), (v1, w1)) = (volume(body), volume(&out.body));
        (v0 - v1, w0 + w1)
    };
    let ((a, pa), (b, pb)) = (taken(&slotted), taken(&plain));
    assert!((a - b).abs() <= pa + pb + 1e-11, "slotted {a}, plain {b}");
}

/// Half a disc of radius 1, `z ∈ [0, 1]`.
fn half_round() -> Body<f64> {
    outline(&[(1.0, 0.0, 1.0), (-1.0, 0.0, 0.0)], 0.0, 1.0)
}
