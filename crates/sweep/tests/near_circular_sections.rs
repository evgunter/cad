//! **The pose decides circle against ellipse once** (Ev, PR 5156,
//! `circular-axes-refuses-between-the-rim-alignment-band-and-the-axes-band`):
//! a section whose tilt the table reads definitely off square is the
//! exact `Ellipse`, however near-circular its semi-axes.
//!
//! Three tilts per scale `r ∈ {1e-2, 1, 1e2}` (and `1e3` for the
//! section rows), at the run's ε, all past
//! the pose's own band and all where the semi-axes differ by at most
//! about Kε/4, far inside the band: just clear of the
//! pose band, where `a − b ≈ ε/2`, and where `a − b ≈ Kε/4`. At each the
//! table serves the ellipse and the served carrier misses both surfaces
//! by rounding along its whole length (measured in double-double), a
//! split of a real body succeeds with both halves passing tiers 1–3 at
//! their closed-form volumes, and a Boolean of the tilted operand
//! against a box builds at its closed-form volume. A tilt in the pose's
//! band reads the same ellipse (the plane × cylinder and plane × cone
//! rows are lane choices, D3); the cylinder pair's band refuses, naming
//! the pose's own predicate.
//!
//! Each section row stands its configuration in three frames (as built,
//! turned about a generic axis, and turned then carried about 1 km off),
//! and the body rows are repeated densely in the turned frame: an
//! axis-aligned frame rounds most of the section's products exactly,
//! which a carrier's frame cannot count on. A sliver crossing of equal
//! walls serves its long bisector semi-axis to a few `u`, down to where
//! `1 − cos φ` rounds to nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom::{Curve3, Surface};
use geom_brep::Reach;
use geom_brep::intersect::{
    EqualCylinderSection, PlaneConeSection, PlaneCylinderSection, SectionError,
    cylinder_cylinder_section, plane_cone_section, plane_cylinder_section,
};
use geom_core::exact::Dd;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

const SCALES: [f64; 3] = [1e-2, 1.0, 1e2];

/// The section rows' scales: [`SCALES`] and a wall a kilometre across.
const SECTION_SCALES: [f64; 4] = [1e-2, 1.0, 1e2, 1e3];

/// The body rows' scales in the turned frame.
const TURNED_SCALES: [f64; 7] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];

/// The sines of the three tilts across the old gap for a section
/// whose pose margin is `sin θ` levered at `lever` and whose semi-axes
/// differ by `spread·sin²θ`: just clear of the pose band, where the
/// semi-axes differ by ε/2, and where they differ by Kε/4.
fn gap_sines(lever: f64, spread: f64) -> [f64; 3] {
    let (eps, hi) = (tol().eps(), band().escalate());
    let s = [
        4.0 * hi / lever,
        (eps / 2.0 / spread).sqrt(),
        (hi / 4.0 / spread).sqrt(),
    ];
    assert!(
        s[0] < s[1] && s[1] < s[2],
        "lever {lever:e}: the gap is open at this ε ({s:?})"
    );
    s
}

/// [`gap_sines`] and, where the frame's rounding is largest against
/// the tilt, five more just past the pose band.
fn dense_sines(lever: f64, spread: f64) -> Vec<f64> {
    let hi = band().escalate();
    [6.0, 10.0, 16.0, 25.0, 40.0]
        .map(|k| k * hi / lever)
        .into_iter()
        .chain(gap_sines(lever, spread))
        .collect()
}

/// The sine of a tilt in the pose's band at `lever`.
fn banded_sine(lever: f64) -> f64 {
    (band().zero() + band().escalate()) / 2.0 / lever
}

// ---- double-double, for measuring a served carrier's miss ----

type V = [Dd; 3];

fn v(p: Vec3<f64>) -> V {
    [Dd::of(p.x), Dd::of(p.y), Dd::of(p.z)]
}

fn between(p: Point3<f64>, q: Point3<f64>) -> V {
    [
        Dd::difference(p.x, q.x),
        Dd::difference(p.y, q.y),
        Dd::difference(p.z, q.z),
    ]
}

fn dot(a: V, b: V) -> Dd {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn axb(a: V, s: Dd) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn minus(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `p`'s distance off the plane through `q` with normal `n` (any length).
fn off_plane(p: Point3<f64>, q: Point3<f64>, n: Vec3<f64>) -> f64 {
    (dot(between(p, q), v(n)) / dot(v(n), v(n)).sqrt())
        .hi()
        .abs()
}

/// `p`'s height along and distance from the line `o + t·a`.
fn about(p: Point3<f64>, o: Point3<f64>, a: Vec3<f64>) -> (Dd, Dd) {
    let (w, a) = (between(p, o), v(a));
    let aa = dot(a, a);
    let h = dot(w, a) / aa;
    let radial = minus(w, axb(a, h));
    (h * aa.sqrt(), dot(radial, radial).sqrt())
}

/// How far `p` misses the stored surface `s`, a cylinder or a cone.
fn off_surface(p: Point3<f64>, s: &Surface<f64>) -> f64 {
    match *s {
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            (about(p, origin, axis).1 - Dd::of(radius.get())).hi().abs()
        }
        Surface::Cone { frame, slope, .. } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let (h, rho) = about(p, apex, axis);
            let (sin, cos) = slope.sin_cos();
            (rho * Dd::of(cos) - h * Dd::of(sin)).hi().abs()
        }
        _ => unreachable!("a cylinder or a cone"),
    }
}

/// The largest miss of `curve` off each of `surfaces`, over its whole
/// period, against the rounding of its own evaluation: a multiple of
/// the unit roundoff at the curve's own coordinate scale. A non-finite
/// semi-axis, sample or miss fails the row.
fn assert_on(
    what: &str,
    curve: &Curve3<f64>,
    plane: Option<(Point3<f64>, Vec3<f64>)>,
    surfaces: &[&Surface<f64>],
) {
    assert_on_within(what, curve, plane, surfaces, f64::INFINITY);
}

/// [`assert_on`] over the part of the curve within `reach` of its
/// centre, at the rounding of that part's coordinates.
fn assert_on_within(
    what: &str,
    curve: &Curve3<f64>,
    plane: Option<(Point3<f64>, Vec3<f64>)>,
    surfaces: &[&Surface<f64>],
    reach: f64,
) {
    let Curve3::Ellipse(conic_k) = *curve else {
        panic!("{what}: an ellipse, got {curve:?}");
    };
    let frame = conic_k.frame();
    let center = frame.origin();
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    assert!(
        semi_u.is_finite() && semi_v.is_finite(),
        "{what}: the served semi-axes are {semi_u:e} and {semi_v:e}"
    );
    let scale = (center - Point3::origin()).norm() + semi_u.max(semi_v).min(reach);
    let rounding = 8.0 * f64::EPSILON * scale;
    let (mut worst_plane, mut worst, mut read) = (0.0_f64, 0.0_f64, 0);
    // The whole period, or where the reach is finite, stations spread
    // evenly along the larger semi-axis's span within it, both sides,
    // each an eccentric anomaly, the parameter from the anchor's.
    let (s0, c0) = geom::Conic::principal_anomaly(&conic_k, 0.0);
    let anchor = s0.atan2(c0);
    let ts: Vec<f64> = if reach.is_finite() {
        let (major, along_u) = (semi_u.max(semi_v), semi_u >= semi_v);
        (0..=4096)
            .flat_map(|i| {
                let x = (f64::from(i) / 2048.0 - 1.0) * reach.min(major) / major;
                if along_u {
                    [x.acos(), -x.acos()]
                } else {
                    [x.asin(), PI - x.asin()]
                }
            })
            .map(|t| t - anchor)
            .collect()
    } else {
        (0..1 << 14)
            .map(|i| f64::from(i) / f64::from(1 << 14) * 2.0 * PI)
            .collect()
    };
    for t in ts {
        let p = curve.eval(t);
        assert!(
            p.x.is_finite() && p.y.is_finite() && p.z.is_finite(),
            "{what}: the carrier evaluates to {p:?} at {t}"
        );
        if (p - center).norm() > reach {
            continue;
        }
        read += 1;
        let misses = plane
            .map(|(q, n)| off_plane(p, q, n))
            .into_iter()
            .chain(surfaces.iter().map(|s| off_surface(p, s)));
        for (i, miss) in misses.enumerate() {
            assert!(miss.is_finite(), "{what}: a miss of {miss:e} at {t}");
            if i == 0 && plane.is_some() {
                worst_plane = worst_plane.max(miss);
            } else {
                worst = worst.max(miss);
            }
        }
    }
    assert!(read > 64, "{what}: {read} samples within the reach");
    assert!(
        worst_plane <= rounding && worst <= rounding,
        "{what}: the served ellipse misses the plane by {worst_plane:e} and the walls by \
         {worst:e}, past rounding {rounding:e} (ε {:e})",
        tol().eps()
    );
}

fn validated_halves(
    what: &str,
    body: &AtRestBody<f64>,
    q: Point3<f64>,
    n: Vec3<f64>,
    volumes: [f64; 2],
) {
    let plane = topo::test_support::split_plane(q, n, tol());
    let got = topo::splitting::split(body, &plane, tol()).unwrap_or_else(|e| {
        panic!(
            "{what}: the split refused: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    for (side, part, want) in [
        ("above", &got.above, volumes[0]),
        ("below", &got.below, volumes[1]),
    ] {
        let half = part
            .body()
            .unwrap_or_else(|| panic!("{what}: the {side} half is empty"));
        assert_volume(&format!("{what}, {side}"), half, want);
    }
}

/// `body` passes tiers 1–3 and its volume is `want` within its pad.
fn assert_volume(what: &str, body: &topo::AtRestBody<f64>, want: f64) {
    topo::validate_closed(body).unwrap_or_else(|e| panic!("{what}: tiers 1–2: {e:?}"));
    topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    let props = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: the volume refused {e:?}"));
    let slack = props.enclosure.volume_pad + 64.0 * f64::EPSILON * want.abs();
    assert!(
        (props.enclosure.volume - want).abs() <= slack,
        "{what}: volume {:e} against {want:e} (± {slack:e})",
        props.enclosure.volume
    );
}

fn rotated(body: &Body<f64>, about: Vec3<f64>, angle: f64) -> AtRestBody<f64> {
    moved_body(
        body,
        &Affine3::rotation_about_axis(Point3::origin(), about, angle),
    )
}

fn moved_body(body: &Body<f64>, map: &Affine3<f64>) -> AtRestBody<f64> {
    finished(
        "the moved body",
        topo::transform_rigid(body, &geom_core::test_support::rigid(map, tol())).unwrap(),
        tol(),
    )
}

/// A turn about a generic axis, which no coordinate of a row's
/// configuration survives exactly.
fn turn() -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.8).normalize(), 0.7)
}

/// The frames a section row stands its configuration in.
fn frames() -> [(&'static str, Affine3<f64>); 3] {
    [
        ("as built", Affine3::identity()),
        ("turned", turn()),
        (
            "far",
            Affine3::translation(Vec3::new(700.0, -500.0, 400.0)) * turn(),
        ),
    ]
}

fn moved(map: &Affine3<f64>, s: &Surface<f64>) -> Surface<f64> {
    let (p, v) = (|x| map.transform_point(x), |x| map.transform_vec(x));
    match *s {
        Surface::Plane {
            frame: carrier_frame,
        } => {
            let (origin, normal, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Plane {
                frame: geom::Frame::new(p(origin), v(normal), v(u_ref)),
            }
        }
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cylinder {
                frame: geom::Frame::new(p(origin), v(axis), v(u_ref)),
                radius,
            }
        }
        Surface::Cone {
            frame: carrier_frame,
            slope,
        } => {
            let (apex, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cone {
                frame: geom::Frame::new(p(apex), v(axis), v(u_ref)),
                slope,
            }
        }
        _ => unreachable!("a plane, a cylinder or a cone"),
    }
}

// ---- plane × cylinder ----

/// The predicate the rod's subtract stops on: the departure reading of a
/// bound's side of the box face.
const SECTOR_SIDE: geom_core::Predicate = topo::SectorPairRead::FaceDeparture.erased();

/// The site label of a rod row: its scale and the tilt's index in the
/// row's sines.
fn rod_site(frame: &str, r: f64, k: usize) -> String {
    format!("{frame}r {r:e}, tilt {k}")
}

/// The margin a rod row's site refuses with at `4·escalate`, in units of
/// the band's `zero`.
const AT_FOUR: f64 = 1.244;
/// The same at `6·escalate`.
const AT_SIX: f64 = 1.865;

/// A rod-minus-box row held at its stop on every ε row: it reads
/// every site and stops on the list of sites whose subtract escalates on
/// [`SECTOR_SIDE`] in band, the sites where `r·sin θ` is `4·escalate`
/// or `6·escalate`
/// (`work/splice/a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579.md`).
/// `refusing` names each such site with its margin in units of the band's
/// `zero`, the run's ε; the row pins the first two digits the margin prints
/// with at the row's `zero`, which at the least ε are not the multiple's
/// own. The departure reads the
/// stretch's middle, not its far end: that end stands in the band's gap
/// and owes a meeting (C5's end rule), so it is no free end and its
/// window stops the stretch an escalation short of it. The middle reads
/// a little under a quarter of the far end's `≈ -5` and `≈ -7.5` on the
/// parabola the span leaves by: [`AT_FOUR`] and [`AT_SIX`].
fn pinned_rod_row(what: &str, sites: usize, refusing: &[(String, f64)], row: fn()) {
    let band = format!(" in {:?}", band());
    let mut says = vec![format!(
        "{} of {sites} sites refuse in band",
        refusing.len()
    )];
    says.extend(refusing.iter().map(|(site, m)| {
        let printed = format!("{:e}", m * tol().eps());
        format!("{site}: -{}", &printed[..3])
    }));
    says.push(band);
    let says: Vec<&str> = says.iter().map(String::as_str).collect();
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::every_row(),
        what,
        &says,
        row,
    );
}

/// One site's subtract: the body, or `None` with the site and its
/// reading pushed on `refused` where it escalates on [`SECTOR_SIDE`] in
/// band. Any other refusal stops the row.
fn subtract_or_in_band(
    site: &str,
    rod: &AtRestBody<f64>,
    cutter: &AtRestBody<f64>,
    refused: &mut Vec<String>,
) -> Option<topo::BooleanResult<f64>> {
    let got = topo::subtract(rod, cutter, tol());
    let read = crate::common::escalation::in_band_on(&got, SECTOR_SIDE);
    match (got, read) {
        (Ok(got), _) => Some(got),
        (Err(_), Some(read)) => {
            refused.push(format!("{site}: {read}"));
            None
        }
        (Err(e), None) => panic!(
            "{site}: the subtract refused: {}",
            e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

/// The stop a rod row ends on where any site refused in band.
fn refused_in_band(sites: usize, refused: &[String]) {
    assert!(
        refused.is_empty(),
        "{} of {sites} sites refuse in band on {SECTOR_SIDE}: {}",
        refused.len(),
        refused.join("; ")
    );
}

/// The disk of radius `r` about `z` extruded over `z ∈ [0, r]`.
fn rod(r: f64) -> Body<f64> {
    sweep::test_support::prism(
        vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)],
        r,
        tol(),
    )
}

fn wall(r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn tilted_z(s: f64) -> Vec3<f64> {
    Vec3::new(s, 0.0, (1.0 - s * s).sqrt())
}

/// The table serves the tilted ellipse, on both surfaces to rounding,
/// in every frame, and in the pose's band too.
#[test]
fn a_near_square_plane_cuts_a_cylinder_in_its_exact_ellipse() {
    for (frame, map) in frames() {
        for r in SECTION_SCALES {
            let cyl = moved(&map, &wall(r));
            let q = map.transform_point(Point3::new(0.0, 0.0, 0.5 * r));
            let reach = {
                let lever = 5.0_f64.sqrt() * r;
                Reach::fixture(q, lever)
            };
            let section = |s: f64| {
                let plane = moved(
                    &map,
                    &Surface::Plane {
                        frame: geom::Frame::new(
                            Point3::new(0.0, 0.0, 0.5 * r),
                            tilted_z(s),
                            Vec3::unit_y(),
                        ),
                    },
                );
                plane_cylinder_section(&plane, &cyl, &reach, band())
            };
            for s in gap_sines(r, r / 2.0) {
                let what = format!("{frame}, r {r:e}, sin θ {s:e}");
                let got = section(s);
                let Ok(PlaneCylinderSection::TiltedEllipse(e)) = &got else {
                    panic!("{what}: the tilted ellipse, got {got:?}");
                };
                let n = map.transform_vec(tilted_z(s));
                assert_on(&what, e, Some((q, n)), &[&cyl]);
            }
            let s = banded_sine(r);
            let what = format!("{frame}, r {r:e} in the pose's band");
            let got = section(s);
            let Ok(PlaneCylinderSection::TiltedEllipse(e)) = &got else {
                panic!("{what}: the tilted ellipse, got {got:?}");
            };
            assert_on(&what, e, Some((q, map.transform_vec(tilted_z(s)))), &[&cyl]);
        }
    }
}

/// A split of the rod at each gap tilt: two halves at `π r²·r/2` each.
#[test]
fn a_near_square_split_of_a_rod_validates_its_halves() {
    for r in SCALES {
        let body = finished("the rod", rod(r), tol());
        let q = Point3::new(0.0, 0.0, 0.5 * r);
        let half = PI * r * r * r / 2.0;
        for s in gap_sines(r, r / 2.0) {
            validated_halves(
                &format!("r {r:e}, sin θ {s:e}"),
                &body,
                q,
                tilted_z(s),
                [half, half],
            );
        }
    }
}

/// The rod turned `θ` about `y`, minus the box over `z ≥ r/2`: the
/// rod's length below the box's face is `r/(2 cos θ)` along its axis,
/// and the cut's wedges cancel about it.
#[test]
fn a_near_square_rod_minus_a_box_builds() {
    pinned_rod_row(
        "the near-square rod minus a box",
        SCALES.len() * 3,
        // At the least ε the 100 m rod's rounding takes a part in 250 off its
        // margin, which prints `-1.698e-12` beside the others' `-1.704e-12`.
        &SCALES.map(|r| (rod_site("", r, 0), if r == 1e2 { 1.239 } else { AT_FOUR })),
        a_near_square_rod_minus_a_box_builds_row,
    );
}

/// The row [`a_near_square_rod_minus_a_box_builds`] runs, under its pin.
fn a_near_square_rod_minus_a_box_builds_row() {
    let (mut sites, mut refused) = (0, Vec::new());
    for r in SCALES {
        let cutter = finished(
            "the box",
            brick::<f64>(
                (-2.0 * r, 2.0 * r),
                (-2.0 * r, 2.0 * r),
                (0.5 * r, 2.0 * r),
                tol(),
            ),
            tol(),
        );
        for (k, s) in gap_sines(r, r / 2.0).into_iter().enumerate() {
            sites += 1;
            let site = rod_site("", r, k);
            let what = format!("{site} (sin θ {s:e})");
            let rod = rotated(&rod(r), Vec3::unit_y(), s.asin());
            let Some(got) = subtract_or_in_band(&site, &rod, &cutter, &mut refused) else {
                continue;
            };
            let cos = (1.0 - s * s).sqrt();
            assert_volume(
                &what,
                &got.body().expect("a body").body,
                PI * r * r * (0.5 * r / cos),
            );
        }
    }
    refused_in_band(sites, &refused);
}

// ---- plane × cone ----

/// The frustum of scale `S`: radius `r0 = S/2 + S/2` at `y = 0` and
/// `r1 = S/2` at `y = S`, half-angle `atan ½`, apex above on `y`.
struct Frustum {
    /// `None` at 1 km, where the frustum's largest coordinate is the
    /// session box's own edge: the section rows read only its cone there,
    /// and no body is built.
    body: Option<Body<f64>>,
    cone: Surface<f64>,
    r0: f64,
    r1: f64,
    /// The apex's height over the base.
    apex: f64,
}

fn frustum(scale: f64) -> Frustum {
    let alpha = 0.5_f64.atan();
    let (h, r1) = (scale, 0.5 * scale);
    let r0 = r1 + h * alpha.tan();
    // The session box bounds each coordinate (`[tolerance.units]`), and
    // the frustum's largest is `max(r0, h) = S`. At the kilometre scale
    // that is the box's own edge, decided by rounding, so the body is
    // built only at the scales well inside it; the kilometre rows read
    // the cone alone.
    let body = (r0.max(h) <= 0.5 * geom_core::tolerance::SESSION_BOX_EXTENT).then(|| {
        test_utils::kernel_limit::pinned(
            sweep::test_support::try_revolved_about_y_at(
                vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(r0, 0.0), 0.0),
                    (Point2::new(r1, h), 0.0),
                    (Point2::new(0.0, h), 0.0),
                ],
                sweep::Revolution::Full,
                tol(),
            ),
            tol().eps(),
            &[],
            "the frustum",
        )
        .expect("a frustum well inside the box builds")
    });
    let apex = h + r1 / alpha.tan();
    Frustum {
        body,
        cone: Surface::Cone {
            frame: geom::Frame::new(
                Point3::new(0.0, apex, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::unit_x(),
            ),
            slope: geom::ConeSlope::fixture(0.5_f64),
        },
        r0,
        r1,
        apex,
    }
}

/// **A zero pad is the closed form's, rounding and all.** A frustum
/// measures with `volume_pad == 0.0` (every face takes a closed form),
/// and its volume is off its exact value by the rounding of its faces'
/// flux terms, which no pad states (`topo::MassProperties`): within
/// `4·u·|V|`, as built and turned, at every body scale ([`SCALES`]).
/// Measured at 2.2 or less of `u·|V|`. The bound is in units of the
/// volume, not of the terms: a walk that read the faces about a point
/// far from the body would grow its terms and its error together, and
/// reds here (moving every shell's reference 1 km off does).
///
/// A pose carried far is not a row here. There the rigid motion rounds
/// each vertex by about `u` of its distance, which moves the stored
/// geometry off the frustum this row's closed form names; that is
/// the motion's rounding, not the measurement's.
#[test]
fn a_frustums_zero_pad_carries_its_closed_forms_rounding() {
    let u = f64::EPSILON / 2.0;
    for scale in SCALES {
        let f = frustum(scale);
        let want = PI * scale / 3.0 * (f.r0 * f.r0 + f.r0 * f.r1 + f.r1 * f.r1);
        for (pose, map) in [("as built", Affine3::identity()), ("turned", turn())] {
            let body = moved_body(f.body.as_ref().expect("the frustum builds"), &map);
            let props =
                topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
                    .expect("it measures");
            assert_eq!(
                props.enclosure.volume_pad, 0.0,
                "{scale:e} {pose}: every face is closed-form"
            );
            let err = (props.enclosure.volume - want).abs();
            assert!(
                err <= 4.0 * u * want,
                "{scale:e} {pose}: {} against {want}, off by {err:e}, {:.2} of u·|V|",
                props.enclosure.volume,
                err / (u * want)
            );
        }
    }
}

fn tilted_y(s: f64) -> Vec3<f64> {
    Vec3::new(s, (1.0 - s * s).sqrt(), 0.0)
}

/// The volume of the cone from its apex to the plane at distance
/// `delta` from it, tilted `θ` off square: a third of the section
/// ellipse's area times `delta`, the semi-axes the table's closed form.
fn apex_cone_volume(delta: f64, s: f64) -> f64 {
    let alpha = 0.5_f64.atan();
    let (sa, ca) = alpha.sin_cos();
    let c = (1.0 - s * s).sqrt();
    let k = (ca * c - sa * s) * (ca * c + sa * s);
    let (major, minor) = (delta * sa * ca / k, delta * sa / k.sqrt());
    PI * major * minor * delta / 3.0
}

/// The frustum's semi-axis spread per `sin²θ` at the rim radius `ρ`:
/// `a − b ≈ ρ·sin²θ·(1/2 + tan²α)`, `tan α = 1/2`.
fn cone_spread(rho: f64) -> f64 {
    rho * 0.75
}

#[test]
fn a_near_square_plane_cuts_a_frustum_in_its_exact_ellipse() {
    for (frame, map) in frames() {
        for scale in SECTION_SCALES {
            let f = frustum(scale);
            let cone = moved(&map, &f.cone);
            let q0 = Point3::new(0.0, 0.5 * scale, 0.0);
            let q = map.transform_point(q0);
            let rim = 0.5 * (f.r0 + f.r1);
            let lever = (2.0 * f.r0).max((scale * scale + (f.r0 + f.r1).powi(2)).sqrt());
            let reach = Reach::fixture(map.transform_point(Point3::new(0.0, f.apex, 0.0)), lever);
            let section = |s: f64| {
                let plane = moved(
                    &map,
                    &Surface::Plane {
                        frame: geom::Frame::new(q0, tilted_y(s), Vec3::unit_z()),
                    },
                );
                plane_cone_section(&plane, &cone, &reach, band())
            };
            for s in gap_sines(f.r1, cone_spread(rim)) {
                let what = format!("{frame}, scale {scale:e}, sin θ {s:e}");
                let got = section(s);
                let Ok(PlaneConeSection::TiltedEllipse(e)) = &got else {
                    panic!("{what}: the tilted ellipse, got {got:?}");
                };
                let n = map.transform_vec(tilted_y(s));
                assert_on(&what, e, Some((q, n)), &[&cone]);
            }
            let s = banded_sine(lever);
            let what = format!("{frame}, scale {scale:e} in the pose's band");
            let got = section(s);
            let Ok(PlaneConeSection::TiltedEllipse(e)) = &got else {
                panic!("{what}: the tilted ellipse, got {got:?}");
            };
            assert_on(
                &what,
                e,
                Some((q, map.transform_vec(tilted_y(s)))),
                &[&cone],
            );
        }
    }
}

/// A split of the frustum at each gap tilt (levered at its top rim, the
/// rim edge's own plane-parallel question): the halves are the frustum
/// below and above the plane through its mid-height axis point.
#[test]
fn a_near_square_split_of_a_frustum_validates_its_halves() {
    for scale in SCALES {
        let f = frustum(scale);
        let body = finished(
            "the frustum",
            f.body.clone().expect("the frustum builds"),
            tol(),
        );
        let q = Point3::new(0.0, 0.5 * scale, 0.0);
        let rim = 0.5 * (f.r0 + f.r1);
        let whole = PI * (f.r0 * f.r0 * f.apex - f.r1 * f.r1 * (f.apex - scale)) / 3.0;
        for s in gap_sines(f.r1, cone_spread(rim)) {
            let cut = apex_cone_volume((f.apex - 0.5 * scale) * (1.0 - s * s).sqrt(), s);
            let above = cut - PI * f.r1 * f.r1 * (f.apex - scale) / 3.0;
            validated_halves(
                &format!("scale {scale:e}, sin θ {s:e}"),
                &body,
                q,
                tilted_y(s),
                [above, whole - above],
            );
        }
    }
}

/// The frustum turned `θ` about `z`, minus the box over `y ≥ S/2`: what
/// is left is the cone from its apex to the base less the cone from its
/// apex to the box's face.
#[test]
fn a_near_square_frustum_minus_a_box_builds() {
    for scale in SCALES {
        let f = frustum(scale);
        let y0 = 0.5 * scale;
        let cutter = finished(
            "the box",
            brick::<f64>(
                (-4.0 * scale, 4.0 * scale),
                (y0, 4.0 * scale),
                (-4.0 * scale, 4.0 * scale),
                tol(),
            ),
            tol(),
        );
        let rim = 0.5 * (f.r0 + f.r1);
        for s in gap_sines(f.r1, cone_spread(rim)) {
            let what = format!("scale {scale:e}, sin θ {s:e}");
            let turned = rotated(
                f.body.as_ref().expect("the frustum builds"),
                Vec3::unit_z(),
                s.asin(),
            );
            let got = topo::subtract(&turned, &cutter, tol()).unwrap_or_else(|e| {
                panic!(
                    "{what}: the subtract refused: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
            let delta = f.apex * (1.0 - s * s).sqrt() - y0;
            let want = PI * f.r0 * f.r0 * f.apex / 3.0 - apex_cone_volume(delta, s);
            assert_volume(&what, &got.body().expect("a body").body, want);
        }
    }
}

// ---- the equal-cylinder bisector ----

/// Equal walls of radius `r` about `z` and about `z` turned `φ` about
/// `y`, through the origin: the bisector across both axes is the
/// near-circular ellipse (semi-axes `r/cos(φ/2)` and `r`), the one along
/// them the long one (`r/sin(φ/2)` and `r`). Both are served; each
/// misses both walls by rounding, the near-circular one along its whole
/// length and the long one over the walls' reach, in every frame.
#[test]
fn declared_equal_walls_meeting_at_a_sliver_are_the_bisector_ellipses() {
    for (frame, map) in frames() {
        for r in SECTION_SCALES {
            bisector_rows(frame, &map, r);
        }
    }
}

/// Equal walls of radius `r` about `z` and about `z` turned `φ` about
/// `y`, through the origin, carried by `map`.
fn sliver_walls(map: &Affine3<f64>, r: f64, phi: f64) -> (Surface<f64>, Surface<f64>) {
    let turned = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    (moved(map, &wall(r)), moved(map, &turned))
}

fn bisector_rows(frame: &str, map: &Affine3<f64>, r: f64) {
    let reach = Reach::fixture(map.transform_point(Point3::origin()), r);
    let walls = |phi: f64| sliver_walls(map, r, phi);
    // a − b = r·(sec(φ/2) − 1) ≈ r·sin²φ/8.
    for s in gap_sines(r, r / 8.0) {
        let what = format!("{frame}, r {r:e}, sin φ {s:e}");
        let (a, b) = walls(s.asin());
        let got = cylinder_cylinder_section(&a, &b, &reach.ball(), band());
        let Ok(EqualCylinderSection::TwoEllipses { e1, e2, .. }) = &got else {
            panic!("{what}: the two bisector ellipses, got {got:?}");
        };
        let near = |e: &Curve3<f64>| match *e {
            Curve3::Ellipse(ellipse) => {
                let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                (semi_u - semi_v).abs() < r
            }
            _ => false,
        };
        let (round, long) = if near(e1) { (e1, e2) } else { (e2, e1) };
        assert!(
            near(round) && !near(long),
            "{what}: one near-circular, one long"
        );
        assert_on(&format!("{what}, across"), round, None, &[&a, &b]);
        assert_on_within(&format!("{what}, along"), long, None, &[&a, &b], 4.0 * r);
    }
    let (a, b) = walls(banded_sine(r).asin());
    let got = cylinder_cylinder_section(&a, &b, &reach.ball(), band());
    assert!(
        matches!(&got, Err(SectionError::Escalated(d)) if d.predicate == Some(geom_brep::CcDecision::Parallel.erased())),
        "{frame}, r {r:e} in the pose's band: got {got:?}"
    );
}

/// **Two equal walls almost parallel, read far from where their axes
/// cross**: the long bisector ellipse's in-reach part stands on the wall
/// it is cut from at its own coordinates' rounding, in every frame,
/// however far off its centre is. The axes stand a radius apart at the
/// origin and close at `φ`, so they cross `r/φ` away, and an ellipse held
/// there misses by that point's rounding, `u·r/φ`: 1e-10 at `φ = 1e-6`.
///
/// On the second wall it stands to `u·r/φ` in any form where the frame
/// turns: the stored axes' directions round, so they pass that far apart
/// where they cross, a gap the pose decided zero.
#[test]
fn a_long_bisector_ellipse_stands_on_its_wall_where_it_is_read() {
    let mut held = 0;
    for (frame, map) in frames() {
        for phi in [1e-2_f64, 1e-4, 1e-5, 1e-6, 1e-7] {
            for (sense, off) in [(1.0, 0.0), (1.0, 3.0), (-1.0, 0.0)] {
                let what = format!("{frame}, φ {phi:e}, sense {sense}, {off} along");
                let (r, place) = (1.0, |p: Point3<f64>| map.transform_point(p));
                let wall_at = |o: Point3<f64>, a: Vec3<f64>| {
                    let wall = Surface::Cylinder {
                        frame: geom::Frame::new(o, a, Vec3::unit_y()),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    };
                    moved(&map, &wall)
                };
                let a = wall_at(Point3::origin(), Vec3::unit_z());
                let toward = Vec3::new(phi.sin(), 0.0, phi.cos()) * sense;
                let b = wall_at(Point3::new(r, 0.0, 0.0), toward);
                let reach = Reach::fixture(place(Point3::new(0.0, 0.0, off)), 4.0);
                let got = cylinder_cylinder_section(&a, &b, &reach.ball(), band());
                let (e1, e2) = match &got {
                    Ok(EqualCylinderSection::TwoEllipses { e1, e2, .. }) => (e1, e2),
                    // At a coarse tolerance the axes read parallel, and at a
                    // fine one the frame's rounding parts them where they
                    // cross.
                    _ if 8.0 * phi < 2.0 * band().escalate()
                        || 8.0 * f64::EPSILON * r / phi > band().zero() =>
                    {
                        continue;
                    }
                    _ => panic!("{what}: the bisector ellipses, got {got:?}"),
                };
                // The long one's plane has the axes' difference for its normal.
                let long = if sense > 0.0 { e1 } else { e2 };
                for (z, side) in [-2.0, -0.5, 0.0, 1.0, 2.5]
                    .into_iter()
                    .flat_map(|z| [(z, 1.0), (z, -1.0)])
                {
                    // Midway between the axes, on the first wall.
                    let x = 0.5 * (r + (off + z) * phi);
                    let y = side * (r * r - x * x).sqrt();
                    let near = place(Point3::new(x, y, off + z));
                    let t = long.conic().expect("an ellipse").azimuth(near).near(0.0);
                    let p = long.eval(t);
                    assert!(
                        (p - near).norm() < 0.01,
                        "{what}: {p:?} is the ellipse's point by {near:?}"
                    );
                    let scale = (p - Point3::origin()).norm() + r;
                    let own = 8.0 * f64::EPSILON * scale;
                    let (on, across) = (off_surface(p, &a), off_surface(p, &b));
                    assert!(
                        on <= own,
                        "{what}: the ellipse misses the wall it is cut from by {on:e}, past \
                         {own:e}, at {p:?}"
                    );
                    let gap = 8.0 * f64::EPSILON * scale / phi;
                    assert!(
                        across <= own + gap,
                        "{what}: the ellipse misses the second wall by {across:e} at {p:?}"
                    );
                }
                held += 1;
            }
        }
    }
    assert!(held >= 6, "{held} poses held their ellipses");
}

/// `r / sin(φ/2)` for the stored axes `a` and `b`, `φ` their angle,
/// in double-double: half the length of `â − b̂`.
fn long_semi_axis(r: f64, a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    let unit = |x: Vec3<f64>| {
        let x = v(x);
        axb(x, Dd::of(1.0) / dot(x, x).sqrt())
    };
    let d = minus(unit(a), unit(b));
    (Dd::of(2.0 * r) / dot(d, d).sqrt()).hi()
}

/// A sliver crossing of equal walls, `φ` down to where `1 − cos φ`
/// rounds to nothing: the long bisector ellipse's semi-axis is
/// `r / sin(φ/2)` to a few `u` of the stored axes' own angle, in every
/// frame, or the pose reads the axes parallel or refuses in its band.
#[test]
fn a_sliver_crossing_serves_its_long_semi_axis_to_a_few_u() {
    for (frame, map) in frames() {
        let mut served = 0;
        for (r, phi) in [1.0, 4.0]
            .into_iter()
            .flat_map(|r| [2e-9, 8e-9, 4e-8, 1e-6, 1e-4].map(|phi| (r, phi)))
        {
            let what = format!("{frame}, r {r:e}, φ {phi:e}");
            let (a, b) = sliver_walls(&map, r, phi);
            let reach = Reach::fixture(map.transform_point(Point3::origin()), r);
            let got = cylinder_cylinder_section(&a, &b, &reach.ball(), band());
            let (
                Surface::Cylinder {
                    frame: cylinder_frame_2,
                    ..
                },
                Surface::Cylinder {
                    frame: cylinder_frame,
                    ..
                },
            ) = (&a, &b)
            else {
                unreachable!("two cylinders");
            };
            let aa = cylinder_frame_2.axis();
            let ab = cylinder_frame.axis();
            match &got {
                Ok(EqualCylinderSection::TwoEllipses { e1, e2, .. }) => {
                    let semi = |e: &Curve3<f64>| match *e {
                        Curve3::Ellipse(ellipse) => {
                            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                            semi_u.max(semi_v)
                        }
                        _ => panic!("{what}: an ellipse, got {e:?}"),
                    };
                    let long = semi(e1).max(semi(e2));
                    let want = long_semi_axis(r, aa, ab);
                    assert!(
                        long.is_finite() && (long - want).abs() <= 8.0 * f64::EPSILON * want,
                        "{what}: the long semi-axis is {long:e}, against {want:e}"
                    );
                    served += 1;
                }
                Err(SectionError::Escalated(d))
                    if d.predicate == Some(geom_brep::CcDecision::Parallel.erased())
                        && phi * r < 2.0 * band().escalate() => {}
                // Parallel by the pose, through one origin: one wall.
                Err(SectionError::CoincidentSurfaces) if phi * r < 2.0 * band().escalate() => {}
                _ => panic!("{what}: the bisector ellipses, got {got:?}"),
            }
        }
        // φ = 1e-4 is past the pose's band at every ε row, at both radii.
        assert!(served >= 2, "{frame}: {served} crossings served");
    }
}

/// [`a_near_square_split_of_a_rod_validates_its_halves`] densely over
/// the scale and the tilt, in the turned frame.
#[test]
fn a_turned_near_square_split_of_a_rod_validates_its_halves() {
    let map = turn();
    for r in TURNED_SCALES {
        let body = moved_body(&rod(r), &map);
        let q = map.transform_point(Point3::new(0.0, 0.0, 0.5 * r));
        let half = PI * r * r * r / 2.0;
        for s in dense_sines(r, r / 2.0) {
            validated_halves(
                &format!("turned, r {r:e}, sin θ {s:e}"),
                &body,
                q,
                map.transform_vec(tilted_z(s)),
                [half, half],
            );
        }
    }
}

/// [`a_near_square_rod_minus_a_box_builds`] densely over the scale and
/// the tilt, in the turned frame.
#[test]
fn a_turned_near_square_rod_minus_a_box_builds() {
    pinned_rod_row(
        "the turned near-square rod minus a box",
        TURNED_SCALES.len() * 8 - 1,
        &TURNED_SCALES
            .into_iter()
            .flat_map(|r| {
                // At the least ε the turned 100 m rod's fifth tilt builds.
                let least = test_utils::eps_row(tol().eps()) == "least";
                [
                    ((r, 0) != EDGE_SITE).then(|| (rod_site("turned, ", r, 0), AT_SIX)),
                    (!(least && r == 1e2)).then(|| (rod_site("turned, ", r, 5), AT_FOUR)),
                ]
            })
            .flatten()
            .collect::<Vec<_>>(),
        a_turned_near_square_rod_minus_a_box_builds_row,
    );
}

/// **The turned rod's site whose outcome rests on rounding at the band's
/// edge**, its scale and tilt: at ε 1e-9 it builds, at 1e-6 it refuses
/// in band like the tilt-0 site of every other scale (`-1.87`), which
/// refuse at both. Its stretch's middle stands where a rounding puts it
/// either side of the band's zero, so it is neither pinned to refuse nor
/// to build: it is read, its volume checked where it builds and any other
/// refusal a stop, and it is counted neither way.
const EDGE_SITE: (f64, usize) = (5.0, 0);

/// The row [`a_turned_near_square_rod_minus_a_box_builds`] runs, under its pin.
fn a_turned_near_square_rod_minus_a_box_builds_row() {
    let (mut sites, mut refused) = (0, Vec::new());
    let map = turn();
    for r in TURNED_SCALES {
        let cutter = moved_body(
            &brick(
                (-2.0 * r, 2.0 * r),
                (-2.0 * r, 2.0 * r),
                (0.5 * r, 2.0 * r),
                tol(),
            ),
            &map,
        );
        for (k, s) in dense_sines(r, r / 2.0).into_iter().enumerate() {
            let edge = (r, k) == EDGE_SITE;
            let mut aside = Vec::new();
            if !edge {
                sites += 1;
            }
            let site = rod_site("turned, ", r, k);
            let what = format!("{site} (sin θ {s:e})");
            let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), s.asin());
            let rod = moved_body(&rod(r), &(map * tilt));
            let counted = if edge { &mut aside } else { &mut refused };
            let Some(got) = subtract_or_in_band(&site, &rod, &cutter, counted) else {
                continue;
            };
            let cos = (1.0 - s * s).sqrt();
            assert_volume(
                &what,
                &got.body().expect("a body").body,
                PI * r * r * (0.5 * r / cos),
            );
        }
    }
    refused_in_band(sites, &refused);
}
