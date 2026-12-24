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

use core::f64::consts::{PI, TAU};

use crate::band_open_mixed_chain::{edges_at, outline, section, tol, volume};
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2};
use sweep::Revolution;
use sweep::blend::{BlendError, Blended, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{RevolvedBody, assert_naming_totality, at_rest, keyed};
use topo::{Body, EdgeKey, validate_geometric};

/// The scalars a row runs at.
trait Scalar: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy {}
impl<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy> Scalar for T {}

/// A meridian outline's `(radius, height, bulge)` vertices.
type Meridian = &'static [(f64, f64, f64)];

#[derive(Clone, Copy, Debug)]
enum Verb {
    Fillet,
    Chamfer,
}

fn revolved<T: Scalar>(m: Meridian, rev: Revolution<T>) -> RevolvedBody<T> {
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
fn row<T: Scalar>(
    what: &str,
    verb: Verb,
    m: Meridian,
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
const SWEEPS: [f64; 4] = [1.0, -2.5, 4.0, 6.0];

/// A neck (cylinder) opening into a flare (cone) below it, closed by
/// planes: `NECK` is concave, `LIP` convex between cone and plane, `TOP`
/// convex between cylinder and plane, `BORE` the bore's mouth.
const FLARED: Meridian = &[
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
const BULLET: Meridian = &[
    (0.0, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (1.0, 0.6, 0.0),
    (0.5, 1.2, 0.0),
    (0.0, 1.2, 0.0),
];
const SHOULDER: usize = 2;

/// A boss on a plate: `ROOT` is concave between plane and cylinder.
const BOSS: Meridian = &[
    (0.2, 0.0, 0.0),
    (2.0, 0.0, 0.0),
    (2.0, 0.5, 0.0),
    (1.0, 0.5, 0.0),
    (1.0, 1.0, 0.0),
    (0.2, 1.0, 0.0),
];
const ROOT: usize = 3;

/// Two cones meeting at a waist (concave) and at a belt (convex).
const CONES: Meridian = &[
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
const DOME: Meridian = &[
    (0.2, 0.0, 0.0),
    (1.0, 0.0, 0.35639395869260065),
    (0.2, 0.9797958971132712, 0.0),
];
const EQUATOR: usize = 1;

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
    kinds::<Interval>(&[1.0, 4.0]);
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
