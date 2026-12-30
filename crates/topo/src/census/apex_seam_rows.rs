//! **A cone's apex is read on the half its face lies on, whatever slope its
//! seam's spline leaves it by** (`rest::apex`): `crates/topo/src/link/README.md`,
//! "A cone's apex".
//!
//! Two solids of one shell each, whose one touch is a cone's apex on the
//! block's own bottom face. The cone is wide, 80° at the half-angle, so a seam
//! that leaves the apex 14° off its ruling points at the other half of the
//! double cone. It is back on its ruling within some ε, and stays within ε of
//! it, which is all that its certificate says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::euler::MevSite;
use crate::offset_nappe::Nappe;
use crate::test_support_fixtures::{brick, cone_cap, cone_cap_mirrored, seamless_cone_band_on};
use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Point2, Tol, Vec3};
use std::sync::Arc;

type P = Point3<f64>;

/// The cone's half-angle, and its height.
pub(crate) const WIDE: f64 = 1.4;
pub(crate) const HIGH: f64 = 0.1;
/// The least ε a spline that ends at the apex certifies at, along the axes:
/// 1e-9.
pub(crate) const LEAST: f64 = 0.9e-9;
/// Where the apex stands.
const TIP: P = P::new(0.0, 0.0, 0.0);

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn at(body: &Body<f64>, v: VertexKey) -> P {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

fn moved(body: &Body<f64>, by: &Affine3<f64>) -> Body<f64> {
    crate::transform_rigid(body, &geom_core::test_support::rigid(by, tol())).unwrap()
}

/// The face at height `z` that looks up (`up` 1) or down (−1), of those not
/// in `but`.
fn level(body: &Body<f64>, z: f64, up: f64, but: &[FaceKey]) -> FaceKey {
    let holds = |f: FaceKey| {
        let normal = crate::face_normal::face_outward_normal(body, f)?;
        let geom::Surface::Plane { frame } = body.face(f)?.surface().ok()? else {
            return None;
        };
        (normal.vec().z * up > 0.99 && (frame.origin().z - z).abs() < 1e-9).then_some(())
    };
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| !but.contains(&f) && holds(f).is_some())
        .unwrap()
}

/// `part` made one with `body` through its face at `z` that looks against
/// `body`'s there, which looks `up`.
fn glue(body: &mut Body<f64>, part: &Body<f64>, z: f64, up: f64) {
    let own: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let on = level(body, z, up, &[]);
    super::self_touch_curved::graft_in(body, part);
    let foot = level(body, z, -up, &own);
    let carried = body.kfmrh_carried_redescriptions(on, foot).unwrap();
    body.kfmrh_describing(on, foot, &carried, tol()).unwrap();
}

/// The cone, apex at the origin and base at `z = HIGH`, with one seam from
/// its rim to the apex, which leaves the apex `off` from its ruling.
///
/// Its face lies on the `half` of the double cone that its surface states:
/// the axis runs up the cone, or down out of its apex.
pub(crate) fn cone(off: f64, half: Nappe) -> Body<f64> {
    cone_to(HIGH, off, half)
}

/// [`cone`] with its base at `z = high`.
pub(crate) fn cone_to(high: f64, off: f64, half: Nappe) -> Body<f64> {
    let cap = match half {
        Nappe::Opening => cone_cap,
        Nappe::Mirror => cone_cap_mirrored,
    };
    let (mut body, wall) = cap(WIDE, high, tol());
    let outer = body.get_face(wall).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        panic!("the wall has a rim")
    };
    let rim = at(&body, body.get_half_edge(first).unwrap().start);
    let surface = body.get_face(wall).unwrap().surface;
    let long = (rim - P::origin()).norm();
    let ruling = (rim - P::origin()) * (1.0 / long);
    let spec = |description, carrier| EdgeCurveSpec {
        description,
        carrier: StatedCurve::new(carrier),
        param_start: 0.0,
        param_end: long,
    };
    let straight = Curve3::line(rim, geom_core::UnitVec3::along(-ruling));
    let site = MevSite::Fan {
        he1: first,
        he2: first,
    };
    let seam = body
        .mev(
            site,
            P::origin(),
            spec(EdgeDescriptionSpec::wrap(surface), straight),
            tol(),
        )
        .unwrap()
        .edge;
    if off != 0.0 {
        // Two cubics joined with one tangent, the last over a stretch so short
        // that the spline strays 0.4 ε from the ruling at most.
        let down = (ruling * ruling.z - Vec3::unit_z()).normalize();
        let leaves = ruling * off.cos() + down * off.sin();
        let last = 0.4 * tol().eps() / (4.0 / 27.0 * off.tan());
        let on = |s: f64| P::origin() + ruling * s;
        let first = long - last;
        let poles = vec![
            rim,
            on(long - first / 3.0),
            on(long - first * 2.0 / 3.0),
            on(last * 2.0 / 3.0),
            P::origin() + leaves * (last / 3.0),
            P::origin(),
        ];
        let knots = [0.0, 0.0, 0.0, 0.0, first, first, long, long, long, long];
        let knots = KnotVector::clamped(knots.to_vec(), 3).unwrap();
        let curve = NurbsCurve3::new(knots, poles, vec![1.0; 6]).unwrap();
        // The ruling's own image, stated as a net: none is derived at an apex.
        crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
        let half = body.get_edge(seam).unwrap().he_plus;
        let image = body.pcurve(half).unwrap().pcurve().clone();
        let ends: Vec<Point2<f64>> = vec![image.eval(0.0), image.eval(long)];
        let knots = KnotVector::clamped(vec![0.0, 0.0, long, long], 1).unwrap();
        let image = NurbsCurve2::new(knots, ends, vec![1.0; 2]).unwrap();
        let description = EdgeDescriptionSpec::Chart {
            surface,
            image: Some(Box::new(geom_brep::Pcurve::General(Arc::new(image)))),
            wrap: true,
            declared: None,
        };
        let spec = spec(description, Curve3::Nurbs(Arc::new(curve)));
        body.set_edge_curve(seam, spec, tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    body.join_edges(band(), tol()).unwrap();
    body
}

/// What tier 3′ says of `body` turned by `pose`, the apex on the bottom on
/// record. It runs tier 3's own checks first, and any finding of theirs comes
/// alone.
fn read(mut body: Body<f64>, pose: &Affine3<f64>) -> Result<(), Vec<ValidationError>> {
    let bottom = level(&body, 0.0, -1.0, &[]);
    let tip = body
        .vertices()
        .map(|(v, _)| v)
        .find(|&v| (at(&body, v) - TIP).norm() < 1e-9)
        .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    let body = moved(&body, pose);
    assert_eq!((body.solids().count(), body.shells().count()), (1, 1));
    let pair = (crate::Cell::Vertex(tip), crate::Cell::Face(bottom));
    let records = crate::test_support::records(&body, [pair]);
    crate::validate_pseudomanifold(&body, &records, tol()).map(|_| ())
}

/// The poses, and how far off its ruling the seam leaves in each: not at
/// all; 6°, on its own half; just either side of `90° − 80.2°`, where its
/// slope changes halves; and 14°, toward the other half.
///
/// A spline that ends at an apex certifies along the axes down to an `ε` of
/// 1e-9, and turned off them only at a coarser one: its image's envelope
/// there is a root of its rounding. A finer one has the straight seam alone,
/// and `link::apex_rows` reads the same corner at every `ε`.
fn cases() -> Vec<(f64, Affine3<f64>)> {
    let turns = core::f64::consts::FRAC_PI_2 - WIDE;
    let deg = f64::to_radians;
    let off = [deg(6.0), turns - 1e-3, turns + 1e-3, deg(14.0)];
    let about = Vec3::new(0.3, 0.7, 0.4).normalize();
    let turned = Affine3::rotation_about_axis(P::origin(), about, 0.9);
    let mut cases = vec![(0.0, Affine3::identity()), (0.0, turned)];
    for (pose, least) in [(Affine3::identity(), LEAST), (turned, 0.9e-6)] {
        if tol().eps() >= least {
            cases.extend(off.map(|off| (off, pose)));
        }
    }
    cases
}

fn block(high: f64) -> Body<f64> {
    brick::<f64>((-3.0, 1.5), (-1.5, 1.5), (0.0, high), tol())
}

/// The one case that the fast rows read: 14° off, along the axes, or the
/// straight seam where no other certifies.
fn worst() -> (f64, Affine3<f64>) {
    let certifies = tol().eps() >= LEAST;
    let off = if certifies { 14_f64.to_radians() } else { 0.0 };
    (off, Affine3::identity())
}

/// The pit, whose apex stands on its block's bottom, passes.
fn the_pit_passes((off, pose): (f64, Affine3<f64>), half: Nappe) {
    let mut body = block(HIGH);
    glue(&mut body, &cone(off, half).reverted(), HIGH, 1.0);
    let read = read(body, &pose);
    assert!(read.is_ok(), "{half:?}, the seam {off} off: {read:?}");
}

/// **A conical pit whose apex stands on its block's bottom passes**: the two
/// touch there and nowhere else.
#[test]
fn a_pit_that_touches_its_blocks_bottom_with_its_apex_passes() {
    the_pit_passes(worst(), Nappe::Opening);
}

/// The same with the cone's axis run the other way.
#[test]
fn a_pit_on_its_cones_mirror_half_passes() {
    the_pit_passes(worst(), Nappe::Mirror);
}

/// The same wherever its seam leaves, and turned.
#[test]
fn a_pits_apex_passes_whichever_way_its_seam_leaves() {
    for half in [Nappe::Opening, Nappe::Mirror] {
        cases()
            .into_iter()
            .for_each(|case| the_pit_passes(case, half));
    }
}

/// A block whose chamber hangs out through its bottom by a neck, wide below,
/// with a spire back up from there to the bottom, its seam `off` its ruling,
/// if it has one.
fn hanging(spire: Option<(f64, Nappe)>) -> Body<f64> {
    let (neck, _) = seamless_cone_band_on((-3.1, 0.1), -HIGH, 1.0, tol());
    let aside = Affine3::translation(Vec3::unit_x() * -2.0);
    let mut chamber = brick::<f64>((-2.8, 1.2), (-1.2, 1.2), (-1.0, -HIGH), tol());
    glue(&mut chamber, &moved(&neck, &aside), -HIGH, 1.0);
    if let Some((off, half)) = spire {
        let over = Affine3::rotation_about_axis(P::origin(), Vec3::unit_x(), core::f64::consts::PI);
        glue(&mut chamber, &moved(&cone(off, half), &over), -HIGH, 1.0);
    }
    let mut body = block(1.0);
    glue(&mut body, &chamber.reverted(), 1.0, 1.0);
    body
}

/// The chamber with its spire is named as crossing itself.
fn the_spire_crosses((off, pose): (f64, Affine3<f64>), half: Nappe) {
    let got = read(hanging(Some((off, half))), &pose).expect_err("it passes");
    let crossed = |e: &ValidationError| matches!(e, ValidationError::BoundaryCrossesItself { .. });
    assert!(
        got.iter().all(crossed),
        "{half:?}, the seam {off} off: {got:?}"
    );
}

/// **A chamber that hangs out through its block's bottom, with a spire back up
/// to it, does not pass**: the spire's void lies against the bottom from
/// outside the block. No edge pierces the bottom, since the wall that leaves
/// through it has no seam, so of tier 3′ the apex alone tells.
#[test]
fn a_spire_that_comes_back_to_its_blocks_bottom_does_not_pass() {
    the_spire_crosses(worst(), Nappe::Opening);
}

/// The same with the cone's axis run the other way.
#[test]
fn a_spire_on_its_cones_mirror_half_does_not_pass() {
    the_spire_crosses(worst(), Nappe::Mirror);
}

/// The same wherever its seam leaves, and turned.
#[test]
fn a_spires_apex_crosses_whichever_way_its_seam_leaves() {
    for half in [Nappe::Opening, Nappe::Mirror] {
        cases()
            .into_iter()
            .for_each(|case| the_spire_crosses(case, half));
    }
}

/// **The gate's question refuses the chamber without its spire**, whose neck
/// leaves through its block's bottom. The neck's wall has no seam, so no edge
/// pierces a face, and tier 3′ passes the body: within one solid that crossing
/// is the at-rest gate's to find ([`crate::clearance::embedded`];
/// `work/embedgate/the-at-rest-gate-certifies-embedding.md`).
#[test]
fn a_chamber_that_leaves_through_its_blocks_bottom_is_not_embedded() {
    let mut body = hanging(None);
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    crate::validate_geometric(&body, tol()).unwrap();
    let faces = body.faces().map(|(f, _)| f).collect();
    let of = crate::rest_facts::Geometric::fixture(&body);
    let budgets = crate::clearance::Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let report = crate::clearance::embedded(&of, faces, band(), budgets);
    let crate::clearance::Embedding::Crosses(crossing) = report.verdict else {
        panic!("the neck crosses the bottom: {:?}", report.verdict)
    };
    let crate::clearance::Crossing::Coincidence { faces, .. } = crossing else {
        panic!("a point of both: {crossing:?}")
    };
    let bottom = level(&body, 0.0, -1.0, &[]);
    let round = |f| crate::query::face_surface_kind(&body, f) == Some(geom::SurfaceKind::Cone);
    let neck = body.faces().map(|(f, _)| f).find(|&f| round(f)).unwrap();
    assert!(
        faces == (bottom, neck) || faces == (neck, bottom),
        "{faces:?}"
    );
}

/// **The half is read off both a face's extreme corners** ([`crate::sector_face::half_at_apex`]): a
/// cap's two corners, each stood at a height of its own above the apex. A
/// corner at the apex says nothing, one on each side refuses, and one in band
/// of the apex refuses unless the other settles it.
#[test]
fn a_faces_half_is_read_off_both_its_extreme_corners() {
    use crate::ApexUnread;
    use crate::test_support_fixtures::{Stored, restate_geometry};
    let (cap, wall) = cone_cap(0.5, 1.0, tol());
    let near = 5.0 * tol().eps();
    let (up, down) = (Ok(Nappe::Opening), Ok(Nappe::Mirror));
    let (unread, in_band) = (Err("both halves"), Err("in band"));
    for (heights, want) in [
        ([0.5, 0.7], up),
        ([0.0, 0.7], up),
        ([-0.5, -0.7], down),
        ([0.0, -0.7], down),
        ([-0.5, 0.7], unread),
        ([0.0, 0.0], unread),
        ([near, 0.7], in_band),
        ([-near, 0.7], in_band),
        ([-near, -0.7], in_band),
        ([near, 0.0], in_band),
    ] {
        for heights in [heights, [heights[1], heights[0]]] {
            let mut body = cap.clone();
            let met = core::cell::Cell::new(0);
            restate_geometry(&mut body, |stored, x| {
                if stored != Stored::Point {
                    return x;
                }
                let n = met.replace(met.get() + 1);
                if n % 3 == 2 { heights[n / 3] } else { x }
            });
            assert_eq!(met.get(), 6, "two corners");
            let got = crate::sector_face::half_at_apex(&body, wall, band());
            let got = got.map_err(|why| match why {
                ApexUnread::HalfInBand { .. } => "in band",
                ApexUnread::BothHalves => "both halves",
                other => panic!("{heights:?}: {other:?}"),
            });
            assert_eq!(got, want, "{heights:?}");
        }
    }
}
