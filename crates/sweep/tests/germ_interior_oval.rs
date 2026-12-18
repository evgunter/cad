//! **A curved face that meets the other operand only in a closed loop
//! interior to both faces, while crossings exist elsewhere.**
//!
//! Nothing on the crossings path sees such a loop: no edge event marks
//! it, the join cuts nothing along it, and face-region propagation
//! carries each face's side across it. Before the guard these fixtures
//! came back as VALID bodies that were wrong — the overlap counted twice
//! under ∪ and dropped under ∩ and ∖. The section certificate
//! (`topo::boolean::section_cert`, run by `ops::interior_loop_verdict`
//! on the crossings path and by the fallback's section pass without
//! crossings) classifies every face pair's section and refuses a loop it
//! certifies interior to both faces. These rows pin those refusals, the
//! answers it gives back (with their closed forms), and the verdict it
//! reaches per pair (`topo::test_support::section_report`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;
use sweep::ExtrudeSide;
use topo::construction::Construct;

use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use revolve_common::{axis_y, validated};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body};

/// The certificate's verdicts on the crossings path, one string per
/// pair: `Ok([...])` with each component's witness, or `Err(...)` with
/// the refusal.
fn verdicts(a: &Body<f64>, b: &Body<f64>) -> Vec<String> {
    topo::test_support::section_report(topo::BooleanOp::Union, a, b, Tol::witness())
        .expect("the reduction runs")
        .into_iter()
        .map(|(_, _, v)| v)
        .collect()
}

fn in_solid(b: &Body<f64>, q: Point3<f64>) -> Option<bool> {
    let band = geom_core::Band::linear(Tol::witness()).expect("the run's band");
    match topo::point_in_solid(b, q, band, Tol::witness()) {
        Ok(topo::SolidContainment::In) => Some(true),
        Ok(topo::SolidContainment::Out) => Some(false),
        _ => None,
    }
}

/// A C-shaped profile in the `xz` plane, extruded symmetrically in `y`.
fn bracket_xz(pts: &[(f64, f64)], half_y: f64) -> Body<f64> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, z)| Point2::new(x, z)));
    let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(
            Mat3::from_cols(Vec3::unit_x(), Vec3::unit_z(), -Vec3::unit_y()),
            Vec3::new(0.0, half_y, 0.0),
        ),
        geom_core::Tol::witness(),
    ));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the bracket profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: 2.0 * half_y,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the bracket extrudes")
    .body
    .into_body()
}

fn half_donut() -> AtRestBody<f64> {
    let vp = validated(vec![revolve_common::donut_profile()]);
    let half = revolve(
        &vp,
        axis_y(),
        Revolution::Partial(std::f64::consts::PI),
        Tol::witness(),
    )
    .expect("the half donut revolves")
    .body;
    finished("the half donut", half, Tol::witness())
}

fn torus_bracket() -> AtRestBody<f64> {
    let bracket = bracket_xz(
        &[
            (1.95, -0.1),
            (2.05, -0.1),
            (2.05, 0.8),
            (3.0, 0.8),
            (3.0, -2.45),
            (-1.0, -2.45),
            (-1.0, -2.8),
            (3.2, -2.8),
            (3.2, 1.0),
            (1.95, 1.0),
        ],
        0.3,
    );
    finished("the torus bracket", bracket, Tol::witness())
}

fn dome() -> AtRestBody<f64> {
    let t = (std::f64::consts::PI / 8.0).tan();
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), t),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    let vp = validated(vec![lp]);
    let mut up = revolve(&vp, axis_y(), Revolution::Full, Tol::witness())
        .expect("the dome revolves")
        .body
        .into_body();
    up.merge_coplanar_faces(Tol::witness())
        .expect("the split base disc merges");
    finished("the dome", up, Tol::witness())
}

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(x.0, y.0),
        Point2::new(x.1, y.0),
        Point2::new(x.1, y.1),
        Point2::new(x.0, y.1),
    ]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the box profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: z.1 - z.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the box extrudes")
    .body
    .into_body()
}

/// The cap direction: azimuth 90° off the dome's seam, latitude 30°.
fn cap_dir() -> Vec3<f64> {
    Vec3::new(0.0, 0.5, 0.75_f64.sqrt())
}

fn dome_bracket() -> AtRestBody<f64> {
    let top = top_box();
    let u = cap_dir();
    let e2 = Vec3::new(0.0, 0.75_f64.sqrt(), -0.5);
    let foot = topo::transform_rigid(
        &boxed((-0.55, 0.55), (-0.6, 1.2), (0.95, 1.3)),
        &geom_core::test_support::rigid(
            &Affine3::from_parts(
                Mat3::from_cols(Vec3::unit_x(), e2, u),
                Vec3::new(0.0, 0.0, 0.0),
            ),
            Tol::witness(),
        ),
    )
    .expect("the foot tilts");
    let foot = finished("the tilted foot", foot, Tol::witness());
    let r = topo::union(&top, &foot, Tol::witness()).expect("the bracket's two boxes union");
    r.body().expect("non-empty").body.clone()
}

fn top_box() -> AtRestBody<f64> {
    finished(
        "the top box",
        boxed((-0.6, 0.6), (0.9, 1.5), (-0.6, 0.6)),
        Tol::witness(),
    )
}

fn volume(b: &Body<f64>) -> f64 {
    topo::test_support::pinned_volume(
        "the volume integrates",
        &topo::test_support::finished("the measured body", topo::Body::clone(b), Tol::witness()),
        Tol::witness(),
    )
    .volume
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{what}: {got} against the closed form {want}"
    );
}

fn refuses_as_the_interior_loop_guard(
    r: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    op: topo::BooleanOp,
    kind: geom::SurfaceKind,
    what: &str,
) {
    refuses_at(r, topo::PairRefusalSite::InteriorLoopGuard, op, kind, what);
}

/// The refusal names its SITE, so a row can tell the guard from the
/// operand gate, which refuses a kind with no arm up front.
fn refuses_at(
    r: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    site: topo::PairRefusalSite,
    op: topo::BooleanOp,
    kind: geom::SurfaceKind,
    what: &str,
) {
    match r {
        Err(topo::BooleanError::CurvedPairUnsupported {
            op: Some(o),
            site: s,
            kind: k,
            ..
        }) => {
            assert_eq!((s, o, k), (site, op, kind), "{what}");
        }
        Err(e) => panic!("{what}: refused, but not at {site:?}: {e:?}"),
        Ok(r) => panic!(
            "{what}: answered {:?}, volume {:?}",
            r.body().map(|b| b.kind),
            r.body().map(|b| volume(&b.body))
        ),
    }
}

/// **The live case: a half donut and a bracket whose foot cuts an oval
/// off the outer equator.** The pin's crossings through the cap are the
/// only events, so the oval was never seen, and ∪ came back a valid
/// `Seamed` body of volume `π²/2 + 1.476 − 0.006` — the lens counted
/// twice; ∩ came back a body missing the lens. Every op now refuses at
/// the GUARD, in both operand orders of ∖ and ∩: the roster every op
/// reads has the torus, so the guard is what keeps ∖ and ∩ off the wrong answer.
#[test]
fn a_torus_oval_refuses_every_op_at_the_guard() {
    use topo::BooleanOp as Op;
    let (h, c) = (half_donut(), torus_bracket());
    let torus = geom::SurfaceKind::Torus;
    for (op, r, what) in [
        (Op::Union, topo::union(&h, &c, Tol::witness()), "h ∪ c"),
        (
            Op::Intersect,
            topo::intersect(&h, &c, Tol::witness()),
            "h ∩ c",
        ),
        (
            Op::Intersect,
            topo::intersect(&c, &h, Tol::witness()),
            "c ∩ h",
        ),
        (
            Op::Subtract,
            topo::subtract(&h, &c, Tol::witness()),
            "h ∖ c",
        ),
        (
            Op::Subtract,
            topo::subtract(&c, &h, Tol::witness()),
            "c ∖ h",
        ),
    ] {
        refuses_as_the_interior_loop_guard(r, op, torus, what);
    }
    // The foot's top face cuts a scrape oval with no event, witnessed
    // strictly inside both faces: a certified interior loop.
    assert!(
        verdicts(&h, &c).iter().any(|v| v == "Err(Loop)"),
        "{:?}",
        verdicts(&h, &c)
    );
    // The lens is real: a point inside both operands.
    let q = Point3::new(0.0, 0.0, -2.47);
    assert_eq!(
        in_solid(&h, q),
        Some(true),
        "the lens point is in the half donut"
    );
    assert_eq!(
        in_solid(&c, q),
        Some(true),
        "the lens point is in the bracket"
    );
}

/// **The pin alone answers its closed form** (the stopgap refused it on
/// reach). The pin's `x = 1.95` and `x = 2.05` faces cut scrape ovals
/// with no event whose witness points lie outside the pin face (W3); its
/// `y` faces cut two parallels and its `z` faces two `(0,1)` loops (W2).
/// The union is `vol(H) + vol(C) − 0.006`, the pin's piece in the tube.
/// Red against: the per-op reach kept, `σ` swapped in the scrape
/// witness, and W3 reading the torus face only.
#[test]
fn the_pin_alone_answers_its_closed_form() {
    let pin_only = pin_only_bracket();
    let h = half_donut();
    let v = verdicts(&h, &pin_only);
    assert!(v.iter().all(|x| x.starts_with("Ok(")), "{v:?}");
    assert!(
        v.iter().any(|x| x.contains("Out(")),
        "a W3 clearance: {v:?}"
    );
    let r = topo::union(&h, &pin_only, Tol::witness())
        .unwrap_or_else(|e| panic!("the pin alone: {e:?}"));
    let b = &r.body().expect("non-empty").body;
    assert_eq!(topo::validate_geometric(b, Tol::witness()), Ok(()));
    close(
        volume(b),
        volume(&h) + volume(&pin_only) - 0.006,
        "the pin's union",
    );
    for (q, want) in [
        // The pin's piece inside the tube.
        (Point3::new(2.0, 0.0, -0.05), true),
        // Torus only, beside the pin, inside a scrape oval's lens side.
        (Point3::new(1.9, 0.45, -0.05), true),
        // Torus only, far round the ring.
        (Point3::new(0.0, 0.0, -2.0), true),
        // Bracket only.
        (Point3::new(3.1, 0.0, 0.0), true),
        // Neither: between the tube and the bracket wall.
        (Point3::new(2.7, 0.0, -0.1), false),
    ] {
        assert_eq!(in_solid(b, q), Some(want), "{q:?}");
    }
}

/// The bracket without its foot: the pin, the bridge and the upright.
/// Its profile is `0.99 m²` (the pin `0.1 × 1.1`, the bridge
/// `1.15 × 0.2`, the upright `0.2 × 3.25`), `0.6` thick, so `0.594 m³`.
fn pin_only_bracket() -> AtRestBody<f64> {
    let bracket = bracket_xz(
        &[
            (1.95, -0.1),
            (2.05, -0.1),
            (2.05, 0.8),
            (3.0, 0.8),
            (3.0, -2.45),
            (3.2, -2.45),
            (3.2, 1.0),
            (1.95, 1.0),
        ],
        0.3,
    );
    finished("the pin-only bracket", bracket, Tol::witness())
}

/// **The pin alone under ∖ and ∩, both orders, in closed form.** The
/// pin's piece below the half donut's cap, `0.1 × 0.6 × 0.1 = 0.006`,
/// lies wholly inside the tube (every point is within `√(0.05² + 0.3²)`
/// of the spine), and the rest of the bracket stands clear of it. So
/// `h ∩ p = 0.006`, `h ∖ p = π²/2 − 0.006` (the half donut is
/// `π²R r²`, `R = 2`, `r = 0.5`) and `p ∖ h = 0.594 − 0.006`, each valid
/// at tier 3 and each placing the witnesses where the two operands do.
/// The section certificate clears every pair (the row above), so
/// nothing but the torus's place on the roster stands between these
/// and a refusal.
#[test]
fn the_pin_alone_answers_subtract_and_intersect_in_closed_form() {
    let (h, p) = (half_donut(), pin_only_bracket());
    let half = std::f64::consts::PI.powi(2) / 2.0;
    close(volume(&h), half, "the half donut");
    close(volume(&p), 0.594, "the pin-only bracket");
    // (the pin's piece in the tube, above the cap in the pin, the
    // torus beside the pin, the torus far round the ring, the upright)
    let q = [
        Point3::new(2.0, 0.0, -0.05),
        Point3::new(2.0, 0.0, 0.5),
        Point3::new(1.9, 0.45, -0.05),
        Point3::new(0.0, 0.0, -2.0),
        Point3::new(3.1, 0.0, 0.0),
    ];
    for (what, r, want, inside) in [
        (
            "h ∩ p",
            topo::intersect(&h, &p, Tol::witness()),
            0.006,
            [true, false, false, false, false],
        ),
        (
            "h ∖ p",
            topo::subtract(&h, &p, Tol::witness()),
            half - 0.006,
            [false, false, true, true, false],
        ),
        (
            "p ∖ h",
            topo::subtract(&p, &h, Tol::witness()),
            0.594 - 0.006,
            [false, true, false, false, true],
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = &r.body().expect("non-empty").body;
        assert_eq!(
            topo::validate_geometric(b, Tol::witness()),
            Ok(()),
            "{what}"
        );
        close(volume(b), want, what);
        for (&x, want) in q.iter().zip(inside) {
            assert_eq!(in_solid(b, x), Some(want), "{what} at {x:?}");
        }
    }
    for (&x, (in_h, in_p)) in q.iter().zip([
        (true, true),
        (false, true),
        (true, false),
        (true, false),
        (false, true),
    ]) {
        assert_eq!(in_solid(&h, x), Some(in_h), "the half donut at {x:?}");
        assert_eq!(in_solid(&p, x), Some(in_p), "the pin-only bracket at {x:?}");
    }
}

/// **The sphere analogue: a dome and a bracket whose foot cuts a cap off
/// the dome's side, clear of its seams, while the bracket's top crosses
/// the dome's crown.** On main every op answered a valid body missing
/// the side cap: `dome ∩ bracket` came back as the crown alone, and a
/// point inside the side cap, inside both operands, read `Out` of it.
/// The guard proves the side circle inside both faces (R-loop), and the
/// crossings path cuts the dome's face in through it and re-enters, so
/// every op builds at its closed form: the two caps, of heights `0.1`
/// (the crown) and `0.05` (the side, under the foot's near face at
/// `0.95` along `cap_dir`), are disjoint, the side cap's highest point
/// lying at `y = sin 48.2° < 0.9`.
#[test]
fn a_sphere_cap_behind_crossings_elsewhere_builds_every_op() {
    let (d, c) = (dome(), dome_bracket());
    let band = geom_core::Band::linear(Tol::witness()).expect("the run's band");
    let q = Point3::origin() + cap_dir() * 0.97;
    for (name, body) in [("dome", &d), ("bracket", &c)] {
        assert!(
            matches!(
                topo::point_in_solid(body, q, band, Tol::witness()),
                Ok(topo::SolidContainment::In)
            ),
            "the witness point is inside the {name}"
        );
    }
    assert!(
        verdicts(&d, &c).iter().any(|v| v == "Err(Loop)"),
        "{:?}",
        verdicts(&d, &c)
    );
    let cap = |h: f64| std::f64::consts::PI * h * h * (3.0 - h) / 3.0;
    let both = cap(0.1) + cap(0.05);
    let (vd, vc) = (2.0 * std::f64::consts::PI / 3.0, volume(&c));
    for (what, r, want, inside) in [
        (
            "dome ∪ bracket",
            topo::union(&d, &c, Tol::witness()),
            vd + vc - both,
            true,
        ),
        (
            "dome ∩ bracket",
            topo::intersect(&d, &c, Tol::witness()),
            both,
            true,
        ),
        (
            "dome ∖ bracket",
            topo::subtract(&d, &c, Tol::witness()),
            vd - both,
            false,
        ),
        (
            "bracket ∖ dome",
            topo::subtract(&c, &d, Tol::witness()),
            vc - both,
            false,
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        sweep::test_support::cut_trace::assert_no_cut_trace(what, &r, [&d, &c]);
        let b = &r.body().expect("non-empty").body;
        assert_eq!(
            topo::validate_geometric(b, Tol::witness()),
            Ok(()),
            "{what}"
        );
        close(volume(b), want, what);
        assert_eq!(
            in_solid(b, q),
            Some(inside),
            "{what} at the side cap's witness"
        );
    }
}

/// **The sphere lane the guard must leave answering.** The bracket's top
/// box alone cuts the dome's crown at `y = 0.9`: the section circle
/// crosses the dome's seams, so the pair has events, and the other box
/// faces stand clear of the ball. The answers are the closed forms —
/// the crown cap `πh²(3r − h)/3` at `h = 0.1` and its complements —
/// valid at tier 3.
#[test]
fn the_crown_alone_still_answers_its_closed_form() {
    let (d, t) = (dome(), top_box());
    let cap = std::f64::consts::PI * 0.01 * (3.0 - 0.1) / 3.0;
    let dome_v = 2.0 * std::f64::consts::PI / 3.0;
    let box_v = 1.2 * 0.6 * 1.2;
    for (what, r, want) in [
        ("dome ∩ top", topo::intersect(&d, &t, Tol::witness()), cap),
        (
            "dome ∖ top",
            topo::subtract(&d, &t, Tol::witness()),
            dome_v - cap,
        ),
        (
            "dome ∪ top",
            topo::union(&d, &t, Tol::witness()),
            dome_v + box_v - cap,
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = &r.body().expect("non-empty").body;
        assert_eq!(
            topo::validate_geometric(b, Tol::witness()),
            Ok(()),
            "{what}"
        );
        close(volume(b), want, what);
    }
}

/// **Whatever ∪ answers for the half donut and bracket, it does not
/// count the lens twice.** The pre-guard answer was a valid body of
/// volume `vol(H) + vol(C) − 0.006` — only the pin's overlap removed.
/// The true union is smaller by the lens, so a body at that volume (or
/// above) is the wrong answer, and a refusal is the only other outcome
/// this row accepts.
#[test]
fn the_half_donut_union_never_counts_the_lens_twice() {
    let (h, c) = (half_donut(), torus_bracket());
    let truth = volume(&h) + volume(&c) - (0.006 + oval_lens_volume());
    if let Ok(r) = topo::union(&h, &c, Tol::witness()) {
        let got = volume(&r.body().expect("non-empty").body);
        assert!(
            (got - truth).abs() <= 1e-6,
            "the union's volume {got} is not the true union's {truth} \
             (vol A + vol B − the pin's 0.006 − the oval's lens)"
        );
    }
}

/// **The oval's lens**: the part of the donut (`R = 2`, `r = 0.5` about
/// `y`) below `z = −2.45`, which lies inside the bracket's foot. At
/// height `y` the tube's section is the annulus `2 ± s(y)`,
/// `s = √(0.25 − y²)`; the plane `z = −2.45` cuts off the outer disc's
/// circular segment `a²·acos(d/a) − d·√(a² − d²)` (`a = 2 + s`,
/// `d = 2.45`) wherever `a > d`, and the inner disc never reaches it.
/// Integrated over `y` by composite Simpson; the integrand's square-root
/// edge at `|y| = √(0.25 − 0.45²)` is resolved by the step count.
fn oval_lens_volume() -> f64 {
    let d = 2.45_f64;
    let y0 = (0.25_f64 - 0.45 * 0.45).sqrt();
    let segment = |y: f64| {
        let a = 2.0 + (0.25 - y * y).max(0.0).sqrt();
        if a <= d {
            0.0
        } else {
            a * a * (d / a).acos() - d * (a * a - d * d).sqrt()
        }
    };
    let n = 20_000;
    let h = 2.0 * y0 / f64::from(n);
    let mut sum = segment(-y0) + segment(y0);
    for i in 1..n {
        let w = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += w * segment(-y0 + h * f64::from(i));
    }
    sum * h / 3.0
}

/// **The lens is far above the row's tolerance**, so the row above
/// tells the true union from the lens counted twice. The bracket: the
/// segment at `y = 0` (`≈ 0.0147 m²`) over a width of at most the chord
/// `2·√(0.25 − 0.45²) ≈ 0.436 m` bounds it above, and it is not a
/// sliver below.
#[test]
fn the_oval_lens_is_well_above_the_rows_tolerance() {
    let lens = oval_lens_volume();
    assert!(lens > 1e-3, "the lens volume {lens}");
    assert!(lens < 0.02, "the lens volume {lens}");
}

/// **The corner bar: a second lens, built true.** A `0.2`-square bar
/// across the donut's hole, cut to the length that puts all eight
/// corners on the inner face. Its end squares' edges along `y` keep a
/// constant `ρ`, so their interiors run inside the tube, and the lens
/// between each end square and the tube is bounded only by the corners'
/// own contacts. Each end square stands past the inner equator and cuts
/// one null oval, a general spiric quartic, which the section value
/// marches: the union builds a valid body, held to the donut's and the
/// bar's closed forms less their overlap, which [`corner_bar_overlap`]
/// integrates apart from the kernel, and so does every other op that
/// passes the piece sort, whose probe reads no torus face a marched edge
/// trims.
#[test]
fn the_corner_bar_builds_its_lenses() {
    let d = donut();
    let hw = 0.1_f64;
    let rho = 2.0 - (0.25 - hw * hw).sqrt();
    let z = (rho * rho - hw * hw).sqrt();
    let b = finished(
        "the corner bar",
        boxed((-hw, hw), (-hw, hw), (-z, z)),
        Tol::witness(),
    );
    let (vd, vb, vo) = (
        core::f64::consts::PI.powi(2),
        4.0 * hw * hw * 2.0 * z,
        corner_bar_overlap(hw, z),
    );
    assert!(vo > 0.0, "the bar's ends cut the tube");
    let (mut held, mut sorted) = (0, Vec::new());
    for (what, r, want) in [
        ("∪", topo::union(&d, &b, Tol::witness()), vd + vb - vo),
        ("∩", topo::intersect(&d, &b, Tol::witness()), vo),
        ("∖", topo::subtract(&d, &b, Tol::witness()), vd - vo),
        (
            "∖ reversed",
            topo::subtract(&b, &d, Tol::witness()),
            vb - vo,
        ),
    ] {
        let r = match r {
            // The piece sort's probe reads no torus face a marched edge
            // trims (`work/inside/point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord.md`).
            Err(topo::BooleanError::Pieces(topo::PieceSortError::Probe {
                source: topo::PointInSolidError::PartialTorusFace { .. },
                ..
            })) if what != "∪" => {
                sorted.push(what);
                continue;
            }
            r => r.unwrap_or_else(|e| panic!("{what}: the corner bar builds, got {e:?}")),
        };
        let body = r.body().unwrap_or_else(|| panic!("{what}: a body"));
        assert_eq!(
            topo::validate_geometric(&body.body, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        let got = volume(&body.body);
        assert!(
            (got - want).abs() < 1e-8,
            "{what}: volume {got} against {want}"
        );
        held += usize::from(what != "∪");
    }
    // The ops past ∪ that stop at the piece sort read no torus face a
    // marched edge trims (`work/inside/point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord.md`);
    // at least one builds and is held to its truth.
    assert!(
        held >= 1,
        "no op past ∪ builds to its truth; at the piece sort: {sorted:?}"
    );
}

/// **The corner bar's overlap with the donut** `R = 2`, `r = 0.5` about
/// `y`: over the bar's square `|x|, |y| ≤ hw` by the midpoint rule, the
/// run of `|z| ≤ z_end` where `√(x² + z²)` reaches the tube's inner wall
/// at height `y`, `2 − √(r² − y²)`, taken in closed form. At 600 × 600
/// cells it is within `1e-9` of the limit.
pub(crate) fn corner_bar_overlap(hw: f64, z_end: f64) -> f64 {
    let n = 600_u32;
    let h = 2.0 * hw / f64::from(n);
    let mut sum = 0.0;
    for i in 0..n {
        let x = -hw + (f64::from(i) + 0.5) * h;
        for j in 0..n {
            let y = -hw + (f64::from(j) + 0.5) * h;
            let inner = 2.0 - (0.25 - y * y).sqrt();
            let from = (inner * inner - x * x).max(0.0).sqrt();
            sum += 2.0 * (z_end - from).max(0.0);
        }
    }
    sum * h * h
}

/// The full donut, `R = 2`, `r = 0.5` about `y`.
fn donut() -> AtRestBody<f64> {
    let vp = validated(vec![revolve_common::donut_profile()]);
    let donut = revolve(&vp, axis_y(), Revolution::Full, Tol::witness())
        .expect("the donut revolves")
        .body;
    finished("the donut", donut, Tol::witness())
}

/// A wedge above the donut, `6` deep in `z`: its profile runs from
/// `y = 2.2` at `x = −3` down to `y = 0.4` at `x = 3` along the
/// underside `0.3x + y = 1.3`, and up to `y = 2.5` — `7.2 m²`.
fn wedge_above_the_donut() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(-3.0, 2.2),
        Point2::new(3.0, 0.4),
        Point2::new(3.0, 2.5),
        Point2::new(-3.0, 2.5),
    ]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, -3.0));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the wedge profile validates");
    let wedge = sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: 6.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the wedge extrudes")
    .body;
    finished("the wedge", wedge, Tol::witness())
}

/// **A wedge clear of the donut's carrier answers although its box
/// overlaps.** A wedge above the donut (`R = 2`, `r = 0.5` about `y`), its
/// underside tilted along the plane `0.3x + y = 1.3`: every face's
/// carrier plane clears the torus — the underside by its support
/// `R·|n⊥| + r ≈ 1.075` against a distance `≈ 1.245`, the top, the ends
/// and the caps by more — while the underside's BOX, running down to
/// `y = 0.4` at `x = 3`, overlaps the donut faces' boxes. There are no
/// crossings, so the fallback runs, and the section pass certifies each
/// pair apart (W0: the torus × plane classification returns no
/// component), so the fallback answers the two disjoint solids — `π²`
/// (the donut, `2π²Rr²`) plus the wedge's `7.2 × 6`.
#[test]
fn a_wedge_clear_of_the_donuts_carrier_is_answered_though_its_box_overlaps() {
    let (donut, wedge) = (donut(), wedge_above_the_donut());
    let r = topo::union(&donut, &wedge, Tol::witness())
        .unwrap_or_else(|e| panic!("the certified-apart pair is answered: {e:?}"));
    let b = r.body().expect("non-empty");
    assert_eq!(b.kind, topo::BooleanResultKind::Assembly);
    close(
        volume(&b.body),
        std::f64::consts::PI.powi(2) + 7.2 * 6.0,
        "donut ∪ wedge",
    );
}

/// **The same wedge under ∖ and ∩, both orders.** The section pass
/// certifies every pair apart, so the fallback's vertex probe answers
/// each op from the two disjoint solids: `donut ∖ wedge` is the donut
/// (`π²`), `wedge ∖ donut` the wedge (`43.2`), and `donut ∩ wedge`
/// empty. A point under the wedge's low end, inside its box but below
/// its underside, is in neither.
#[test]
fn the_wedge_clear_of_the_donut_answers_subtract_and_intersect() {
    let (d, w) = (donut(), wedge_above_the_donut());
    let q = [
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(0.0, 2.4, 0.0),
        Point3::new(2.5, 0.45, 0.0),
    ];
    for (what, r, want, kind, inside) in [
        (
            "donut ∖ wedge",
            topo::subtract(&d, &w, Tol::witness()),
            std::f64::consts::PI.powi(2),
            topo::BooleanResultKind::OperandA,
            [true, false, false],
        ),
        (
            "wedge ∖ donut",
            topo::subtract(&w, &d, Tol::witness()),
            7.2 * 6.0,
            topo::BooleanResultKind::OperandA,
            [false, true, false],
        ),
    ] {
        let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let b = r.body().expect("non-empty");
        assert_eq!(b.kind, kind, "{what}");
        assert_eq!(
            topo::validate_geometric(&b.body, Tol::witness()),
            Ok(()),
            "{what}"
        );
        close(volume(&b.body), want, what);
        for (&x, want) in q.iter().zip(inside) {
            assert_eq!(in_solid(&b.body, x), Some(want), "{what} at {x:?}");
        }
    }
    assert!(
        matches!(
            topo::intersect(&d, &w, Tol::witness()),
            Ok(topo::BooleanResult::Empty)
        ),
        "donut ∩ wedge is empty"
    );
}

/// The bump's control-net height: its interior control points stand
/// at `z = BUMP_H`, its boundary rows in `z = 0`.
const BUMP_H: f64 = 2.0;

/// A block `[−2, 2]² × [−1, 0]` whose top face carries a bicubic bump:
/// a `4 × 4` net over the square, boundary rows in `z = 0` (so the
/// four top edges are the lines they were) and the interior four at
/// `BUMP_H`. The bump peaks at `(3/4)²·BUMP_H` over the centre.
fn nurbs_bump() -> Body<f64> {
    use geom_core::spline::KnotVector;
    let mut body = boxed((-2.0, 2.0), (-2.0, 2.0), (-1.0, 0.0));
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut control = Vec::new();
    for i in 0..4 {
        for j in 0..4 {
            let inner = (1..3).contains(&i) && (1..3).contains(&j);
            control.push(Point3::new(
                -2.0 + 4.0 * f64::from(i) / 3.0,
                -2.0 + 4.0 * f64::from(j) / 3.0,
                if inner { BUMP_H } else { 0.0 },
            ));
        }
    }
    let patch = geom::NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 16]).unwrap();
    let top = body
        .faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.origin().z.abs() < 1e-12 && frame.axis().z.abs() > 0.5
            )
        })
        .map(|(k, _)| k)
        .expect("the block has a top face");
    // Lifts RechartStrandsDescriptions: the bump's net is the fixture; the top edges stay the lines they were.
    body.set_face_surface_unvouched_for_tests(
        top,
        topo::construction::FaceSurface::New {
            surface: geom::Surface::Nurbs(std::sync::Arc::new(patch)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .expect("the bump replaces the top face's carrier");
    body
}

/// A clamp over the bump block: a plate `[−3, 3]² × [0.8, 2.5]` whose
/// underside grazes the bump in an oval interior to both faces, hung on
/// a leg outside the block at `x ∈ [−3, −2.5]` from a bar
/// `[−3, 3] × [−1, 1] × [−0.7, −0.3]` that runs through the block. The
/// bar's four long edges pierce the block's `x = ±2` walls (the
/// crossings). Every clamp edge stands below `z = 0`, at `x ≤ −2.5` or
/// `x = 3`, or at `y = ±3`: clear of the bump face's box.
fn nurbs_clamp() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let plate = finished(
        "the plate",
        boxed((-3.0, 3.0), (-3.0, 3.0), (0.8, 2.5)),
        tol,
    );
    let leg = finished(
        "the leg",
        boxed((-2.9, -2.5), (-1.2, 1.2), (-0.8, 1.0)),
        tol,
    );
    let bar = finished(
        "the bar",
        boxed((-2.8, 3.0), (-1.0, 1.0), (-0.7, -0.3)),
        tol,
    );
    let r = topo::union(&plate, &leg, Tol::witness()).expect("plate ∪ leg");
    let r = topo::union(&r.body().expect("non-empty").body, &bar, Tol::witness())
        .expect("(plate ∪ leg) ∪ bar");
    r.body().expect("non-empty").body.clone()
}

/// The bump face's pair verdicts: `(A kind, B kind, verdict)` for every
/// in-scope pair with a NURBS face.
fn nurbs_verdicts(a: &Body<f64>, b: &Body<f64>) -> Vec<String> {
    let kind = |x: &Body<f64>, f| x.face_surface(f).expect("its surface resolves").kind();
    topo::test_support::section_report(topo::BooleanOp::Union, a, b, Tol::witness())
        .expect("the reduction runs")
        .into_iter()
        .map(|(fa, fb, v)| (kind(a, fa), kind(b, fb), v))
        .filter(|(ka, kb, _)| [ka, kb].contains(&&geom::SurfaceKind::Nurbs))
        .map(|(ka, kb, v)| format!("{ka:?} × {kb:?}: {v}"))
        .collect()
}

/// **The NURBS graze: a bump a clamp's plate grazes in an oval, behind
/// crossings elsewhere.** The oval is interior to both faces and no edge
/// event marks it; the bar's crossings through the block's walls are the
/// only events. The section certificate examines the bump × plate pair:
/// the plane cuts the bump's control net, so the guard reads the
/// section whole (C3's `ImplicitSection::all`), which lists the oval as one
/// closed loop with its witness. The pair has no event, so the witness
/// decides it, and the bump face's region does not place it (its
/// pcurves are the stranded top's, below): the pair refuses undecided,
/// in both operand orders. Red against a scope that leaves NURBS out (no
/// NURBS pair is examined), against W0 reading any one control point
/// clear of the plane rather than all (the pair is parted), and against
/// the boundary clause read true for a closed loop (the pair clears).
///
/// The bump block is not a finished body: its top edges keep the line
/// descriptions of the plane the bump replaced, so the at-rest gate
/// refuses it there (and on the bump's pcurves) before any boolean takes
/// it. The row pins that refusal, so the day the bump block is built as
/// a finished body it goes red and the door legs return.
#[test]
fn a_nurbs_graze_behind_crossings_is_refused_on_every_op() {
    let (a, b) = (nurbs_bump(), nurbs_clamp());
    assert_eq!(
        nurbs_verdicts(&a, &b),
        vec!["Nurbs × Plane: Err(Undecided)".to_string()],
        "the bump × plate pair is read whole and its loop refuses undecided"
    );
    assert_eq!(
        nurbs_verdicts(&b, &a),
        vec!["Plane × Nurbs: Err(Undecided)".to_string()],
        "the same with the operands swapped"
    );
    let errors = topo::finish(topo::Built::of(a), Tol::witness())
        .expect_err("the stranded bump block is not a finished body");
    assert_eq!(
        errors
            .iter()
            .filter(|e| matches!(e, topo::ValidationError::DescriptionNotAdjacent { .. }))
            .count(),
        4,
        "the four top edges keep the replaced plane's descriptions: {errors:?}"
    );
    assert!(
        errors.iter().all(|e| matches!(
            e,
            topo::ValidationError::DescriptionNotAdjacent { .. }
                | topo::ValidationError::Pcurve { .. }
        )),
        "every finding is the stranded top's: {errors:?}"
    );
}

/// **A plane clear of the bump's control net is parted before the
/// certificate is asked, though its box overlaps.** A wedge over the bump block whose underside
/// rises along `z = 2.4 + 0.3x`: every control point of the net lies
/// below it (the inner four by `0.2` at the least, at `x = −2/3`), while
/// the underside's box reaches down to `z = 1.5` into the bump face's.
/// Every wedge edge stands at `x = ±3` or `y = ±3`, so the pair meets no
/// crossing, and the walk's narrow phase (`separating`) parts
/// it along the underside's own normal before the certificate is asked.
/// Red against the walk reading the box overlap alone, which hands the
/// pair to the certificate's W0 (whose own row is `section_cert_rows`'
/// NURBS × plane one).
#[test]
fn a_plane_clear_of_the_bumps_net_never_reaches_the_certificate() {
    let wedge = {
        let lp = ProfileLoop::polygon([
            Point2::new(-3.0, 1.5),
            Point2::new(3.0, 3.3),
            Point2::new(3.0, 3.5),
            Point2::new(-3.0, 3.5),
        ]);
        let vp = profile::Profile::new(
            profile::SketchPlane::from_frame(geom_core::test_support::rigid(
                &Affine3::from_parts(
                    Mat3::from_cols(Vec3::unit_x(), Vec3::unit_z(), -Vec3::unit_y()),
                    Vec3::new(0.0, 3.0, 0.0),
                ),
                geom_core::Tol::witness(),
            )),
            vec![lp],
        )
        .validate(Tol::witness())
        .expect("the wedge profile validates");
        sweep::extrude(
            &vp,
            sweep::Extrusion::Distance {
                depth: 6.0,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .expect("the wedge extrudes")
        .body
    };
    assert_eq!(nurbs_verdicts(&nurbs_bump(), &wedge), Vec::<String>::new());
}
