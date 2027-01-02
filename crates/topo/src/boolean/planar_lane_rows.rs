//! **The planar lane on `cross`** (GERM U4c): a line's and a conic's
//! crossings of a plane face are `cross`'s answer read through the face's
//! trim, as the curved lane's are (`reduce::span_verdict`).
//!
//! `A`'s direction of the sweep runs directly
//! (`planar_lane_carrier_rows::sweep_a`), so each row reads where the
//! sweep put a vertex of `A` on the face (`on_face`), or which refusal
//! it raised. The oracles are computed from the stored data in their own
//! arithmetic (a double-double [`Dd`]), never by the kernel's pose.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::planar_lane_carrier_rows::{on_face, sweep_a};
use crate::Body;
use crate::test_support_fixtures::prism_z;
use geom_core::exact::Dd;
use geom_core::{Point3, Sign, Tol, Vec3};

/// `a · b` over three components.
fn dot(a: [Dd; 3], b: [Dd; 3]) -> Dd {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A point's or a vector's components, as double-doubles.
fn dd3(x: f64, y: f64, z: f64) -> [Dd; 3] {
    [Dd::of(x), Dd::of(y), Dd::of(z)]
}

/// The run's band: the sweep's own (`sweep_a`).
fn band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// **A far line crossing a plane at a small tilt is split where the plane
/// crosses its carrier**, not where its vertex points' offsets
/// interpolate (U4c: the line formula goes).
///
/// A brick's face lies in the vertical plane through `C = (X, ½X, 0)`,
/// `X = 900` m, inside the session box at every ε (every coordinate
/// within 1 km, `[tolerance.units]`: at `X = 10⁶` m the bodies' first
/// edges are refused at certification by the box), along
/// `û = (cos 0.6, sin 0.6, 0)`; a triangular prism's long edges run
/// through `C` along `û` turned `10⁻⁶` rad, from `C − 100ê` to `C + 100ê`,
/// at `z = ±½`. Its ends stand `∓10⁻⁴` m off the plane, past the band at
/// every ε, so they straddle it; and the face reaches 40 m each way, so
/// the edges stand `4·10⁻⁵` m off its rims, past the band too, and the
/// crossing is told apart from them. The `C − 100ê` vertex points are moved
/// half the zero band off their carrier, towards the face's normal: an
/// edge whose vertex points stand within the band of its carrier, as a
/// built edge's may. The oracle is the stored carrier's crossing of the
/// stored plane, `s = ((o − O)·n̂)/(d̂·n̂)` along the carrier from its
/// origin `O`, in double-double. The sweep's split lies on the plane
/// within the zero band, and along the edge within the crossing's own
/// conditioning of the oracle: at a tilt `θ` an offset read with rounding
/// `δ` moves the crossing `δ/θ` along the edge, and the rounding of an
/// offset at the edge's length `L` is a few ulps of `L`, so the bound is
/// `64·ε_f64·L/θ`, about `3·10⁻⁶` m. No reading of the crossing in `f64`
/// holds it to the zero band along the edge at this tilt, the old
/// interpolation's included: its offsets round at the same scale.
///
/// Red at every ε where the crossing is interpolated between the vertex
/// points' offsets from the face's plane (`t₀ + (t₁ − t₀)·d₁/(d₁ − d₂)`,
/// the planar lane's old line formula): the half band at the moved end
/// moves the interpolated crossing about `½ζ/10⁻⁶` along the edge,
/// `2.5·10⁻⁴` m at the default ε, past the bound.
#[test]
fn a_far_line_crossing_a_plane_at_a_small_tilt_is_split_where_its_carrier_crosses() {
    let zero = band().zero();
    let a = 0.6f64;
    let u = Vec3::new(a.cos(), a.sin(), 0.0);
    // The face's outward normal: `û` turned a quarter clockwise.
    let n_out = Vec3::new(a.sin(), -a.cos(), 0.0);
    // 900 m out at every ε: the prism's far corner stands near 983 m, in
    // the session box. The crossing's bound below is the edge's length's,
    // not the placement's, and the half band moved at one end is what the
    // old line formula misreads, wherever the pair stands.
    let far = 900.0;
    let c = Point3::new(far, 0.5 * far, 0.0);
    let e = Vec3::new((a + 1e-6).cos(), (a + 1e-6).sin(), 0.0);
    let xy = |p: Point3<f64>| (p.x, p.y);
    // The brick: the face `Q₀ → Q₁` first, counter-clockwise.
    let (q0, q1) = (c - u * 40.0, c + u * 40.0);
    let b = prism_z::<f64>(
        &[xy(q0), xy(q1), xy(q1 - n_out), xy(q0 - n_out)],
        -1.0,
        1.0,
        Tol::witness(),
    );
    let face = b.side_faces[0];
    // The prism: its long edge `P₁ → P₀` first, counter-clockwise.
    let (p0, p1, p2) = (c - e * 100.0, c + e * 100.0, c + n_out * 3.0);
    let mut prism = prism_z::<f64>(&[xy(p1), xy(p0), xy(p2)], -0.5, 0.5, Tol::witness());
    for v in [prism.bottom[1], prism.top[1]] {
        let at = prism.body.get_vertex(v).expect("the vertex").point;
        let p = prism.body.points[at];
        prism.body.points[at] = p + n_out * (0.5 * zero);
    }
    let a_body = prism.body;
    // The oracle, from the stored carrier and the stored plane.
    let geom::Surface::Plane { frame } = *b.body.proven_face(face).expect_described() else {
        panic!("the brick's side face is a plane");
    };
    let (o, n) = (frame.origin(), frame.axis());
    let crossing = |line: geom::Line<f64>| {
        let dir = line.dir.get();
        let (oo, d) = (line.origin, dd3(dir.x, dir.y, dir.z));
        let rel = [
            Dd::difference(o.x, oo.x),
            Dd::difference(o.y, oo.y),
            Dd::difference(o.z, oo.z),
        ];
        let nn = dd3(n.x, n.y, n.z);
        let s = dot(rel, nn) / dot(d, nn);
        let at = |k: usize, x: f64| (Dd::of(x) + d[k] * s).hi();
        Point3::new(at(0, oo.x), at(1, oo.y), at(2, oo.z))
    };
    let want: Vec<Point3<f64>> = a_body
        .edges()
        .filter_map(|(k, _)| {
            let curve = a_body.proven_edge(k).certified()?;
            let line = curve.carrier().as_line()?;
            // The two long edges: along `ê`.
            (line.dir.get().dot(e).abs() > 1.0 - 1e-9).then(|| crossing(line))
        })
        .collect();
    assert_eq!(want.len(), 2, "the prism's two long edges");
    let got = on_face(sweep_a(&a_body, &b.body), face);
    assert_eq!(got.len(), 2, "one split on each long edge: {got:?}");
    let off_plane = |p: Point3<f64>| {
        let rel = [
            Dd::difference(p.x, o.x),
            Dd::difference(p.y, o.y),
            Dd::difference(p.z, o.z),
        ];
        dot(rel, dd3(n.x, n.y, n.z)).hi().abs()
    };
    let along = 64.0 * f64::EPSILON * 200.0 / 1e-6;
    for w in &want {
        let near = got
            .iter()
            .map(|g| (*g - *w).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(
            near <= along,
            "the split stands within the crossing's conditioning ({along:e}) of the carrier's \
             crossing {w:?}: {near:e} off, {got:?}"
        );
    }
    for g in &got {
        assert!(
            off_plane(*g) <= zero,
            "the split lies on the face's plane within the zero band ({zero:e}): {:e} off",
            off_plane(*g)
        );
    }
}

/// **A crossing within the band of a narrow face's two opposite edges
/// refuses.** The far line's pose at a half-metre face, tilted by the zero
/// band per metre: the prism's long edges pass half a zero band off each
/// upright rim of the brick's face, half a metre either side of the
/// crossing. That is a meeting at two places decided apart, and the
/// crossing is one meeting with at most one of them (`geom-core`'s README,
/// DL5.2). On a face reaching 40 m each way the pose is
/// [`a_far_line_crossing_a_plane_at_a_small_tilt_is_split_where_its_carrier_crosses`]'s,
/// and splits.
#[test]
fn a_line_crossing_a_narrow_face_within_the_band_of_both_its_edges_refuses() {
    let e = Vec3::new(1.0, band().zero(), 0.0).normalize();
    let b: Body<f64> =
        crate::test_support_fixtures::brick((-0.5, 0.5), (0.0, 1.0), (-1.0, 1.0), Tol::witness());
    let xy = |along: f64, down: f64| (e.x * along, e.y * along - down);
    let prism = prism_z::<f64>(
        &[xy(100.0, 0.0), xy(-100.0, 0.0), xy(0.0, 3.0)],
        -0.5,
        0.5,
        Tol::witness(),
    );
    let got = sweep_a(&prism.body, &b).map(|_| ());
    assert!(
        matches!(
            got,
            Err(crate::boolean::BooleanError::CurvedPierceUnsupported {
                trim: Some(crate::boolean::TrimUnread::TwoPlaces),
                ..
            })
        ),
        "both upright rims are met: {got:?}"
    );
}

/// States each edge of `body` along `e` and longer than `0.2` as the same line
/// on a cubic Bézier: how many there are.
pub(super) fn state_as_cubics(body: &mut Body<f64>, e: Vec3<f64>) -> usize {
    let long: Vec<_> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let curve = body.proven_edge(k).certified().unwrap();
            let (t0, t1) = curve.params();
            let chord = curve.carrier().eval(t1) - curve.carrier().eval(t0);
            chord.norm() > 0.2 && chord.normalize().dot(e).abs() > 0.99999
        })
        .collect();
    for &k in &long {
        let curve = body.proven_edge(k).certified().unwrap();
        let (t0, t1) = curve.params();
        let (q0, q1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        let (s1, s2) = crate::readback::edge_sides(body, k).unwrap().surfaces();
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        let net = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|t| q0 + (q1 - q0) * t);
        let net = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(q0 + (q1 - q0) * 0.5),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(net))),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(k, spec, Tol::witness()).unwrap();
    }
    long.len()
}

/// A triangular prism whose two long edges cross a brick's face at `sine`,
/// `over` zero bands over its upright trim edge: the finished pair. The long
/// edges are lines, or with `cubic` the same lines stated as cubic Béziers.
fn prism_over_a_trim_edge(sine: f64, over: f64, cubic: bool) -> [crate::AtRestBody<f64>; 2] {
    let tol = Tol::witness();
    let e = Vec3::new(1.0, sine, 0.0).normalize();
    let xy = |along: f64, off: f64| (e.x * along - e.y * off, e.y * along + e.x * off);
    let mut a = prism_z::<f64>(
        &[xy(-0.3, 0.0), xy(0.27, 0.0), xy(0.0, 0.2)],
        -0.3,
        0.3,
        tol,
    )
    .body;
    if cubic {
        assert_eq!(state_as_cubics(&mut a, e), 2, "the prism's two long edges");
    }
    let b = crate::test_support_fixtures::brick::<f64>(
        (-1.0, over * band().zero() / sine),
        (0.0, 1.0),
        (-1.0, 1.0),
        tol,
    );
    [a, b].map(|body| crate::finish(crate::Built::of(body), tol).expect("finished"))
}

/// Every operation on [`prism_over_a_trim_edge`]'s pair builds.
#[track_caller]
fn every_operation_builds(sine: f64, over: f64, cubic: bool) {
    let [a, b] = prism_over_a_trim_edge(sine, over, cubic);
    for (what, got) in [
        ("union", crate::union(&a, &b, Tol::witness())),
        ("subtract", crate::subtract(&a, &b, Tol::witness())),
        ("intersect", crate::intersect(&a, &b, Tol::witness())),
    ] {
        assert!(
            got.as_ref().is_ok_and(|r| r.body().is_some()),
            "{what} at sine {sine}, {over} over, cubic {cubic}: {:?}",
            got.err()
        );
    }
}

/// **A prism whose edges cross a face half a zero band over its trim edge
/// builds**, by every operation. The two long edges cross the brick's face
/// at a sine of `10⁻²` to `10⁻⁴`, their roots up to five thousand zero
/// bands from the trim edge, on either side of it; each is split where it
/// meets the edge, and the fragments and the sections agree on that vertex.
///
/// Red where the crossing is read at its root's own point: with the root
/// inside the face the body refuses at the corner.
#[test]
fn a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds() {
    for sine in [1e-2, 1e-3, 1e-4] {
        for over in [0.5, -0.5] {
            every_operation_builds(sine, over, false);
        }
    }
}

/// A triangular prism whose long edges start half a zero band under the plane
/// of a brick's face `y = 0` and cross it at `sine`, `run` along, with the
/// brick's side at a `share` of the run back from the crossing; and `run`.
fn prism_beside_a_side(sine: f64, share: f64) -> ([Body<f64>; 2], f64) {
    let tol = Tol::witness();
    let zero = band().zero();
    let run = 0.5 * zero / sine;
    let e = Vec3::new(1.0, sine, 0.0).normalize();
    let at = |along: f64, off: f64| (e.x * along - e.y * off, e.y * along + e.x * off);
    let corners = [at(-run, 0.0), at(0.27, 0.0), at(0.0, 0.2)];
    let prism = prism_z::<f64>(&corners, -0.3, 0.3, tol).body;
    let brick = crate::test_support_fixtures::brick::<f64>;
    let brick = brick((-share * run, 1.0), (0.0, 1.0), (-1.0, 1.0), tol);
    ([prism, brick], run)
}

/// **Every operation on it holds what clipping the prism's section by the
/// brick's two planes gives**, wherever the side stands between the corner and
/// the crossing.
///
/// The brick's upright edge lies in the prism's long face, which the split at
/// the side parts into two: the piece back to the corner is so short that all
/// of it is within the band of the brick's face, and the piece past it is not.
/// The crossing along the upright edge is of the second. Red where it is
/// recorded on the first, both of whose bounds lie in the brick's face.
#[test]
fn a_prism_starting_in_band_beside_a_side_builds() {
    let tol = Tol::witness();
    for (sine, share) in [(1e-2, 0.5), (1e-2, 0.3), (1e-3, 0.8)] {
        let (bodies, run) = prism_beside_a_side(sine, share);
        let [a, b] = bodies.map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
        // The section's corners as built, its area, and its part in the
        // brick, whose two far sides it does not reach.
        let e = Vec3::new(1.0, sine, 0.0).normalize();
        let corners = [(-run, 0.0), (0.27, 0.0), (0.0, 0.2)]
            .map(|(s, o)| (e.x * s - e.y * o, e.y * s + e.x * o));
        let inside = clipped(&corners, |q| q.0 + share * run);
        let common = 0.6 * area(&clipped(&inside, |q| q.1));
        let (ours, theirs) = (0.6 * area(&corners), 2.0 * (1.0 + share * run));
        for (op, got, owed) in [
            ("union", crate::union(&a, &b, tol), ours + theirs - common),
            ("subtract", crate::subtract(&a, &b, tol), ours - common),
            (
                "the brick less it",
                crate::subtract(&b, &a, tol),
                theirs - common,
            ),
            ("intersect", crate::intersect(&a, &b, tol), common),
        ] {
            let got = held(got);
            assert!(
                got.as_ref().is_ok_and(|v| (v - owed).abs() < 1e-5),
                "sine {sine}, the side {share} along, {op}: {got:?}, not {owed}"
            );
        }
    }
}

/// A convex polygon's part where `side` is not negative.
fn clipped(polygon: &[(f64, f64)], side: impl Fn((f64, f64)) -> f64) -> Vec<(f64, f64)> {
    let mut kept = Vec::new();
    for (k, &q) in polygon.iter().enumerate() {
        let r = polygon[(k + 1) % polygon.len()];
        let (a, b) = (side(q), side(r));
        if a >= 0.0 {
            kept.push(q);
        }
        if a * b < 0.0 {
            let s = a / (a - b);
            kept.push((q.0 + s * (r.0 - q.0), q.1 + s * (r.1 - q.1)));
        }
    }
    kept
}

/// A polygon's area.
fn area(polygon: &[(f64, f64)]) -> f64 {
    let n = polygon.len();
    let twice = |k: usize| {
        let (q, r) = (polygon[k], polygon[(k + 1) % n]);
        q.0 * r.1 - q.1 * r.0
    };
    (0..n).map(twice).sum::<f64>().abs() / 2.0
}

/// **A line split on a face's boundary beside its end is read against that
/// face again, both pieces of it.** Each long edge of [`prism_beside_a_side`]
/// is split at the side. The piece back to the start then reads as lying in
/// the plane, and the piece past it as leaving the split into the brick.
///
/// Red where the pieces go on from the next face: neither side is read.
#[test]
fn both_pieces_of_a_line_split_beside_its_end_are_read_against_the_face_again() {
    use crate::boolean::Operand;
    let (tol, zero) = (Tol::witness(), band().zero());
    let ([prism, brick], run) = prism_beside_a_side(1e-2, 0.5);
    let low = brick
        .faces()
        .map(|(k, _)| k)
        .find(|&f| crate::face_normal::face_plane(&brick, f).is_some_and(|p| p.normal.y < -0.5));
    let low = low.expect("the brick's face y = 0");
    let (mut x, mut y) = (prism.clone(), brick.clone());
    let mut acc = super::ContactAcc::default();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(&prism)),
        &mut y,
        Operand::A,
        &crate::boolean::GluedPairs::default(),
        &mut acc,
        band(),
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        tol,
    )
    .unwrap();
    let sides = acc.take_line_sides();
    let split = |v: crate::VertexKey| {
        let (_, p) = x.vertex_points().find(|(k, _)| *k == v).unwrap();
        (p.x + 0.5 * run).abs() < zero && p.y.abs() < zero
    };
    let lying = sides.lying.iter().filter(|l| l.2 == low).count();
    let into = sides
        .leaving
        .iter()
        .filter(|((_, _, v, f, _), side)| *f == low && split(*v) && **side == Sign::Negative)
        .count();
    assert_eq!((lying, into), (2, 2), "of the two long edges");
}

/// **And where the edges are straight cubics**, at a sine of `10⁻³`. Split at
/// the trim edge, a cubic's fragment starts within the band of the face and
/// has its root five hundred zero bands along: `cross` answers the start's
/// meeting with a run that holds the root, and the fragment is not split
/// again.
#[test]
fn a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds() {
    for over in [0.5, -0.5] {
        every_operation_builds(1e-3, over, true);
    }
}

/// **And wherever the cubic's root stands against the trim**: eight to ten
/// zero bands from it at a sine of `5·10⁻³`, and at `10⁻⁴`, where the root
/// is thousands of them along. The fragment past the trim starts on the edge
/// and is read from there, so where its root stands moves nothing. Each
/// result holds what the straight prism's does, and the three volumes add up.
///
/// Red where the root's own foot is placed against the trim: in band at
/// some of the first, and unsettled at the last.
#[test]
fn a_cubic_prism_builds_wherever_its_root_stands_against_the_trim() {
    let volumes = |sine, over, cubic| {
        let [a, b] = prism_over_a_trim_edge(sine, over, cubic);
        let tol = Tol::witness();
        let volume = |body: &crate::AtRestBody<f64>| {
            let to = crate::test_support::resolution(1e-6);
            let read = crate::mass_properties(body, tol, to).unwrap();
            read.met().unwrap().volume
        };
        let of = |got: Result<crate::BooleanResult<f64>, crate::BooleanError>| match got {
            Ok(crate::BooleanResult::Body(got)) => volume(&got.body),
            got => panic!("sine {sine}, {over} over, cubic {cubic}: {:?}", got.err()),
        };
        let [union, less, common] = [
            of(crate::union(&a, &b, tol)),
            of(crate::subtract(&a, &b, tol)),
            of(crate::intersect(&a, &b, tol)),
        ];
        let (a, b) = (volume(&a), volume(&b));
        assert!(
            (union + common - a - b).abs() < 1e-6,
            "sine {sine}: the union"
        );
        assert!((less + common - a).abs() < 1e-6, "sine {sine}: the rest");
        common
    };
    let near = [8.0, 8.5, 9.0, 9.5, 10.0].map(|along| (5e-3, 5e-3 * along));
    for (sine, over) in near.into_iter().chain([(1e-4, 0.5)]) {
        let (cubic, straight) = (volumes(sine, over, true), volumes(sine, over, false));
        assert!(
            (cubic - straight).abs() < 1e-6,
            "sine {sine}, {over} over: {cubic} {straight}"
        );
    }
}

/// **A conic grazing a plane face inside its trim is split at the touch
/// point**, as the graze net did (U4 §2.3: the planar lane's touch
/// treatment). The unit cylinder wall's sheet over `u ∈ [−1, 1]`,
/// `v ∈ [0, 2]` has its bottom rim on the unit circle at `z = 0`, which
/// touches the brick's face `x = 1` at `(1, 0, 0)` and nowhere else: the
/// plane is the circle's tangent there. The brick's face holds that
/// point (`y ∈ [−½, ½]`, `z ∈ [−½, ½]`), and the top rim at `z = 2`
/// touches the plane outside it. `cross` answers the bottom rim's touch,
/// the face reading finds its arc on the face, and the planar lane places
/// the touch point and splits there: one vertex of the sheet on the face,
/// at `(1, 0, 0)`, the circle's own tangent point.
///
/// Red where the planar touch takes the curved face's typed frontier
/// (`FaceMeeting::TouchOnFace` read as `SpanVerdict::Unsettled` on a
/// plane too): the sweep refuses the pair.
#[test]
fn a_conic_grazing_a_plane_face_inside_its_trim_is_split_at_the_touch_point() {
    let mut sheet = Body::<f64>::new();
    crate::test_support_fixtures::cyl_wall_sheet(
        &mut sheet,
        crate::test_support_fixtures::CylFrame::canonical(1.0),
        (-1.0, 1.0),
        (0.0, 2.0),
        Tol::witness(),
    );
    let b: Body<f64> =
        crate::test_support_fixtures::brick((1.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), Tol::witness());
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|p| p.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = 1");
    let got = on_face(sweep_a(&sheet, &b), face);
    let touch = Point3::new(1.0, 0.0, 0.0);
    assert!(
        got.len() == 1 && (got[0] - touch).norm() <= band().zero(),
        "one vertex of the sheet on the face, at the touch point {touch:?}: {got:?}"
    );
}

/// **An end read on the face owns the line's meeting there: a root of the
/// carrier just inside the span is that end's, never a split beside it**
/// (C5's end rule). A brick's face lies in `x = 1`. A triangular prism's
/// edge runs from `V`, half the zero band short of the plane
/// (`x = 1 − ½ζ`, so its side reads `Zero`), into the brick at a tilt of
/// `10⁻³` rad over a metre. The carrier itself crosses `x = 1` at
/// `½ζ/10⁻³` along the edge from `V`, past the band at every ε, and its
/// run back to `V` stands within `½ζ` of the plane: `cross` answers the
/// root as `V`'s meeting. The sweep records `V` (and its twin on the top
/// rim) on the face, and cuts no vertex beside it.
///
/// Red where the root is placed by its chord alone and split at: a sliver
/// `½ζ/10⁻³` long, and two more vertices on the face.
#[test]
fn an_end_read_on_the_face_owns_a_root_of_its_carrier_just_inside_the_span() {
    let zero = band().zero();
    let v = (1.0 - 0.5 * zero, 0.0);
    let theta = 1e-3f64;
    let p = (v.0 + theta.sin(), v.1 + theta.cos());
    let r = (v.0 - 1.0, v.1 + 0.5);
    // Counter-clockwise: `V → P → R` turns left.
    let prism = prism_z::<f64>(&[v, p, r], -0.25, 0.25, Tol::witness());
    let ends: Vec<Point3<f64>> = [prism.bottom[0], prism.top[0]]
        .into_iter()
        .map(|w| {
            prism
                .body
                .vertex_points()
                .find_map(|(k, q)| (k == w).then_some(q))
                .expect("the vertex")
        })
        .collect();
    let b: Body<f64> =
        crate::test_support_fixtures::brick((1.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), Tol::witness());
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|q| q.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = 1");
    let mut got = on_face(sweep_a(&prism.body, &b), face);
    got.sort_by(|a, b| a.z.total_cmp(&b.z));
    got.dedup_by(|a, b| a.equals_exactly(*b));
    assert!(
        got.len() == 2 && got.iter().zip(&ends).all(|(g, e)| g.equals_exactly(*e)),
        "the face holds V and its twin, and no vertex cut beside them: {got:?}, V at {ends:?}"
    );
}

/// **Two roots of a conic within the band of each other, where the face
/// holds them, refuse** (C5: a window the face may hold refuses the face
/// reading), where the conic root lane inserted them once. An ellipse of
/// semi-axes `10` (along `x`) and `ζ/10` crosses the plane
/// `x = 10·cos ½` at `θ = ±½`: decided roots of a definite belly, whose
/// chord, `2·(ζ/10)·sin ½`, is inside the zero band, so the placement
/// cannot part them (`place`'s `Together`). A brick's face in that plane
/// holds both points. The planar lane's reading refuses, at its typed
/// frontier (`plane_refused`).
///
/// Red where the two roots are inserted as one meeting: the lane splits at
/// it.
#[test]
fn two_roots_within_the_band_of_each_other_on_the_face_refuse() {
    use super::super::BooleanError;
    let zero = band().zero();
    let x0 = 10.0 * 0.5f64.cos();
    let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(10.0),
        geom_core::Size::fixture(0.1 * zero),
    ));
    let b: Body<f64> = crate::test_support_fixtures::brick(
        (x0, x0 + 1.0),
        (-0.5, 0.5),
        (-0.5, 0.5),
        Tol::witness(),
    );
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|q| q.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = x0");
    let surface = b.proven_face(face).expect_described().clone();
    let span = geom_brep::curve_pair::Span::new(&ellipse, (-1.0, 1.0));
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let got = super::span_verdict(
        (&b, super::super::Operand::B, face),
        &surface,
        &span,
        answer,
        band(),
        (
            &super::no_nappe,
            &|why| {
                super::plane_refused(
                    why,
                    super::EdgeEnds::unnamed(),
                    |margin| {
                        super::AskedReading::of_plane_pose(
                            margin,
                            super::super::DeclarationRead::Moot,
                        )
                    },
                    || BooleanError::TangencyUnsupported,
                )
            },
            &|why| {
                super::crossing_unstored(
                    why,
                    (super::super::Operand::B, face),
                    &super::door_escalates,
                )
            },
            &|why| panic!("no crossing of the ellipse is read beside the trim: {why:?}"),
        ),
    );
    assert!(
        matches!(got, Err(BooleanError::TangencyUnsupported)),
        "two roots the band cannot part, on the face, refuse at the frontier: {got:?}"
    );
}

/// **A span in a bisector plane lies on the partner wall only because it
/// lies on its own** (the factored read's premise, `factored_crossing`): a
/// unit circle about the origin in the bisector plane `z = x` of the unit
/// cylinders about `z` and about `x` reads `Lies` against the plane, and
/// not against the cylinder about `x`. The partner's residual is the
/// product of the two planes' distances only at a point of the edge's own
/// wall; a span in the plane off its wall (a circle there, where the
/// wall's section is an ellipse) is no edge of that wall in a valid body.
#[test]
fn a_circle_in_a_bisector_plane_does_not_lie_on_the_partner_wall() {
    use geom_brep::curve_face::{Pose, pose};
    let n = Vec3::new(-1.0, 0.0, 1.0).normalize();
    let u = Vec3::new(1.0, 0.0, 1.0).normalize();
    let circle = geom::Curve3::circle(Point3::origin(), n, geom_core::Size::fixture(1.0), u);
    let span = geom_brep::curve_pair::Span::new(&circle, (0.0, core::f64::consts::TAU));
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), n, u),
    };
    assert!(
        matches!(pose(&span, &plane, band()), Ok(Pose::Lies(_))),
        "the circle lies in the bisector plane"
    );
    let partner = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let read = pose(&span, &partner, band());
    assert!(
        !matches!(read, Ok(Pose::Lies(_))),
        "the circle does not lie on the partner wall: {read:?}"
    );
}

/// The crescent's tip on a plane: a circle of
/// radius `0.3` about the origin in `z = 0`, against the plane square to
/// `x` that it dips `0.03ζ` past at azimuth `0`, and the long arc from `s`
/// round to `−s`, `s` half the azimuth the circle crosses the plane at,
/// so both ends read within the band of the plane, beside a crest the arc
/// does not hold. The plane is stated at a point with the given `offset`
/// past the crest's depth, so a row can push the arc further past it.
fn crescent(offset: f64) -> (geom::Curve3<f64>, (f64, f64), Point3<f64>, Vec3<f64>) {
    let zero = band().zero();
    let depth = 0.03 * zero;
    let s = 0.5 * (depth / 0.15).sqrt();
    let circle = geom::Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.3),
        Vec3::unit_x(),
    );
    let origin = Point3::new(0.3 - depth - offset, 0.0, 0.0);
    (
        circle,
        (s, core::f64::consts::TAU - s),
        origin,
        -Vec3::unit_x(),
    )
}

/// **A dip within the band in a closed span's gap is each end's touch,
/// by the span's end rule** (`short_arcs_at_a_crescents_tip`'s tip, read
/// here on `cross`'s own answer): the long arc of [`crescent`] dips
/// `0.03ζ` past the plane between azimuths `±2s`, which `cross` cannot
/// tell from a touch. The touch lies in the gap the arc leaves, and its
/// in-band arc holds both the arc's ends, so its runs to each end through
/// the gap are on the plane and it is the meeting of each
/// (`geom_brep::curve_pair::Span::place_root`; C5): `cross` answers a
/// touch at the start and one at the stop, with no window left. The
/// planar lane reads each as that end's, at its vertex's row.
///
/// Red where the touch's place is read by its chord alone (the tip is a
/// tangency window), and where its runs are read from its copy about the
/// arc's middle (one end's meeting, the one rounding picks).
#[test]
fn a_dip_within_the_band_in_the_gap_is_each_ends_touch() {
    use geom_brep::curve_face::{MeetingKind, OnSpan};
    let (circle, params, origin, normal) = crescent(0.0);
    let span = geom_brep::curve_pair::Span::new(&circle, params);
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(origin, normal, Vec3::unit_y()),
    };
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    assert!(
        matches!(
            &answer,
            Ok(found) if matches!(
                found.meetings[..],
                [
                    geom_brep::curve_face::Meeting {
                        on_span: OnSpan::Joined {
                            end: geom_brep::curve_pair::SpanEnd::Start,
                            ..
                        },
                        kind: MeetingKind::Touch { .. },
                        ..
                    },
                    geom_brep::curve_face::Meeting {
                        on_span: OnSpan::Joined {
                            end: geom_brep::curve_pair::SpanEnd::Stop,
                            ..
                        },
                        kind: MeetingKind::Touch { .. },
                        ..
                    }
                ]
            )
        ),
        "the crescent's tip is each end's touch, by its runs: {answer:?}"
    );
}

/// **An arc that crosses a face twice, the second time on its trim edge, is
/// split at both.** A unit circle's rim stands `over` zero bands past the
/// brick's face at its top, and leaves through the face's edge
/// `y = c`; its first crossing stands at `y = -c`, inside the face.
#[test]
fn an_arc_through_a_face_and_out_over_its_trim_edge_is_split_at_both_crossings() {
    let mut wrong = Vec::new();
    for over in [12.0, 15.0, 19.0, 25.0, 40.0] {
        let h = over * band().zero();
        let c = (h * (2.0 - h)).sqrt();
        let mut sheet = Body::<f64>::new();
        crate::test_support_fixtures::cyl_wall_sheet(
            &mut sheet,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (-1.0, 1.0),
            (0.0, 2.0),
            Tol::witness(),
        );
        let b: Body<f64> = crate::test_support_fixtures::brick(
            (1.0 - h, 2.0),
            (-1.0, c),
            (-0.5, 0.5),
            Tol::witness(),
        );
        let face = b
            .faces()
            .map(|(k, _)| k)
            .find(|&f| {
                crate::face_normal::face_plane(&b, f)
                    .is_some_and(|p| p.normal.dot(Vec3::unit_x()) < -0.5)
            })
            .expect("the brick's face");
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            on_face(sweep_a(&sheet, &b), face)
        }));
        let at = |y: f64| {
            got.as_ref().is_ok_and(|all| {
                all.iter()
                    .any(|p| (p.y - y).abs() < 0.1 * c && p.z.abs() < 0.1)
            })
        };
        if !at(-c) {
            wrong.push(format!(
                "{over} over, half chord {c:e}: {:?}",
                got.as_ref().ok()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A cubic prism finishes with a hair between two of its edges' knots, or
/// from an edge's start to its first**: a knot span far shorter than the
/// band leaves the edge no less an edge, and its caps' loops are read past
/// it.
///
/// Red against: such a span read as a part of its edge that turns back
/// (`geom_brep::curve_pair::parts_that_run_on`).
#[test]
fn a_cubic_prism_with_a_hair_of_a_knot_span_finishes() {
    let tol = Tol::witness();
    // The two long edges of the prism, straight and at one speed over
    // `[from, 1]`, on cubics with the knots `inner` inside.
    let built = |inner: &[f64], from: f64| {
        let mut body = prism_z::<f64>(&[(-0.3, 0.1), (0.3, 0.1), (0.0, 0.4)], -0.3, 0.3, tol).body;
        let ends = |body: &Body<f64>, edge| {
            let curve = body.proven_edge(edge).certified().unwrap();
            let (t0, t1) = curve.params();
            [t0, t1].map(|t| curve.carrier().eval(t))
        };
        let long: Vec<_> = body
            .edges()
            .map(|(edge, _)| edge)
            .filter(|&edge| {
                let [p, q] = ends(&body, edge);
                (q.x - p.x).abs() > 0.55
            })
            .collect();
        assert_eq!(long.len(), 2);
        for edge in long {
            let [p, q] = ends(&body, edge);
            let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
            let start = if from < 0.0 { -1.0 } else { 0.0 };
            let knots = [&[start; 4], inner, &[1.0; 4]].concat();
            let at = |t: f64| p + (q - p) * ((t - from) / (1.0 - from));
            let net: Vec<_> = knots[1..knots.len() - 1]
                .windows(3)
                .map(|k| at((k[0] + k[1] + k[2]) / 3.0))
                .collect();
            let weights = vec![1.0; net.len()];
            let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
            let carrier = geom::NurbsCurve3::new(knots, net, weights).unwrap();
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(s1, s2),
                    selector: geom_brep::CurveSelector::Witness(p + (q - p) * 0.5),
                },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(
                    carrier,
                ))),
                param_start: from,
                param_end: 1.0,
            };
            body.set_edge_curve(edge, spec, tol).unwrap();
        }
        crate::finish(crate::Built::of(body), tol)
    };
    for d in [1e-8, 1e-10, 1e-13] {
        let between = built(&[0.5, 0.5 + d], 0.0);
        assert!(between.is_ok(), "{d:e} between: {:?}", between.err());
        let before = built(&[0.0], -d);
        assert!(before.is_ok(), "{d:e} before: {:?}", before.err());
    }
}

/// A bar of triangular `section`, its first corner the ridge: from `start`
/// along `e`, `length` long. The section's first axis is level, and its second
/// is square to it and to the ridge.
fn bar(start: Vec3<f64>, e: Vec3<f64>, section: [(f64, f64); 3], length: f64) -> Body<f64> {
    use crate::test_support_fixtures as fixtures;
    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
    let up = e.cross(level);
    let mut body = Body::<f64>::new();
    fixtures::prism_ops(
        &mut body,
        &section,
        (0.0, length),
        |u, v, w| Point3::origin() + (start + level * u + up * v + e * w),
        fixtures::FaceGeometry::Certified,
        Tol::witness(),
    );
    fixtures::describe_as_intersections(&mut body, Tol::witness());
    body
}

/// The volume of `got`, zero where it is empty; its refusal as it stands.
fn held(
    got: Result<crate::BooleanResult<f64>, crate::BooleanError>,
) -> Result<f64, crate::BooleanError> {
    Ok(got?.body().map_or(0.0, |got| {
        let to = crate::test_support::resolution(1e-6);
        let read = crate::mass_properties(&got.body, Tol::witness(), to).unwrap();
        read.met().unwrap().volume
    }))
}

/// A bar standing over the plane `z = 1`, its ridge from `x = from` to its
/// line's crossing of that plane at `x = root`, both in zero bands, half a
/// zero band over the plane at the start or, with `high` negative, under it.
fn bar_over_the_plane(from: f64, root: f64, high: f64) -> Body<f64> {
    let zero = band().zero();
    let along = Vec3::new(root - from, 0.0, -0.5 * high);
    bar(
        Vec3::new(from * zero, 0.5, 1.0 + 0.5 * high * zero),
        along.normalize(),
        [(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)],
        0.3,
    )
}

/// The union of a bar and the unit-high brick over `x` holds both volumes.
#[track_caller]
fn unites(bar: Body<f64>, x: (f64, f64), what: &str) {
    let tol = Tol::witness();
    let brick = crate::test_support_fixtures::brick(x, (0.0, 1.0), (0.0, 1.0), tol);
    let [bar, brick] =
        [bar, brick].map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
    let union = held(crate::union(&bar, &brick, tol));
    assert!(
        union
            .as_ref()
            .is_ok_and(|v| (v - (x.1 - x.0) - 0.0045).abs() < 1e-5),
        "{what}: {union:?}"
    );
}

/// **A bar whose ridge rests in band on a brick's face and leaves over its
/// side unites with the brick**: the bar stands over the face, its ridge
/// starts inside the side `x = 0`, and its line crosses the face's plane past
/// the side. The two bodies meet in the band alone, so the union holds both
/// volumes.
///
/// The short piece of the ridge between its start and the side is recorded as
/// lying in the face, and the result's ridge is one edge again, which leaves
/// the plane. Red, a stale record, where an edge in a face is confirmed by its
/// two ends; and from `15ε`, where the piece's middle is in the band of the
/// side, where it is read at its middle alone.
#[test]
fn a_ridge_resting_on_a_face_beside_its_side_unites_with_the_brick() {
    for from in [50.0, 15.0] {
        for high in [1.0, -1.0] {
            let bar = bar_over_the_plane(from, -50.0, high);
            unites(bar, (0.0, 1.0), &format!("from {from}, {high}"));
        }
    }
}

/// **And with a wall so thin that the ridge is in the band of a side all the
/// way across it**: the wall is `19ε` thick, and the ridge crosses both its
/// sides at a right angle.
///
/// Red where the piece between them is placed by its middle alone, in the
/// sweep or in the record's confirmation.
#[test]
fn a_ridge_resting_across_a_thin_wall_unites_with_it() {
    for high in [1.0, -1.0] {
        let bar = bar_over_the_plane(100.0, -50.0, high);
        unites(bar, (0.0, 19.0 * band().zero()), &format!("{high}"));
    }
}

/// A bar whose ridge starts beside the corner of a wedge's top, in band of
/// the top's plane, and a wedge whose corner is an upright edge at the origin.
struct OverACorner {
    /// The way the ridge heads, an angle in the top's plane.
    heading: f64,
    /// How far along itself the ridge passes the corner, and how far to the
    /// left of it (right, negative), in zero bands.
    corner: (f64, f64),
    /// How far along itself its line crosses the top's plane, in zero bands.
    /// It starts half a zero band over the plane, or `under` it.
    root: f64,
    under: bool,
    /// The bar's section, a ridge and two corners `0.2` off it: the first's
    /// angle, and the second's past it.
    section: (f64, f64),
    /// The wedge's first side's angle, and its second's past it.
    wedge: (f64, f64),
}

/// The bar and the wedge, finished; with `cubic`, the bar's three long edges
/// are stated as cubics.
fn over_a_corner(pose: &OverACorner, cubic: bool) -> [crate::AtRestBody<f64>; 2] {
    let (tol, zero) = (Tol::witness(), band().zero());
    let at = |turn: f64, r: f64| (r * turn.cos(), r * turn.sin());
    let two = |(first, past): (f64, f64), r| [(0.0, 0.0), at(first, r), at(first + past, r)];
    let (x, y) = at(pose.heading, 1.0);
    let (ahead, left) = (Vec3::new(x, y, 0.0), Vec3::new(-y, x, 0.0));
    let up = Vec3::new(0.0, 0.0, if pose.under { -0.5 } else { 0.5 });
    let start = ahead * (-pose.corner.0 * zero) + left * (pose.corner.1 * zero);
    let along = (ahead - up / pose.root).normalize();
    let start = start + Vec3::new(0.0, 0.0, 0.5) + up * zero;
    let mut bar = bar(start, along, two(pose.section, 0.2), 0.31);
    if cubic {
        assert_eq!(state_as_cubics(&mut bar, along), 3, "the bar's long edges");
    }
    let wedge = prism_z::<f64>(&two(pose.wedge, 0.6), -0.5, 0.5, tol).body;
    [bar, wedge].map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"))
}

/// **Every operation on a bar and a wedge whose corner its ridge passes holds
/// what clipping the two convex bodies by half-spaces gives**, computed apart
/// from the kernel: the volumes of the bar, the wedge and their common part.
///
/// - The ridge passes over a side about where its line crosses the top's
///   plane, on into the wedge. Red where no joined run is read against the
///   boundary: the operations refuse in the band's gap
///   (`Coincidence(VertexOnFace)`). At `ε = 1e-6` the bar's sectors read in
///   the gap, and an operation may refuse so.
/// - The ridge crosses the wedge near its corner, `19ε` from side to side.
///   Red where that piece is placed by its middle alone, which is in the band
///   of a side.
/// - The ridge, a cubic, passes the corner at `0.56ε`, so the wedge's top edge
///   ends on it. Red where an edge that a joined run's end is on is read over
///   the whole of the run.
/// - The ridge crosses its plane as it passes the corner at `0.8ε`, so the
///   wedge's side edge starts on it and leaves at an angle. Red at the least
///   `ε`, for the wedge less the bar, where an edge that leaves the one its end
///   is on is not shown clear of it before some point of it is decided so.
/// - The ridge, a cubic, starts `29ε` beside a side it runs along. Red at the
///   least `ε` where only the pair's own pass can show that side clear: it
///   leaves the few hundred `ε` of the cubic open.
#[test]
fn a_bar_whose_ridge_passes_a_wedges_corner_in_band_builds() {
    let onto_a_side = OverACorner {
        heading: 1.49,
        corner: (80.0, 53.3),
        root: 98.1,
        under: true,
        section: (-1.11, 1.79),
        wedge: (0.84, 1.85),
    };
    let across = OverACorner {
        heading: -0.3693,
        corner: (127.155, 37.68),
        root: 207.6,
        under: true,
        section: (-0.777, 1.9),
        wedge: (1.99, 0.3496),
    };
    let at_the_corner = OverACorner {
        heading: 0.18,
        corner: (200.1784, -0.56),
        root: 143.6,
        under: true,
        section: (-1.99, 2.26),
        wedge: (1.3, 1.42),
    };
    let past_the_corner = OverACorner {
        heading: -1.741_04,
        corner: (167.532, -0.825_45),
        root: 165.111,
        under: true,
        section: (-2.355_29, 0.493_326),
        wedge: (-1.242_015, 0.377_638),
    };
    let beside_a_side = OverACorner {
        heading: -0.502_66,
        corner: (160.306, -34.6757),
        root: 243.121,
        under: true,
        section: (2.4, 1.98),
        wedge: (-0.118_836, 2.792_53),
    };
    for (what, pose, cubic, [ours, theirs, common]) in [
        (
            "onto a side",
            onto_a_side,
            false,
            [0.006_051_640, 0.173_029_537, 0.003_205_541],
        ),
        ("across", across, false, [0.005_867_061, 0.061_653_966, 0.0]),
        (
            "at the corner",
            at_the_corner,
            true,
            [0.004_784_867, 0.177_957_317, 0.000_154_126],
        ),
        (
            "past the corner",
            past_the_corner,
            false,
            [0.002_936_059, 0.066_370_668, 0.0],
        ),
        (
            "beside a side",
            beside_a_side,
            true,
            [0.005_688_115, 0.061_563_085, 0.0],
        ),
    ] {
        let [bar, wedge] = over_a_corner(&pose, cubic);
        let tol = Tol::witness();
        let mut built = vec![
            (
                "union",
                crate::union(&bar, &wedge, tol),
                ours + theirs - common,
            ),
            (
                "subtract",
                crate::subtract(&bar, &wedge, tol),
                ours - common,
            ),
            ("intersect", crate::intersect(&bar, &wedge, tol), common),
        ];
        // A cubic edge is not split at another body's vertex.
        if !cubic {
            let less = crate::subtract(&wedge, &bar, tol);
            built.push(("the wedge less it", less, theirs - common));
        }
        for (op, got, owed) in built {
            let got = held(got);
            let in_band = what == "onto a side"
                && band().zero() > 1e-7
                && matches!(got, Err(crate::BooleanError::Escalated(..)));
            assert!(
                in_band || got.as_ref().is_ok_and(|v| (v - owed).abs() < 1e-5),
                "{what}, {op}: {got:?}, not {owed}"
            );
        }
    }
}

/// A bar whose ridge starts in band under the top of a plate, passes over a
/// notch in the plate's side and rises off the plane past it. Lengths are in
/// zero bands.
struct OverANotch {
    /// The way the ridge heads, an angle in the top's plane.
    heading: f64,
    /// How far along itself the ridge passes the notch's corner, how far along
    /// its line crosses the top's plane, and how far under it it starts.
    corner: f64,
    root: f64,
    under: f64,
    /// The bar's section, as [`OverACorner`]'s.
    section: (f64, f64),
    /// The notch: its opening's distance from the corner, and its width.
    opening: f64,
    width: f64,
}

/// **Every operation on a bar whose ridge rises off a plate's top beside a
/// notch's corner holds the volumes that clipping by half-spaces gives.**
///
/// The ridge leaves the top's plane so slowly that its two faces cross the
/// top along rays that part by less than the band over the short piece of the
/// notch's rim at the corner; along the ridge's own length it is far off the
/// plane.
///
/// - `one half`: both rays lie in one half of the top's corner. Red where
///   their order is read by their directions alone.
/// - `on the bisector`: both lie on the corner's bisector. Red where one of
///   the two crossings is taken for the bisector's only one.
#[test]
fn a_ridge_rising_off_a_face_beside_a_notchs_corner_builds() {
    let (tol, zero) = (Tol::witness(), band().zero());
    let at = |turn: f64, r: f64| (r * turn.cos(), r * turn.sin());
    for (what, pose, [ours, common]) in [
        (
            "one half",
            OverANotch {
                heading: 2.405_663_7,
                corner: 213.281,
                root: 232.863,
                under: 0.192_352,
                section: (-2.522_622_7, 1.570_536),
                opening: 79.752_8,
                width: 151.418,
            },
            [0.006_2, 0.005_626_375],
        ),
        (
            "on the bisector",
            OverANotch {
                heading: 1.565_075_29,
                corner: 274.328,
                root: 374.679,
                under: 0.415_242,
                section: (-1.110_961_2, 0.517_687),
                opening: 122.357,
                width: 155.957,
            },
            [0.003_068_204, 0.003_067_985],
        ),
    ] {
        let (x, y) = at(pose.heading, 1.0);
        let (ahead, up) = (Vec3::new(x, y, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let along = (ahead + up * (pose.under / pose.root)).normalize();
        let start = ahead * (-pose.corner * zero) + up * (0.5 - pose.under * zero);
        let (first, past) = pose.section;
        let section = [(0.0, 0.0), at(first, 0.2), at(first + past, 0.2)];
        let bar = bar(start, along, section, 0.31);
        let (open, wide) = (pose.opening * zero, pose.width * zero);
        let plate = prism_z::<f64>(
            &[
                (-0.5, -0.5),
                (open, -0.5),
                (open, 0.0),
                (-0.3, 0.0),
                (-0.3, wide),
                (open, wide),
                (open, 0.5),
                (-0.5, 0.5),
            ],
            -0.5,
            0.5,
            tol,
        )
        .body;
        let theirs = open + 0.5 - (open + 0.3) * wide;
        let [bar, plate] =
            [bar, plate].map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
        for (op, got, owed) in [
            (
                "union",
                crate::union(&bar, &plate, tol),
                ours + theirs - common,
            ),
            (
                "subtract",
                crate::subtract(&bar, &plate, tol),
                ours - common,
            ),
            (
                "the plate less it",
                crate::subtract(&plate, &bar, tol),
                theirs - common,
            ),
            ("intersect", crate::intersect(&bar, &plate, tol), common),
        ] {
            let got = held(got);
            assert!(
                got.as_ref().is_ok_and(|v| (v - owed).abs() < 1e-5),
                "{what}, {op}: {got:?}, not {owed}"
            );
        }
    }
}

/// A pyramid whose one edge passes a plate's top within the band beside a
/// corner of its outline. Lengths are in metres, but for the two shifts, in
/// zero bands.
struct PyramidOverAPlate {
    /// The pyramid's apex, and its base counterclockwise about its outward
    /// normal (four corners to the last bit, so that they lie in one plane).
    apex: [f64; 3],
    base: &'static [[f64; 3]],
    shift: [f64; 3],
    /// The plate's outline, counterclockwise, each corner with its shift.
    outline: &'static [[f64; 4]],
}

/// **Every operation on a pyramid whose edge rises off a plate's top beside a
/// corner holds the volumes that clipping by half-spaces gives**: the ridge
/// of three or four faces that meet at a point, and not of a bar.
///
/// - `a wedge's corner`: both of the edge's faces cross the top along the
///   corner's bisector, though the outline has no notch.
/// - `a reflex edge`: the pyramid's section has a dent there, so the faces'
///   germs turn the other way about it.
/// - `a notch's tip`: the corner is reflex, and the apex is the end in band.
///
/// The unions of the last two are built, and the finish refuses them: whether
/// each crosses itself at the corner reads in band
/// (`work/censusread/a-ridge-in-band-over-a-corner-leaves-a-union-whose-touch-of-itself-the-gate-reads-in-band.md`).
/// The row pins that refusal, and moves with it.
#[test]
fn a_pyramids_edge_rising_off_a_face_beside_a_corner_builds() {
    let (tol, zero) = (Tol::witness(), band().zero());
    let poses = [
        (
            "a wedge's corner",
            PyramidOverAPlate {
                apex: [0.017_163_355, 0.309_524_155, 0.499_534_469],
                base: &[
                    [-0.098_293_32, 0.005_541_512, 0.560_552_019],
                    [-0.137_998_176, 0.007_692_579, 0.526_909_558],
                    [0.0, 0.0, 0.5],
                ],
                shift: [-33.0235, -229.3193, 0.4404],
                outline: &[
                    [0.0, 0.0, 47.1675, -26.2533],
                    [0.340_795_676, 0.493_820_116, 47.1675, -26.2533],
                    [-0.599_081_959, 0.033_178_395, 47.1675, -26.2533],
                ],
            },
            [2.955_239e-4, 0.153_572_888, 3.834_2e-8],
        ),
        (
            "a reflex edge",
            PyramidOverAPlate {
                apex: [0.046_256_63, -0.306_529_108, 0.500_479_717],
                base: &[
                    [0.0, 0.0, 0.5],
                    [
                        -0.019_629_571_969_284_7,
                        -0.003_205_546_680_996_6,
                        0.344_501_093_025_413_2,
                    ],
                    [
                        -0.056_619_137_783_085_1,
                        -0.008_392_413_361_238_0,
                        0.596_914_377_392_570_4,
                    ],
                    [
                        0.211_084_813_187_934_2,
                        0.031_721_530_012_721_9,
                        0.415_575_833_605_841_7,
                    ],
                ],
                shift: [18.904, 85.2501, -0.6087],
                outline: &[
                    [0.0, 0.0, 6.4608, -166.7174],
                    [-0.267_218_491, -0.537_209_715, 6.4608, -166.7174],
                    [0.419_482_453, -0.428_992_391, 6.4608, -166.7174],
                ],
            },
            [1.378_594_8e-3, 0.169_992_374, 4.010_499e-4],
        ),
        (
            "a notch's tip",
            PyramidOverAPlate {
                apex: [0.0, 0.0, 0.5],
                base: &[
                    [0.289_815_03, -0.110_032_357, 0.499_641_354],
                    [0.359_785_842, 0.073_924_908, 0.603_759_418],
                    [0.232_625_402, -0.261_045_875, 0.616_635_506],
                ],
                shift: [-295.7455, 76.3721, 0.3961],
                outline: &[
                    [-0.171_141_889, 0.686_083_416, 0.0, 0.0],
                    [-0.564_697_478, 0.030_929_787, 0.0, 0.0],
                    [-0.285_043_603, -0.137_060_347, -38.8175, 23.318],
                    [0.0, 0.0, -4.4215, 80.5773],
                    [-0.096_708_865, -0.250_194_405, -38.8175, 23.318],
                    [0.292_527_827, -0.484_011_74, 0.0, 0.0],
                    [0.686_083_416, 0.171_141_889, 0.0, 0.0],
                ],
            },
            [2.058_358_7e-3, 0.735_241_704, 2.173_5e-8],
        ),
    ];
    for (what, pose, [ours, theirs, common]) in poses {
        let outline: Vec<_> = pose
            .outline
            .iter()
            .map(|&[x, y, dx, dy]| (x + dx * zero, y + dy * zero))
            .collect();
        let plate = prism_z::<f64>(&outline, -0.5, 0.5, tol).body;
        let [a, b] = [pose.pyramid(), plate]
            .map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
        for (op, got, owed) in [
            ("union", crate::union(&a, &b, tol), ours + theirs - common),
            ("subtract", crate::subtract(&a, &b, tol), ours - common),
            (
                "the plate less it",
                crate::subtract(&b, &a, tol),
                theirs - common,
            ),
            ("intersect", crate::intersect(&a, &b, tol), common),
        ] {
            let got = held(got);
            if op == "union" && what != "a wedge's corner" {
                assert!(
                    got.as_ref().is_err_and(|why| matches!(
                        why,
                        crate::BooleanError::ResultInvalid { .. }
                    ) && format!("{why:?}")
                        .contains("BoundaryCrossesItselfUndecided")),
                    "{what}, {op}: the gate's reading of the touch has moved: {got:?}"
                );
                continue;
            }
            assert!(
                got.as_ref()
                    .is_ok_and(|v| *v > 0.0 && (v - owed).abs() < 1e-5),
                "{what}, {op}: {got:?}, not {owed}"
            );
        }
    }
}

impl PyramidOverAPlate {
    fn pyramid(&self) -> Body<f64> {
        use crate::polyhedron_by_euler_ops::{Faces, topology};
        use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
        let (tol, zero) = (Tol::witness(), band().zero());
        let on = |p: [f64; 3]| core::array::from_fn(|i| p[i] + self.shift[i] * zero);
        let names = ["b0", "b1", "b2", "b3"];
        let corners: Vec<(&'static str, [f64; 3])> = core::iter::once(("apex", on(self.apex)))
            .chain(names.into_iter().zip(self.base.iter().map(|&p| on(p))))
            .collect();
        let faces: &Faces = if self.base.len() == 3 {
            &[
                ("base", &["b0", "b1", "b2"]),
                ("0", &["apex", "b1", "b0"]),
                ("1", &["apex", "b2", "b1"]),
                ("2", &["apex", "b0", "b2"]),
            ]
        } else {
            &[
                ("base", &["b0", "b1", "b2", "b3"]),
                ("0", &["apex", "b1", "b0"]),
                ("1", &["apex", "b2", "b1"]),
                ("2", &["apex", "b3", "b2"]),
                ("3", &["apex", "b0", "b3"]),
            ]
        };
        let at = |name: &str| {
            let &(_, [x, y, z]) = corners.iter().find(|(n, _)| *n == name).unwrap();
            Point3::new(x, y, z)
        };
        let (built, _) = topology(&corners, faces, &|a, b| line(at(a), at(b)));
        let mut body = built.body;
        plane_every_face(&mut body, tol);
        describe_as_intersections(&mut body, tol);
        body
    }
}

/// A unit brick beside a bar whose ridge goes `long` from `start`, `along`,
/// with a record that the ridge lies in the brick's top, finished.
fn with_a_record_of_its_ridge(
    ridge: (Vec3<f64>, Vec3<f64>, f64),
) -> Result<crate::AtRestBody<f64>, crate::NotFinished> {
    let unit = (0.0, 1.0);
    let brick = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, Tol::witness());
    beside_with_a_record_of_its_ridge(brick, ridge)
}

/// `body` beside a bar whose ridge goes `long` from `start`, `along`, with a
/// record that the ridge lies in `body`'s one top, finished.
fn beside_with_a_record_of_its_ridge(
    mut body: Body<f64>,
    (start, along, long): (Vec3<f64>, Vec3<f64>, f64),
) -> Result<crate::AtRestBody<f64>, crate::NotFinished> {
    use crate::boolean::Cell;
    let tol = Tol::witness();
    let bar = bar(start, along, [(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)], long);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    crate::graft_disjoint_all_keyed(&mut body, &bar).unwrap();
    let at = |v, q: Vec3<f64>| {
        let (_, p) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
        (p - (Point3::origin() + q)).norm() < 1e-9
    };
    let ridge = body.edges().map(|(k, _)| k).find(|&k| {
        let (a, b) = crate::query::edge_ends(&body, k);
        let stop = start + along * long;
        at(a, start) && at(b, stop) || at(b, start) && at(a, stop)
    });
    let pair = crate::Contact::new(&body, Cell::Edge(ridge.unwrap()), Cell::Face(top)).unwrap();
    let record = crate::Cited::new(pair, crate::Cites::decided(0));
    let records: crate::ContactRecords = [record].into_iter().collect();
    crate::finish(crate::Built::of(body).recording(records), tol)
}

/// **An edge that crosses a face's plane inside the face lies in no face**:
/// a bar's ridge goes `0.2` m into a brick at a sine of `0.1`, both its ends
/// decided off the plane, and a record says that the ridge lies in the
/// brick's top. The gate refuses that record.
///
/// Red where a record is confirmed by the run of an edge within the band of
/// the plane, whatever the edge does past that run: the two solids stand in
/// each other, and the body is finished.
#[test]
fn a_record_that_an_edge_piercing_a_face_lies_in_it_is_refused() {
    let along = Vec3::new(1.0, 0.0, -0.1).normalize();
    let start = Vec3::new(0.5, 0.5, 1.0) - along * 0.2;
    let got = with_a_record_of_its_ridge((start, along, 0.4));
    assert!(got.is_err(), "finished, with one solid 2 cm into the other");
}

/// **A run that leaves the side its end is on, and meets it again farther
/// on, is not read as meeting nothing**: a cubic starts in band of a brick's
/// top, `0.4ε` beside the side `y = 0`, goes `29ε` from it, and comes back
/// over it `10⁴ε` along at a sine of `10⁻²`, a thousand `ε` before it crosses
/// the top's plane. It meets the side there, or refuses.
///
/// Red, `NoInterior`, where the side is shown clear of the run from the last
/// point decided clear of it on the way back to the end
/// (`face_reading::Beside::misses`): the run crosses the side between the two.
#[test]
fn a_run_that_comes_back_to_its_ends_side_is_not_read_as_missing_it() {
    use super::{SpanVerdict, wall_crossing};
    use crate::boolean::{BooleanError, Operand};
    let tol = Tol::witness();
    let zero = band().zero();
    let brick =
        crate::test_support_fixtures::brick::<f64>((-0.5, 0.5), (0.0, 1.0), (0.0, 1.0), tol);
    let top = crate::test_support_fixtures::face_facing(&brick, 1.0);
    let plane = brick.face(top).unwrap().surface().unwrap().clone();
    // How far off the side it goes, where it is back, its root, its height
    // over the plane and its start's distance from the side, in zero bands.
    let mut missed = Vec::new();
    for (off, back, root, high, beside) in [
        (29.3, 10106.0, 11129.0, -0.91, -0.40),
        (-15.0, 6926.0, 7581.0, 0.67, 0.31),
        (23.2, 22020.0, 23751.0, -0.71, -0.15),
    ] {
        let long: f64 = 30.0 * root;
        // `y = beside + 4·off·(s/back)(1 − s/back)`, as a cubic.
        let (first, second) = (
            4.0 * off * long / back,
            -4.0 * off * f64::powi(long / back, 2),
        );
        let y = [
            0.0,
            first / 3.0,
            (2.0 * first + second) / 3.0,
            first + second,
        ];
        let net = [3_u8, 2, 1, 0].map(|k| {
            let t = f64::from(k) / 3.0;
            let (x, z) = (long * t, high * (1.0 - long * t / root));
            Point3::new(
                x * zero,
                (beside + y[usize::from(k)]) * zero,
                1.0 + z * zero,
            )
        });
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let cubic = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        let got = wall_crossing(
            &brick,
            top,
            Operand::B,
            &plane,
            &geom::Curve3::Nurbs(std::sync::Arc::new(cubic)),
            0.0,
            1.0,
            super::EdgeEnds::unnamed(),
            band(),
            &super::door_escalates,
        );
        let met = 1.0 - back / long;
        match got {
            Ok(SpanVerdict::Pierce { t, .. }) if (t - met).abs() < 0.02 * back / long => {}
            Ok(SpanVerdict::Unsettled) | Err(BooleanError::Escalated(..)) => {}
            got => missed.push(format!("back at {back}: {got:?}")),
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// **A bar whose ridge runs in band over a slot in a plate is parted by it**: the
/// ridge starts in band of the plate's top, runs over the slot,
/// `143ε` wide, and crosses the plate's plane past it; one piece of it that a
/// face holds is in the band of a side at its middle. What the two have in
/// common builds, and what the bar has beside it, and the two make the bar up.
///
/// At `ε = 1e-6` the bar's sectors read in the gap, and an operation may refuse
/// so.
///
/// Red where the census places a piece of an edge lying in a face by its middle
/// alone.
#[test]
fn a_ridge_over_a_slot_is_parted_with_nothing_lost() {
    let (tol, zero) = (Tol::witness(), band().zero());
    let heading = 0.477_701_f64;
    let ahead = Vec3::new(heading.cos(), heading.sin(), 0.0);
    let start = ahead * (-37.6103 * zero) + Vec3::new(0.0, 0.0, 0.5 - 0.425_174 * zero);
    let along = (ahead + Vec3::new(0.0, 0.0, 0.425_174 / 133.994)).normalize();
    let at = |turn: f64| (0.2 * turn.cos(), 0.2 * turn.sin());
    let section = [(0.0, 0.0), at(-1.199_84), at(-0.630_845)];
    let bar = bar(start, along, section, 0.31);
    let brick = crate::test_support_fixtures::brick::<f64>;
    let half = (-0.5, 0.5);
    let slot = brick((-0.3, 0.3), (0.0, 143.329 * zero), (-0.7, 0.7), tol);
    let [bar, plate, slot] = [bar, brick(half, half, half, tol), slot]
        .map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
    let plate = crate::subtract(&plate, &slot, tol).unwrap();
    let plate = plate.body().unwrap().body.clone();
    let read = crate::mass_properties(&bar, tol, crate::test_support::resolution(1e-6));
    let whole = read.unwrap().met().unwrap().volume;
    let parts = [
        held(crate::intersect(&bar, &plate, tol)),
        held(crate::subtract(&bar, &plate, tol)),
    ];
    let in_band = |got: &Result<f64, _>| matches!(got, Err(crate::BooleanError::Escalated(..)));
    if zero > 1e-7 && parts.iter().any(in_band) {
        return;
    }
    let [Ok(common), Ok(less)] = parts else {
        panic!("{parts:?}");
    };
    assert!(common > 1e-5 && (common + less - whole).abs() < 1e-5);
}

/// **Nor does an edge that dives into a face beside its side**: the ridge
/// starts half a zero band over a brick's top, `0.1` m inside the side
/// `x = 1`, and goes on at a sine of `0.1` out through that side, a centimetre
/// beneath the top. The gate refuses a record that it lies in the top.
///
/// Red where the edge is held to dive only over a cell whose middle the face
/// holds: nothing cuts this one at the side, which it passes far beneath the
/// boundary, so its middle is past the side.
#[test]
fn a_record_of_an_edge_that_dives_in_beside_a_side_is_refused() {
    let along = Vec3::new(1.0, 0.0, -0.1).normalize();
    let start = Vec3::new(0.9, 0.5, 1.0 + 0.5 * band().zero());
    let got = with_a_record_of_its_ridge((start, along, 0.4));
    assert!(got.is_err(), "finished, with one solid through the other");
}

/// **Nor does an edge that rests on one part of a face and dives into another**:
/// a brick with a slot in its top, `100ε` wide, and a ridge that starts half a
/// zero band over the top, rests on it for a centimetre, passes the slot, and
/// goes `40ε` into the brick past it. The gate refuses a record that it lies in
/// the top.
///
/// Red where the edge is held for the part that rests, whatever it does over the
/// rest of the face: nothing else in the body is found, and it is finished with
/// one solid in the other.
#[test]
fn a_record_of_an_edge_that_rests_and_then_dives_in_is_refused() {
    use crate::ValidationError as Finding;
    let (tol, zero) = (Tol::witness(), band().zero());
    // The slot runs out of the brick at one end, so that the top is one face.
    let plan = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.5 + 100.0 * zero, 1.0),
        (0.5 + 100.0 * zero, 0.2),
        (0.5, 0.2),
        (0.5, 1.0),
        (0.0, 1.0),
    ];
    let slotted = crate::test_support_fixtures::prism_z::<f64>(&plan, 0.0, 1.0, tol).body;
    let start = Vec3::new(0.49, 0.6, 1.0 + 0.5 * zero);
    let along = Vec3::new(1.0, 0.0, -100.0 * zero).normalize();
    let refused = beside_with_a_record_of_its_ridge(slotted, (start, along, 0.4));
    let refused = refused.expect_err("finished, with one solid in the other");
    let stale = |f: &Finding| matches!(f, Finding::StaleContactDeclaration { .. });
    assert!(refused.as_slice().iter().any(stale), "{refused:?}");
}

/// **An edge in band beneath a face where it leaves the face, or where it
/// ends, is neither confirmed nor stale**: the ridge starts half a zero band
/// over a brick's top and goes down. Over the side `x = 1` it is on the plane,
/// in band beneath it, or decided beneath it: its record is confirmed, refused
/// in band, or stale. A ridge that ends over the top in band beneath it is
/// refused in band, and so is one that is in band over it throughout.
///
/// Red where the edge is read on past the place where it is decided off the
/// plane: the middle of what is beneath stands for the ridge that leaves
/// beneath, and is past the side.
#[test]
fn a_record_of_an_edge_in_band_beneath_its_face_is_refused_in_band() {
    use crate::ValidationError as Finding;
    let zero = band().zero();
    let said = |ridge| {
        let Err(refused) = with_a_record_of_its_ridge(ridge) else {
            return [false; 2];
        };
        let any = |is: fn(&Finding) -> bool| refused.as_slice().iter().any(is);
        [
            any(|f| matches!(f, Finding::StaleContactDeclaration { .. })),
            any(|f| matches!(f, Finding::CensusEscalated { .. })),
        ]
    };
    let over_a_side = |depth: f64| {
        let along = Vec3::new(1.0, 0.0, -0.1).normalize();
        let back = 10.0 * (0.5 + depth) * zero;
        let start = Vec3::new(1.0 - back, 0.5, 1.0 + 0.5 * zero);
        said((start, along, 0.4))
    };
    assert!(!over_a_side(0.6)[0], "it leaves on the plane");
    assert_eq!(over_a_side(5.0), [false, true], "it leaves in band");
    assert!(over_a_side(40.0)[0], "it leaves beneath");
    let start = Vec3::new(0.3, 0.5, 1.0 + 0.5 * zero);
    let along = Vec3::new(0.4, 0.0, -5.5 * zero).normalize();
    assert_eq!(said((start, along, 0.4)), [false, true], "it ends in band");
    let level = (
        Vec3::new(0.3, 0.5, 1.0 + 5.0 * zero),
        Vec3::new(1.0, 0.0, 0.0),
        0.4,
    );
    assert_eq!(said(level), [false, true], "it is in band throughout");
}

/// **A record that an edge touching a face at a point lies in it is stale, and
/// not in band**: a ridge stands on a brick's top, or half a zero band over or
/// beneath it, and leaves the top, steeply or at a slight angle, up or down, with
/// its foot well inside the top or on its side `x = 1`, along the side or a few
/// degrees off it. The carry asks this of
/// edges that only touch a face, and refuses the operation where it isn't
/// answered.
///
/// Where the ridge goes out over a second side in band of the plane, whether it
/// rests from side to side is in band, and its record is refused so. One with its
/// foot beside the side in its band is stale where it is steep: whether the side
/// cuts it is not decided, and it is on the plane for no length either way.
///
/// Red where such an edge is asked how long it stays near the plane, or where
/// what is near it lies, and not whether it is on the plane at both ends of
/// what a side cuts off.
#[test]
fn a_record_that_an_edge_touching_a_face_at_a_point_lies_in_it_is_stale() {
    use crate::{EntityId, ValidationError as Finding};
    let zero = band().zero();
    let from = |y: f64, sine: f64, (across, on): (f64, f64), (past, over): (f64, f64)| {
        let level = (1.0 - sine * sine).sqrt() / f64::hypot(across, on);
        let along = Vec3::new(across * level, on * level, sine);
        let start = Vec3::new(1.0 + past, y, 1.0 + over * zero);
        let Err(refused) = with_a_record_of_its_ridge((start, along, 0.4)) else {
            return [false; 2];
        };
        let any = |is: fn(&Finding) -> bool| refused.as_slice().iter().any(is);
        [
            any(|f| matches!(f, Finding::StaleContactDeclaration { .. })),
            any(|f| {
                matches!(
                    f,
                    Finding::CensusEscalated {
                        a: EntityId::Edge(_),
                        b: EntityId::Face(_),
                        ..
                    }
                )
            }),
        ]
    };
    let said = |sine, way, foot| from(0.3, sine, way, foot);
    let inside = (-0.6, 0.0);
    for (sine, way, foot) in [
        (0.11, (1.0, 0.0), inside),
        (0.19, (1.0, 0.0), inside),
        (0.21, (1.0, 0.0), inside),
        (0.98, (-1.0, 0.0), (0.0, 0.0)),
        (0.3, (-1.0, 0.0), (0.0, 0.5)),
        (0.05, (0.0, 1.0), (0.0, 0.0)),
        (-0.05, (0.0, 1.0), (0.0, 0.0)),
        (0.03, (0.3, 1.0), (0.0, 0.0)),
        (0.03, (-0.2, 1.0), (0.0, 0.0)),
        (0.09, (1.0, 0.0), inside),
        (0.001, (1.0, 0.0), inside),
    ] {
        assert_eq!(
            said(sine, way, foot),
            [true, false],
            "{sine} {way:?} {foot:?}"
        );
    }
    // Up through the plane at the side: half of its stretch is over the top.
    let past = (0.1 * (1.0 - 0.15_f64.powi(2)).sqrt(), -0.015 / zero);
    assert_eq!(
        said(0.15, (-1.0, 0.0), past),
        [true, false],
        "over the side"
    );
    let beside = said(0.98, (0.1, 1.0), (-5.0 * zero, 0.0));
    assert_eq!(beside, [true, false], "beside the side in its band");
    // From the side `x = 1` in, and out over the side `y = 1` where it is `up`
    // zero bands over the plane.
    let over_another = |up: f64| {
        let ahead = f64::hypot(0.2, 1.0) / (1.0 - 0.03_f64.powi(2)).sqrt();
        from(
            1.0 - up * zero / (0.03 * ahead),
            0.03,
            (-0.2, 1.0),
            (0.0, 0.0),
        )
    };
    for up in [2.0, 5.0, 9.0] {
        assert_eq!(
            over_another(up),
            [false, true],
            "over a second side, {up} up"
        );
    }
}

/// **A shallow ridge flush with a box's side is carried through a union that
/// merges the face it crosses**: the ridge lies in the box's side `y = 1`, goes
/// up along it, and crosses the box's bottom edge there. A tall slab across the
/// box, flush with its bottom, takes that edge's record to the merged bottom,
/// and the carry asks whether the ridge lies in it: it touches it at a point of
/// its side, or at the corner where the slab's side `x = 0.4` leaves it. The
/// union builds, with the ridge's bar beside both.
///
/// Red, `CarryRefused`, where the ridge near that point is placed by its
/// distance in space from the side below it (a sine of `0.05`), and where each
/// half of its stretch there is a length in band (`0.15`). Red at the corner
/// (`0.08`) where the ridge is held to rest beside it: the finished union is
/// refused, as if the slab's bottom went through the bar at the ridge.
#[test]
fn a_shallow_ridge_flush_with_a_side_is_carried_through_a_union() {
    carried_flush_with_a_side(&[(0.05, 0.65, 0.06), (0.15, 0.65, 0.06)]);
}

/// The corner of [`a_shallow_ridge_flush_with_a_side_is_carried_through_a_union`].
#[test]
fn a_shallow_ridge_flush_with_a_side_is_carried_past_a_slabs_corner() {
    carried_flush_with_a_side(&[(0.08, 0.4, 0.005)]);
}

/// The unions of [`a_shallow_ridge_flush_with_a_side_is_carried_through_a_union`],
/// for each sine of the ridge, where it crosses, and how high its bar stands
/// over it.
fn carried_flush_with_a_side(poses: &[(f64, f64, f64)]) {
    use crate::test_support_fixtures::brick;
    let tol = Tol::witness();
    for &(sine, at, top) in poses {
        let along = Vec3::new(1.0, 0.0, sine).normalize();
        let bottom = 1.0;
        let start = Vec3::new(at - 0.15, 1.0, bottom - 0.15 * sine);
        let section = [(0.0, 0.0), (-0.1, top), (-0.1, -0.1)];
        let bar = bar(start, along, section, 0.5);
        let block = brick::<f64>((-0.5, 1.3), (1.0, 1.6), (bottom, 2.2), tol);
        let slab = brick::<f64>((0.2, 0.4), (-1.0, 3.0), (bottom, 2.5), tol);
        let [bar, block, slab] =
            [bar, block, slab].map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
        let both = crate::union(&block, &bar, tol).unwrap();
        let all = held(crate::union(&both.body().unwrap().body, &slab, tol));
        // Where the ridge crosses at the slab's side, the bar's top is over the
        // bottom a little before that: a wedge of the bar is in the slab too.
        let lap = if at > 0.4 {
            0.0
        } else {
            0.1 * top.powi(2) * (1.0 + sine * sine) / (6.0 * sine)
        };
        let owed =
            1.8 * 0.6 * 1.2 + 0.2 * 4.0 * 1.5 - 0.2 * 0.6 * 1.2 + 0.5 * 0.05 * (top + 0.1) - lap;
        assert!(
            all.as_ref().is_ok_and(|v| (v - owed).abs() < 1e-9),
            "{sine}: {all:?}, not {owed}"
        );
    }
}

/// **A thin bar that rests on one arm of a plate and goes down between its two
/// arms and under the other unites with it**: the plate is `2` mm thick, the
/// bar's ridge rests on the near arm for `20ε`, leaves over its side, and
/// passes `4` mm under the far arm's top, the bar `0.6` mm high. The two meet in
/// the band alone, so the union holds both volumes.
///
/// At `ε = 1e-6` the operation may refuse in band.
///
/// Red, a stale record, where the ridge is held to dive into the face by a cell
/// of it that starts at the near arm's side, is beneath the plane at its end,
/// and has its middle under the far arm.
#[test]
fn a_bar_that_rests_on_one_arm_and_passes_under_the_other_unites() {
    let (tol, zero) = (Tol::witness(), band().zero());
    let along = Vec3::new(1.0, 0.0, -0.05).normalize();
    let section = [(0.0, 0.0), (0.0004, 0.0006), (-0.0004, 0.0006)];
    for high in [0.5, 0.9] {
        let start = Vec3::new(0.3, 0.5, 1.0 + high * zero);
        let bar = bar(start, along, section, 0.28);
        let (near, far) = (0.3 + 20.0 * zero, 0.38);
        let outline = [
            (0.0, 0.0),
            (1.5, 0.0),
            (1.5, 1.0),
            (far, 1.0),
            (far, 0.2),
            (near, 0.2),
            (near, 1.0),
            (0.0, 1.0),
        ];
        let plate = prism_z::<f64>(&outline, 0.998, 1.0, tol).body;
        let [bar, plate] =
            [bar, plate].map(|b| crate::finish(crate::Built::of(b), tol).expect("finished"));
        let both = volume(&bar) + volume(&plate);
        let got = held(crate::union(&bar, &plate, tol));
        let in_band = zero > 1e-7 && matches!(got, Err(crate::BooleanError::Escalated(..)));
        assert!(
            in_band || got.as_ref().is_ok_and(|v| (v - both).abs() < 1e-9),
            "{high}: {got:?}"
        );
    }
}

/// A finished prism over `plan`, given at `z = 1`, between two heights; a point
/// of it moves by `lean` for each unit it stands over that.
fn leaning(plan: &[(f64, f64)], z: (f64, f64), lean: (f64, f64)) -> crate::AtRestBody<f64> {
    use crate::test_support_fixtures as fixtures;
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let place = |x, y, z| Point3::new(x + lean.0 * (z - 1.0), y + lean.1 * (z - 1.0), z);
    let faces = fixtures::FaceGeometry::Certified;
    fixtures::prism_ops(&mut body, plan, z, place, faces, tol);
    fixtures::describe_as_intersections(&mut body, tol);
    crate::finish(crate::Built::of(body), tol).expect("finished")
}

/// The corners of the rectangle over `x` and `y`.
fn rectangle(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The union of `members`, joined in turn.
#[track_caller]
fn joined(members: &[&crate::AtRestBody<f64>], what: &str) -> crate::AtRestBody<f64> {
    let mut at = members[0].clone();
    for (step, member) in members.iter().enumerate().skip(1) {
        at = match crate::union(&at, member, Tol::witness()) {
            Ok(crate::BooleanResult::Body(got)) => got.body,
            got => panic!("{what}, step {step}: {:?}", got.err()),
        };
    }
    at
}

/// The volume of `body`.
fn volume(body: &crate::AtRestBody<f64>) -> f64 {
    let to = crate::test_support::resolution(1e-6);
    let read = crate::mass_properties(body, Tol::witness(), to);
    read.unwrap().met().unwrap().volume
}

/// The members of [`a_record_carried_past_a_leaning_riser_refuses_no_union`]:
/// a wall, a diamond with an edge in the wall's front, and a bar across the
/// wall, their sides at `sine` to the level, leaning `along` the seam for each
/// `across` it. And that lean.
fn about_a_leaning_riser(
    sine: f64,
    (along, across): (f64, f64),
) -> ([crate::AtRestBody<f64>; 3], (f64, f64)) {
    let far = (1.0 - sine * sine).sqrt() / sine / f64::hypot(along, across);
    let lean = (far * along, far * across);
    let wall = leaning(&rectangle((-0.5, 1.3), (1.0, 1.6)), (0.5, 2.7), lean);
    let diamond = [(0.9, 0.8), (0.75, 1.0), (0.6, 0.8), (0.75, 0.6)];
    let diamond = leaning(&diamond, (0.47, 1.03), lean);
    let bar = leaning(&rectangle((0.2, 0.4), (-1.0, 3.0)), (0.5, 3.0), lean);
    ([wall, diamond, bar], lean)
}

/// **A record carried through a union does not refuse it for an edge that goes
/// through a face's plane at the face's side**: a wall whose front leans, a
/// diamond whose edge lies in that front, and a bar across the wall. The
/// diamond's edge passes the plane of the wall's bottom where that bottom ends.
/// The members are upright ones sheared, which moves no volume, so what they
/// fill is known apart from the kernel. The walls lean straight across the seam.
///
/// Red, `CarryRefused`, where the edge's stretch on the plane is asked its
/// length, each of the two parts that the side cuts it into being in band.
#[test]
fn a_record_carried_past_a_leaning_riser_refuses_no_union() {
    unites_about_a_leaning_riser(0.15, (0.0, -1.0));
}

/// **And where the walls lean along the seam too**, so that the edge passes the
/// plane at 18 degrees to the side that ends the bottom.
///
/// Red there as well; and where the part over the bottom is held to rest there:
/// the finished union is refused for its sides.
#[test]
fn a_record_carried_past_a_riser_that_leans_along_its_seam_refuses_no_union() {
    unites_about_a_leaning_riser(0.05, (-3.0, -1.0));
}

/// The members of [`about_a_leaning_riser`] unite, and hold the volume that they
/// hold upright.
#[track_caller]
fn unites_about_a_leaning_riser(sine: f64, lean: (f64, f64)) {
    let ([wall, diamond, bar], _) = about_a_leaning_riser(sine, lean);
    let got = volume(&joined(&[&diamond, &wall, &bar], "the riser"));
    // The bar goes through the wall, and the diamond meets neither inside.
    let owed = 1.8 * 0.6 * 2.2 + 0.2 * 4.0 * 2.5 - 0.2 * 0.6 * 2.2 + 0.06 * 0.56;
    assert!((got - owed).abs() < 1e-5, "{got}, not {owed}");
}

/// **And with a stepped plate among the members, at more leans and in more
/// orders**: at 3 degrees to the side that ends the bottom, where the edge's
/// place on the plane is in the band of that side; and at 18.
#[test]
fn a_stepped_plate_joins_about_a_leaning_riser_in_any_order() {
    let tol = Tol::witness();
    let pocket = [
        (-1.0, -1.0),
        (2.0, -1.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.5),
        (-1.0, 1.5),
    ];
    // The walls' sine, and how far they lean along the seam and across it.
    for (sine, along, across) in [
        (0.15, 0.0, -1.0),
        (0.1, 20.0, 1.0),
        (0.05, 20.0, -1.0),
        (0.1, -3.0, 1.0),
        (0.05, -3.0, -1.0),
    ] {
        let ([wall, diamond, bar], lean) = about_a_leaning_riser(sine, (along, across));
        let whole = leaning(&rectangle((0.0, 3.0), (0.0, 2.0)), (0.0, 2.0), lean);
        let plate = match crate::subtract(&whole, &leaning(&pocket, (1.0, 3.0), lean), tol) {
            Ok(crate::BooleanResult::Body(got)) => got.body,
            got => panic!("the plate: {:?}", got.err()),
        };
        for order in [
            [&wall, &diamond, &bar, &plate],
            [&diamond, &wall, &bar, &plate],
            [&plate, &wall, &bar, &diamond],
        ] {
            let what = format!("{sine} {along} {across}");
            let got = volume(&joined(&order, &what));
            assert!((got - 12.7238).abs() < 1e-5, "{what}: {got}");
        }
    }
}

/// A prism that lies by an edge on the front of a ramp of 5 degrees, the ramp,
/// and a bar of the same lean through both: the members of
/// [`an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there`].
/// And their lean.
fn on_a_ramps_front() -> ([crate::AtRestBody<f64>; 3], (f64, f64)) {
    let lean = (0.0, 1.0 / 5.0_f64.to_radians().tan());
    let prism = [(1.2, 0.2), (1.35, 0.0), (1.5, 0.2), (1.35, 0.4)];
    let prism = leaning(&prism, (0.45, 1.15), lean);
    let ramp = rectangle((1.2, 2.4), (-0.6, 0.0));
    let ramp = leaning(&ramp, (0.5, 1.6), lean);
    let bar = leaning(&rectangle((1.0, 1.5), (-1.3, 1.4)), (0.5, 1.5), lean);
    ([prism, ramp, bar], lean)
}

/// A block over half the prism of [`on_a_ramps_front`].
fn over_half_the_prism() -> crate::AtRestBody<f64> {
    let plan = rectangle((1.35, 1.6), (-6.4, -5.6));
    leaning(&plan, (0.3, 0.9), (0.0, 0.0))
}

/// **An edge that only ends on a face's corner, at a slight angle, is not
/// recorded as lying in that face**: a prism lies by an edge on the front of a
/// ramp of 5 degrees, and a bar of the same lean goes through both. What a block
/// over half the prism has in common with the result is then asked for; its
/// volume is that of the members' level slices, summed apart from the kernel.
///
/// Red, `CarryRefused`, where the prism's edge beneath the ramp, which is
/// within the zero of its bottom's plane for some `11ε` before it ends at a
/// corner of that bottom, takes a record that it lies there: the next operation
/// refuses on it.
#[test]
fn an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there() {
    let ([prism, ramp, bar], _) = on_a_ramps_front();
    let at = joined(&[&prism, &ramp, &bar], "the ramp");
    let common = held(crate::intersect(
        &at,
        &over_half_the_prism(),
        Tol::witness(),
    ));
    let near = |v: &f64| (v - 0.014_095_33).abs() < 1e-6;
    assert!(common.as_ref().is_ok_and(near), "{common:?}");
}

/// **And with a shorter ramp in the first and a block at their foot**: the
/// block over half the prism joins the result, is cut from it and is met with
/// it, and the three volumes agree.
#[test]
fn an_edge_that_ends_on_a_ramps_corner_leaves_the_next_operation_whole() {
    let tol = Tol::witness();
    let ([prism, ramp, bar], lean) = on_a_ramps_front();
    let shorter = leaning(&rectangle((1.2, 1.9), (-0.6, 0.0)), (0.5, 1.6), lean);
    let foot = leaning(&rectangle((0.0, 3.0), (0.0, 2.0)), (0.0, 1.0), (0.0, 0.0));
    let at = joined(&[&prism, &ramp, &shorter, &bar, &foot], "the ramps");
    let tool = over_half_the_prism();
    let both = volume(&at) + volume(&tool);
    let all = held(crate::union(&at, &tool, tol)).expect("the union");
    let common = held(crate::intersect(&at, &tool, tol)).expect("the common part");
    let less = held(crate::subtract(&at, &tool, tol)).expect("the rest");
    assert!((all + common - both).abs() < 1e-5, "{all} {common}");
    assert!((less + common - volume(&at)).abs() < 1e-5, "{less}");
}

/// **A ridge that rests on a brick, and loses the side it leaves over, is
/// refused by its record**: the ridge starts half a zero band beneath the
/// brick's top, `50ε` inside its side, and rises over that side; a second brick,
/// flush with the first, takes the side away. On the one top that is left the
/// ridge comes off the plane over the face, so its record is stale, and the
/// union that makes the two tops one is refused, whichever brick comes last.
///
/// Red where that union builds, or is refused for another reason.
#[test]
fn a_ridge_whose_side_goes_away_is_refused_by_its_record() {
    let orders = [[0, 1, 2], [0, 2, 1]];
    assert_eq!(refused_by_the_ridges_record(&orders), orders);
}

/// **And so where a brick comes first and the ridge second**. Where the bricks
/// are one before the ridge comes, the union holds the volumes of its members
/// and leaves the census nothing to report.
#[test]
fn a_ridge_whose_side_goes_away_is_refused_unless_the_bricks_are_one_first() {
    let first = refused_by_the_ridges_record(&[[1, 0, 2], [1, 2, 0], [2, 0, 1]]);
    assert_eq!(first, [[1, 0, 2], [2, 0, 1]], "a brick comes last");
}

/// Those of `orders` in which joining the ridge's bar (`0`) and the two bricks
/// is refused by a stale record. In the others every union holds its members'
/// volumes, and leaves the census nothing to report.
#[track_caller]
fn refused_by_the_ridges_record(orders: &[[usize; 3]]) -> Vec<[usize; 3]> {
    use crate::CarryRefusal;
    let tol = Tol::witness();
    let brick = crate::test_support_fixtures::brick::<f64>;
    let unit = (0.0, 1.0);
    let of = [
        (bar_over_the_plane(50.0, -50.0, -1.0), 0.0045),
        (brick(unit, unit, unit, tol), 1.0),
        (brick((-1.0, 0.0), unit, unit, tol), 1.0),
    ]
    .map(|(b, v)| {
        (
            crate::finish(crate::Built::of(b), tol).expect("finished"),
            v,
        )
    });
    let (mut wrong, mut stale) = (Vec::new(), Vec::new());
    for &order in orders {
        let (mut at, mut owed) = of[order[0]].clone();
        for &next in &order[1..] {
            let (member, its) = &of[next];
            owed += its;
            match crate::union(&at, member, tol) {
                Ok(crate::BooleanResult::Body(got)) => at = got.body,
                Err(crate::BooleanError::CarryRefused {
                    refusal: CarryRefusal::Stale { .. },
                    ..
                }) => {
                    stale.push(order);
                    break;
                }
                Err(crate::BooleanError::ResultInvalid { findings })
                    if format!("{findings:?}").contains("StaleContactDeclaration") =>
                {
                    stale.push(order);
                    break;
                }
                got => {
                    wrong.push(format!("{order:?}, joining {next}: {:?}", got.err()));
                    break;
                }
            }
            let holds = volume(&at);
            if (holds - owed).abs() > 1e-5 {
                wrong.push(format!("{order:?}, joining {next}: {holds}, not {owed}"));
            }
            if let Err(found) = crate::validate_pseudomanifold(&at, at.records(), tol) {
                wrong.push(format!("{order:?}, joining {next}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    stale
}
