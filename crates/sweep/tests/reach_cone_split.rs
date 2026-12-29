//! The plane × cone split: a cone frustum cut by a plane meets its cone
//! in the exact `Ellipse` — the axis-normal `Circle` at its boundary —
//! and the halves are valid at every tier with the closed-form volumes.
//!
//! Two frusta, one per nappe of the stored cone: `revolve` stores the
//! NARROWING frustum's cone with its apex above it and its axis `+y`, so
//! that face sits on the mirror nappe (`v < 0`), and the WIDENING
//! frustum's apex below it, on the `v > 0` nappe. Every row runs both,
//! so both signs of the cone chart's nappe convention run — in the chart
//! image and in the chord's arc-side frame.
//!
//! Two volume oracles, independent of each other and of the kernel's
//! flux. A cut that stays inside the lateral face leaves an apex-side
//! piece that is the oblique cone over the section ellipse, minus the
//! small cone beyond the far cap: `(π/3)·A·b·|δ| − π/12`, with the
//! semi-axes in closed form. Every cut is also integrated slice by slice
//! (a disk segment per height, Simpson), which needs no ellipse at all
//! and covers the cuts that cross a cap.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::revolve_common::{axis_y, validated};
use geom::Curve3;
use geom_brep::{EdgeDescription, Pcurve};
use geom_core::{Band, Point2, Point3, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::{Revolution, revolve};
use topo::splitting::{SplitError, SplitFinishError, SplitPart, SplitPlane, SplitResult, split};
use topo::{Body, JoinError, ValidationError, validate, validate_closed, validate_geometric};

/// The cone's half-angle: the radius changes by 1/2 per unit height.
pub(crate) fn alpha() -> f64 {
    0.5f64.atan()
}

/// One frustum of height 1 between radii 1 and 1/2 about `+y`.
pub(crate) struct Frustum {
    pub(crate) body: Body<f64>,
    /// The radius at height `y`.
    pub(crate) r: fn(f64) -> f64,
    /// The cone's apex height.
    apex_y: f64,
}

pub(crate) fn revolved(pts: &[(f64, f64)]) -> Body<f64> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// Narrowing upward: apex at `y = 2`, the face on the mirror nappe.
pub(crate) fn narrowing() -> Frustum {
    Frustum {
        body: revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
        r: |y| 1.0 - y / 2.0,
        apex_y: 2.0,
    }
}

/// Widening upward: apex at `y = −1`, the face on the `v > 0` nappe.
pub(crate) fn widening() -> Frustum {
    Frustum {
        body: revolved(&[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        r: |y| 0.5 + y / 2.0,
        apex_y: -1.0,
    }
}

/// `π·h/3·(R² + R·r + r²)` at `h = 1`, `R = 1`, `r = 1/2`.
pub(crate) const FRUSTUM_VOLUME: f64 = 7.0 * PI / 12.0;

/// A cut normal minted the way a caller holding a direction mints one.
pub(crate) fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
    let band = Band::linear(Tol::witness()).expect("the witness tolerance forms a band");
    UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).expect("a cut normal has a length")
}

/// The plane through `(0, qy, 0)` with normal `(sin φ, cos φ, 0)`.
fn plane(phi: f64, qy: f64) -> SplitPlane<f64> {
    SplitPlane {
        origin: Point3::new(0.0, qy, 0.0),
        normal: unit(Vec3::new(phi.sin(), phi.cos(), 0.0)),
    }
}

fn vol(b: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished("the measured body", b.clone(), Tol::witness()),
        Tol::witness(),
    )
    .volume
}

/// The volume of the solid of revolution `r(y)`, `y ∈ [0, 1]`, on the
/// positive side of `plane(phi, qy)` — integrated slice by slice: at
/// height `y` the slice is a disk of radius `r` cut by the line
/// `x = d`, and the side kept is `x > d` (or the whole disk / nothing).
fn slice_oracle(r_of: fn(f64) -> f64, phi: f64, qy: f64) -> f64 {
    past_line(r_of, |y| (qy - y) * phi.cos() / phi.sin())
}

/// The volume of the solid of revolution `r(y)`, `y ∈ [0, 1]`, past the
/// line `x = d(y)` of each slice.
pub(crate) fn past_line(r_of: fn(f64) -> f64, d_of: impl Fn(f64) -> f64) -> f64 {
    let n = 200_000;
    let h = 1.0 / f64::from(n);
    let segment = |y: f64| {
        let r = r_of(y);
        let d = d_of(y);
        if d >= r {
            0.0
        } else if d <= -r {
            PI * r * r
        } else {
            r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
        }
    };
    let mut s = segment(0.0) + segment(1.0);
    for i in 1..n {
        s += if i % 2 == 1 { 4.0 } else { 2.0 } * segment(h * f64::from(i));
    }
    s * h / 3.0
}

/// The apex-side piece of a cut that stays inside the lateral face: the
/// oblique cone over the section ellipse, minus the small cone of
/// radius 1/2 and height 1 beyond the far cap. With `c = cos φ` (the
/// axis against the normal), `δ = (apex − q)·n` and
/// `K = c² − sin²α = (cos α·c − sin α·sin φ)·(cos α·c + sin α·sin φ)`,
/// read in the product form:
/// `A = |δ|·sin α·cos α / K`, `b = |δ|·sin α / √K`.
fn apex_side_closed_form(f: &Frustum, phi: f64, qy: f64) -> f64 {
    let (s, c) = alpha().sin_cos();
    let (sin_phi, cos_phi) = phi.sin_cos();
    let k = (c * cos_phi - s * sin_phi) * (c * cos_phi + s * sin_phi);
    let delta = ((f.apex_y - qy) * cos_phi).abs();
    let major = delta * s * c / k;
    let minor = delta * s / k.sqrt();
    PI / 3.0 * major * minor * delta - PI / 12.0
}

/// Both halves exist and are valid at every tier.
pub(crate) fn halves(result: &SplitResult<f64>, what: &str) -> (Body<f64>, Body<f64>) {
    let (SplitPart::Body(above), SplitPart::Body(below)) = (&result.above, &result.below) else {
        panic!("{what}: both sides carry material");
    };
    for part in [above, below] {
        assert_eq!(validate(part), Ok(()), "{what}: tier 1");
        assert_eq!(validate_closed(part), Ok(()), "{what}: tier 2");
        if let Err(errs) = validate_geometric(part, Tol::witness()) {
            panic!("{what}: tier 3: {errs:?}");
        }
    }
    (topo::Body::clone(above), topo::Body::clone(below))
}

/// The cut's section on a half: its conic edges are wall × plane
/// `Intersection`s certified to rounding scale, their spans close the
/// conic once, and — for a tilted cut — the cone faces store the exact
/// `FocalSection` chart image of each.
fn assert_section(part: &Body<f64>, tilted: bool, what: &str) {
    let mut span = 0.0;
    for (_, edge) in part.edges() {
        let Some(c) = part.get_curve_geom(edge.curve).and_then(|g| g.certified()) else {
            continue;
        };
        let conic = match c.carrier() {
            Curve3::Ellipse(..) => tilted,
            Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                let frame = the_circle.frame();
                let center = frame.origin();
                !tilted && center.y == 0.5
            }
            _ => false,
        };
        if !conic {
            continue;
        }
        assert!(
            matches!(c.description(), EdgeDescription::Intersection { .. }),
            "{what}: a section edge is a described intersection"
        );
        assert!(
            c.certificate().max_residual < 1e-12,
            "{what}: residual {:e}",
            c.certificate().max_residual
        );
        let (t0, t1) = c.params();
        span += t1 - t0;
    }
    assert!((span - TAU).abs() < 1e-9, "{what}: section span {span}");
    if tilted {
        let images = part
            .pcurves()
            .filter(|(_, cache)| matches!(cache.pcurve(), Pcurve::FocalSection(_)))
            .count();
        // The section is one closed edge, its image on the cone face.
        assert!(images >= 1, "{what}: {images} focal-section images");
    }
}

/// Tilts across the elliptic range that keep the cut inside the lateral
/// face, the axis-normal circle (`φ = 0`) at its boundary: valid halves,
/// volumes that close, the apex-side piece at the closed form and every
/// piece at the slice oracle.
#[test]
fn tilted_cuts_across_the_elliptic_range_are_exact_on_both_nappes() {
    for (name, f) in [("narrowing", narrowing()), ("widening", widening())] {
        assert!(
            (vol(&f.body) - FRUSTUM_VOLUME).abs() < 1e-12,
            "{name}: the uncut frustum"
        );
        for phi in [0.0, 0.15, 0.3, 0.45] {
            let what = format!("{name}, phi {phi}");
            let result = split(
                &sweep::test_support::finished("the operand", f.body.clone(), Tol::witness()),
                &plane(phi, 0.5),
                Tol::witness(),
            )
            .unwrap_or_else(|e| {
                panic!(
                    "{what}: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
            let (above, below) = halves(&result, &what);
            assert_section(&above, phi > 0.0, &what);
            assert_section(&below, phi > 0.0, &what);
            let (va, vb) = (vol(&above), vol(&below));
            assert!(
                (va + vb - FRUSTUM_VOLUME).abs() < 1e-12,
                "{what}: the halves sum to the frustum"
            );
            let apex_side = if f.apex_y > 0.5 { va } else { vb };
            let closed = apex_side_closed_form(&f, phi, 0.5);
            assert!(
                (apex_side - closed).abs() < 1e-10,
                "{what}: apex side {apex_side} vs closed form {closed}"
            );
            if phi > 0.0 {
                let oracle = slice_oracle(f.r, phi, 0.5);
                assert!((va - oracle).abs() < 1e-10, "{what}: {va} vs {oracle}");
            }
        }
    }
}

/// Cuts the closed form does not cover, against the slice oracle: tilts
/// that leave through a cap, one just short of the parabola (the long
/// ellipse), one through the empty region where the frustum's apex would
/// be, and one through that apex itself (the apex lane: two generators,
/// straight chords).
#[test]
fn cuts_through_a_cap_and_the_apex_region() {
    let f = narrowing();
    for (phi, qy) in [
        (0.6, 0.5),
        (0.9, 0.5),
        (1.0, 0.5),
        (0.9, 1.5),
        (10.0f64.atan(), 2.0),
    ] {
        let what = format!("phi {phi}, through y = {qy}");
        let result = split(
            &sweep::test_support::finished("the operand", f.body.clone(), Tol::witness()),
            &plane(phi, qy),
            Tol::witness(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let (above, below) = halves(&result, &what);
        let (va, vb) = (vol(&above), vol(&below));
        assert!((va + vb - FRUSTUM_VOLUME).abs() < 1e-12, "{what}: sum");
        let oracle = slice_oracle(f.r, phi, qy);
        assert!((va - oracle).abs() < 1e-10, "{what}: {va} vs {oracle}");
    }
}

/// The two halves of a solid cut along an open conic, of the volumes
/// `wants`: each certified enclosure holds its volume, and is no wider than
/// the pinned resolution admits over an area of `10`, more than any solid
/// here has (a frustum's is `9.2`, and a half's is under its whole's). Such
/// a half's faces are bounded by a spline, so its volume is an enclosure
/// and not a closed form.
pub(crate) fn spline_halves_hold(
    what: &str,
    (above, below): (&Body<f64>, &Body<f64>),
    wants: (f64, f64),
) {
    for (side, half, want) in [("above", above, wants.0), ("below", below, wants.1)] {
        spline_half_holds(&format!("{what}, {side}"), half, want);
    }
}

/// One half of [`spline_halves_hold`].
fn spline_half_holds(what: &str, half: &Body<f64>, want: f64) {
    let tol = Tol::witness();
    let half = sweep::test_support::finished(what, half.clone(), tol);
    let m = topo::test_support::pinned_volume(what, &half, tol);
    println!(
        "[measured] {what}: {} ± {:e} against {want}",
        m.volume, m.volume_pad
    );
    assert!(
        (m.volume - want).abs() <= m.volume_pad + 1e-10
            && m.volume_pad <= crate::common::differential::resolution_pad(tol, 10.0),
        "{what}: {} ± {:e} against {want}",
        m.volume,
        m.volume_pad
    );
}

/// Past the ellipse: a plane parallel to a generator cuts a parabola and
/// a steeper one a hyperbola. Each splits either frustum along the conic's
/// exact arcs, the halves valid, their volumes closing and the upper at
/// the slice oracle, which reads no conic.
#[test]
fn cuts_along_a_parabola_and_a_hyperbola_are_exact_on_both_nappes() {
    for (name, f) in [("narrowing", narrowing()), ("widening", widening())] {
        for (phi, qy) in [
            (FRAC_PI_2 - alpha(), 0.5),
            (1.3, 0.5),
            (1.3, 0.9),
            (1.5, 0.2),
        ] {
            let what = format!("{name}, phi {phi}, through y = {qy}");
            splits_open(
                &what,
                (&f.body, FRUSTUM_VOLUME),
                (Point3::new(0.0, qy, 0.0), phi),
                geom_core::Affine3::identity(),
                slice_oracle(f.r, phi, qy),
            );
        }
    }
}

/// The plane parallel to the axis, off it: across the whole wall at
/// `x = 0.3`, and at `x = 0.7`, past the narrow rim's radius, over the
/// hyperbola's vertex, where one cap alone is cut.
#[test]
fn a_cut_parallel_to_the_axis_is_exact_on_both_nappes() {
    for (name, f) in [("narrowing", narrowing()), ("widening", widening())] {
        for x in [0.3, 0.7] {
            let what = format!("{name}, x = {x}");
            splits_open(
                &what,
                (&f.body, FRUSTUM_VOLUME),
                (Point3::new(x, 0.0, 0.0), FRAC_PI_2),
                geom_core::Affine3::identity(),
                past_line(f.r, |_| x),
            );
        }
    }
}

/// A turn about an axis askew to all three and a step off the origin.
pub(crate) fn askew() -> geom_core::Affine3<f64> {
    geom_core::Affine3::translation(Vec3::new(3.1, -1.7, 2.3))
        * geom_core::Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(0.48, 0.6, 0.64),
            0.83,
        )
}

/// `body` cut by the plane through `at` of normal `(sin φ, cos φ, 0)`,
/// both first carried by `pose`: the halves are valid at every tier and
/// their volumes are `oracle` and the rest of `volume`.
fn splits_open(
    what: &str,
    (body, volume): (&Body<f64>, f64),
    (at, phi): (Point3<f64>, f64),
    pose: geom_core::Affine3<f64>,
    oracle: f64,
) -> [Body<f64>; 2] {
    let tol = Tol::witness();
    let rigid = geom_core::test_support::rigid(&pose, tol);
    let placed = topo::transform_rigid(body, &rigid).unwrap();
    let normal = pose.transform_vec(Vec3::new(phi.sin(), phi.cos(), 0.0));
    let cut = SplitPlane {
        origin: pose.transform_point(at),
        normal: unit(normal),
    };
    let result = split(
        &sweep::test_support::finished("the operand", placed, tol),
        &cut,
        tol,
    )
    .unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build)));
    let (above, below) = halves(&result, what);
    spline_halves_hold(what, (&above, &below), (oracle, volume - oracle));
    [above, below]
}

/// **An open conic's split holds wherever the body stands**: turned about
/// an axis askew to all three and moved off the origin.
#[test]
fn an_open_conics_split_holds_moved_and_turned() {
    let pose = askew();
    for (name, f) in [("narrowing", narrowing()), ("widening", widening())] {
        for (phi, qy) in [(FRAC_PI_2 - alpha(), 0.5), (1.3, 0.5)] {
            let what = format!("{name}, phi {phi}, through y = {qy}, moved");
            let at = Point3::new(0.0, qy, 0.0);
            let oracle = slice_oracle(f.r, phi, qy);
            splits_open(&what, (&f.body, FRUSTUM_VOLUME), (at, phi), pose, oracle);
        }
        for x in [0.3, 0.7] {
            let what = format!("{name}, x = {x}, moved");
            let at = Point3::new(x, 0.0, 0.0);
            let oracle = past_line(f.r, |_| x);
            splits_open(
                &what,
                (&f.body, FRUSTUM_VOLUME),
                (at, FRAC_PI_2),
                pose,
                oracle,
            );
        }
    }
}

/// **A plane near a cone's axis splits it**, on a cone whole to its apex:
/// the hyperbola turns within `d` of the apex and runs down either side.
#[test]
fn a_cut_near_a_whole_cones_axis_splits_it() {
    let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    for d in [3e-2, 1e-2, 1e-4] {
        if d < 1e3 * Tol::witness().eps() {
            println!("SKIPPED d {d:e}: in reach of the band");
            continue;
        }
        let oracle = past_line(|y| 1.0 - y, |_| d);
        splits_open(
            &format!("a whole cone at x = {d:e}"),
            (&cone, PI / 3.0),
            (Point3::new(d, 0.0, 0.0), FRAC_PI_2),
            geom_core::Affine3::identity(),
            oracle,
        );
    }
}

/// **A tilt near the parabola's splits on its own conic**: an ellipse a
/// little to one side, a hyperbola a little to the other, neither closing
/// nor turning inside the frustum. An ellipse whose own size rounds past
/// the run's ε is not asked
/// (`work/germ/conic-section-just-past-its-band-fails-certification-downstream.md`).
#[test]
fn a_tilt_near_the_parabola_splits() {
    let f = narrowing();
    for off in [-1e-3, -1e-5, 1e-5, 1e-3] {
        if off < 0.0 && -off * Tol::witness().eps() < 1e-16 {
            println!("SKIPPED {off:e}: its ellipse is longer than this ε holds");
            continue;
        }
        let phi = FRAC_PI_2 - alpha() + off;
        splits_open(
            &format!("{off:e} past the parabola's tilt"),
            (&f.body, FRUSTUM_VOLUME),
            (Point3::new(0.0, 0.5, 0.0), phi),
            geom_core::Affine3::identity(),
            slice_oracle(f.r, phi, 0.5),
        );
    }
}

/// The part past `x = d(y)` of the pocket `x > from`, `y` in `heights`,
/// `z > out` in the solid of revolution `r(y)`.
fn pocket_past(
    r_of: fn(f64) -> f64,
    (from, heights, out): (f64, (f64, f64), f64),
    d_of: impl Fn(f64) -> f64,
) -> f64 {
    let slice = |y: f64| {
        let r = r_of(y);
        let end = (r * r - out * out).sqrt();
        let under = |x: f64| f64::midpoint(x * (r * r - x * x).sqrt(), r * r * (x / r).asin());
        let start = d_of(y).max(from).min(end);
        under(end) - under(start) - out * (end - start)
    };
    let (n, h) = (2_000, (heights.1 - heights.0) / 2_000.0);
    (0..n)
        .map(|k| heights.0 + f64::from(k) * h)
        .map(|y| h / 6.0 * (slice(y) + 4.0 * slice(y + h / 2.0) + slice(y + h)))
        .sum()
}

/// The widening frustum less the pocket [`pocket_past`] reads, `bite`,
/// cut by the plane through `at` of tilt `phi`, from either side of it, as
/// it stands and moved: the wall so bitten, and then every half.
fn splits_a_bitten_wall(
    what: &str,
    bite: (f64, (f64, f64), f64),
    (at, phi): (Point3<f64>, f64),
) -> Vec<(String, Body<f64>)> {
    let (tol, f) = (Tol::witness(), widening());
    let (from, heights, out) = bite;
    let pocket = sweep::test_support::brick::<f64>((from, 3.0), heights, (out, 3.0), tol);
    let pocket = sweep::test_support::finished("the pocket", pocket, tol);
    let wall = sweep::test_support::finished("the operand", f.body, tol);
    let topo::BooleanResult::Body(bitten) = topo::subtract(&wall, &pocket, tol).unwrap() else {
        panic!("{what}: the pocket leaves a solid");
    };
    let whole = topo::Body::clone(&bitten.body);
    let mut parts = vec![(format!("{what}, the wall before the cut"), whole)];
    let d_of = |y: f64| at.x + (at.y - y) * phi.cos() / phi.sin();
    let volume = FRUSTUM_VOLUME - pocket_past(f.r, bite, |_| -3.0);
    let oracle = past_line(f.r, d_of) - pocket_past(f.r, bite, d_of);
    // From its other side the plane's halves trade places, and the walk
    // along the arc runs back.
    for (side, phi, past) in [
        ("", phi, oracle),
        (", turned round", phi + PI, volume - oracle),
    ] {
        for (how, pose) in [("", geom_core::Affine3::identity()), (", moved", askew())] {
            let what = format!("{what}{side}{how}");
            let both = splits_open(&what, (&bitten.body, volume), (at, phi), pose, past);
            parts.extend(both.map(|part| (what.clone(), part)));
        }
    }
    parts
}

/// **The order of two crossings at one point is the walk's**: a pocket
/// turned 45°, its upright edge in the cut plane and the rest of it past.
/// The half before the plane is the plain frustum's. The half past it meets
/// itself along that edge, which no body at rest does undeclared, so it is
/// held to the validity tiers and its volume is not read. Red where the
/// crossings are paired in the order they come in.
#[test]
fn a_turned_pockets_corner_on_the_arc_parts_two_chords() {
    let (tol, f) = (Tol::witness(), widening());
    let x = 0.55;
    let turn = geom_core::Affine3::translation(Vec3::new(x, 0.5, 0.0))
        * geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_4);
    let brick = sweep::test_support::brick::<f64>((0.0, 3.0), (0.0, 3.0), (0.1, 3.0), tol);
    let pocket = topo::transform_rigid(&brick, &geom_core::test_support::rigid(&turn, tol));
    let pocket = sweep::test_support::finished("the pocket", pocket.unwrap(), tol);
    let wall = sweep::test_support::finished("the wall", f.body, tol);
    let topo::BooleanResult::Body(bitten) = topo::subtract(&wall, &pocket, tol).unwrap() else {
        panic!("the pocket leaves a solid");
    };
    let want = FRUSTUM_VOLUME - past_line(f.r, |_| x);
    for (how, pose) in [("", geom_core::Affine3::identity()), (", moved", askew())] {
        let rigid = geom_core::test_support::rigid(&pose, tol);
        let placed = topo::transform_rigid(&bitten.body, &rigid).unwrap();
        let placed = sweep::test_support::finished("the bitten wall", placed, tol);
        for side in [1.0, -1.0] {
            let what = format!("a turned pocket's corner, normal {side}{how}");
            let cut = SplitPlane {
                origin: pose.transform_point(Point3::new(x, 0.0, 0.0)),
                normal: unit(pose.transform_vec(Vec3::unit_x() * side)),
            };
            let result = split(&placed, &cut, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let (above, below) = halves(&result, &what);
            let before = if side > 0.0 { below } else { above };
            spline_half_holds(&what, &before, want);
        }
    }
}

/// **A chord whose arc does not mint names the mint's cause**: a whole
/// cone cut parallel to a ruling, so near its apex that a corner of the
/// section stands off the branch by more than the band.
#[test]
fn a_chord_off_its_branch_refuses_by_that_cause() {
    let tol = Tol::witness();
    let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    let cone = sweep::test_support::finished("the operand", cone, tol);
    // The corner's miss is its rounding over the branch's opening, about
    // `1e-16/d`: past the band there at the finest ε alone.
    if tol.eps() > test_utils::least_eps() {
        println!(
            "SKIPPED at ε {:e}: no such corner is past the band",
            tol.eps()
        );
        return;
    }
    for d in [1e-6, 1e-7, 1e-8, 1e-9] {
        let cut = SplitPlane {
            origin: Point3::new(-d, 1.0, 0.0),
            normal: unit(Vec3::new(FRAC_PI_4.cos(), FRAC_PI_4.sin(), 0.0)),
        };
        let got = split(&cone, &cut, tol);
        let Err(SplitError::Join(JoinError::OpenConicChord { source, .. })) = &got else {
            panic!("d {d:e}: {got:?}");
        };
        assert!(
            matches!(source, geom_brep::ConicArcError::WindowOffSection { .. }),
            "d {d:e}: {source:?}"
        );
    }
}

/// **A cone face an open conic crosses four times is cut in two chords**:
/// a pocket bitten out of the wall holds the middle of the arc, so the
/// section runs into the face, out into the pocket, in again and out at
/// the rim, on a hyperbola and on a parabola. Red where the crossings are
/// paired in any order but the curve's own.
#[test]
fn a_pocket_across_the_arc_leaves_two_chords() {
    let heights = (0.35, 0.42);
    let along = (Point3::new(0.62, 0.0, 0.0), FRAC_PI_2);
    splits_a_bitten_wall("a pocket across a hyperbola", (0.5, heights, 0.1), along);
    let along = (Point3::new(0.0, 0.5, 0.0), FRAC_PI_2 - alpha());
    splits_a_bitten_wall("a pocket across a parabola", (-0.3, heights, 0.1), along);
}

/// **An open conic through a pocket's corner is cut there**: the arc
/// touches the pocket at that one point and lies in the face on either
/// side, so the chord that ends there and the one that starts there meet.
/// The two crossings come in the walk's order here from either side of the
/// plane; `splitting::join`'s `open_conic_rows` gives them in every order.
#[test]
fn a_pockets_corner_on_the_arc_parts_two_chords() {
    assert_eq!(pockets_corner_bodies().len(), 9);
}

/// **The halves of [`a_pockets_corner_on_the_arc_parts_two_chords`] are
/// embedded, and so is the bitten wall**, as built and turned off every axis: in four of the eight the
/// hyperbola passes the pocket's corner, in two arcs that the cut's face runs
/// along as one, against a wall that no reading presents at the corner. The cone
/// holds both arcs, which is what parts them. Red if that is not asked of a
/// curve that runs on along the next edge.
#[test]
fn the_halves_of_a_pockets_corner_on_the_arc_are_embedded() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    for (what, half) in pockets_corner_bodies() {
        let half = sweep::test_support::finished("the half", half, Tol::witness());
        let report = embedded(
            &half.geometric(),
            half.faces().map(|(k, _)| k).collect(),
            Band::linear(Tol::witness()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 4_096,
            },
        );
        assert_eq!(report.verdict, Embedding::Embedded, "{what}");
    }
}

fn pockets_corner_bodies() -> Vec<(String, Body<f64>)> {
    let (x, top) = (0.62, 0.42);
    let r = (widening().r)(top);
    let out = (r * r - x * x).sqrt();
    let along = (Point3::new(x, 0.0, 0.0), FRAC_PI_2);
    splits_a_bitten_wall(
        "a pocket's corner on a hyperbola",
        (0.5, (0.35, top), out),
        along,
    )
}

/// The volume of the widening frustum past `x = 0.3` on the side of the
/// plane through `at` that `n` names, by midpoints in the height and in
/// the angle `x = r·sin θ`, each a chord in `z` clipped at the plane.
fn half_past(at: Point3<f64>, n: Vec3<f64>) -> f64 {
    let f = widening();
    let (rows, across) = (1200, 1200);
    let mut volume = 0.0;
    for i in 0..rows {
        let y = (f64::from(i) + 0.5) / f64::from(rows);
        let r = (f.r)(y);
        let from = (0.3 / r).asin();
        let step = (FRAC_PI_2 - from) / f64::from(across);
        for j in 0..across {
            let (sin, cos) = (from + (f64::from(j) + 0.5) * step).sin_cos();
            let end = r * cos;
            // `n·(p − at) > 0` at `p = (r·sin θ, y, z)`.
            let rest = n.x * (r * sin - at.x) + n.y * (y - at.y) - n.z * at.z;
            let chord = if n.z == 0.0 {
                if rest > 0.0 { 2.0 * end } else { 0.0 }
            } else {
                let cut = (-rest / n.z).clamp(-end, end);
                if n.z > 0.0 { end - cut } else { cut + end }
            };
            volume += chord * end * step / f64::from(rows);
        }
    }
    volume
}

/// **A half splits again, across its arc, along it and beside it**: a
/// plane that crosses the hyperbola, one that crosses the wall alone, and
/// one that holds the whole arc, which leaves the half as it is. The
/// pieces are valid at every tier, their volumes are the half's, and each
/// is what a quadrature that reads no conic finds on its side.
#[test]
fn a_half_splits_again_beside_its_arc() {
    let tol = Tol::witness();
    let plane = |origin, normal| SplitPlane {
        origin,
        normal: unit(normal),
    };
    let wall = sweep::test_support::finished("the operand", widening().body, tol);
    let first = plane(Point3::new(0.3, 0.0, 0.0), Vec3::unit_x());
    let SplitPart::Body(half) = split(&wall, &first, tol).unwrap().above else {
        panic!("the half past the plane has material");
    };
    let whole = topo::test_support::pinned_volume("the half", &half, tol);
    for (what, origin, normal) in [
        ("level", Point3::new(0.0, 0.6, 0.0), Vec3::unit_y()),
        (
            "tilted",
            Point3::new(0.0, 0.6, 0.0),
            Vec3::new(0.2, 1.0, 0.1),
        ),
        ("along the axis", Point3::new(0.0, 0.0, 0.1), Vec3::unit_z()),
        ("through the vertex", Point3::origin(), Vec3::unit_z()),
        ("beside", Point3::new(0.6, 0.0, 0.0), Vec3::unit_x()),
        (
            "steep",
            Point3::new(0.4, 0.5, 0.0),
            Vec3::new(1.0, 0.3, 0.2),
        ),
    ] {
        let again = split(&half, &plane(origin, normal), tol).unwrap_or_else(|e| {
            panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build))
        });
        let (above, below) = halves(&again, what);
        let [a, b] = [above, below].map(|part| {
            let part = sweep::test_support::finished(what, part, tol);
            topo::test_support::pinned_volume(what, &part, tol)
        });
        let want = half_past(origin, normal);
        println!("[measured] {what}: {} against {want}", a.volume);
        assert!(
            (a.volume - want).abs() <= a.volume_pad + 3e-5,
            "{what}: {} against {want}",
            a.volume
        );
        assert!(
            (a.volume + b.volume - whole.volume).abs()
                <= a.volume_pad + b.volume_pad + whole.volume_pad + 1e-10,
            "{what}: {} and {} against {}",
            a.volume,
            b.volume,
            whole.volume
        );
    }
    let same = split(&half, &first, tol).unwrap();
    assert!(
        matches!(same.above, SplitPart::Body(_)) && !matches!(same.below, SplitPart::Body(_)),
        "the plane the half was cut by leaves it whole"
    );
}

/// **A solid with a side in the cut plane is cut along an open conic**: a
/// boss on the wall whose one side the plane holds, on either side of it.
/// The section's face and the boss's side are one plane, and meet along
/// the arc.
#[test]
fn a_boss_flush_with_the_cut_splits() {
    let (tol, f) = (Tol::witness(), widening());
    let (x, heights, tip) = (0.55, (0.4, 0.6), 1.2);
    let wall = sweep::test_support::finished("the wall", f.body, tol);
    for (side, span) in [("past", (x, 0.75)), ("before", (0.35, x))] {
        let boss = sweep::test_support::brick::<f64>(span, heights, (0.1, tip), tol);
        let boss = sweep::test_support::finished("the boss", boss, tol);
        let topo::BooleanResult::Body(bossed) = topo::union(&wall, &boss, tol).unwrap() else {
            panic!("{side}: one solid");
        };
        // What the boss adds: its brick less the wall's part of it.
        let within = |from| pocket_past(f.r, (from, heights, 0.1), |_| -3.0);
        let added = (span.1 - span.0) * (heights.1 - heights.0) * (tip - 0.1)
            - (within(span.0) - within(span.1));
        let past = past_line(f.r, |_| x) + if side == "past" { added } else { 0.0 };
        for (how, pose) in [("", geom_core::Affine3::identity()), (", moved", askew())] {
            splits_open(
                &format!("a boss {side} the cut{how}"),
                (&bossed.body, FRUSTUM_VOLUME + added),
                (Point3::new(x, 0.0, 0.0), FRAC_PI_2),
                pose,
                past,
            );
        }
    }
}

/// **The two halves of an open conic's cut unite to the whole**, of a
/// frustum and of a cone whole to its apex, as they stand and moved.
#[test]
fn the_halves_unite_again() {
    let tol = Tol::witness();
    let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    let upright = (Point3::new(0.2, 0.0, 0.0), FRAC_PI_2);
    let along = |alpha| (Point3::new(0.0, 0.5, 0.0), FRAC_PI_2 - alpha);
    let frustum = widening().body;
    for (what, body, volume, (at, phi)) in [
        ("a frustum's hyperbola", &frustum, FRUSTUM_VOLUME, upright),
        (
            "a frustum's parabola",
            &frustum,
            FRUSTUM_VOLUME,
            along(alpha()),
        ),
        ("a cone's hyperbola", &cone, PI / 3.0, upright),
    ] {
        for (how, pose) in [("", geom_core::Affine3::identity()), (", moved", askew())] {
            let what = format!("{what}{how}");
            let rigid = geom_core::test_support::rigid(&pose, tol);
            let placed = topo::transform_rigid(body, &rigid).unwrap();
            let cut = SplitPlane {
                origin: pose.transform_point(at),
                normal: unit(pose.transform_vec(Vec3::new(phi.sin(), phi.cos(), 0.0))),
            };
            let placed = sweep::test_support::finished("the operand", placed, tol);
            let parts = split(&placed, &cut, tol).unwrap();
            let (SplitPart::Body(above), SplitPart::Body(below)) = (&parts.above, &parts.below)
            else {
                panic!("{what}: two halves");
            };
            let whole = match topo::union(above, below, tol) {
                Ok(topo::BooleanResult::Body(whole)) => whole.body,
                Ok(_) => panic!("{what}: a solid"),
                Err(e) => panic!("{what}: {e:?}"),
            };
            let m = topo::test_support::pinned_volume(&what, &whole, tol);
            assert!(
                (m.volume - volume).abs() <= m.volume_pad + 1e-10,
                "{what}: {} ± {:e} against {volume}",
                m.volume,
                m.volume_pad
            );
        }
    }
}

/// A tilt within a few ε of the parabola escalates on the conic-type
/// trilean, from either side, rather than being snapped to a conic.
#[test]
fn a_tilt_in_the_parabolas_band_escalates() {
    let f = narrowing();
    let parabola = FRAC_PI_2 - alpha();
    let eps = Tol::witness().get().eps;
    for k in [-3.0, 3.0] {
        let err = split(
            &sweep::test_support::finished("the operand", f.body.clone(), Tol::witness()),
            &plane(parabola + k * eps, 0.5),
            Tol::witness(),
        )
        .unwrap_err();
        let SplitError::Join(JoinError::Escalated { diag, .. }) = &err else {
            panic!("{k}ε: expected the in-band escalation, got {err:?}");
        };
        assert_eq!(
            diag.predicate,
            geom_brep::SectionPoseRead::PlaneConeType.erased(),
            "{k}ε"
        );
    }
}

/// A body with a cone face splits where the plane misses the cone: a
/// cylinder under a frustum, cut through the cylinder. The half below
/// is the half-cylinder `π·r²·h/2` the plane through the axis's
/// mid-height leaves, whatever the tilt — within the certified bracket
/// of the tilted cylinder face's quadrature.
#[test]
fn a_plane_missing_the_cone_splits_the_body() {
    let tower = revolved(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 2.0), (0.0, 2.0)]);
    let tower = sweep::test_support::finished("the tower", tower, Tol::witness());
    let total = PI + FRUSTUM_VOLUME;
    for phi in [0.0, 0.3] {
        let what = format!("phi {phi}");
        let result = split(&tower, &plane(phi, 0.5), Tol::witness()).unwrap_or_else(|e| {
            panic!(
                "{what}: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let (above, below) = halves(&result, &what);
        let props = |b: &Body<f64>| {
            topo::mass_properties(
                &topo::test_support::finished(
                    "the measured body",
                    topo::Body::clone(b),
                    Tol::witness(),
                ),
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
        };
        let (pa, pb) = (props(&above), props(&below));
        let slack = pa.enclosure.volume_pad + pb.enclosure.volume_pad + 1e-12;
        assert!(
            (pb.enclosure.volume - PI / 2.0).abs() <= pb.enclosure.volume_pad + 1e-12,
            "{what}: below {} ± {}",
            pb.enclosure.volume,
            pb.enclosure.volume_pad
        );
        assert!(
            (pa.enclosure.volume + pb.enclosure.volume - total).abs() <= slack,
            "{what}: sum"
        );
    }
}

/// The halves of a cut tilted about `x` — a section whose height peaks
/// inside its arcs, not at their ends on the seams — answer the solid
/// containment door correctly. The three points are outside the half they are asked
/// of, between the section's true height and the window its vertices
/// fold; a cone trim reading that window answered `In` for each.
#[test]
fn a_tilted_cone_cut_is_never_misread_by_containment() {
    use topo::{SolidContainment, point_in_solid};
    let f = narrowing();
    let n = Vec3::new(0.0, 0.4f64.cos(), 0.4f64.sin());
    let cut = SplitPlane {
        origin: Point3::new(0.0, 0.5, 0.0),
        normal: unit(n),
    };
    let result = split(
        &sweep::test_support::finished("the operand", f.body.clone(), Tol::witness()),
        &cut,
        Tol::witness(),
    )
    .unwrap();
    let (above, below) = halves(&result, "x-tilted cut");
    let band = crate::common::approx::band();
    for q in [
        Point3::new(-0.212, 0.507, -0.439),
        Point3::new(0.013, 0.3945, 0.686),
        Point3::new(-0.437, 0.282, 0.686),
    ] {
        let up = n.dot(q - cut.origin) > 0.0;
        for (part, inside) in [(&above, up), (&below, !up)] {
            match point_in_solid(part, q, band, Tol::witness()) {
                Ok(SolidContainment::In) if inside => {}
                Ok(SolidContainment::Out) if !inside => {}
                other => panic!("{q:?} (inside: {inside}): {other:?}"),
            }
        }
    }
    // Far from the body, a ray that misses the cone answers: the
    // untrimmable face refuses only a query it could decide.
    for q in [Point3::new(10.0, 10.0, 10.0), Point3::new(-3.0, -8.0, 2.0)] {
        for part in [&above, &below] {
            assert_eq!(
                point_in_solid(part, q, band, Tol::witness()).unwrap(),
                SolidContainment::Out,
                "{q:?}"
            );
        }
    }
}

/// The upright cone, `revolve` of the triangle `(0,0), (1,0), (0,1)`:
/// its lateral faces run from the base rim to the APEX at `y = 1`, on
/// the stored cone's mirror nappe. A cut's chord on such a face co-bounds
/// a run that crosses the apex, where the chart has no azimuth — the
/// window is the face's apex-closed lift's, never a branch pinned across
/// it. Every tilt × height × azimuth of the plane (the azimuth moves the
/// cut against the faces' seams), plus the axis-normal circle: valid
/// halves, volumes that close on the cone's `π/3`, and the slice oracle.
#[test]
fn an_upright_cone_splits_at_every_pose_through_its_apex_faces() {
    let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    let cone = sweep::test_support::finished("the cone", cone, Tol::witness());
    let total = PI / 3.0;
    assert!((vol(&cone) - total).abs() < 1e-12, "the uncut cone");
    for qy in [0.15, 0.4, 0.75] {
        let what = format!("axis-normal circle at y = {qy}");
        let result = split(&cone, &plane(0.0, qy), Tol::witness()).unwrap_or_else(|e| {
            panic!(
                "{what}: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let (above, below) = halves(&result, &what);
        let tip = PI * (1.0 - qy).powi(3) / 3.0;
        assert!((vol(&above) - tip).abs() < 1e-12, "{what}: the tip cone");
        assert!(
            (vol(&above) + vol(&below) - total).abs() < 1e-12,
            "{what}: sum"
        );
        for psi in (0..12).map(|i| f64::from(i) * 0.53) {
            for phi in [0.05f64, 0.2, 0.5, 0.7] {
                let what = format!("psi {psi:.2}, phi {phi}, through y = {qy}");
                let cut = SplitPlane {
                    origin: Point3::new(0.0, qy, 0.0),
                    normal: unit(Vec3::new(
                        phi.sin() * psi.cos(),
                        phi.cos(),
                        phi.sin() * psi.sin(),
                    )),
                };
                let result = split(&cone, &cut, Tol::witness()).unwrap_or_else(|e| {
                    panic!(
                        "{what}: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
                let (above, below) = halves(&result, &what);
                let (va, vb) = (vol(&above), vol(&below));
                assert!((va + vb - total).abs() < 1e-12, "{what}: sum {}", va + vb);
                let oracle = slice_oracle(|y| 1.0 - y, phi, qy);
                assert!((va - oracle).abs() < 1e-8, "{what}: {va} vs {oracle}");
            }
        }
    }
}

/// Steep frusta (top radius `S/2`, height `S`, half-angle `α`) in a
/// generic rigid pose, cut through `(0, S/2, 0)` by a plane standing
/// `φ = f·(π/2 − α)` off the axis: a well-conditioned ellipse on a
/// near-flat cone, whose carrier must close on the vertices where the
/// plane crosses the caps' rims at a shallow dihedral angle. The split
/// succeeds and its halves are valid at tiers 1 to 3, with volumes that
/// sum to the whole and to its closed form within the certified pads and
/// a relative `1e-12`, wherever the props lane can read them; where it
/// cannot, the split's at-rest gate refuses the halves, and every finding
/// is the volume the props lane could not compute.
///
/// One ε floor is not this cut's: at scale 100 the props lane's bound
/// on the section ellipse's elevation escalates at ε = 1e-12
/// (`props-cone-ellipse-elevation-over-reads-a-section-ellipse-by-twenty-fold`),
/// so the `(1.3, 100)` split refuses there. `(1.55, 100)`, whose cap
/// reaches 4.8 km, is past the session box.
#[test]
fn steep_frusta_in_a_generic_pose_split_at_a_shallow_tilt() {
    use geom_core::{Affine3, test_support::rigid};
    let tol = Tol::witness();
    let eps = tol.get().eps;
    let motion = Affine3::rotation_about_axis(
        Point3::new(0.37, -0.21, 0.13),
        Vec3::new(0.3, 0.5, 0.8).normalize(),
        0.7,
    );
    // (α, S, f, the least ε the operand revolves at, the least ε tier 3
    // reads the halves at)
    for (alpha, scale, f, builds_from, measured_from) in [
        (1.3, 100.0, 0.5, 0.0, 1e-9),
        (1.55, 1.0, 0.3, 0.0, 0.0),
        (1.55, 1.0, 0.5, 0.0, 0.0),
        (1.55, 1.0, 0.7, 0.0, 0.0),
    ] {
        let what = format!("alpha {alpha}, S {scale}, f {f}");
        if eps < builds_from {
            println!(
                "SKIPPED at ε {eps:e}: {what}: the operand does not revolve below ε {builds_from:e}"
            );
            continue;
        }
        let (h, r1) = (scale, 0.5 * scale);
        let r0 = r1 + h * f64::tan(alpha);
        let body = sweep::test_support::revolved_about_y(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(r0, 0.0), 0.0),
                (Point2::new(r1, h), 0.0),
                (Point2::new(0.0, h), 0.0),
            ],
            Revolution::Full,
            tol,
        );
        // The turned frustum finishes at every ε; at ε = 1e-12 the 0.9 km
        // steep frustum's cut reads past the band at its own extent's
        // rounding: limb 2's kernel limit, at the split (below)
        // (`work/shell/eps-min-leaves-no-certification-headroom-at-the-box-edge.md`).
        let pinned: &[f64] = &[];
        let turned = topo::transform_rigid(&body, &rigid(&motion, tol))
            .unwrap_or_else(|e| panic!("{what}: a rigid map maps the frustum: {e:?}"));
        let phi = f * (FRAC_PI_2 - alpha);
        let cut = topo::test_support::split_plane(
            motion.transform_point(Point3::new(0.0, 0.5 * h, 0.0)),
            motion.transform_vec(Vec3::new(phi.sin(), phi.cos(), 0.0)),
            tol,
        );
        let Some(operand) = test_utils::kernel_limit::pinned(
            topo::finish(topo::Built::of(turned), tol),
            eps,
            pinned,
            &what,
        ) else {
            continue;
        };
        let answer = split(&operand, &cut, tol);
        if eps < measured_from {
            match answer {
                Err(SplitError::Finish(SplitFinishError::ResultNotAtRest {
                    findings: ref errors,
                    ..
                })) if !errors.is_empty()
                    && errors
                        .iter()
                        .all(|e| matches!(e, ValidationError::VolumeUncomputable { .. })) =>
                {
                    println!(
                        "SKIPPED at ε {eps:e}: {what}: the halves' volumes, below ε \
                         {measured_from:e}; the split's at-rest gate refuses them"
                    );
                    continue;
                }
                Err(ref e)
                    if alpha == 1.3
                        && test_utils::kernel_limit::at_row(eps, &[test_utils::least_eps()])
                        && format!("{e:?}").contains("KernelLimit") =>
                {
                    test_utils::vacuity::stood_down(
                        &format!("{what} at ε {eps:e}"),
                        "limb 2's kernel limit refuses the steep frustum's cut",
                    );
                    continue;
                }
                other => panic!(
                    "{what}: below ε {measured_from:e} the at-rest gate refuses on the \
                     props lane's volume alone, not {other:?}"
                ),
            }
        }
        let result = answer.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let (SplitPart::Body(above), SplitPart::Body(below)) = (&result.above, &result.below)
        else {
            panic!("{what}: both sides carry material");
        };
        for part in [above, below] {
            assert_eq!(validate(part), Ok(()), "{what}: tier 1");
            assert_eq!(validate_closed(part), Ok(()), "{what}: tier 2");
        }
        halves(&result, &what);
        let props = |b: &Body<f64>| {
            topo::mass_properties(
                &topo::test_support::finished("the measured body", topo::Body::clone(b), tol),
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .unwrap()
        };
        let (pw, pa, pb) = (props(&operand), props(above), props(below));
        let whole = PI * h / 3.0 * (r0 * r0 + r0 * r1 + r1 * r1);
        let slack = 1e-12 * whole;
        assert!(
            (pw.enclosure.volume - whole).abs() <= pw.enclosure.volume_pad + slack,
            "{what}: the uncut frustum {} ± {}, want {whole}",
            pw.enclosure.volume,
            pw.enclosure.volume_pad
        );
        let sum = pa.enclosure.volume + pb.enclosure.volume;
        assert!(
            (sum - whole).abs() <= pa.enclosure.volume_pad + pb.enclosure.volume_pad + slack,
            "{what}: the halves sum to {sum} ± {}, want {whole}",
            pa.enclosure.volume_pad + pb.enclosure.volume_pad
        );
    }
}
