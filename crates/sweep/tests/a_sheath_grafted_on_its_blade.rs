//! **A sheath grafted on its blade at their shared section**: the
//! witness that a rim tangent at two points builds, cut at them. Two lens lofts
//! stand on one base section, in one plane, running away from it in
//! opposite directions, so each one's base rim arcs ARE the other's, and
//! each arc rises into a NURBS wall of its own body.
//!
//! The boolean reads each rim arc against the other body's spline walls
//! by their boundary first (C5's curve × face clause): along the wall it
//! shares, a run of one circle the curve-pair reading decides; against
//! the lens's other wall, the other body's own rim edge, which meets that
//! wall at the two tips only. Neither asks the surface anything, so the
//! union gets past the contact, in either operand order. A NURBS tip
//! seam rising from the shared plane is read against the other body's
//! base cap there by the curve × face table's ring-composite arm, which
//! finds no crossing inside it: its start on the cap is its end vertex's
//! meeting. Each NURBS seam of one body is read against the other's
//! NURBS walls by the table's spline-face arm, its end at a tip accounted
//! for as the end vertex's meeting. At the result, the shared rim, a
//! seam between the two bodies' NURBS walls, reads transverse: each
//! wall's normal off the rim's image in its chart, levered over each
//! chart's certified curvature. The rim is the `v = 0` row of both walls,
//! a curve known in advance, so it is described by that shared row (D2's
//! structural selector), certified per wall with no uniqueness tube. Its
//! certificate bounds the walls' crossing over the whole edge, and on
//! one of the lens's two rims the walls are tangent at two points,
//! symmetric about the rim's middle: their crossing reading changes sign
//! across each. So the union first cuts that rim at the two, and each piece
//! certifies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::loft_body;

/// The lens on chord `width`, rising `ridge` above it and dropping
/// `keel` below, run counterclockwise from the `+s` margin.
fn lens([width, ridge, keel]: [f64; 3]) -> Vec<ProfileLoop<f64>> {
    let half = 0.5 * width;
    vec![bulge_loop(vec![
        (Point2::new(half, 0.0), -ridge / half),
        (Point2::new(-half, 0.0), -keel / half),
    ])]
}

/// A lens blade from the origin along `d`, its spine an arc of length
/// `len` turning `curl` rad toward `v`, five stations, the section
/// `section(s)` at the fraction `s` of the way.
fn blade(
    d: Vec3<f64>,
    v: Vec3<f64>,
    (len, curl): (f64, f64),
    section: impl Fn(f64) -> [f64; 3],
    tol: Tol,
) -> topo::AtRestBody<f64> {
    const STATIONS: usize = 5;
    let band = Band::linear(tol).expect("the run's tolerance forms a band");
    let u = v.cross(d);
    let r = len / curl;
    let mut sections = Vec::with_capacity(STATIONS);
    let mut places = Vec::with_capacity(STATIONS);
    for k in 0..STATIONS {
        #[allow(clippy::cast_precision_loss)]
        let s = (k as f64) / ((STATIONS - 1) as f64);
        let (sa, ca) = (curl * s).sin_cos();
        let p = Point3::origin() + d * (r * sa) + v * (r * (1.0 - ca));
        let vk = v * ca - d * sa;
        sections.push(lens(section(s)));
        places.push(SketchPlane::from_frame(
            RigidMotion::gram_schmidt(p, u, vk, geom_core::test_support::StandIn::Reading, band)
                .expect("the station's two directions span a plane"),
        ));
    }
    let lofted = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol)
        .expect("the lens blade lofts")
        .body;
    topo::test_support::finished("a lens blade", lofted, tol)
}

/// How many times `recorded` certified an arc rim's image on a wall. The
/// arc rim's certificate alone asks whether its edge lies in the image's
/// arc, once at each end of the edge. What a search read of a candidate is
/// left out: the record keeps none of it where the candidate is clear and no
/// margin fell in band on the way, so whether it shows turns on ε.
fn arc_rim_certificates(recorded: &geom_core::k_stats::Recorded) -> usize {
    use geom_core::k_stats::MarkItem;
    let mut marks = recorded.marks.iter().peekable();
    let (mut inside, mut ends) = (0_usize, 0);
    for (k, verdict) in recorded.verdicts.iter().enumerate() {
        while let Some(mark) = marks.next_if(|m| m.before <= k) {
            match mark.item {
                MarkItem::Named(..) => inside += 1,
                MarkItem::Closed => inside -= 1,
                _ => {}
            }
        }
        if inside == 0 && verdict.predicate == geom_brep::IsoImageRead::ArcSpan.erased() {
            ends += 1;
        }
    }
    assert!(ends % 2 == 0, "a certificate reads both ends: {ends}");
    ends / 2
}

/// **The union turns where the walls touch on the rim.** Each rim is each
/// wall's `v = 0` row, recovered as the walls' shared row. On one of them
/// (rim 1) the walls are tangent at two points symmetric about `u = ½`, near
/// `u ≈ 0.3024` and `u ≈ 0.6977` (the PR 5959 re-review's reading off the
/// walls' own derivatives), and the crease there turns from convex to concave
/// and back. An edge ends where its crease turns (DESIGN
/// `[topology.conventions]`), so the union cuts that rim in three and builds,
/// in both orders: the four walls and the two far caps. The blade and the
/// sheath share their base cap alone, so the body's volume is the two's sum.
///
/// Red (the rim refused `NotTransverse` at an exact zero) where the union
/// describes the whole rim as one edge.
///
/// The count of [`arc_rim_certificates`] is a measure of cost, over the
/// describing of four edges on two walls each and every later check of the
/// result: it grows where one more reader certifies a rim's image again.
#[test]
fn a_sheath_on_its_blade_turns_where_its_walls_touch_on_the_rim() {
    let tol = Tol::witness();
    let base = [0.170, 0.028, 0.020];
    let (d, v) = (Vec3::unit_x(), Vec3::unit_z());
    let leaf = blade(
        d,
        v,
        (1.2, -0.3),
        |s| [0, 1, 2].map(|i| base[i] + ([0.300, 0.034, 0.016][i] - base[i]) * s),
        tol,
    );
    let sheath = blade(-d, v, (0.34, 0.85), |_| base, tol);
    let measured = |body: &topo::AtRestBody<f64>| {
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the body is measured")
            .enclosure
    };
    let [one, other] = [&leaf, &sheath].map(measured);
    for (what, a, b) in [
        ("blade ∪ sheath", &leaf, &sheath),
        ("sheath ∪ blade", &sheath, &leaf),
    ] {
        let (union, read) = geom_core::k_stats::detached(|| topo::union(a, b, tol));
        let union = union.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert_eq!(
            arc_rim_certificates(read.recorded()),
            46,
            "{what}: an arc rim's image certified, over the whole union"
        );
        let body = &union.body().expect("a body").body;
        assert_eq!(
            (body.faces().count(), body.edges().count()),
            (6, 12),
            "{what}: four walls and two caps; four struts, the caps' four arcs, and the \
             shared rims' two arcs, one of them in three"
        );
        assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
        // The rim lies in the plane both start on, and runs between the
        // lens's two corners: what else lies there is the two turns, each
        // the other's mirror image across the lens's middle.
        let mut turns: Vec<Point3<f64>> = (body.points().map(|(_, p)| p))
            .filter(|p| p.x.abs() < 1e-7)
            .copied()
            .collect();
        turns.sort_by(|p, q| p.y.total_cmp(&q.y));
        assert_eq!(
            turns.len(),
            4,
            "{what}: two corners and two turns: {turns:?}"
        );
        let (left, right) = (turns[1], turns[2]);
        assert!(
            (left.y + right.y).abs() < 1e-6 && (left.z - right.z).abs() < 1e-6 && right.y > 1e-3,
            "{what}: the turns stand mirrored: {turns:?}"
        );
        let whole = measured(body);
        let pads = whole.volume_pad + one.volume_pad + other.volume_pad;
        assert!(
            (whole.volume - one.volume - other.volume).abs() <= pads
                && pads < 1e-6 + 20.0 * tol.eps(),
            "{what}: volume {} ± {} against {} and {}, all ± {pads}",
            whole.volume,
            whole.volume_pad,
            one.volume,
            other.volume
        );
        // The cap read on the way: every spline edge of A, against every
        // plane face of B, through the arm the planar lane reads, crosses
        // nothing inside itself.
        let band = Band::linear(tol).expect("the run's tolerance forms a band");
        let mut read = 0;
        for (_, edge) in a.edges() {
            let Some(curve) = a
                .get_curve_geom(edge.curve)
                .and_then(topo::CurveGeom::certified)
            else {
                continue;
            };
            if !matches!(curve.carrier(), geom::Curve3::Nurbs(_)) {
                continue;
            }
            for (fk, _) in b.faces() {
                let Ok(plane @ geom::Surface::Plane { .. }) = b.face_surface(fk) else {
                    continue;
                };
                let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
                let found = geom_brep::curve_face::cross(&span, plane, band);
                let inside = found.as_ref().map(|found| {
                    found
                        .meetings
                        .iter()
                        .filter(|m| matches!(m.on_span, geom_brep::curve_face::OnSpan::Inside))
                        .count()
                });
                assert!(
                    matches!(inside, Ok(0)),
                    "{what}: a seam of A crosses a cap of B: {found:?}"
                );
                read += 1;
            }
        }
        assert!(read > 0, "{what}: A has a spline edge and B a plane face");
    }
}

/// **The interior-loop guard reads the two bodies' walls with their
/// shared rims handed in.** The section certificate over every face
/// pair of blade × sheath, as if the sweep had found no event: each wall
/// of one body against the wall of the other that shares its rim reads
/// that rim, the `v = 0` row of both, as a row handed in
/// (`boolean::spline_known`). On rim 2 the walls cross at an angle all
/// along it. On rim 1 they are tangent at two points, and about each they
/// run on smoothly into one another, which the cover reads as the walls
/// apart but for the rim (`geom_brep`'s `ssi::apart`). So on both the
/// section there is the row, a `Side` region on a side of both charts, and
/// the pair clears by W1′. The union cuts rim 1 at those two points
/// ([`a_sheath_on_its_blade_turns_where_its_walls_touch_on_the_rim`]). The
/// walls that share no rim meet at the lens's tips, corners of both charts handed in as corners
/// (`boolean::spline_known::corners`, read from the loops' lifts), and
/// clear; so do the plane caps. Red against no corner handed in (the two
/// pairs that meet at the tips refuse `PairTangency::Boundary`), against no row handed in
/// (rim 2 refuses `PairTangency::Boundary`), against the cover's width
/// dropped (likewise), against the walls never read apart (rim 1 refuses
/// `PairTangency::Row`), and against a `Side` region read as a loop (rim 2
/// is placed nowhere: R-undec).
#[test]
fn the_guard_reads_the_walls_with_their_shared_rims_handed_in() {
    let tol = Tol::witness();
    let base = [0.170, 0.028, 0.020];
    let (d, v) = (Vec3::unit_x(), Vec3::unit_z());
    let leaf = blade(
        d,
        v,
        (1.2, -0.3),
        |s| [0, 1, 2].map(|i| base[i] + ([0.300, 0.034, 0.016][i] - base[i]) * s),
        tol,
    );
    let sheath = blade(-d, v, (0.34, 0.85), |_| base, tol);
    let report = topo::test_support::no_event_section_report(&leaf, &sheath, &[], tol)
        .expect("the bodies' boxes build");
    let refused: Vec<&str> = report
        .iter()
        .filter(|(_, _, v)| !v.starts_with("Ok("))
        .map(|(_, _, v)| v.as_str())
        .collect();
    assert!(refused.is_empty(), "every pair clears: {report:?}");
    let spline = |b: &topo::AtRestBody<f64>, f| {
        b.face_surface(f)
            .is_ok_and(|s| s.kind() == geom::SurfaceKind::Nurbs)
    };
    let walls = report
        .iter()
        .filter(|(fa, fb, _)| spline(&leaf, *fa) && spline(&sheath, *fb))
        .count();
    assert_eq!(walls, 4, "every wall pair is read: {report:?}");
}
