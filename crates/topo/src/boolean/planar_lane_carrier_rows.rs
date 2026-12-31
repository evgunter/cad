//! **A spline or spiric carrier at the sweep's two arms**: the plane
//! arm reads each through the curve × face table, a spline by the
//! ring-composite arm (the curved arm's rows are
//! `curved_lane_spline_rows`) and a spiric by its section reduction. At
//! the curved arm a spiric has no crossing lane and refuses.
//!
//! Two operands, each a planar sheet bounded by one curved edge and the
//! chord back:
//!
//! - in `z = 0`, a quadratic Bézier arc (a NURBS carrier) from
//!   `(0, 0, 0)` through the control point `(mx, 2h, 0)` to `(2, 0, 0)`;
//! - in `x = ½`, the spiric of the torus `R = 2`, `r = 1` about `ẑ` over
//!   `v ∈ [−π/2, π/2]`.
//!
//! The partner is a brick with a side face across the curve, or, for the
//! spiric, a cylinder wall. `A`'s direction of the sweep runs directly, so the
//! rows read what the sweep's arms themselves do with it: where it split
//! the edge, or which arm refused (`EdgeCarrierSite`). Each sheet is built fresh-keyed
//! (`fresh_keyed_body`), so the face a refusal names resolves in one
//! operand only.
//!
//! The oracles are closed forms, never the kernel's evaluator: the
//! Bézier's `x(t) = 2t(1−t)·mx + 2t²`, `y(t) = 4t(1−t)·h`, and the
//! spiric's `P(v) = (½, √(ρ² − ¼), sin v)` with `ρ = 2 + cos v`. Each row
//! first shows from one that the curve crosses the face where an
//! endpoint reading of the edge says something else.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::boolean::{BooleanError, EdgeCarrierSite};
use crate::test_support_fixtures::{bezier_arc_sheet, bezier_lens_sheet, brick, spiric_cap};
use crate::{Body, FaceKey};
use geom_core::{Point3, Tol, Vec3};

/// The spiric cap's closed form at `v`: `(½, √(ρ² − ¼), sin v)`,
/// `ρ = 2 + cos v`.
fn spiric_at(v: f64) -> (f64, f64, f64) {
    let rho = 2.0 + v.cos();
    (0.5, (rho * rho - 0.25).sqrt(), v.sin())
}

/// A brick over `x ∈ [x0, x1]`, `y ∈ [y0, y1]`, `z ∈ [−1, 1]`, and its
/// face whose outward normal is `n`.
fn brick_face(x: (f64, f64), y: (f64, f64), n: Vec3<f64>) -> (Body<f64>, FaceKey) {
    let b: Body<f64> = brick(x, y, (-1.0, 1.0), Tol::witness());
    let g = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| crate::face_normal::face_plane(&b, f).is_some_and(|p| p.normal.dot(n) > 0.5))
        .expect("the brick has the face");
    (b, g)
}

/// `A`'s direction of the sweep alone: the swept sheet and its contacts.
pub(super) fn sweep_a(
    a: &Body<f64>,
    b: &Body<f64>,
) -> Result<(Body<f64>, crate::boolean::ReductionContacts), BooleanError> {
    sweep_under(a, b, &crate::boolean::GluedPairs::default())
}

/// [`sweep_a`] with the pairs read as `declared`.
pub(super) fn sweep_under(
    a: &Body<f64>,
    b: &Body<f64>,
    declared: &crate::boolean::GluedPairs<f64>,
) -> Result<(Body<f64>, crate::boolean::ReductionContacts), BooleanError> {
    let (x, contacts, _) = sweep_a_under(a, b, declared)?;
    Ok((x, contacts))
}

/// [`sweep_under`], and the rows its contacts cite.
fn sweep_a_under(
    a: &Body<f64>,
    b: &Body<f64>,
    declared: &crate::boolean::GluedPairs<f64>,
) -> Result<
    (
        Body<f64>,
        crate::boolean::ReductionContacts,
        Vec<super::PendingRow>,
    ),
    BooleanError,
> {
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = super::ContactAcc::default();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(a)),
        &mut y,
        crate::boolean::Operand::A,
        declared,
        &mut acc,
        band,
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        Tol::witness(),
    )?;
    let (contacts, pending) = acc.finish()?;
    Ok((x, contacts, pending))
}

/// The arc's closed form at `t`.
fn bezier(mx: f64, h: f64, t: f64) -> (f64, f64) {
    (
        2.0 * t * (1.0 - t) * mx + 2.0 * t * t,
        4.0 * t * (1.0 - t) * h,
    )
}

/// The refusal a row with no lane expects: the curved edge, at a face of
/// `b`. The face named is the first one whose box the edge's box meets,
/// and a carrier with no lane cannot be cleared of any face.
fn assert_refused(
    got: Result<(Body<f64>, crate::boolean::ReductionContacts), BooleanError>,
    edge: crate::EdgeKey,
    [a, b]: [&Body<f64>; 2],
    at: EdgeCarrierSite,
) {
    match got.map(|(_, contacts)| contacts) {
        Err(BooleanError::EdgeCarrierUnsupported {
            operand: crate::boolean::Operand::A,
            edge: e,
            face,
            face_of: crate::boolean::Operand::B,
            site,
        }) => {
            assert_eq!(site, at, "the refusal names the arm that read the edge");
            assert_eq!(e, edge, "the refusal names the curved edge");
            // A's keys are fresh-keyed (`fresh_keyed_body`), so a face
            // read in the wrong body resolves in neither.
            assert!(
                b.get_face(face).is_some() && a.get_face(face).is_none(),
                "the refusal names a face of B, not of A: {face:?}"
            );
        }
        other => panic!("the curve has no crossing lane and must refuse at the sweep: {other:?}"),
    }
}

/// The points at which the sweep put a vertex of `A` on `face` of `B`.
pub(super) fn on_face(
    got: Result<(Body<f64>, crate::boolean::ReductionContacts), BooleanError>,
    face: FaceKey,
) -> Vec<Point3<f64>> {
    let (x, contacts) = got.unwrap_or_else(|e| panic!("the sweep reads the arc: {e:?}"));
    contacts
        .on(crate::boolean::Operand::A)
        .filter(|c| c.record.face == face)
        .map(|c| {
            x.vertex_points()
                .find_map(|(v, p)| (v == c.record.vertex).then_some(p))
                .expect("a contact's vertex is in the swept sheet")
        })
        .collect()
}

/// Whether `got` holds a point within `1e-9` of each of `want`, and no
/// other.
fn lands_at(got: &[Point3<f64>], want: &[(f64, f64)]) -> bool {
    got.len() == want.len()
        && want.iter().all(|&(x, y)| {
            got.iter()
                .any(|p| (p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9 && p.z.abs() < 1e-9)
        })
}

/// **An arc that dips through a plane face and back is split at both
/// crossings.** Its ends both lie at `y = 0`, below the brick's face
/// `y = ½`, and the arc (`mx = 1`, `h = 1`) crosses that face twice, at
/// `t = (1 ± √½)/2`, inside the face. Read as a line, same-side ends are
/// no crossing; read through the ring composite, the sweep puts a vertex
/// of the arc on the face at each.
#[test]
fn an_arc_dipping_through_a_plane_face_is_split_at_both_crossings() {
    let (mx, h) = (1.0, 1.0);
    let (b, face) = brick_face((0.2, 1.8), (0.5, 3.5), Vec3::new(0.0, -1.0, 0.0));
    let mut want = Vec::new();
    for t in [(1.0 - 0.5f64.sqrt()) / 2.0, (1.0 + 0.5f64.sqrt()) / 2.0] {
        let (x, y) = bezier(mx, h, t);
        assert!(
            (y - 0.5).abs() < 1e-12,
            "the oracle root t = {t} is on y = ½: {y}"
        );
        assert!(
            0.2 < x && x < 1.8,
            "the oracle root t = {t} lands inside the face: x = {x}"
        );
        want.push((x, y));
    }
    let (a, _) = bezier_arc_sheet(mx, h, Tol::witness());
    let got = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&got, &want), "on the face at {want:?}: {got:?}");
}

/// **An arc crossing a plane face once is split where it crosses, not
/// where its ends interpolate.** Its ends straddle the brick's face
/// `x = 1.5`; the arc (`mx = 0.4`, `h = 1`) crosses it at `t = 5/6`, the
/// root of `1.2t² + 0.8t − 1.5`. The endpoint interpolation puts the
/// crossing at `t = 3/4`, which the closed form places `0.225` off the
/// face's plane. The sheet's chord back crosses the face too, at
/// `(1.5, 0)`.
#[test]
fn an_arc_crossing_a_plane_face_once_is_split_where_it_crosses() {
    let (mx, h) = (0.4, 1.0);
    let (b, face) = brick_face((1.5, 4.5), (-1.0, 3.0), Vec3::new(-1.0, 0.0, 0.0));
    let (x, y) = bezier(mx, h, 5.0 / 6.0);
    assert!(
        (x - 1.5).abs() < 1e-12,
        "the oracle root is on x = 1.5: {x}"
    );
    assert!(
        -1.0 < y && y < 3.0,
        "the oracle root lands inside the face: y = {y}"
    );
    let (x_interp, _) = bezier(mx, h, 0.75);
    assert!(
        (x_interp - 1.5).abs() > 0.2,
        "the endpoint interpolation lands off the plane: x = {x_interp}"
    );
    let (a, _) = bezier_arc_sheet(mx, h, Tol::witness());
    let got = on_face(sweep_a(&a, &b), face);
    let want = [(x, y), (1.5, 0.0)];
    assert!(lands_at(&got, &want), "on the face at {want:?}: {got:?}");
}

/// **An arc crossing a face on the face's trim edge is split there: two
/// aligned bodies.** The arc and brick of
/// [`an_arc_crossing_a_plane_face_once_is_split_where_it_crosses`], the
/// brick's side now starting where the arc crosses (`y` from the
/// crossing's own), so the arc crosses the face `x = 1.5` on that face's
/// bottom edge. The crossing is the ring composite's, a searched root,
/// admitted only inside the bracket its walk closed on about the
/// residual's sign change, and its reach along the arc is that bracket's
/// length, inside the band's zero, so the boundary reading at it is every
/// candidate's: the sweep splits the arc and the brick's edge together
/// at the crossing, one vertex pair.
#[test]
fn an_arc_crossing_a_face_on_its_trim_edge_is_split_there() {
    let (mx, h) = (0.4, 1.0);
    let (x, y) = bezier(mx, h, 5.0 / 6.0);
    assert!((x - 1.5).abs() < 1e-12, "the arc crosses x = 1.5: {x}");
    let (b, _) = brick_face((1.5, 4.5), (y, 3.0), Vec3::new(-1.0, 0.0, 0.0));
    let (a, _) = bezier_arc_sheet(mx, h, Tol::witness());
    let (swept, contacts) =
        sweep_a(&a, &b).unwrap_or_else(|e| panic!("the sweep reads the arc: {e:?}"));
    let split: Vec<Point3<f64>> = contacts
        .vv()
        .map(|c| {
            swept
                .vertex_points()
                .find_map(|(v, p)| (v == c.record.a).then_some(p))
                .expect("a contact's vertex is in the swept sheet")
        })
        .collect();
    assert!(
        lands_at(&split, &[(x, y)]) && contacts.len() == 1,
        "the arc and the brick's edge are split together at ({x}, {y}): {contacts:?}"
    );
}

/// **A spiric that dips through a plane face and back is split at both
/// crossings.** Its ends (`v = ±π/2`) lie at `y = √3.75 ≈ 1.94`, below the
/// brick's face `y = 2.5`, and its middle (`v = 0`) at `y = √8.75 ≈ 2.96`,
/// above it; the closed form crosses `y = 2.5` where `ρ = √6.5`, at
/// `z = ±√(1 − (√6.5 − 2)²) ≈ ±0.84`, inside the face.
#[test]
fn a_spiric_dipping_through_a_plane_face_is_split_at_both_crossings() {
    let (_, y_end, _) = spiric_at(core::f64::consts::FRAC_PI_2);
    let (_, y_mid, _) = spiric_at(0.0);
    assert!(
        y_end < 2.5 && y_mid > 2.5,
        "the oracle dips through y = 2.5: ends {y_end}, middle {y_mid}"
    );
    let z = (1.0 - (6.5f64.sqrt() - 2.0).powi(2)).sqrt();
    assert!(
        z < 1.0,
        "the oracle's crossings land inside the face: z = ±{z}"
    );
    let (b, face) = brick_face((0.0, 1.0), (2.5, 4.0), Vec3::new(0.0, -1.0, 0.0));
    let (a, _) = spiric_cap(
        2.0,
        1.0,
        0.5,
        (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    );
    let mut got = on_face(sweep_a(&a, &b), face);
    got.sort_by(|p, q| p.z.total_cmp(&q.z));
    let off: Vec<f64> = (got.iter().zip([-z, z]))
        .map(|(p, z)| (*p - Point3::new(0.5, 2.5, z)).norm())
        .collect();
    assert!(
        got.len() == 2 && off.iter().all(|off| *off < 1e-9),
        "at (0.5, 2.5, ±{z}): {got:?}"
    );
}

/// **A spiric whose plane is the face's meets no crossing there**: it lies in
/// the brick's face `x = ½`, and its ends are the face's to hold. The chord
/// back lies there too and holds the same two ends, so the sweep's trace says
/// that the arc's own reading found them.
#[test]
fn a_spiric_lying_in_a_plane_face_is_held_by_its_ends() {
    let (b, face) = brick_face((0.5, 1.5), (1.0, 4.0), Vec3::new(-1.0, 0.0, 0.0));
    let (a, arc) = spiric_cap(2.0, 1.0, 0.5, (-0.5, 0.5), Tol::witness());
    let (mut x, mut y) = (a.clone(), b);
    let mut acc = super::ContactAcc::default();
    let mut trace = crate::sweep_trace::SweepPairs::default();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(&a)),
        &mut y,
        crate::boolean::Operand::A,
        &crate::boolean::GluedPairs::default(),
        &mut acc,
        geom_core::Band::linear(Tol::witness()).unwrap(),
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        Some(&mut trace),
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        Tol::witness(),
    )
    .expect("the sweep reads the arc");
    assert!(trace.accepted().contains(&(arc, face)), "{trace:?}");
    let got = on_face(Ok((x, acc.finish().unwrap().0)), face);
    let want = [-0.5, 0.5].map(spiric_at);
    assert!(
        got.len() == 2
            && want.iter().all(|&(x, y, z)| got
                .iter()
                .any(|p| (*p - Point3::new(x, y, z)).norm() < 1e-9)),
        "its two ends {want:?}: {got:?}"
    );
}

/// The cap of the torus `R = 2`, `r = 1` cut by `x = ½`, over `span`.
fn cap(span: (f64, f64)) -> Body<f64> {
    spiric_cap(2.0, 1.0, 0.5, span, Tol::witness()).0
}

/// A quarter turn either way of the oval's outermost point.
const HALF: (f64, f64) = (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2);

/// The band's zero, and its escalation over it.
fn widths() -> (f64, f64) {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    (band.zero(), band.k())
}

/// The points the sweep of `a` put on `face`, by `z`; `None` where the
/// spiric's reading refused, in the band or as one it cannot settle.
fn read_on(a: &Body<f64>, (b, face): &(Body<f64>, FaceKey)) -> Option<Vec<Point3<f64>>> {
    match sweep_a(a, b) {
        Err(BooleanError::Escalated(..) | BooleanError::SplineCrossingUnsettled { .. }) => None,
        got => {
            let mut at = on_face(got, *face);
            at.sort_by(|p, q| p.z.total_cmp(&q.z));
            Some(at)
        }
    }
}

/// Whether `got` is the spiric's own points at `want`, by `z`.
fn at_angles(got: &[Point3<f64>], want: &[f64]) -> bool {
    got.len() == want.len()
        && got.iter().zip(want).all(|(p, &v)| {
            let (x, y, z) = spiric_at(v);
            (*p - Point3::new(x, y, z)).norm() < 1e-9
        })
}

/// **A face that the spiric only grazes refuses, and one past the band of it
/// holds nothing.** The oval's outermost point stands `off` zero bands past
/// the face, or short of it.
#[test]
fn a_spiric_grazing_a_plane_face_refuses() {
    let (zero, k) = widths();
    let top = spiric_at(0.0).1;
    let at = |off: f64| {
        let face = brick_face(
            (0.0, 1.0),
            (top - off * zero, 4.0),
            Vec3::new(0.0, -1.0, 0.0),
        );
        read_on(&cap(HALF), &face)
    };
    for off in [0.0, 0.5, -0.5, 2.0, -2.0, 0.9 * k, -0.9 * k] {
        let got = at(off);
        assert!(got.is_none(), "{off} zeros past the face: {got:?}");
    }
    let short = at(-3.0 * k);
    assert!(
        short.as_ref().is_some_and(Vec::is_empty),
        "short of the face"
    );
    let past = at(1e4 * k);
    assert!(
        past.as_ref().is_none_or(|at| at.len() == 2),
        "well past it: {past:?}"
    );
}

/// `body` turned about the cap's own normal line through the middle of the
/// chord, by `angle` about `axis`.
fn turned(body: &Body<f64>, axis: Vec3<f64>, angle: f64) -> Body<f64> {
    use geom_core::RigidMotion;
    let to = Vec3::new(0.5, spiric_at(HALF.1).1, 0.0);
    let shift = |by| RigidMotion::translation(by).unwrap();
    let turn = RigidMotion::rotation(geom_core::UnitVec3::along(axis), angle).unwrap();
    let by = shift(to)
        .compose(turn)
        .unwrap()
        .compose(shift(-to))
        .unwrap();
    crate::transform::transform_rigid(body, &by).unwrap()
}

/// **A spiric in the plane of a face is read by its ends; in band of it, it
/// refuses; past the band, nothing of it is on the face.** The face stands
/// `off` zero bands off the oval's own plane, or is turned until the oval's
/// farthest point stands that far off it, about each direction of the plane.
/// The arc is never split: it lies in the face, or it does not.
#[test]
fn a_spiric_in_a_faces_plane_is_read_by_its_ends_and_in_band_of_it_refuses() {
    let (zero, k) = widths();
    let (a, tol) = (cap(HALF), Tol::witness());
    let edges = a.edges().count();
    // The brick's face `x = ½ + off`, the brick beyond it.
    let block = |off: f64| {
        let x0 = 0.5 + off * zero;
        let body: Body<f64> = brick((x0, x0 + 1.0), (1.0, 4.0), (-2.0, 2.0), tol);
        let face = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| crate::face_normal::face_plane(&body, f).is_some_and(|p| p.normal.x < -0.5));
        let face = face.expect("the brick has the face");
        (body, face)
    };
    // How far the arc reaches from the line that the face is turned about.
    let reach = |across: Vec3<f64>| {
        let from = Point3::new(0.5, spiric_at(HALF.1).1, 0.0);
        (0..=400)
            .map(|i| {
                let (x, y, z) = spiric_at(HALF.0 + (HALF.1 - HALF.0) * f64::from(i) / 400.0);
                (Point3::new(x, y, z) - from).dot(across).abs()
            })
            .fold(0.0, f64::max)
    };
    let mut posed = vec![("its own plane".to_string(), 0.0, block(0.0))];
    for off in [0.5, -0.5, 2.0, -2.0, 0.9 * k, -0.9 * k, 3.0 * k] {
        posed.push((format!("{off} zeros off"), off, block(off)));
        for (axis, across) in [
            (Vec3::unit_y(), Vec3::unit_z()),
            (Vec3::unit_z(), Vec3::unit_y()),
        ] {
            let (body, face) = block(0.0);
            let body = turned(&body, axis, off * zero / reach(across));
            // No pose turned past the band is clear of the face: it crosses it.
            if off.abs() < k {
                posed.push((
                    format!("turned {off} zeros about {axis:?}"),
                    off,
                    (body, face),
                ));
            }
        }
    }
    for (what, off, posed) in &posed {
        let swept = sweep_a(&a, &posed.0);
        if let Ok((x, _)) = &swept {
            assert_eq!(x.edges().count(), edges, "{what}: nothing is split");
        }
        let got = read_on(&a, posed);
        let ends = |at: &Vec<Point3<f64>>| at_angles(at, &[HALF.0, HALF.1]);
        if *off == 0.0 {
            assert!(got.as_ref().is_some_and(ends), "{what}: {got:?}");
        } else if off.abs() < 1.0 {
            assert!(got.as_ref().is_none_or(ends), "{what}: {got:?}");
        } else if off.abs() < k {
            assert!(got.is_none(), "{what}: {got:?}");
        } else {
            assert!(got.as_ref().is_some_and(Vec::is_empty), "{what}");
        }
    }
}

/// **A spiric clear of a face's plane has nothing on the face**, whose box
/// its own box meets: the plane leans past the oval.
#[test]
fn a_spiric_clear_of_a_leaned_plane_face_is_no_event() {
    let tol = Tol::witness();
    let n = Vec3::new(0.0, 1.0, 1.0) * 0.5f64.sqrt();
    // The brick's face `z = 0`, turned to face down the oval's side.
    let body: Body<f64> = brick((-1.0, 2.0), (-3.0, 3.0), (0.0, 1.0), tol);
    let turn = geom_core::RigidMotion::rotation(
        geom_core::UnitVec3::exact_x(),
        -core::f64::consts::FRAC_PI_4,
    )
    .unwrap();
    for gap in [0.05, 0.4] {
        let far = (0..=400)
            .map(|i| {
                let (x, y, z) = spiric_at(HALF.0 + (HALF.1 - HALF.0) * f64::from(i) / 400.0);
                Vec3::new(x, y, z).dot(n)
            })
            .fold(f64::NEG_INFINITY, f64::max);
        let by = geom_core::RigidMotion::translation(n * (far + gap)).unwrap();
        let body = crate::transform::transform_rigid(&body, &by.compose(turn).unwrap()).unwrap();
        let face = body.faces().map(|(f, _)| f).find(|&f| {
            crate::face_normal::face_plane(&body, f).is_some_and(|p| p.normal.dot(n) < -0.5)
        });
        let got = read_on(&cap(HALF), &(body, face.expect("the brick has the face")));
        assert!(
            got.as_ref().is_some_and(Vec::is_empty),
            "{gap} clear of the oval"
        );
    }
}

/// **A spiric that ends on a plane face and meets it again farther on is read
/// at both, or refuses.** The arc starts on the face at `v = −h` and the
/// closed form comes back to it at `v = h`: far, both are read, and near, where
/// the arc rises over the face between them by less than the band, no
/// reading takes the second for the end's. The start alone is on the face where
/// the arc leaves it for good.
#[test]
fn a_spiric_ending_on_a_plane_face_and_meeting_it_again_is_read_at_both() {
    let (zero, k) = widths();
    let escalate = zero * k;
    let face = |h: f64| brick_face((0.0, 1.0), (spiric_at(h).1, 4.0), Vec3::new(0.0, -1.0, 0.0));
    let mut read = 0;
    // `h` by the chord between the two, about `2h` on a tube of radius 1.
    let near = [5.0, 20.0, 100.0].map(|bands| 0.5 * bands * zero);
    for h in near.into_iter().chain([1e-4, 1e-3, 1e-2, 0.1, 0.5, 1.0]) {
        let got = read_on(&cap((-h, 1.5)), &face(h));
        // The rise of the arc between them, in its closed form.
        let rise = spiric_at(0.0).1 - spiric_at(h).1;
        match got {
            None => assert!(rise < 1e3 * escalate, "{h}: {rise} over the face refuses"),
            Some(at) => {
                assert!(
                    rise > escalate,
                    "{h}: a rise of {rise} is in the band: {at:?}"
                );
                assert!(at_angles(&at, &[-h, h]), "{h}: {at:?}");
                read += 1;
            }
        }
    }
    assert!(read >= 3, "{read} read");
    let away = read_on(&cap((0.5, 1.5)), &face(0.5));
    assert!(
        away.as_ref().is_some_and(|at| at_angles(at, &[0.5])),
        "{away:?}"
    );
}

/// **A spiric crossing a cylinder wall refuses with the same variant**,
/// the curved arm's spiric half. The spiric's distance from the axis,
/// `|(x, y)| = ρ`, runs `2 → 3 → 2`, so it crosses the wall `ρ = 2.5`
/// twice, at `v = ±π/3`: `(½, √6, ±√3/2)`, inside the half-wall
/// `y > 0`, `|z| ≤ 2`.
#[test]
fn a_spiric_crossing_a_cylinder_wall_refuses() {
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    let (x, y, z) = spiric_at(core::f64::consts::FRAC_PI_3);
    assert!(
        ((x * x + y * y).sqrt() - 2.5).abs() < 1e-12 && y > 0.0 && z.abs() < 2.0,
        "the oracle crosses the wall inside the sheet: ({x}, {y}, {z})"
    );
    let mut b = Body::<f64>::new();
    cyl_wall_sheet(
        &mut b,
        CylFrame::canonical(2.5),
        (0.0, core::f64::consts::PI),
        (-2.0, 2.0),
        Tol::witness(),
    );
    let (a, e) = spiric_cap(
        2.0,
        1.0,
        0.5,
        (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    );
    assert_refused(
        sweep_a(&a, &b),
        e,
        [&a, &b],
        EdgeCarrierSite::CurvedCrossing,
    );
}

/// **An arc touching a plane face's carrier outside the face is no
/// event there.** The arc (`mx = 1`, `h = 1`) peaks at `(1, 1)`, where it
/// touches the plane `y = 1` from below. The brick's face on that plane
/// spans `x ∈ [1.5, 3]`, which the arc's box reaches but the touch does
/// not: the composite finds the touch, whose arc is certified off the
/// face.
#[test]
fn an_arc_touching_a_plane_outside_the_face_is_no_event() {
    let (mx, h) = (1.0, 1.0);
    assert_eq!(bezier(mx, h, 0.5), (1.0, 1.0), "the oracle peaks at (1, 1)");
    let (b, face) = brick_face((1.5, 3.0), (1.0, 4.0), Vec3::new(0.0, -1.0, 0.0));
    let (a, _) = bezier_arc_sheet(mx, h, Tol::witness());
    let got = on_face(sweep_a(&a, &b), face);
    assert!(got.is_empty(), "nothing on the face: {got:?}");
}

/// **The same touch inside the face is split there**, at the peak and
/// nowhere else, as a circle's is. The face spans `x ∈ [0.5, 3]`, which
/// holds it.
#[test]
fn an_arc_touching_a_plane_inside_the_face_is_split_at_the_touch() {
    let (mx, h) = (1.0, 1.0);
    let (b, face) = brick_face((0.5, 3.0), (1.0, 4.0), Vec3::new(0.0, -1.0, 0.0));
    let (a, _) = bezier_arc_sheet(mx, h, Tol::witness());
    let got = on_face(sweep_a(&a, &b), face);
    assert!(lands_at(&got, &[(1.0, 1.0)]), "at the peak: {got:?}");
}

/// **A touch inside the span of a one-sidedly covered spline that ends on
/// the plane is an incidence beside the end's**: both are read, and
/// neither stands for the other. The quadratic B-spline (knots
/// `0, 0, 0, 1, 2, 2, 2`) starts on the brick's face `y = ½`, runs below
/// it, comes back to touch it inside its second knot span and ends `0.9`
/// below. Its depths below the plane are `0.3·h`, `h`'s Bézier
/// coefficients `(0, c₁, 0.02)` on the first span and `(0.02, −√0.06, 3)`
/// on the second, whose discriminant is zero (`b₁² = b₀·b₂`): a double
/// root at `s = (b₀ − b₁)/(b₀ − 2b₁ + b₂)`. The cover says the span
/// stands on the face's outer side and one end is on the plane: a crossing
/// inside would contradict it, and the touch does not. Red where the span
/// is read by its end alone.
#[test]
fn a_covered_spline_touching_the_face_past_its_end_is_read_at_both() {
    use super::curved_lane_spline_rows::{cover_all, spline_sheet_on, sweep_declared};
    use crate::boolean::CoverSide;
    let (b0, b2) = (0.02f64, 3.0f64);
    let b1 = -(b0 * b2).sqrt();
    let c1 = 2.0 * b0 - b1;
    let h = |s: f64| b0 * (1.0 - s).powi(2) + 2.0 * b1 * s * (1.0 - s) + b2 * s * s;
    let at = (b0 - b1) / (b0 - 2.0 * b1 + b2);
    assert!(
        0.0 < at && at < 1.0 && h(at).abs() < 1e-15 && h(at - 0.05) > 1e-3 && h(at + 0.05) > 1e-3,
        "the oracle touches the plane inside its second span: h({at}) = {}",
        h(at)
    );
    let depth = [0.0, c1, b1, b2].map(|c| 0.3 * c);
    let xs = [0.4, 0.7, 1.1, 1.5];
    let control: Vec<Point3<f64>> = xs
        .iter()
        .zip(depth)
        .map(|(&x, d)| Point3::new(x, 0.5 - d, 0.0))
        .collect();
    let (a, _, edge) = spline_sheet_on(
        &[0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        &control,
        &[1.0; 4],
        Vec3::unit_z(),
    );
    let (b, face) = brick_face((0.2, 1.8), (0.5, 3.5), Vec3::new(0.0, -1.0, 0.0));
    let declared = cover_all(&a, &b, CoverSide::Off(geom_core::Sign::Positive));
    // The second span's quadratic in `x`: `(0.7 + 1.1)/2` to `1.5`.
    let touch = 0.9 * (1.0 - at).powi(2) + 2.0 * 1.1 * at * (1.0 - at) + 1.5 * at * at;
    let got = on_face(sweep_declared(&a, &b, &declared), face);
    assert!(
        lands_at(&got, &[(0.4, 0.5), (touch, 0.5)]),
        "the end and the touch at x = {touch} of {edge:?}: {got:?}"
    );
}

/// **A spline edge lying in a face's plane is no crossing of it**: a lens
/// of two Bézier arcs against a brick whose top face is the lens's own
/// plane. The arcs' ends are the only points the sweep reads on that face,
/// and neither arc is split, as a line or a conic lying in the plane is
/// not. No other edge ends there and both arcs run alike, so each point
/// is read at one end of a spline or not at all.
#[test]
fn a_spline_edge_in_a_faces_plane_is_read_by_its_ends() {
    let tol = Tol::witness();
    let a = bezier_lens_sheet(1.0, 0.5, tol);
    let b: Body<f64> = brick((-1.0, 3.0), (-1.0, 3.0), (-1.0, 0.0), tol);
    let top = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|p| p.normal.dot(Vec3::unit_z()) > 0.5)
        })
        .expect("the brick has a top");
    let edges = a.edges().count();
    let got = sweep_a(&a, &b);
    assert!(
        got.as_ref().is_ok_and(|(x, _)| x.edges().count() == edges),
        "no arc is split: {:?}",
        got.as_ref().map(|(x, _)| x.edges().count())
    );
    let mut at: Vec<f64> = on_face(got, top).iter().map(|p| p.x).collect();
    at.sort_by(f64::total_cmp);
    assert_eq!(at, [0.0, 2.0], "its two ends, on the top");
}

/// **An edge of a face glued to a plane lies in it by the record**: the
/// sheet of the Bézier arc, its chord a line, against a brick whose top
/// stands five zero bands under it, in band. Declared one carrier with the
/// top, the sheet's two edges are read on it by their ends alone and neither
/// is split; undeclared, the sweep measures them and refuses. Each end's row
/// quotes the five bands it stands off, which decide nothing. Red where that
/// reading refuses the end, or where its row says it is on the top exactly.
#[test]
fn the_edges_of_a_sheet_glued_to_a_plane_in_band_of_it_are_read_by_their_ends() {
    use crate::boolean::{Glue, GluedPair, GluedPairs};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (a, _) = bezier_arc_sheet(1.0, 0.5, tol);
    let under = -5.0 * band.zero();
    let b: Body<f64> = brick((-1.0, 3.0), (-1.0, 3.0), (-1.0, under), tol);
    let top = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|p| p.normal.dot(Vec3::unit_z()) > 0.5)
        })
        .expect("the brick has a top");
    let sheet = a.faces().next().expect("the sheet has a face").0;
    let decls = Glue {
        pairs: vec![GluedPair::new(sheet, top, crate::contact::GlueClass::Rest)],
        ..Glue::none()
    };
    let declared = GluedPairs::of_one_carrier(&decls, [(sheet, top)].into_iter().collect());
    let edges = a.edges().count();
    let got = sweep_a_under(&a, &b, &declared);
    assert!(
        got.as_ref().is_ok_and(|(x, ..)| x.edges().count() == edges),
        "no edge is split: {:?}",
        got.as_ref().map(|(x, ..)| x.edges().count())
    );
    let (x, contacts, pending) = got.unwrap();
    assert_eq!(pending.len(), 2, "a row for each end: {pending:?}");
    for row in &pending {
        let off = match row.margin.map(|m| m.diagnostic_f64_for_error_text()) {
            Some(geom_core::ErrorTextReading::Value(off)) => off,
            other => panic!("the end's own offset: {other:?}"),
        };
        assert!((off.abs() + under).abs() < 1e-3 * band.zero(), "{off}");
    }
    let got = Ok((x, contacts));
    let mut at: Vec<f64> = on_face(got, top).iter().map(|p| p.x).collect();
    at.sort_by(f64::total_cmp);
    assert_eq!(at, [0.0, 2.0], "the ends, on the top");
    let undeclared = sweep_a(&a, &b);
    assert!(
        matches!(undeclared, Err(BooleanError::Escalated { .. })),
        "{:?}",
        undeclared.map(|(x, _)| x.edges().count())
    );
}
