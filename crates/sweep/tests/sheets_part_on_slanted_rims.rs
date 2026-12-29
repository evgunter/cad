//! **Tangent walls whose rims cross on the tangent ruling**: an inner
//! rod (radius 1 about `(1, 0)`) and an outer one (radius 2 about the
//! origin), tangent inside one another along `x = 2, y = 0`, each cut
//! by a plane through `(2, 0, 0)`. Where the cut rims cross there, the
//! two walls leave the point to either side of the rims and part
//! (`topo::boolean::reduce` `sheets_part`), so both rims split there.
//! A cut plane slanted about the x axis makes that rim an ellipse; two
//! slanted the same way about it, two ellipses in two planes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::k_stats::Bracket;
use geom_core::{Affine3, Arc2, Point2, Point3, Sign, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;
use topo::boolean::{BooleanError, BooleanOp, BooleanResult, SweepStrategy, boolean_op_with};

fn tol() -> Tol {
    Tol::witness()
}

/// The rods' extent below and above the cuts.
const H: f64 = 3.0;

/// A rod of radius `r` about `(cx, 0)`, `z ∈ [−H, H]`, its two vertices
/// at `±y`, off the tangent ruling.
fn rod(r: f64, cx: f64) -> Body<f64> {
    let rim = RawLoop::new((0..2).map(|k| {
        let at = FRAC_PI_2 + PI * f64::from(k);
        (
            Point2::new(cx + r * at.cos(), r * at.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, 0.0),
                radius: r,
                sweep: PI,
            }),
        )
    }));
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let body = extrude(
        &profile,
        Extrusion::straight(2.0 * H, ExtrudeSide::Along),
        tol(),
    )
    .unwrap()
    .body;
    let lift = Affine3::translation(Vec3::new(0.0, 0.0, -H));
    topo::transform_rigid(&body, &geom_core::test_support::rigid(&lift, tol())).unwrap()
}

/// `body` cut below (`below`) or above the plane `z = y·tan(tilt)`.
fn cut(body: &Body<f64>, tilt: f64, below: bool) -> Body<f64> {
    let z = if below { (-10.0, 0.0) } else { (0.0, 10.0) };
    let brick = sweep::test_support::brick((-10.0, 10.0), (-10.0, 10.0), z, tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), tilt);
    let half =
        topo::transform_rigid(&brick, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    match op(BooleanOp::Intersect, body, &half) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("cutting a rod at tilt {tilt}: {other:?}"),
    }
}

fn op(o: BooleanOp, a: &Body<f64>, b: &Body<f64>) -> Result<BooleanResult<f64>, BooleanError> {
    let a = topo::test_support::finished("a", a.clone(), tol());
    let b = topo::test_support::finished("b", b.clone(), tol());
    boolean_op_with(o, &a, &b, SweepStrategy::Realized, tol())
}

/// The inner rod below `z = y·tan(t_a)` and the outer above
/// `z = y·tan(t_b)`, their rims crossing at `(2, 0, 0)`: a circle where
/// a tilt is zero, an ellipse elsewhere, in two planes where the tilts
/// differ.
fn rims(t_a: f64, t_b: f64) -> (Body<f64>, Body<f64>) {
    (
        cut(&rod(1.0, 1.0), t_a, true),
        cut(&rod(2.0, 0.0), t_b, false),
    )
}

/// `o` on `x` and `y`, with the signs `topo::TouchSheetsRead::Part` decided
/// on the way, in decision order.
fn op_reading_the_parting(
    o: BooleanOp,
    x: &Body<f64>,
    y: &Body<f64>,
) -> (Result<BooleanResult<f64>, BooleanError>, Vec<Sign>) {
    let bracket = Bracket::open();
    let got = op(o, x, y);
    let parted = bracket
        .finish()
        .verdicts
        .iter()
        .filter(|v| v.predicate == topo::TouchSheetsRead::Part.erased())
        .map(|v| v.sign)
        .collect();
    (got, parted)
}

/// The ops on [`rims`] at `(t_a, t_b)`, each held to its closed form,
/// tiers 1–3′; and each read
/// as the walls parting at the crossing, once.
///
/// `A` is `3π`, `B` is `12π`: each plane's `y`-moment vanishes on its
/// disc. They share the part of `A`'s disc between the two planes, on
/// the side where `B`'s dips below `A`'s: `∫|y|·|tan t_a − tan t_b|`
/// over a half disc, `(2/3)|tan t_a − tan t_b|`. The walls part there:
/// each leaves the crossing away from the other, about the ruling, so
/// `topo::TouchSheetsRead::Part` reads Negative. With `A` first the sweep
/// reads `A`'s rim against `B`'s wall, bounded there by `B`'s rim; with
/// `B` first, the other way about.
fn builds_at_its_closed_form((t_a, t_b): (f64, f64), ops: &[(BooleanOp, &str)]) {
    let (a, b) = rims(t_a, t_b);
    let shared = 2.0 / 3.0 * (t_a.tan() - t_b.tan()).abs();
    let (va, vb) = (3.0 * PI, 12.0 * PI);
    for &(o, name) in ops {
        let (closed, x, y) = match name {
            "A−B" => (va - shared, &a, &b),
            "A∩B" => (shared, &a, &b),
            "A∪B" => (va + vb - shared, &a, &b),
            "B−A" => (vb - shared, &b, &a),
            _ => panic!("no row {name}"),
        };
        let what = format!("tilts ({t_a}, {t_b}) {name}");
        let (got, parted) = op_reading_the_parting(o, x, y);
        assert_eq!(parted, [Sign::Negative], "{what}: the walls' parting");
        let res = match got {
            Ok(BooleanResult::Body(res)) => res,
            other => panic!("{what}: {other:?}"),
        };
        let body = &res.body;
        topo::validate(body).unwrap_or_else(|e| panic!("{what}: tier 1: {e:?}"));
        topo::validate_closed(body).unwrap_or_else(|e| panic!("{what}: tier 2: {e:?}"));
        topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
        let m = topo::test_support::pinned_volume(&what, body, tol());
        assert!(
            (m.volume - closed).abs() <= m.volume_pad + 1e-9 * closed,
            "{what}: volume {} ± {} against the closed form {closed}",
            m.volume,
            m.volume_pad
        );
        topo::validate_pseudomanifold(body, res.contacts(), tol())
            .unwrap_or_else(|e| panic!("{what}: tier 3′: {e:?}"));
    }
}

/// **The walls part where an ellipse rim crosses a wall's ellipse rim**
/// in another plane (tilts `(0.2, 0.5)`), read with the crossing rim's
/// operand first; the body builds at its closed form, tiers 1–3′.
#[test]
fn an_ellipse_rim_crossing_a_walls_ellipse_rim_reads_the_walls_parting() {
    builds_at_its_closed_form((0.2, 0.5), &[(BooleanOp::Subtract, "A−B")]);
}

/// **The other handedness builds too**: tilts `(0.5, 0.2)`, `tan t_a >
/// tan t_b`, so the two rims share the half of `A`'s disc at `y > 0`
/// and `B`'s section arc leaves the pinch along the tangent of the rim
/// its corner arrives on, A∖B at its closed form, tiers 1–3′.
#[test]
fn a_rim_crossing_with_the_inner_plane_steeper_builds() {
    builds_at_its_closed_form((0.5, 0.2), &[(BooleanOp::Subtract, "A−B")]);
}

/// **Every op, both handednesses**: a flat rim against a slanted one
/// and two rims in two planes, each with `tan t_a` below `tan t_b` and
/// above it, up to their near-equality at `(0.45, 0.5)` and
/// `(0.5, 0.45)`. Every body passes tiers 1–3′ at its closed form; on
/// `A ∪ B` and `B ∖ A` tier 3′ reads the coplanar touch of `B`'s rim and
/// the section arc, placed by the curve-pair reader.
#[test]
fn rims_crossing_on_tangent_walls_build_every_op() {
    for tilts in [
        (0.0, 0.3),
        (0.0, 1.0),
        (0.2, 0.5),
        (-0.3, 0.6),
        (0.45, 0.5),
        (0.0, -0.5),
        (0.3, -0.4),
        (0.5, 0.2),
        (0.5, 0.45),
    ] {
        builds_at_its_closed_form(
            tilts,
            &[
                (BooleanOp::Subtract, "A−B"),
                (BooleanOp::Intersect, "A∩B"),
                (BooleanOp::Union, "A∪B"),
                (BooleanOp::Subtract, "B−A"),
            ],
        );
    }
}

/// **Whether the rods' walls in `body` lie on the two sides of `B`'s cut
/// `z = y·tan(t_b)`**, `A`'s nowhere over it and `B`'s nowhere under it, and
/// meet on it at the crossing `(2, 0, 0)` alone. Read apart from the kernel's
/// own readings, from points of the walls' edges: a wall is straight along
/// `z`, so its height over the plane is greatest and least on its edges.
fn walls_either_side_of_bs_cut(body: &Body<f64>, t_b: f64) -> bool {
    // Two of the narrowest ε: the edges on the cut are on it to a rounding.
    let fuzz = 2.0 * tol().eps();
    let mut sampled = [0, 0];
    let mut apart = true;
    for (_, edge) in body.edges() {
        let c = body
            .get_curve_geom(edge.curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = c.params();
        for he in [edge.he_plus, edge.he_minus] {
            let surface = body
                .get_face(body.face_of_half_edge(he).unwrap())
                .unwrap()
                .surface;
            let Ok(geom::Surface::Cylinder { radius, .. }) = body.get_surface(surface) else {
                continue;
            };
            let inner = radius.get() < 1.5;
            for k in 0..=200 {
                let p = c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 200.0);
                let over = p.z - p.y * t_b.tan();
                sampled[usize::from(inner)] += 1;
                apart &= if inner { over <= fuzz } else { over >= -fuzz };
                // On the plane, a point of `A`'s wall is on `B`'s cylinder
                // only at the crossing: `4 − x² − y² = 2(2 − x)` on `A`'s.
                if inner && over.abs() <= fuzz && (p - Point3::new(2.0, 0.0, 0.0)).norm() > 1e-3 {
                    apart &= p.x.hypot(p.y) < 2.0;
                }
            }
        }
    }
    assert!(
        sampled.iter().all(|&n| n > 0),
        "both rods' walls: {sampled:?}"
    );
    apart
}

/// **No body at the crossing rims is told it crosses.** Every op of
/// [`rims_crossing_on_tangent_walls_build_every_op`], each solid asked
/// the embedding question at the census door's budgets. In `B ∖ A` and
/// `A ∪ B` a face of each rod shares the crossing `(2, 0, 0)` alone with
/// a face of the other, and beside it the two are within the band of
/// each other out to about `√(4·K·ε)`, where they are apart. Beside what
/// two faces share distance does not decide, so a pair of cells there is
/// the certificate's. `A ∖ B` and `A ∩ B` are `Embedded`, and so is `A ∪ B`
/// at seven of the nine tilts. Every other such body is refused at
/// that vertex, `Uncertified`, `Departure`. In `B ∖ A` it is a cap of `B` less `A`
/// against the wall its rim is tangent to: tier 3 keeps the rim's side, which may
/// certify the pair and does not, and refuses nothing (`topo::injective`'s
/// `into_corner_apart`).
///
/// `A ∪ B` is valid at every tilt, apart from the question: `A`'s wall ends
/// on the lower of the two cuts, so it lies nowhere over `B`'s, and `B`'s
/// wall lies nowhere under it ([`walls_either_side_of_bs_cut`]). The two meet
/// on that plane alone, where the rods' sections are tangent at the crossing,
/// one inside the other. `A`'s wall has a corner there, of its section by
/// `B`'s cut and of its own rim, and is read from the section, an ellipse
/// (`topo::injective`'s `tied_rims`), whether the other rim is straight in the
/// wall's chart, cut flat, or a second ellipse. At tilts (0.45, 0.5) and
/// (0.5, 0.45), and beside the row's own at (0, 0.004) and (0, 0.05), `A ∪ B` is
/// refused at a flat cap against a wall, and at (0, 1.3) at two pieces of `B`'s
/// cut cap
/// (`work/embedgate/the-crossing-rims-flat-cap-against-the-outer-wall-is-refused-at-tilts-a-corners-quadrant-leans-past.md`).
///
/// Red where distance reads a pair of cells beside the vertex: the
/// verifier finds two stations within the band about `3e-5` from it and
/// answers `Crosses(Coincidence)` on `B ∖ A`, a valid body, at every
/// tilt.
#[test]
fn no_body_at_the_crossing_rims_is_told_it_crosses() {
    // Pinned red at ε 1e-6: `B ∖ A` at tilts (0, 0.3) spends the pair
    // budget beside the shared vertex rather than refusing there
    // (`work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the crossing rims at ε 1e-6",
        &[
            "tilts (0, 0.3) B−A: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }",
            "a: FaceKey(4v1), b: FaceKey(6v7)",
        ],
        no_body_at_the_crossing_rims_is_told_it_crosses_as_written,
    );
}

fn no_body_at_the_crossing_rims_is_told_it_crosses_as_written() {
    use topo::clearance::{
        Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell,
        embedded,
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    for (t_a, t_b) in [
        (0.0, 0.3),
        (0.0, 1.0),
        (0.2, 0.5),
        (-0.3, 0.6),
        (0.45, 0.5),
        (0.0, -0.5),
        (0.3, -0.4),
        (0.5, 0.2),
        (0.5, 0.45),
    ] {
        let (a, b) = rims(t_a, t_b);
        for (o, name, x, y) in [
            (BooleanOp::Subtract, "A−B", &a, &b),
            (BooleanOp::Intersect, "A∩B", &a, &b),
            (BooleanOp::Union, "A∪B", &a, &b),
            (BooleanOp::Subtract, "B−A", &b, &a),
        ] {
            let what = format!("tilts ({t_a}, {t_b}) {name}");
            let res = match op(o, x, y) {
                Ok(BooleanResult::Body(res)) => res,
                other => panic!("{what}: {other:?}"),
            };
            // The union is valid at every tilt by where its walls lie. `B ∖ A`,
            // valid by another argument, has both walls over the cut.
            if matches!(name, "A∪B" | "B−A") {
                assert_eq!(
                    walls_either_side_of_bs_cut(&res.body, t_b),
                    name == "A∪B",
                    "{what}: the walls' sides of B's cut"
                );
            }
            let of = res.body.geometric();
            for (solid, _) in of.body().solids() {
                let faces = of.body().faces_of_solid(solid).unwrap_or_default();
                let verdict = embedded(
                    &of,
                    faces,
                    band,
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 1 << 16,
                    },
                )
                .verdict;
                println!("{what}: {verdict:?}");
                assert!(
                    !matches!(verdict, Embedding::Crosses(_)),
                    "{what} is valid, never told it crosses: {verdict:?}"
                );
                // Today's reading of each op, pinned: a move off it is a
                // re-measure, a move to `Crosses` the defect above.
                let at_the_vertex = matches!(
                    verdict,
                    Embedding::Refused(EngineRefusal::Uncertified {
                        shared: SharedCell::Vertex(_),
                        arm: CertificateArm::Departure,
                        ..
                    })
                );
                match name {
                    "A−B" | "A∩B" => assert!(
                        matches!(verdict, Embedding::Embedded),
                        "{what}: {verdict:?}"
                    ),
                    // At these two a flat cap stands 0.05 rad off a wall, less
                    // than a corner's quadrant leans.
                    "A∪B" if !matches!((t_a, t_b), (0.45, 0.5) | (0.5, 0.45)) => assert!(
                        matches!(verdict, Embedding::Embedded),
                        "{what}: {verdict:?}"
                    ),
                    // The pair refused there is the flat cap and a wall.
                    "A∪B" => {
                        let kinds = match &verdict {
                            Embedding::Refused(EngineRefusal::Uncertified { a, b, .. }) => [*a, *b]
                                .map(|k| {
                                    of.body()
                                        .faces()
                                        .find(|(f, _)| *f == k)
                                        .and_then(|(_, f)| of.body().get_surface(f.surface).ok())
                                        .map(|s| matches!(s, geom::Surface::Plane { .. }))
                                }),
                            _ => [None; 2],
                        };
                        let cap_and_wall =
                            matches!(kinds, [Some(true), Some(false)] | [Some(false), Some(true)]);
                        assert!(at_the_vertex && cap_and_wall, "{what}: {verdict:?}");
                    }
                    _ => assert!(at_the_vertex, "{what}: {verdict:?}"),
                }
            }
        }
    }
}

/// **Two slanted rims tangent on the ruling build at their touch.** The
/// inner rod below `z = y·tan t`, the outer above it: both rims are
/// ellipses in one plane, tangent at `(2, 0, 0)` (circles, cut flat).
/// The crossing layer places their touch, and the union and `A ∖ B`
/// build at their closed forms, tiers 3 and 3′.
#[test]
fn two_slanted_rims_tangent_on_the_ruling_build_at_their_touch() {
    for tilt in [0.0, 0.3] {
        let a = cut(&rod(1.0, 1.0), tilt, true);
        let b = cut(&rod(2.0, 0.0), tilt, false);
        let (va, vb) = (3.0 * PI, 12.0 * PI);
        for (o, name, closed) in [
            (BooleanOp::Union, "A∪B", va + vb),
            (BooleanOp::Subtract, "A−B", va),
        ] {
            let what = format!("tilt {tilt} {name}");
            let got = op(o, &a, &b);
            let res = match got {
                Ok(BooleanResult::Body(res)) => res,
                other => panic!("{what}: {other:?}"),
            };
            let body = &res.body;
            topo::validate_geometric(body, tol())
                .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
            topo::validate_pseudomanifold(body, res.contacts(), tol())
                .unwrap_or_else(|e| panic!("{what}: tier 3′: {e:?}"));
            let m = topo::test_support::pinned_volume(&what, body, tol());
            assert!(
                (m.volume - closed).abs() <= m.volume_pad + 1e-9 * closed,
                "{what}: volume {} ± {} against {closed}",
                m.volume,
                m.volume_pad
            );
        }
    }
}

/// **The bodies built at the slanted rims' touch are right point by
/// point.** [`two_slanted_rims_tangent_on_the_ruling_build_at_their_touch`]'s
/// union and `A ∖ B`, at tilts `0` and `0.3`, read by `point_in_solid`
/// against the operands' analytic membership: beside the touch at
/// `(2, 0, 0)` down to `10⁻⁵`, and across the rods. No point reads
/// wrong.
#[test]
fn the_bodies_at_the_slanted_rims_touch_read_right_point_by_point() {
    for tilt in [0.0f64, 0.3] {
        let a = cut(&rod(1.0, 1.0), tilt, true);
        let b = cut(&rod(2.0, 0.0), tilt, false);
        let k = tilt.tan();
        let in_a = |p: Point3<f64>| {
            ((p.x - 1.0).powi(2) + p.y.powi(2) < 1.0) && p.z < p.y * k && p.z.abs() < H
        };
        let in_b =
            |p: Point3<f64>| (p.x.powi(2) + p.y.powi(2) < 4.0) && p.z > p.y * k && p.z.abs() < H;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        for (o, name) in [(BooleanOp::Union, "A∪B"), (BooleanOp::Subtract, "A−B")] {
            let Ok(BooleanResult::Body(res)) = op(o, &a, &b) else {
                panic!("tilt {tilt} {name}: refused")
            };
            let mut samples = Vec::new();
            for &dx in &[-1e-2, -1e-3, -1e-5, 1e-5, 1e-3, 1e-2] {
                for &dy in &[-0.3, -1e-3, 0.0, 1e-3, 0.3] {
                    for &dz in &[-0.7, -1e-3, 1e-3, 0.7] {
                        samples.push(Point3::new(2.0 + dx, dy, dy * k + dz));
                    }
                }
            }
            for &x in &[-1.5, -0.5, 0.5, 1.0, 1.5, 1.9] {
                for &y in &[-1.2, -0.5, 0.0, 0.5, 1.2] {
                    for &dz in &[-1.0, -0.2, 0.2, 1.0] {
                        samples.push(Point3::new(x, y, y * k + dz));
                    }
                }
            }
            let mut wrong = Vec::new();
            for p in samples {
                let want = match name {
                    "A∪B" => in_a(p) || in_b(p),
                    _ => in_a(p) && !in_b(p),
                };
                match topo::point_in_solid(&res.body, p, band, tol()) {
                    Ok(topo::SolidContainment::In) if want => {}
                    Ok(topo::SolidContainment::Out) if !want => {}
                    Ok(topo::SolidContainment::In | topo::SolidContainment::Out) => wrong.push(p),
                    _ => {}
                }
            }
            assert!(wrong.is_empty(), "tilt {tilt} {name}: wrong at {wrong:?}");
        }
    }
}
