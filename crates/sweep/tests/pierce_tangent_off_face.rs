//! **An edge tangent to a curved carrier where the face is not.** A
//! line edge of one operand touches the carrier of the other's curved
//! face at one point, and that point lies on a part of the carrier the
//! face does not hold: trimmed away by a lens's other sphere, or in the
//! mouth a 270° extrusion or revolution leaves open. The bodies are
//! disjoint, so every op builds, in both operand orders, against the
//! volumes of the operands computed here from their dimensions alone.
//! The brick is turned about the touching edge so that its two faces
//! through it leave the carrier at 45°: only the edge touches.
//!
//! The near-miss rows slide the touch across the lens's rim. Outside by
//! a few balls the touch is no event; inside it, it is a tangency of the
//! two boundaries, and refuses typed. Within the ball of the rim the
//! touch is not certified clear of the face's edge: a tangent edge that
//! crosses the rim's latitude reaches the face and refuses typed, while
//! one running along the rim never reaches it, since the face's box (its
//! chart rectangle) misses the edge's. The rows place the touch
//! by [`reach`], `√(2r·(zero + escalate))`: how far along a line tangent
//! to a carrier of radius `r` the line stays within the band of it.
//! The kernel's ball (`topo::boolean::face_reading::window_off_face`) is
//! `ℓ + |d(m)| + escalate` about the foot of a cluster's middle `m`,
//! `ℓ` the cluster's half-length in metres and `d(m)` its distance from
//! the carrier. The localization stops cutting near that same scale,
//! so the two agree to within a few percent for these poses (1.02 to
//! 1.04 across ε 1e-12, 1e-9 and 1e-6), and "three balls outside" and
//! "0.3 balls" straddle the kernel's own threshold at every band.
//!
//! The donut rows add the torus's inner side, where its reach is
//! `min(r, R − r)`, and a span whose middle lies on the torus axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI};

use geom_core::{Affine3, Band, Mat3, Point2, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, BooleanError, BooleanOp};

const R1: f64 = 1.0;
const R2: f64 = 0.8;
const D: f64 = 1.4;

/// A ball of radius `r` centred at `(0, y, 0)`, poled on y.
fn ball(r: f64, y: f64) -> Body<f64> {
    let b = sweep::test_support::revolved_about_y(
        vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
        Revolution::Full,
        Tol::witness(),
    );
    moved(&b, &Affine3::translation(Vec3::new(0.0, y, 0.0)))
}

fn moved(b: &Body<f64>, m: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(m, Tol::witness())).unwrap()
}

fn boolean(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
) -> Result<topo::BooleanResult<f64>, BooleanError> {
    let (a, b) = (
        &sweep::test_support::finished("operand A", a.clone(), Tol::witness()),
        &sweep::test_support::finished("operand B", b.clone(), Tol::witness()),
    );
    match op {
        BooleanOp::Union => topo::boolean::union(a, b, Tol::witness()),
        BooleanOp::Intersect => topo::boolean::intersect(a, b, Tol::witness()),
        BooleanOp::Subtract => topo::boolean::subtract(a, b, Tol::witness()),
    }
}

/// The boolean's body, `None` for an empty result; a refusal fails with
/// the payload.
fn built(op: BooleanOp, a: &Body<f64>, b: &Body<f64>) -> Option<Body<f64>> {
    boolean(op, a, b)
        .unwrap_or_else(|e| panic!("{op:?} refused: {e:?}"))
        .body()
        .map(|b| (*b.body).clone())
}

/// The lens `ball(R1, 0) ∩ ball(R2, D)`. Its unit-sphere face is the cap
/// above the radical plane `y = RIM`.
fn lens() -> Body<f64> {
    built(BooleanOp::Intersect, &ball(R1, 0.0), &ball(R2, D)).expect("the lens")
}

/// The height of the lens's rim, the radical plane of its two spheres.
const RIM: f64 = (D * D + R1 * R1 - R2 * R2) / (2.0 * D);

/// The volume of a spherical cap of height `h` on a sphere of radius `r`.
fn cap_volume(r: f64, h: f64) -> f64 {
    PI * h.powi(2) * (3.0 * r - h) / 3.0
}

fn lens_volume() -> f64 {
    cap_volume(R1, R1 - RIM) + cap_volume(R2, R2 - (D - RIM))
}

/// The brick `[−h, h] × [0, w] × [0, w]` carried so that its x edge at
/// the origin runs along `along` through `at`, its faces through that
/// edge leaving along `(n ± m)/√2`: at 45° to the plane of `along` and
/// `m`, on `n`'s side of it. Volume `2h·w²`.
fn edge_brick(
    (h, w): (f64, f64),
    at: Vec3<f64>,
    along: Vec3<f64>,
    n: Vec3<f64>,
    m: Vec3<f64>,
) -> Body<f64> {
    let (s1, s2) = ((n + m) * FRAC_1_SQRT_2, (n - m) * FRAC_1_SQRT_2);
    let (s1, s2) = if along.cross(s1).dot(s2) > 0.0 {
        (s1, s2)
    } else {
        (s2, s1)
    };
    let brick = sweep::test_support::brick((-h, h), (0.0, w), (0.0, w), Tol::witness());
    moved(
        &brick,
        &Affine3::from_parts(Mat3::from_cols(along, s1, s2), at),
    )
}

/// A brick of half-length `h` whose edge touches the unit sphere at
/// polar angle `theta` from `+y` in the plane `x = 0`, along x, leaving
/// outward: it holds the closed half-space beyond that tangent plane,
/// which meets the unit ball at the touch alone.
fn brick_touching_unit_sphere(h: f64, theta: f64) -> Body<f64> {
    let n = Vec3::new(0.0, theta.cos(), theta.sin());
    let m = Vec3::new(0.0, -theta.sin(), theta.cos());
    edge_brick((h, 1.0), n, Vec3::new(1.0, 0.0, 0.0), n, m)
}

/// Every tier of validation, a closed tessellation, then the volume
/// against `want` through the kernel's mass properties (exact on
/// closed-form faces), to 1e-9 of the result floored at unit scale.
fn assert_body(label: &str, body: &Body<f64>, want: f64) {
    let tol = Tol::witness();
    assert_eq!(topo::validate(body), Ok(()), "{label}: validate");
    assert_eq!(
        topo::validate_closed(body),
        Ok(()),
        "{label}: validate_closed"
    );
    assert_eq!(
        topo::validate_geometric(body, tol),
        Ok(()),
        "{label}: validate_geometric"
    );
    let m = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-3,
        tol,
    )
    .unwrap_or_else(|e| panic!("{label}: tessellates, got {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&m),
        Ok(()),
        "{label}: a closed manifold mesh"
    );
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap_or_else(|e| panic!("{label}: mass properties, got {e:?}"));
    assert_eq!(
        p.enclosure.volume_pad, 0.0,
        "{label}: closed-form faces only"
    );
    assert!(
        (p.enclosure.volume - want).abs() <= 1e-9 * want.max(1.0),
        "{label}: volume {} against the closed form {want}",
        p.enclosure.volume
    );
}

/// Every op in both operand orders on disjoint operands of volumes `va`,
/// `vb`: the union is both, the intersection empty, each difference its
/// minuend.
fn assert_every_op_apart(label: &str, a: &Body<f64>, b: &Body<f64>, (va, vb): (f64, f64)) {
    for (op, x, y, want) in [
        (BooleanOp::Union, a, b, va + vb),
        (BooleanOp::Union, b, a, va + vb),
        (BooleanOp::Intersect, a, b, 0.0),
        (BooleanOp::Intersect, b, a, 0.0),
        (BooleanOp::Subtract, a, b, va),
        (BooleanOp::Subtract, b, a, vb),
    ] {
        let name = format!("{label}: {op:?}");
        match built(op, x, y) {
            Some(out) => assert_body(&name, &out, want),
            None => assert!(want == 0.0, "{name}: empty against {want}"),
        }
    }
}

const OPS: [BooleanOp; 3] = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];

/// Every op in both operand orders refuses, and `expect` holds of each
/// refusal.
fn assert_every_op_refuses(
    label: &str,
    a: &Body<f64>,
    b: &Body<f64>,
    expect: fn(&BooleanError) -> bool,
) {
    for op in OPS {
        for (order, x, y) in [("A·B", a, b), ("B·A", b, a)] {
            match boolean(op, x, y) {
                Err(e) => assert!(expect(&e), "{label} {op:?} {order}: got {e:?}"),
                Ok(_) => panic!("{label} {op:?} {order}: built across a touch it cannot clear"),
            }
        }
    }
}

fn pierce_refusal(e: &BooleanError) -> bool {
    matches!(e, BooleanError::CurvedPierceUnsupported { .. })
}

/// The radius of the ball about a touch on a carrier of radius `r`.
fn reach(r: f64) -> f64 {
    let band = Band::linear(Tol::witness()).unwrap();
    (2.0 * r * (band.zero() + band.escalate())).sqrt()
}

/// **Sphere, the item's pose.** The brick `[−1, 1] × [−2, −1] × [0, 1]`
/// has its edge `y = −1, z = 0` tangent to the unit sphere at
/// `(0, −1, 0)`, far below the lens's unit-sphere face.
#[test]
fn a_brick_edge_tangent_to_the_lens_sphere_below_its_face_builds() {
    let brick: Body<f64> =
        sweep::test_support::brick((-1.0, 1.0), (-2.0, -1.0), (0.0, 1.0), Tol::witness());
    assert_every_op_apart("lens, brick", &lens(), &brick, (lens_volume(), 2.0));
}

/// **Sphere, only the edge touching.** The turned brick touches the unit
/// sphere at polar angle `π/2`, on the equator, which the lens's face
/// (above the rim) does not reach.
#[test]
fn a_turned_brick_touching_the_lens_sphere_by_its_edge_alone_builds() {
    let brick = brick_touching_unit_sphere(0.5, PI / 2.0);
    assert_every_op_apart("lens, turned brick", &lens(), &brick, (lens_volume(), 1.0));
}

/// The polar angle of the lens's rim on the unit sphere.
fn rim_angle() -> f64 {
    (RIM / R1).acos()
}

/// **Each lens cap's cover is its zone**, from the rim to its own
/// pole, not its ball: the box the rows below lean on. Each cap is one
/// face whose loop is the rim and its seam out to the pole tip and
/// back, which the cover's chart window reads through the pole
/// (`topo::cover::bounded_chart_window`).
#[test]
fn each_lens_caps_cover_is_its_zone() {
    let band = Band::linear(Tol::witness()).unwrap();
    let slack = 1e-6 + 8.0 * Tol::witness().eps();
    let lens = lens();
    let mut caps = 0;
    for (face, _) in lens.faces() {
        let Ok(geom::Surface::Sphere { frame, radius }) = lens.face_surface(face).cloned() else {
            continue;
        };
        caps += 1;
        let radius = radius.get();
        let b = lens.face_cover(face, band).unwrap().aabb(0.0);
        let (lo, hi) = if frame.origin().y < RIM {
            (RIM, R1)
        } else {
            (D - radius, RIM)
        };
        assert!(
            b.min_y >= lo - slack && b.max_y <= hi + slack,
            "the radius-{radius} cap's cover y ∈ [{}, {}], its zone [{lo}, {hi}]",
            b.min_y,
            b.max_y
        );
    }
    assert_eq!(caps, 2, "the lens has two sphere caps");
}

/// **Just outside the face, clear of its rim by three balls**: no event.
#[test]
fn a_touch_just_outside_the_lens_face_builds() {
    let brick = brick_touching_unit_sphere(0.25, rim_angle() + 3.0 * reach(R1));
    assert_every_op_apart("lens, brick outside", &lens(), &brick, (lens_volume(), 0.5));
}

/// **Just inside the face**: the brick's edge touches the lens's own
/// boundary, which the crossing layer cannot represent, and it refuses
/// at the pierce.
#[test]
fn a_touch_just_inside_the_lens_face_refuses() {
    let brick = brick_touching_unit_sphere(0.25, rim_angle() - 3.0 * reach(R1));
    assert_every_op_refuses("lens, brick inside", &lens(), &brick, pierce_refusal);
}

/// **Outside the face, 0.3 balls from its rim, the edge along the
/// rim**: the touch's ball reaches the rim, so the face is not cleared
/// of it (`topo::boolean::face_reading::window_off_face`), but the pair never
/// reaches that door. The face holds the cap `y ≥ RIM`, and its box is
/// its chart rectangle (`topo::cover::bounded_chart_window`), floored
/// at `RIM − pad`, `pad = escalate + 2·zero` (the sweep's). The edge
/// runs along x at `y = cos θ`, θ the rim's angle plus `0.3·reach`, so
/// it lies `RIM − cos θ ≈ sin(rim)·0.3·reach ≈ 0.168·reach` below the
/// cap: 7.9e-7, 2.5e-5 and 7.9e-4 at ε 1e-12, 1e-9 and 1e-6, against
/// pads of 1.2e-11, 1.2e-8 and 1.2e-5. That is 65 pads or more, and the
/// two boxes spend two. The sweep's box cull drops the pair. The ball,
/// about `1.03·reach`, is wider than the gap, but the cull clears the
/// EDGE, and every point where the span can meet the carrier is a
/// point of the edge. The brick holds the half-space beyond the tangent
/// plane, which meets the unit ball at the touch alone, outside the
/// lens, so the operands are disjoint and every op builds.
#[test]
fn a_touch_outside_the_lens_face_within_reach_of_its_rim_along_it_builds() {
    let theta = rim_angle() + 0.3 * reach(R1);
    let band = Band::linear(Tol::witness()).unwrap();
    let pad = topo::test_support::sweep_pad(band);
    assert!(
        RIM - theta.cos() >= 60.0 * pad,
        "the edge's gap below the cap, {}, against the pad {pad}",
        RIM - theta.cos()
    );
    let brick = brick_touching_unit_sphere(0.25, theta);
    assert_every_op_apart(
        "lens, brick at the rim",
        &lens(),
        &brick,
        (lens_volume(), 0.5),
    );
}

/// **The same touch, its edge turned 45° across the rim's latitude**:
/// the edge's box now spans the rim, so the pair reaches the pierce,
/// whose ball about the touch the rim reaches, and the sweep of the
/// brick's edges refuses there. (Swept the other way, the lens's edges
/// against the brick's faces stop first at a containment escalation.)
#[test]
fn a_touch_outside_the_lens_face_within_reach_of_its_rim_across_it_refuses() {
    let theta = rim_angle() + 0.3 * reach(R1);
    let n = Vec3::new(0.0, theta.cos(), theta.sin());
    let m = Vec3::new(0.0, -theta.sin(), theta.cos());
    let along = (Vec3::new(1.0, 0.0, 0.0) + m) * FRAC_1_SQRT_2;
    let brick = edge_brick((0.25, 1.0), n, along, n, n.cross(along));
    for op in OPS {
        match boolean(op, &brick, &lens()) {
            Err(e) => assert!(
                pierce_refusal(&e),
                "lens, turned brick at the rim {op:?}: got {e:?}"
            ),
            Ok(_) => {
                panic!("lens, turned brick at the rim {op:?}: built across a touch it cannot clear")
            }
        }
    }
}

/// A 270° sector of the unit disc, its mouth the quadrant `x > 0, y < 0`.
fn pac_man() -> Vec<(Point2<f64>, f64)> {
    let bulge = (3.0 * PI / 8.0).tan();
    vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), bulge),
        (Point2::new(0.0, -1.0), 0.0),
    ]
}

/// **Cylinder.** The unit 270° extrusion `z ∈ [0, 2]` of [`pac_man`],
/// and a turned brick whose edge touches the wall's carrier at azimuth
/// −45°, height 1: in the mouth, where the wall's box reaches.
#[test]
fn a_brick_edge_tangent_to_a_wall_in_its_mouth_builds() {
    let tol = Tol::witness();
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(pac_man())])
        .validate(tol)
        .unwrap();
    let sector = extrude(
        &profile,
        Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    let c = FRAC_1_SQRT_2;
    let n = Vec3::new(c, -c, 0.0);
    let brick = edge_brick(
        (0.3, 1.0),
        n + Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(c, c, 0.0),
        n,
        Vec3::new(0.0, 0.0, 1.0),
    );
    assert_every_op_apart("sector, brick", &sector, &brick, (1.5 * PI, 0.6));
}

/// The revolution about y, through `sweep`, of the disc of radius `r`
/// about `(big, 0)`: the donut `R = big`, `r` with its mouth the
/// azimuths past `sweep` from `+x` (towards `−z`). Volume
/// `sweep·π·r²·big`.
fn donut(sweep: f64, big: f64, r: f64) -> Body<f64> {
    let tol = Tol::witness();
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(big, -r), 1.0),
            (Point2::new(big, r), 1.0),
        ])],
    )
    .validate(tol)
    .unwrap();
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Partial(sweep),
        tol,
    )
    .unwrap()
    .body
    .into_body()
}

/// **Torus.** The 270° revolution of the donut (`R = 2`, `r = 1/2`)
/// about y, and a turned brick whose edge grazes the torus on its outer
/// equator in the mouth. The line × torus quartic answers a graze as an
/// uncertain count, which the localization reads.
#[test]
fn a_brick_edge_grazing_a_torus_in_its_mouth_builds() {
    let c = FRAC_1_SQRT_2;
    let n = Vec3::new(c, 0.0, c);
    let brick = edge_brick(
        (0.5, 1.0),
        n * 2.5,
        Vec3::new(-c, 0.0, c),
        n,
        Vec3::new(0.0, 1.0, 0.0),
    );
    let donut_volume = 1.5 * PI * PI * 0.5f64.powi(2) * 2.0;
    assert_every_op_apart(
        "donut, brick",
        &donut(1.5 * PI, 2.0, 0.5),
        &brick,
        (donut_volume, 1.0),
    );
}

/// **Torus, its inner side.** The same donut, and a slim brick in its
/// mouth whose edge, along y, touches the tube on its INNER equator
/// from the hole, where the carrier's curvature about the axis has the
/// other sign and its reach is `min(r, R − r)`.
#[test]
fn a_brick_edge_touching_a_torus_inner_equator_in_its_mouth_builds() {
    let c = FRAC_1_SQRT_2;
    let n = Vec3::new(c, 0.0, c);
    let brick = edge_brick(
        (0.25, 0.3),
        n * 1.5,
        Vec3::new(0.0, 1.0, 0.0),
        -n,
        Vec3::new(-c, 0.0, c),
    );
    let donut_volume = 1.5 * PI * PI * 0.5f64.powi(2) * 2.0;
    assert_every_op_apart(
        "donut, inner equator",
        &donut(1.5 * PI, 2.0, 0.5),
        &brick,
        (donut_volume, 0.5 * 0.09),
    );
}

/// **Torus, two touches over its axis.** A quarter donut and a long
/// brick whose edge runs over the torus's top through the axis, at the
/// tube's height, in the three quarters the donut leaves open: the edge
/// touches the carrier twice, at `±R` along it, both off the face, and
/// its span's middle lies on the axis, where the carrier's foot is
/// undefined.
#[test]
fn a_brick_edge_over_a_quarter_donuts_axis_touching_it_twice_builds() {
    let c = FRAC_1_SQRT_2;
    let along = Vec3::new(c, 0.0, c);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let brick = edge_brick((3.0, 0.5), up * 0.5, along, up, along.cross(up));
    let donut_volume = 0.5 * PI * PI * 0.5f64.powi(2) * 2.0;
    assert_every_op_apart(
        "quarter donut, edge over the axis",
        &donut(0.5 * PI, 2.0, 0.5),
        &brick,
        (donut_volume, 6.0 * 0.25),
    );
}

/// **A circle edge.** A coin of radius 0.3 and thickness 0.5 on the x
/// axis, its rim at `x = 0` centred `(0, −1.3, 0)`: that rim circle
/// touches the unit sphere at `(0, −1, 0)`, below the lens's face, and
/// the circle × sphere door answers the tangency as uncertain.
#[test]
fn a_rim_circle_tangent_to_the_lens_sphere_below_its_face_builds() {
    let tol = Tol::witness();
    let r = 0.3;
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![
            profile::circle(Point2::new(0.0, -1.3), r, tol)
                .unwrap()
                .into(),
        ],
    )
    .validate(tol)
    .unwrap();
    let rod = extrude(
        &profile,
        Extrusion::Distance {
            depth: 0.5,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    // A quarter about y carries `(x, y, z)` to `(z, y, −x)`.
    let coin = moved(
        &rod,
        &Affine3::rotation_about_axis(
            geom_core::Point3::origin(),
            Vec3::new(0.0, 1.0, 0.0),
            PI / 2.0,
        ),
    );
    assert_every_op_apart(
        "lens, coin",
        &lens(),
        &coin,
        (lens_volume(), PI * r * r * 0.5),
    );
}
