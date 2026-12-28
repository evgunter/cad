//! **The football revolves.** An arc of a spindle-torus sheet's circle
//! from one of its axis points to the other, closed by its chord on the
//! axis and revolved about that chord: the lemon (`R < 0`), whose two
//! apexes are vertices, and the apple (`0 < R < r`), whose two dimple
//! apexes are. The horn (`R = r`) is reached at its one cusp from one
//! side as a needle tip; from both sides it pinches.
//!
//! Each body is measured against a closed form of revolution written
//! independently of the kernel's: Pappus on the circular segment the
//! profile bounds, and on its arc, for the football; the integral of
//! `πρ(z)²` along the axis for the needle.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common::{half_length, validated};
use core::f64::consts::PI;
use geom_core::test_support::RawEnds as _;
use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use sweep::{Revolution, RevolveAxis, RevolveError, revolve};

fn y_axis() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// The football of the sheet `(R, r)` about the sketch `y` axis
/// ([`crate::revolve_common::football`]).
fn football(big: f64, r: f64) -> profile::ProfileLoop<f64> {
    crate::revolve_common::football(big, r, 0.0)
}

/// The football's volume and area by Pappus. The axis cuts the circle
/// at `d = |R|` from its centre, parting it into a segment of half
/// angle `α = acos(d/r)` across the axis from the centre and the rest:
/// the lemon is that segment, the apple the rest. The segment's area is
/// `r²α − d√(r² − d²)`, its centroid `2(r² − d²)^{3/2}/(3A)` from the
/// centre; an arc of half angle `θ` has its centroid `r·sin θ/θ` from it.
fn pappus(big: f64, r: f64) -> (f64, f64) {
    let d = big.abs();
    let alpha = (d / r).acos();
    let segment = r * r * alpha - d * (r * r - d * d).sqrt();
    let centroid = 2.0 * (r * r - d * d).powf(1.5) / (3.0 * segment);
    if big < 0.0 {
        let arc = 2.0 * r * alpha;
        (
            2.0 * PI * segment * (centroid - d),
            2.0 * PI * arc * (r * alpha.sin() / alpha - d),
        )
    } else {
        // The disc's moment about the axis less the segment's, whose
        // centroid is across the axis.
        let moment = PI * r * r * big - segment * (big - centroid);
        let rest = PI - alpha;
        let arc = 2.0 * r * rest;
        (
            2.0 * PI * moment,
            2.0 * PI * arc * (big + r * alpha.sin() / rest),
        )
    }
}

/// The football's profile area, a plane cap of a part revolve: the
/// circular segment on a lemon, the rest of the disc on an apple
/// ([`pappus`]).
fn cap(big: f64, r: f64) -> f64 {
    let d = big.abs();
    let segment = r * r * (d / r).acos() - d * (r * r - d * d).sqrt();
    if big < 0.0 {
        segment
    } else {
        PI * r * r - segment
    }
}

/// The body revolved, its datum read, meshed closed, through tier 3, and
/// measured against `(volume, area)`.
fn holds(what: &str, lp: profile::ProfileLoop<f64>, sheet: f64, expected: (f64, f64)) {
    holds_by(what, lp, Revolution::Full, (1, sheet), expected);
}

/// [`holds`] revolved `by`, with `faces` sheet faces of major radius
/// `sheet`.
fn holds_by(
    what: &str,
    lp: profile::ProfileLoop<f64>,
    by: Revolution<f64>,
    (faces, sheet): (usize, f64),
    (volume, area): (f64, f64),
) {
    let tol = Tol::witness();
    let built =
        revolve(&validated(vec![lp]), y_axis(), by, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    let sheets: Vec<f64> = built
        .body
        .faces()
        .filter_map(|(fk, _)| match built.body.face_surface(fk) {
            Ok(geom::Surface::Spindle { sheet, .. }) => Some(sheet.major_radius()),
            _ => None,
        })
        .collect();
    assert!(
        sheets.len() == faces && sheets.iter().all(|&m| (m - sheet).abs() <= 1e-15),
        "{what}: the sheet faces' major radii {sheets:?}, not {faces} of {sheet}"
    );
    lifts_close(what, &built.body);
    let delta = 1e-2;
    let mesh = mesh::tessellate(&built.body, delta, tol)
        .unwrap_or_else(|e| panic!("{what}: tessellate: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
    crate::common::differential::assert_meshed_geometry(what, &built.body, &mesh, delta);
    if let Revolution::Partial(theta) = by {
        in_its_wedge(what, &mesh, theta);
    }
    let body = built.body;
    let props = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let got = props.enclosure;
    assert!(
        (got.volume - volume).abs() <= 1e-10 * volume + got.volume_pad,
        "{what}: volume {} against {volume} (pad {})",
        got.volume,
        got.volume_pad
    );
    assert!(
        (got.surface_area - area).abs() <= 1e-10 * area + got.area_pad,
        "{what}: area {} against {area} (pad {})",
        got.surface_area,
        got.area_pad
    );
}

/// Every curved face's outer loop's stored lift closes in its chart
/// (`topo::Lift::closes_in_chart`): a sheet face whose loop reaches an
/// apex takes the turn there on its own side, so the chain winds no
/// period. A plane stores no rows.
fn lifts_close(what: &str, body: &topo::Body<f64>) {
    for (fk, face) in body.faces() {
        if matches!(body.face_surface(fk), Ok(geom::Surface::Plane { .. })) {
            continue;
        }
        let lift = body
            .loop_lift(face.outer)
            .unwrap_or_else(|e| panic!("{what}: face {fk:?}'s lift: {e:?}"));
        assert!(
            lift.closes_in_chart(),
            "{what}: face {fk:?}'s lift winds {:?}",
            lift.winding()
        );
    }
}

/// **The football and the apple build through the revolve door** with
/// their apexes as vertices: one sheet face, its meridian a wrap edge
/// whose tips are the two apexes, meshed closed with a fan at each apex,
/// through tier 3, and measuring their exact volume and area.
#[test]
fn the_football_and_the_apple_revolve() {
    for (what, big, r) in [
        ("the lemon", -0.5, 1.0),
        ("a slim lemon", -0.9, 1.0),
        ("the apple", 0.4, 1.0),
        ("a small apple", 0.3, 0.7),
    ] {
        holds(what, football(big, r), big, pappus(big, r));
    }
}

/// **A horn's cusp reached from one side is a needle tip**: the horn of
/// radius 1 (`R = r`, its centre `(1, 0)` and its cusp at the origin),
/// its arc from the cusp to `(1, 1)`, closed by a line to the axis and
/// down it. The face is the sheet's band `π/2 ≤ v ≤ π` between the cusp
/// and a disc. The arc's centre is read a hair from `r`, the revolve
/// decides it on the axis, and the sheet is stored a horn exactly, its
/// one cusp at the arc's end.
///
/// `ρ(z) = 1 − √(1 − z²)` on `0 ≤ z ≤ 1`, so `π∫ρ² dz = π(5/3 − π/2)`;
/// the area is the band's `2π(π/2 − 1)` and the disc's `π`.
#[test]
fn a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip() {
    let needle = crate::revolve_common::needle_tip(PI / 2.0);
    holds(
        "the needle",
        needle,
        1.0,
        (
            PI * (5.0 / 3.0 - PI / 2.0),
            2.0 * PI * (PI / 2.0 - 1.0) + PI,
        ),
    );
}

/// **A horn's cusp reached from both sides pinches**: the horn's whole
/// circle, its vertex at the cusp, would revolve to a solid that meets
/// itself at one point, which the full revolve refuses at the vertex.
#[test]
fn a_horn_reached_at_its_cusp_from_both_sides_pinches() {
    let quarter = -(PI / 8.0).tan();
    let pinch = bulge_loop(vec![
        (Point2::new(0.0, 0.0), quarter),
        (Point2::new(1.0, 1.0), quarter),
        (Point2::new(2.0, 0.0), quarter),
        (Point2::new(1.0, -1.0), quarter),
    ]);
    let got = revolve(
        &validated(vec![pinch]),
        y_axis(),
        Revolution::Full,
        Tol::witness(),
    );
    assert!(
        matches!(
            got,
            Err(RevolveError::NonManifoldAxisContact { loop_index: 0, .. })
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A football re-stored on the other sheet is refused at its edges.**
/// Both sheets of a spindle torus share their apexes, so a body whose
/// sheet faces are re-stored on the other sheet (`R → −R`, the same axis,
/// apexes and tube) has every vertex where it was and every apex at a
/// vertex: no apex reading can tell it from the football. What tier 3
/// refuses is its edges, off the sheet the faces now name. The apexes'
/// own reading is `topo`'s `chart::tests` row on a sheet's poles.
#[test]
fn a_football_restored_on_the_other_sheet_is_refused_at_its_edges() {
    let tol = Tol::witness();
    for (what, big, r) in [("the lemon", -0.5, 1.0), ("the apple", 0.4, 1.0)] {
        let built = revolve(
            &validated(vec![football(big, r)]),
            y_axis(),
            Revolution::Full,
            tol,
        )
        .unwrap();
        let mut body = built.body.into_body();
        let keys: Vec<_> = body
            .described_surfaces()
            .filter(|(_, s)| matches!(s, geom::Surface::Spindle { .. }))
            .map(|(k, _)| k)
            .collect();
        assert!(!keys.is_empty(), "{what}: no sheet");
        for key in keys {
            let Ok(geom::Surface::Spindle {
                frame: carrier_frame,
                sheet,
            }) = body.get_surface(key).cloned()
            else {
                unreachable!("the key was read off a sheet")
            };
            let (major_radius, minor_radius) = sheet.radii();
            body = body
                .with_surface_moved_for_tests(
                    key,
                    geom::Surface::Spindle {
                        frame: carrier_frame,
                        sheet: geom::SpindleSheet::fixture(
                            -major_radius,
                            minor_radius,
                            geom_core::Tol::witness(),
                        ),
                    },
                )
                .unwrap();
        }
        let errors = topo::finish(topo::Built::of(body), tol).expect_err(what);
        // An edge read off the moved sheet: its incidence read decided
        // off, on the chart the refusal names a sheet.
        let off_sheet = |e: &topo::ValidationError| match e {
            topo::ValidationError::EdgeCertification { error, .. } => {
                matches!(
                    error.incidence_read(),
                    Some(geom_brep::IncidenceRead::Off(_))
                ) && error
                    .chart_carrier_kinds()
                    .is_some_and(|(chart, _)| chart == geom::SurfaceKind::Spindle)
            }
            _ => false,
        };
        assert!(
            errors.iter().any(off_sheet)
                && errors.iter().all(|e| off_sheet(e)
                    || matches!(
                        e,
                        topo::ValidationError::Pcurve { .. }
                            | topo::ValidationError::JoinUndecidedAtRest { .. }
                    )),
            "{what}: {errors:?}"
        );
    }
}

/// **A football revolved part way is its lune**: one sheet face between
/// two meridians that end at both apexes, each shared with a plane cap,
/// meshed closed, through tier 3, and measuring `θ/2π` of the
/// football's volume and of its sheet's area, and two caps of the
/// profile's area: the circular segment on a lemon, the rest of the
/// disc on an apple. Each cap meridian is certified on the sheet up to
/// its apexes, where the sheet's two sheets meet.
#[test]
fn a_football_revolved_part_way_is_its_lune() {
    for (what, big, r, theta) in [
        ("the lemon", -0.5, 1.0, 2.0_f64),
        ("the apple", 0.4, 1.0, 2.0),
        ("a slim lemon", -0.9, 1.0, 1.0),
        ("a lemon past a half turn", -0.5, 1.0, 4.5),
        ("a small apple", 0.3, 0.7, -2.5),
        ("a near-sphere lemon", -0.01, 1.0, 2.0),
        ("a near-sphere apple", 0.01, 1.0, 2.0),
    ] {
        let (volume, area) = pappus(big, r);
        let cap = cap(big, r);
        let share = theta.abs() / (2.0 * PI);
        holds_by(
            what,
            football(big, r),
            Revolution::Partial(theta),
            (1, big),
            (share * volume, share * area + 2.0 * cap),
        );
    }
}

/// Every point of `mesh` off the axis lies in the wedge a turn by
/// `theta` about the `y` axis sweeps from the sketch's `+x` half-plane:
/// its azimuth, read right-handed about `+y` (`+x` toward `−z`), between
/// `0` and `theta`. Some point reaches past `|theta|/2`, so a lune turned
/// the other way, or not turned at all, fails.
fn in_its_wedge(what: &str, mesh: &mesh::Mesh, theta: f64) {
    let azimuths: Vec<f64> = mesh
        .positions
        .iter()
        .filter(|p| p.x.hypot(p.z) > 1e-6)
        .map(|p| {
            let phi = (-p.z).atan2(p.x);
            if theta > 0.0 && phi < -1e-9 {
                phi + 2.0 * PI
            } else if theta < 0.0 && phi > 1e-9 {
                phi - 2.0 * PI
            } else {
                phi
            }
        })
        .collect();
    let (lo, hi) = (theta.min(0.0) - 1e-9, theta.max(0.0) + 1e-9);
    assert!(
        azimuths.iter().all(|&phi| lo <= phi && phi <= hi),
        "{what}: a point off the wedge from 0 to {theta}"
    );
    assert!(
        azimuths.iter().any(|&phi| phi.abs() > theta.abs() / 2.0),
        "{what}: no point past half the turn {theta}"
    );
}

/// The sheet's arc band `v₀ ≤ v ≤ v₁` of the circle `(R, r)`:
/// `∫ πρ² dz` with `ρ = R + r cos v`, `z = r sin v`, and `∫ 2πρ ds`,
/// each in closed form. Signed with the arc's direction; a body's volume
/// is the absolute sum round its closed profile, where a line square to
/// the axis and the axis itself add none.
fn arc_band(big: f64, r: f64, v0: f64, v1: f64) -> (f64, f64) {
    let vol = |v: f64| {
        let (s, c) = v.sin_cos();
        PI * r * (big * big * s + big * r * (v + s * c) + r * r * (s - s.powi(3) / 3.0))
    };
    let area = |v: f64| 2.0 * PI * r * (big * v + r * v.sin());
    (vol(v1) - vol(v0), area(v1) - area(v0))
}

fn apex_angle(big: f64, r: f64) -> f64 {
    (-big / r).acos()
}

/// The football's arc drawn as two halves meeting at its widest point.
fn football_halves(big: f64, r: f64) -> profile::ProfileLoop<f64> {
    let (h, b) = (half_length(big, r), (apex_angle(big, r) / 4.0).tan());
    bulge_loop(vec![
        (Point2::new(0.0, -h), b),
        (Point2::new(big + r, 0.0), b),
        (Point2::new(0.0, h), 0.0),
    ])
}

/// The football's lower half: its arc from the lower apex to its widest
/// point, closed in to the axis and down it.
fn half_lemon(big: f64, r: f64) -> profile::ProfileLoop<f64> {
    let (h, b) = (half_length(big, r), (apex_angle(big, r) / 4.0).tan());
    bulge_loop(vec![
        (Point2::new(0.0, -h), b),
        (Point2::new(big + r, 0.0), 0.0),
        (Point2::new(0.0, 0.0), 0.0),
    ])
}

/// Built, through tier 3, and measured, with no mesh.
fn measures(what: &str, lp: profile::ProfileLoop<f64>, ax: RevolveAxis<f64>, (v, a): (f64, f64)) {
    let tol = Tol::witness();
    let built = revolve(&validated(vec![lp]), ax, Revolution::Full, tol)
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    let body = built.body;
    let g = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    assert!(
        (g.volume - v).abs() <= 1e-10 * v + g.volume_pad,
        "{what}: volume {} against {v} (pad {})",
        g.volume,
        g.volume_pad
    );
    assert!(
        (g.surface_area - a).abs() <= 1e-10 * a + g.area_pad,
        "{what}: area {} against {a} (pad {})",
        g.surface_area,
        g.area_pad
    );
}

/// Meshed closed as well ([`measures`]).
fn meshes_and_measures(
    what: &str,
    lp: profile::ProfileLoop<f64>,
    ax: RevolveAxis<f64>,
    exact: (f64, f64),
) {
    let tol = Tol::witness();
    let built = revolve(&validated(vec![lp.clone()]), ax, Revolution::Full, tol)
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    lifts_close(what, &built.body);
    let delta = 1e-2;
    let mesh = mesh::tessellate(&built.body, delta, tol)
        .unwrap_or_else(|e| panic!("{what}: tessellate: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
    crate::common::differential::assert_meshed_geometry(what, &built.body, &mesh, delta);
    measures(what, lp, ax, exact);
}

/// **More bodies with an apex as a vertex**, each meshed closed, through
/// tier 3 and measuring its closed form of revolution ([`arc_band`]):
/// - half a football (a bullet), its arc from an apex to the widest
///   point and a disc there, either way up;
/// - the football's arc drawn as two halves;
/// - half a football under a hemisphere of its widest radius, a sheet
///   and a sphere meeting on the rim;
/// - the football about a tilted axis off the origin.
#[test]
fn bodies_with_an_apex_as_a_vertex_revolve() {
    for (big, r) in [(-0.5_f64, 1.0_f64), (-0.9, 1.0), (0.4, 1.0), (0.3, 0.7)] {
        let vs = apex_angle(big, r);
        let (h, w, b) = (r * vs.sin(), big + r, (vs / 4.0).tan());
        for upper in [false, true] {
            let (lp, (v, a)) = if upper {
                (
                    bulge_loop(vec![
                        (Point2::new(0.0, 0.0), 0.0),
                        (Point2::new(w, 0.0), b),
                        (Point2::new(0.0, h), 0.0),
                    ]),
                    arc_band(big, r, 0.0, vs),
                )
            } else {
                (
                    bulge_loop(vec![
                        (Point2::new(0.0, -h), b),
                        (Point2::new(w, 0.0), 0.0),
                        (Point2::new(0.0, 0.0), 0.0),
                    ]),
                    arc_band(big, r, -vs, 0.0),
                )
            };
            meshes_and_measures(
                &format!("a bullet R {big} r {r} upper {upper}"),
                lp,
                y_axis(),
                (v.abs(), a + PI * w * w),
            );
        }
    }
    for big in [-0.5_f64, 0.4] {
        let vs = apex_angle(big, 1.0);
        let (h, w, b) = (vs.sin(), big + 1.0, (vs / 4.0).tan());
        meshes_and_measures(
            &format!("the football in halves R {big}"),
            football_halves(big, 1.0),
            y_axis(),
            pappus(big, 1.0),
        );
        let (v, a) = arc_band(big, 1.0, -vs, 0.0);
        meshes_and_measures(
            &format!("half a football under a hemisphere R {big}"),
            bulge_loop(vec![
                (Point2::new(0.0, -h), b),
                (Point2::new(w, 0.0), (PI / 8.0).tan()),
                (Point2::new(0.0, w), 0.0),
            ]),
            y_axis(),
            (v.abs() + 2.0 / 3.0 * PI * w.powi(3), a + 2.0 * PI * w * w),
        );
        let (o, d) = ((0.3, -0.2), (0.6, 0.8));
        let at =
            |rho: f64, z: f64| Point2::new(o.0 + rho * d.1 + z * d.0, o.1 - rho * d.0 + z * d.1);
        meshes_and_measures(
            &format!("the football about a tilted axis R {big}"),
            bulge_loop(vec![(at(0.0, -h), (vs / 2.0).tan()), (at(0.0, h), 0.0)]),
            RevolveAxis {
                origin: Point2::new(o.0, o.1),
                dir: Vec2::new(d.0, d.1),
            },
            pappus(big, 1.0),
        );
    }
}

/// **A football cavity**: a cylinder of radius 1.5 and height 3 with the
/// football hollowed out on its axis. The sheet face is one band with
/// the material outside it, the bit clear, whose boundary encodes no
/// side: a side read off one reading of it, as if it encoded one, is
/// the inverted face this refuses.
#[test]
fn a_football_cavity_revolves() {
    for big in [-0.5_f64, 0.4] {
        let vs = apex_angle(big, 1.0);
        let h = vs.sin();
        let lp = bulge_loop(vec![
            (Point2::new(0.0, -1.5), 0.0),
            (Point2::new(1.5, -1.5), 0.0),
            (Point2::new(1.5, 1.5), 0.0),
            (Point2::new(0.0, 1.5), 0.0),
            (Point2::new(0.0, h), -(vs / 2.0).tan()),
            (Point2::new(0.0, -h), 0.0),
        ]);
        let (v, a) = pappus(big, 1.0);
        let (cyl_v, cyl_a) = (PI * 2.25 * 3.0, 2.0 * PI * 2.25 + 2.0 * PI * 1.5 * 3.0);
        meshes_and_measures(
            &format!("the football cavity R {big}"),
            lp,
            y_axis(),
            (cyl_v - v, cyl_a + a),
        );
    }
}

/// **What a sheet face's own boundary encodes**, read as every reader
/// takes it: the chart image, with the wrap tips it drops held. The
/// football is the whole sheet, its loop the seam out and back, so it
/// encodes no side and the bit is the face's one reading. A bullet's cap
/// is closed by a rim and reaches one apex by its tip: of the rim's two
/// caps only one holds that apex, so it encodes the side the bit states.
/// The needle's rim parts the horn into two caps that both end at its one
/// cusp, and the held tip tells them apart no more than the rim does; the
/// copy of the cusp the stored lift reaches at the tip does, so it
/// encodes the side the bit states too, from above (the needle) and from
/// below (the lower needle).
///
/// Check 6 compares a needle cap's bit against that encoding, and no
/// body reaches it with the two apart: the cap's bit flipped, its stored
/// rows no longer close in its chart, and the pcurve tier refuses it
/// first (`LoopNotClosed`). The flip is pinned so that a body which
/// reaches check 6 that way is seen here.
#[test]
fn a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let needle = crate::revolve_common::needle_tip(PI / 2.0);
    let bullet = |big: f64| {
        let vs = apex_angle(big, 1.0);
        bulge_loop(vec![
            (Point2::new(0.0, -vs.sin()), (vs / 4.0).tan()),
            (Point2::new(big + 1.0, 0.0), 0.0),
            (Point2::new(0.0, 0.0), 0.0),
        ])
    };
    for (what, lp, encodes) in [
        ("the lemon", football(-0.5, 1.0), false),
        ("the apple", football(0.4, 1.0), false),
        ("a lemon bullet", bullet(-0.5), true),
        ("an apple bullet", bullet(0.4), true),
        ("the needle", needle, true),
        ("the lower needle", lower_needle(), true),
    ] {
        let built = revolve(&validated(vec![lp]), y_axis(), Revolution::Full, tol).unwrap();
        let body = &built.body;
        let mut sheets = 0;
        for (fk, f) in body.faces() {
            let s = body.face_surface(fk).unwrap();
            if !matches!(s, geom::Surface::Spindle { .. }) {
                continue;
            }
            sheets += 1;
            // The face's loop as every reader takes it: its chart image,
            // the wrap tips it drops held as the side's datum.
            let (edges, hes) =
                topo::props::chart_image_edges(body.cycle_loop(f.outer).expect("a cycle loop"))
                    .unwrap();
            let (_, cycle) =
                topo::props::loop_edges(body.cycle_loop(f.outer).expect("a cycle loop")).unwrap();
            let held: Vec<_> = topo::surface_boundary::tips(body, &cycle)
                .unwrap()
                .into_iter()
                .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
                .collect();
            let loops: Vec<&[geom_brep::props::LoopEdge<f64>]> = if hes.is_empty() {
                Vec::new()
            } else {
                vec![&edges]
            };
            let got = geom_brep::props::boundary_material_sign_holding(s, &loops, &held, band);
            let want = if encodes {
                geom_brep::props::MaterialSign::Encoded(if f.sense.same_sense() {
                    geom_core::Sign::Positive
                } else {
                    geom_core::Sign::Negative
                })
            } else {
                geom_brep::props::MaterialSign::Unencoded
            };
            assert_eq!(got, Ok(want), "{what}: sense {}", f.sense.same_sense());
            if what.ends_with("needle") {
                let flipped = built
                    .body
                    .clone()
                    .into_body()
                    .flipped_face_sense_for_tests(fk, tol)
                    .unwrap();
                let refused = topo::finish(topo::Built::of(flipped), tol)
                    .expect_err("a flipped bit")
                    .into_findings();
                assert!(
                    matches!(
                        refused.as_slice(),
                        [topo::ValidationError::Pcurve {
                            finding: topo::pcurves::PcurveMintError::LoopNotClosed { .. }
                        }]
                    ),
                    "{what}: its cap's bit flipped reads {refused:?}"
                );
            }
        }
        assert_eq!(sheets, 1, "{what}: one sheet face");
    }
}

/// **A football with its one sheet face's bit flipped is refused**: the
/// face is the whole sheet, whose loop encodes no side, so the body is
/// the sheet's inside out, a negative volume.
#[test]
fn a_football_with_a_sheet_faces_bit_flipped_is_refused() {
    let tol = Tol::witness();
    for big in [-0.5_f64, 0.4] {
        let built = revolve(
            &validated(vec![football(big, 1.0)]),
            y_axis(),
            Revolution::Full,
            tol,
        )
        .unwrap();
        let [sheet] = built.body.faces().map(|(k, _)| k).collect::<Vec<_>>()[..] else {
            panic!("R {big}: the football is one face");
        };
        let body = built
            .body
            .clone()
            .into_body()
            .flipped_face_sense_for_tests(sheet, geom_core::Tol::witness())
            .unwrap();
        let errors = topo::finish(topo::Built::of(body), tol).expect_err("a flipped bit");
        assert!(
            matches!(
                errors.as_slice(),
                [topo::ValidationError::NegativeVolume { .. }]
            ),
            "R {big}: {errors:?}"
        );
    }
}

/// The lower needle's profile: the horn's cusp reached from below.
fn lower_needle() -> profile::ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), -(PI / 8.0).tan()),
        (Point2::new(0.0, 0.0), 0.0),
    ])
}

/// **The wide apples and the lower needle mesh and measure**: sheets
/// with `v* > π − 1`, the horn's lower side among them, each point read
/// in `[−v*, v*]` and the horn's cusp at `−π` on a face reaching it from
/// below.
#[test]
fn the_wide_apples_and_the_lower_needle_mesh_and_measure() {
    meshes_and_measures(
        "the lower needle",
        lower_needle(),
        y_axis(),
        (
            PI * (5.0 / 3.0 - PI / 2.0),
            2.0 * PI * (PI / 2.0 - 1.0) + PI,
        ),
    );
    let z = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for big in [0.6_f64, 0.8, 0.99, 1.0 - (1e3 * z).max(1e-6)] {
        meshes_and_measures(
            &format!("a wide apple R {big}"),
            football(big, 1.0),
            y_axis(),
            pappus(big, 1.0),
        );
    }
}

/// **Near the horn, the drawn ends say which sheet**, the reach decided
/// zero either way. The band reads the arc's ends on the axis against
/// each reading's apexes, which part by `√(2r·|rc − r|)`:
/// - an apple a hair inside the horn drawn apex to apex (two half
///   arcs, `R = 1 − z/10` and `1 − z/100` for the band's zero `z`, its
///   apexes `√(z/5)` and `√(z/50)` along the axis from the centre's
///   foot, far past the band) is its own sheet, `R = rc`, through tier 3
///   and measuring the apple's closed form. Where the stored centre's
///   rounding moves those apexes past the band (at a fine ε), it refuses
///   `ApexEndOffSheet` instead;
/// - the needle, drawn to the centre's foot, is the horn (its own row);
/// - an arc `z/4` outside tangency ending on the axis `√z` from the
///   foot (within `3z/4` of the axis there), at no reading's apex,
///   refuses `ApexEndOffSheet`.
#[test]
fn near_the_horn_the_drawn_ends_say_which_sheet() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let z = band.zero();
    for d in [z / 10.0, z / 100.0] {
        let big = 1.0 - d;
        // The stored circle's centre carries a rounding `u` of its own,
        // which moves its apexes by `u/h` at height `h = √(2d)`: past the
        // band (a fine ε), no reading holds the drawn ends.
        if f64::EPSILON / (2.0 * d).sqrt() > z / 10.0 {
            let got = revolve(
                &validated(vec![football_halves(big, 1.0)]),
                y_axis(),
                Revolution::Full,
                tol,
            );
            assert!(
                matches!(got, Err(RevolveError::ApexEndOffSheet { .. })),
                "R = 1 − {d:e}: {:?}",
                got.map(|_| ())
            );
            continue;
        }
        let built = revolve(
            &validated(vec![football_halves(big, 1.0)]),
            y_axis(),
            Revolution::Full,
            tol,
        )
        .unwrap_or_else(|e| panic!("R = 1 − {d:e}: {e}"));
        for (fk, _) in built.body.faces() {
            if let Ok(geom::Surface::Spindle { sheet, .. }) = built.body.face_surface(fk) {
                let major_radius = sheet.major_radius();
                assert!(
                    (major_radius - big).abs() <= 1e-15,
                    "R = 1 − {d:e}: stored {major_radius}"
                );
            }
        }
        measures(
            &format!("an apple at R = 1 − {d:e}"),
            football_halves(big, 1.0),
            y_axis(),
            pappus(big, 1.0),
        );
    }
    let (cx, y0) = (1.0 + 0.25 * z, z.sqrt());
    let start = Point2::new(cx - (1.0 - y0 * y0).sqrt(), y0);
    let span = PI - y0.asin() - PI / 2.0;
    let got = revolve(
        &validated(vec![bulge_loop(vec![
            (start, -(span / 4.0).tan()),
            (Point2::new(cx, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ])]),
        y_axis(),
        Revolution::Full,
        tol,
    );
    assert!(
        matches!(
            got,
            Err(RevolveError::ApexEndOffSheet {
                loop_index: 0,
                segment_index: 0
            })
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A horn's cusp revolved part way is its lune**: the needle tip, the
/// lower needle, and the horn's circle as four quarter arcs, whose four
/// sheet faces on one record the partial revolve's closing merge makes
/// one face (`sweep::RevolvedKind::Partial`'s `closing_merge`), reaching
/// the cusp from each side. A cap meets the horn along a
/// meridian that ends at the cusp, where the horn's sheet runs tangent
/// to the axis (`ρ ≈ z²/2r`); limb 2 reads a part beside it at its own
/// height (`Meters::certified`). Each meshes watertight inside its wedge,
/// passes tier 3, and holds `θ/2π` of the full revolve plus two caps of
/// the profile.
#[test]
fn a_horns_cusp_revolved_part_way_is_its_lune() {
    let quarter = -(PI / 8.0).tan();
    let theta = 2.0_f64;
    let share = theta / (2.0 * PI);
    // The needle: `π∫ρ² dz` and its band and disc, as in the full row;
    // its profile is the square less a quarter disc. The horn's disc:
    // Pappus about its centre at `1`.
    let needle = (
        PI * (5.0 / 3.0 - PI / 2.0),
        2.0 * PI * (PI / 2.0 - 1.0),
        PI,
        1.0 - PI / 4.0,
    );
    let horn = (2.0 * PI * PI, 4.0 * PI * PI, 0.0, PI);
    for (what, faces, lp, (volume, sheet, disc, profile)) in [
        (
            "the needle",
            1,
            crate::revolve_common::needle_tip(PI / 2.0),
            needle,
        ),
        (
            "the lower needle",
            1,
            bulge_loop(vec![
                (Point2::new(0.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), quarter),
                (Point2::new(0.0, 0.0), 0.0),
            ]),
            needle,
        ),
        (
            "the horn's circle in quarters",
            1,
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), quarter),
                (Point2::new(1.0, 1.0), quarter),
                (Point2::new(2.0, 0.0), quarter),
                (Point2::new(1.0, -1.0), quarter),
            ]),
            horn,
        ),
    ] {
        holds_by(
            what,
            lp,
            Revolution::Partial(theta),
            (faces, 1.0),
            (share * volume, share * (sheet + disc) + 2.0 * profile),
        );
    }
}

/// The distance from `p` to the lemon of the sheet `(R, r)` about the `y`
/// axis: in its meridian half plane, from the circle of radius `r` about
/// `(R, 0)`.
fn off_the_lemon(p: geom_core::Point3<f64>, (big, r): (f64, f64)) -> f64 {
    let rho = p.x.hypot(p.z);
    ((rho - big).hypot(p.y) - r).abs()
}

/// The thin lemons the rows read, `(R, r)`: three of one angular span and
/// a fourth wider. Each is a band of half-length `h` ([`half_length`]) and
/// greatest radius `w = r + R`.
const THIN_LEMONS: [(f64, f64); 4] = [
    (-0.99999, 1.0),
    (-9.9999, 10.0),
    (-4.9999, 5.0),
    (-0.09999, 0.1),
];

/// A thin lemon's profile `lp` revolved `by`, or `None` where the profile
/// door refuses its arc typed as escalated: at ε `1e-6` the sagitta of
/// `(−0.99999, 1)` and of `(−0.09999, 0.1)` is in band for straightness.
/// Any other refusal fails the row.
fn thin_lemon(
    what: &str,
    lp: profile::ProfileLoop<f64>,
    by: Revolution<f64>,
    tol: Tol,
) -> Option<topo::AtRestBody<f64>> {
    match profile::Profile::new(profile::SketchPlane::xy(), vec![lp]).validate(tol) {
        Ok(p) => Some(
            revolve(&p, y_axis(), by, tol)
                .unwrap_or_else(|e| panic!("{what}: {e}"))
                .body,
        ),
        Err(profile::ProfileError::Escalated { .. }) => None,
        Err(e) => panic!("{what}: the profile refused: {e:?}"),
    }
}

/// Whether the profile door admits the thin lemon `(R, r)` at `tol`'s ε:
/// at `1e-6` it refuses the two of [`THIN_LEMONS`] whose greatest radius
/// is `1e-5`, and admits the rest; at `1e-9` and `1e-12` it admits all.
fn thin_lemon_admitted((big, r): (f64, f64), tol: Tol) -> bool {
    tol.eps() < 1e-7 || r + big > 5e-5
}

/// The mesh of `body` at `delta`, closed (`check_mesh`) and wound
/// (`check_winding`).
fn closed_and_wound(what: &str, body: &topo::AtRestBody<f64>, delta: f64, tol: Tol) -> mesh::Mesh {
    let mesh = mesh::tessellate(body, delta, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: not closed: {e:?}"));
    mesh::validate::check_winding(&mesh).unwrap_or_else(|e| panic!("{what}: unwound: {e:?}"));
    mesh
}

/// The band's patch, the mesh points of its triangles that are on no
/// boundary of the body (its rows' points), and its triangle count.
fn band_rows(what: &str, body: &topo::Body<f64>, mesh: &mesh::Mesh) -> (usize, usize) {
    let on_boundary: std::collections::HashSet<u32> = mesh
        .boundaries
        .iter()
        .flat_map(|b| b.points.iter().copied())
        .collect();
    let mut bands = mesh
        .patches
        .iter()
        .filter(|p| matches!(body.face_surface(p.face), Ok(geom::Surface::Spindle { .. })));
    let band = bands
        .next()
        .unwrap_or_else(|| panic!("{what}: no band patch"));
    assert!(bands.next().is_none(), "{what}: one band");
    let off: std::collections::HashSet<u32> = band
        .triangles
        .iter()
        .flatten()
        .copied()
        .filter(|i| !on_boundary.contains(i))
        .collect();
    (off.len(), band.triangles.len())
}

/// **A thin lemon meshes closed, wound and within δ, at δ on both sides
/// of its width.** Revolved full, a lemon is one band whose two sides are
/// its one wrap meridian and whose two rows are its apexes, so every
/// point of its boundary is on that meridian. Where the band's angular
/// span is under the lattice step it takes one interior row, and its
/// patch is not empty. Over [`THIN_LEMONS`], those the profile door
/// admits at ε ([`thin_lemon_admitted`]), at δ = `10h`, `2h` and `w/2`:
///
/// - **closed and wound**, in every cell. At `10h` and `2h` the band takes
///   the row by the floor; without it the chord census stops on the wrap
///   edge's chords, which no triangle carries.
/// - **within δ + ε**, every triangle sampled at fifteen barycentric
///   points against the lemon's closed form. Live at `w/2` only: no
///   point of a mesh whose vertices are on the convex lemon is
///   farther than `w` from it, so at `10h` and `2h` this leg cannot fail.
/// - **one row**, at `(−0.99999, 1)`, `10h` and `2h`, and at `δ = 1e9`:
///   the band is the octagonal bipyramid, 7 points off its boundary and
///   16 triangles. One row is all the floor lays (`[mesh.sizing]`, no
///   margin).
#[test]
fn a_thin_lemon_meshes_closed_wound_and_within_delta() {
    let tol = Tol::witness();
    for (big, r) in THIN_LEMONS {
        let (h, w) = (half_length(big, r), r + big);
        let Some(body) = thin_lemon(
            &format!("R {big}, r {r}"),
            football(big, r),
            Revolution::Full,
            tol,
        ) else {
            assert!(
                !thin_lemon_admitted((big, r), tol),
                "R {big}, r {r}: refused at ε {}",
                tol.eps()
            );
            continue;
        };
        for delta in [10.0 * h, 2.0 * h, w / 2.0] {
            let what = format!("R {big}, r {r}, δ {delta:e}");
            let mesh = closed_and_wound(&what, &body, delta, tol);
            let mut far = 0.0f64;
            for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
                let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
                for i in 0..=4u8 {
                    for j in 0..=4 - i {
                        let (s, t) = (f64::from(i) / 4.0, f64::from(j) / 4.0);
                        far = far.max(off_the_lemon(a + (b - a) * s + (c - a) * t, (big, r)));
                    }
                }
            }
            assert!(
                far <= delta + tol.eps(),
                "{what}: a sampled point lies {far:e} off the lemon"
            );
        }
        if big == -0.99999 {
            for delta in [10.0 * h, 2.0 * h, 1e9] {
                let what = format!("R {big}, r {r}, δ {delta:e}");
                let mesh = closed_and_wound(&what, &body, delta, tol);
                assert_eq!(
                    band_rows(&what, &body, &mesh),
                    (7, 16),
                    "{what}: the band is one row of seven points, sixteen triangles"
                );
            }
        }
    }
}

/// **A thin lemon drawn as two arcs meshes closed and wound.** The
/// football's arc drawn as two halves meeting at its widest point
/// revolves full to one band whose wrap meridian is two edges: its loop
/// walks four traversals, so no chord floor raises them, and the junction
/// is the meridian's one point off the apexes. The walk reads it as the
/// wrap strip as it reads the one-edge lemon. At `(R, r)` =
/// `(−0.99999, 1)` and `(−9.9999, 10)`, as the profile door admits them
/// at ε ([`thin_lemon_admitted`]), at δ `10h` and `2h`.
///
/// Breaks if the band takes no row: the chord census stops on the wrap
/// meridian's chords.
#[test]
fn a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound() {
    let tol = Tol::witness();
    for (big, r) in [THIN_LEMONS[0], THIN_LEMONS[1]] {
        let h = half_length(big, r);
        let Some(body) = thin_lemon(
            &format!("two arcs, R {big}, r {r}"),
            football_halves(big, r),
            Revolution::Full,
            tol,
        ) else {
            assert!(
                !thin_lemon_admitted((big, r), tol),
                "two arcs, R {big}, r {r}: refused at ε {}",
                tol.eps()
            );
            continue;
        };
        for delta in [10.0 * h, 2.0 * h] {
            let what = format!("two arcs, R {big}, r {r}, δ {delta:e}");
            let mesh = closed_and_wound(&what, &body, delta, tol);
            let (_, triangles) = band_rows(&what, &body, &mesh);
            assert!(triangles > 0, "{what}: the band has triangles");
        }
    }
}

/// **The band takes a row only where both of the floor's facts hold.**
/// A thin lemon's lune, revolved 2: both rows are apexes but its two sides
/// are two meridians. A thin half lemon ([`half_lemon`]), revolved full:
/// one wrap meridian, but one row is a rim. At δ ten times the lemon's
/// half-length each band's span is under the lattice step, its boundary
/// already gives triangles, and they use only its boundary's chord
/// points. Read at the first of `(−0.99999, 1)` and `(−9.9999, 10)` the
/// profile door admits at ε.
///
/// A row laid there would be no wrong mesh: forced on, the lune and the
/// half lemon still mesh closed, wound and within δ. It would be margin,
/// which the sizing rule forbids (`[mesh.sizing]`, "No safety factor").
/// Breaks if a strip that does not wrap takes the row (the lune's band
/// gains points off its boundary), or one with a single singular row
/// does (the half lemon's band does).
///
/// At 1e-12 the lune's spindle edge refused limb 2 of its rung-3
/// certificate, its bound `1.350767731087229e-12` m past that ε
/// (`work/curve/the-thin-lemons-lune-refuses-limb-2-on-its-spindle-edge-at-1e-12-since-poly-torus.md`);
/// no admitted run is that tight, and at the least ε (1.37e-12) the
/// bound is within it, so the row runs at every ε.
#[test]
fn a_thin_lemons_lune_and_half_take_no_row() {
    thin_lemons_lune_and_half_take_no_row();
}

/// The row [`a_thin_lemons_lune_and_half_take_no_row`] runs.
fn thin_lemons_lune_and_half_take_no_row() {
    let tol = Tol::witness();
    let lune: fn(f64, f64) -> profile::ProfileLoop<f64> = |big, r| football(big, r);
    let half: fn(f64, f64) -> profile::ProfileLoop<f64> = half_lemon;
    for (what, lp, by) in [
        ("the lune", lune, Revolution::Partial(2.0)),
        ("the half lemon", half, Revolution::Full),
    ] {
        let read = [THIN_LEMONS[0], THIN_LEMONS[1]]
            .into_iter()
            .find_map(|(big, r)| {
                let what = format!("{what}, R {big}, r {r}");
                let Some(body) = thin_lemon(&what, lp(big, r), by, tol) else {
                    assert!(
                        !thin_lemon_admitted((big, r), tol),
                        "{what}: refused at ε {}",
                        tol.eps()
                    );
                    return None;
                };
                let mesh = closed_and_wound(&what, &body, 10.0 * half_length(big, r), tol);
                let (off, triangles) = band_rows(&what, &body, &mesh);
                assert!(triangles > 0, "{what}: the band has triangles");
                assert_eq!(off, 0, "{what}: the band took a row of {off} points");
                Some(())
            });
        assert!(
            read.is_some(),
            "{what}: read at one scale, at ε {}",
            tol.eps()
        );
    }
}
/// **A horn's cusp turns on the face's side, from above and from
/// below**: the needle's lune reaches the cusp at `v = π`, the lower
/// needle's at `v = −π`, both revolved through `θ = 2`. The joint at the
/// cusp turns the face's own sector, so it stores no period, and the
/// stored lift's azimuth window is the lune's `θ`, not the complement
/// `τ − θ` on the far side of the cusp.
#[test]
fn a_horns_cusp_turns_on_the_faces_side_from_above_and_below() {
    let quarter = -(PI / 8.0).tan();
    let theta = 2.0_f64;
    for (what, lp) in [
        (
            "from above",
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), quarter),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(0.0, 1.0), 0.0),
            ]),
        ),
        (
            "from below",
            bulge_loop(vec![
                (Point2::new(0.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), quarter),
                (Point2::new(0.0, 0.0), 0.0),
            ]),
        ),
    ] {
        let body = revolve(
            &validated(vec![lp]),
            y_axis(),
            Revolution::Partial(theta),
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{what}: {e}"))
        .body;
        let (_, face) = body
            .faces()
            .find(|&(fk, _)| matches!(body.face_surface(fk), Ok(geom::Surface::Spindle { .. })))
            .unwrap_or_else(|| panic!("{what}: a sheet face"));
        let lift = body.loop_lift(face.outer).unwrap();
        let cusp = lift
            .rows()
            .iter()
            .map(|row| row.half_edge)
            .find(|&he| {
                let start = body.get_half_edge(he).unwrap().start;
                body.vertex_points()
                    .any(|(v, p)| v == start && p.x.hypot(p.y).hypot(p.z) < 1e-12)
            })
            .unwrap_or_else(|| panic!("{what}: the loop leaves the cusp"));
        assert_eq!(
            body.joint(cusp).map(topo::JointElement::deck),
            Some(topo::Deck::IDENTITY),
            "{what}: the cusp's joint"
        );
        let (lo, hi) = lift.azimuth_window().unwrap();
        assert!(
            ((hi - lo) - theta).abs() < 1e-12,
            "{what}: the lift's azimuth window ({lo}, {hi})"
        );
    }
}

/// **A kill across a closed meridian through a horn's cusp has no turn.**
/// The horn's circle in quarters revolved part way, its four sheet faces
/// merged across their rims into one, which reaches the cusp from above
/// and from below; its stored lift winds no period. A strut at the cusp,
/// in the corner where the face leaves it downward, is described as the
/// whole meridian at `u = 1`, cusp to cusp; a second strut at its far
/// vertex as the meridian at `u = 1.5`. Killing the first strut crosses
/// it whole, and its image runs from one copy of the cusp (`v = −π`) to
/// the other (`v = π`): the face it leaves runs through the cusp from one
/// side to the other, where no turn is the face's, so the kill refuses
/// typed (`KillTurnUndecided`, no escalation) rather than writing a body
/// whose loop does not close.
#[test]
fn a_kill_across_a_closed_meridian_through_a_horns_cusp_has_no_turn() {
    use geom_core::Vec3;
    use topo::construction::{Construct, MevSite, NewVertexSide};
    let quarter = -(PI / 8.0).tan();
    let tol = Tol::witness();
    let mut body = revolve(
        &validated(vec![bulge_loop(vec![
            (Point2::new(0.0, 0.0), quarter),
            (Point2::new(1.0, 1.0), quarter),
            (Point2::new(2.0, 0.0), quarter),
            (Point2::new(1.0, -1.0), quarter),
        ])]),
        y_axis(),
        Revolution::Partial(2.0),
        tol,
    )
    .unwrap()
    .body
    .into_body();
    let sheet =
        |b: &topo::Body<f64>, f| matches!(b.face_surface(f), Ok(geom::Surface::Spindle { .. }));
    let face_of = |b: &topo::Body<f64>, he| {
        b.get_loop(b.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    };
    loop {
        let rim = body.half_edges().find_map(|(he, h)| {
            let e = body.get_edge(h.edge).unwrap();
            let mate = if e.he_plus == he {
                e.he_minus
            } else {
                e.he_plus
            };
            let (a, b) = (face_of(&body, he), face_of(&body, mate));
            (a != b && sheet(&body, a) && sheet(&body, b)).then_some(he)
        });
        let Some(rim) = rim else { break };
        body.kef(rim).unwrap();
    }
    let (face, _) = body.faces().find(|&(f, _)| sheet(&body, f)).unwrap();
    let lift = body.loop_lift(body.get_face(face).unwrap().outer).unwrap();
    assert!(
        lift.closes_in_chart(),
        "the merged sheet face's lift winds {:?}",
        lift.winding()
    );
    // The corner where the loop leaves the cusp downward, at `v = −π`.
    let leaves_down = lift
        .rows()
        .iter()
        .find(|row| {
            let (entry, _) = row.entry_exit_points();
            (entry.y + PI).abs() < 1e-9
        })
        .unwrap()
        .half_edge;
    let y = Vec3::new(0.0, 1.0, 0.0);
    let meridian = |phi: f64| {
        let d = Vec3::new(phi.cos(), 0.0, -phi.sin());
        let circle = geom::Curve3::circle(
            geom_core::Point3::origin() + d,
            d.cross(y),
            geom_core::Size::fixture(1.0),
            d * -1.0,
        );
        geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle),
            0.0,
            core::f64::consts::TAU,
        )
        .unwrap()
    };
    let strut = body
        .mev_null(
            MevSite::Fan {
                he1: leaves_down,
                he2: leaves_down,
            },
            NewVertexSide::Above,
        )
        .unwrap();
    body.set_edge_curve(strut.edge, meridian(1.0), tol).unwrap();
    let back = body.get_edge(strut.edge).unwrap().he_minus;
    let second = body
        .mev_null(
            MevSite::Fan {
                he1: back,
                he2: back,
            },
            NewVertexSide::Above,
        )
        .unwrap();
    let got = body.kev_describing(strut.he_plus, &[(second.edge, meridian(1.5))], tol);
    assert!(
        matches!(
            got,
            Err(topo::EulerOpError::KillTurnUndecided { diag: None, .. })
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// The scalars a row builds a body at.
trait Scalar:
    geom_core::Decide
    + geom_core::Bounds
    + geom_core::CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: geom_core::Decide
        + geom_core::Bounds
        + geom_core::CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The football `(R, r)` revolved `by` at `T`, finished, and measured:
/// `(volume, area)` within the enclosure the measurement returns.
fn finishes_at<T: Scalar>(
    what: &str,
    (big, r): (f64, f64),
    by: Revolution<T>,
    expected: (f64, f64),
) {
    loop_finishes_at(what, &football(big, r), by, expected);
}

/// [`finishes_at`] of any profile about the sketch `y` axis.
fn loop_finishes_at<T: Scalar>(
    what: &str,
    lp: &profile::ProfileLoop<f64>,
    by: Revolution<T>,
    (volume, area): (f64, f64),
) {
    let tol = Tol::witness();
    let profile =
        profile::Profile::new(profile::SketchPlane::xy(), vec![lp.fixture_at(T::from_f64)])
            .validate(tol)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0).map(T::from_f64),
        dir: Vec2::new(0.0, 1.0).map(T::from_f64),
    };
    let built = revolve(&profile, axis, by, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    let body = sweep::test_support::taken::<T>(built.body, tol)
        .unwrap_or_else(|e| panic!("{what}: not finished: {e:?}"));
    let got = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    for (name, want, held) in [
        ("volume", volume, got.volume_bracket()),
        ("area", area, got.area_bracket()),
    ] {
        let slack = 1e-10 * want;
        assert!(
            held.lo() - slack <= want && want <= held.hi() + slack,
            "{what}: {name} [{}, {}] against {want}",
            held.lo(),
            held.hi(),
        );
    }
}

/// The four footballs: the lemon, a slim lemon, the apple and a small
/// apple, as `(what, R, r)`.
const FOOTBALLS: [(&str, f64, f64); 4] = [
    ("the lemon", -0.5, 1.0),
    ("a slim lemon", -0.9, 1.0),
    ("the apple", 0.4, 1.0),
    ("a small apple", 0.3, 0.7),
];

/// **A football revolved whole finishes at both scalars** and measures
/// its closed form: one sheet face, its loop the seam out and back, so no
/// junction between two meridians.
#[test]
fn a_football_revolved_whole_finishes_at_both_scalars() {
    fn rows<T: Scalar>(scalar: &str) {
        for (what, big, r) in FOOTBALLS {
            finishes_at::<T>(
                &format!("{what} at {scalar}"),
                (big, r),
                Revolution::Full,
                pappus(big, r),
            );
        }
    }
    rows::<f64>("f64");
    rows::<geom_core::Interval>("Interval");
}

/// **A football revolved half a turn either way finishes at both
/// scalars** and measures half its closed form and two caps. Its two
/// meridians meet at each apex on opposite half-planes, where the sign
/// of the turn between them rounds either way: at `Interval`, `π`'s
/// enclosure puts both signs in the turn's sine.
#[test]
fn a_football_revolved_half_a_turn_finishes_at_both_scalars() {
    fn rows<T: Scalar>(scalar: &str) {
        for (what, big, r) in FOOTBALLS {
            let (volume, area) = pappus(big, r);
            let cap = cap(big, r);
            for turn in [T::pi(), -T::pi()] {
                finishes_at::<T>(
                    &format!("{what} revolved by {:?} at {scalar}", turn.lo()),
                    (big, r),
                    Revolution::Partial(turn),
                    (volume / 2.0, area / 2.0 + 2.0 * cap),
                );
            }
        }
    }
    rows::<f64>("f64");
    rows::<geom_core::Interval>("Interval");
}

/// **The needle's own disc moved into its sheet is never `Embedded`**: the
/// needle tip's disc ([`a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip`]),
/// which meets the sheet tangent along their rim, read moved down by `h`,
/// its rim with it, and the rim's key and `End` class kept
/// (`topo::test_support::embedded_with_a_face_moved`; no body holds such a
/// pair). The two then cross at the radius `1 − √(2h)`, inside the disc.
/// The disc is presented at its rim and the sheet is stuck at its cusp,
/// off the rim, so the end arm splits the pair, and this is the crossing
/// its split must not certify. At a hundred ε the walk spends its budget,
/// and at `0.01` it is told it crosses. As built (`h = 0`) the body is
/// embedded, the control. Red if the end branch certifies where it should
/// split.
#[test]
fn the_needles_disc_moved_into_its_sheet_is_never_embedded() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let body = revolve(
        &validated(vec![crate::revolve_common::needle_tip(PI / 2.0)]),
        y_axis(),
        Revolution::Full,
        tol,
    )
    .unwrap()
    .body
    .into_body();
    let of = topo::geometric(&body, tol).expect("tier 3 passes the needle");
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let planes: Vec<_> = faces
        .iter()
        .copied()
        .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. })))
        .collect();
    let &[disc] = planes.as_slice() else {
        panic!("the needle has one disc: {planes:?}");
    };
    for h in [0.0, 100.0 * tol.eps(), 1e-2] {
        let verdict = topo::test_support::embedded_with_a_face_moved(
            &of,
            faces.clone(),
            (
                disc,
                geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, -h, 0.0)).unwrap(),
            ),
            band,
            topo::clearance::Budgets {
                max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 4096,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        )
        .expect("the disc moves")
        .verdict;
        println!("the needle's disc moved by {h:e}: {verdict:?}");
        assert_eq!(
            matches!(verdict, topo::clearance::Embedding::Embedded),
            h == 0.0,
            "moved by {h:e}: {verdict:?}"
        );
    }
}

/// **A disc of another solid crossing the needle's sheet is never
/// `Embedded`**: the needle tip with a disc `1.8` across and `0.05` thick
/// grafted in as a solid of its own, at `0.9 ≤ y ≤ 0.95`, where the
/// sheet's radius is `0.56` to `0.69`. The two solids share no edge, so
/// this asks nothing of the needle's rim
/// ([`the_needles_disc_moved_into_its_sheet_is_never_embedded`] does): it
/// is the crossing of a plane and a horn's sheet between two solids. Red
/// if it reads `Embedded`.
#[test]
fn a_disc_of_another_solid_crossing_the_needles_sheet_is_never_embedded() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let solid = |lp| {
        revolve(&validated(vec![lp]), y_axis(), Revolution::Full, tol)
            .unwrap()
            .body
            .into_body()
    };
    let mut body = solid(crate::revolve_common::needle_tip(PI / 2.0));
    let disc = solid(bulge_loop(vec![
        (Point2::new(0.0, 0.9), 0.0),
        (Point2::new(0.9, 0.9), 0.0),
        (Point2::new(0.9, 0.95), 0.0),
        (Point2::new(0.0, 0.95), 0.0),
    ]));
    topo::graft_disjoint(&mut body, &disc).expect("the disc grafts");
    let verdict = match topo::geometric(&body, tol) {
        Ok(of) => {
            topo::clearance::embedded(
                &of,
                body.faces().map(|(k, _)| k).collect(),
                band,
                topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                    max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                },
            )
            .verdict
        }
        Err(findings) => panic!("tier 3 refuses the body, so the gate is not asked: {findings:?}"),
    };
    println!("the disc across the needle's sheet: {verdict:?}");
    assert!(
        !matches!(verdict, topo::clearance::Embedding::Embedded),
        "the disc across the needle's sheet is never embedded: {verdict:?}"
    );
}

/// A profile `lp`'s part-way construction, turned by `theta`, its rows
/// completed: what tier 3 and the embedding question are asked of below.
fn part_way(lp: profile::ProfileLoop<f64>, theta: f64, tol: Tol) -> topo::Body<f64> {
    let built = sweep::test_support::revolve_construction(
        &validated(vec![lp]),
        y_axis(),
        Revolution::Partial(theta),
        tol,
    )
    .expect("the part-way construction");
    topo::test_support::completed(built.body, tol).expect("the rows complete")
}

/// The embedding question of the face pairs `pairs` alone, at 4096 cell
/// pairs.
fn asked_alone(
    body: &topo::Body<f64>,
    pairs: impl IntoIterator<Item = (topo::FaceKey, topo::FaceKey)>,
    tol: Tol,
) -> topo::clearance::Embedding {
    let of = topo::geometric(body, tol).expect("tier 3 passes the body");
    topo::clearance::embedded_asking(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        topo::clearance::Asked::These(pairs.into_iter().collect()),
        geom_core::Band::linear(tol).unwrap(),
        small_budget(),
    )
    .verdict
}

fn small_budget() -> topo::clearance::Budgets {
    topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 4096,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    }
}

/// The two caps of a part-way horn and its sheet: the planes through the
/// `y` axis, and the spindle face.
fn caps_and_sheet(body: &topo::Body<f64>) -> ([topo::FaceKey; 2], topo::FaceKey) {
    let mut caps = Vec::new();
    let mut sheets = Vec::new();
    for (f, _) in body.faces() {
        match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) if frame.axis().y.abs() < 0.5 => caps.push(f),
            Ok(geom::Surface::Spindle { .. }) => sheets.push(f),
            _ => {}
        }
    }
    let (&[a, b], &[sheet]) = (caps.as_slice(), sheets.as_slice()) else {
        panic!("two caps and one sheet: {caps:?}, {sheets:?}");
    };
    ([a, b], sheet)
}

/// The horn's circle in quarters: its one sheet comes to the cusp from each
/// side.
fn horns_circle() -> profile::ProfileLoop<f64> {
    let quarter = -(PI / 8.0).tan();
    bulge_loop(vec![
        (Point2::new(0.0, 0.0), quarter),
        (Point2::new(1.0, 1.0), quarter),
        (Point2::new(2.0, 0.0), quarter),
        (Point2::new(1.0, -1.0), quarter),
    ])
}

/// The horn's part-way profiles that reach its cusp: two needle tips, the
/// lower needle, and the horn's circle.
fn cusp_profiles() -> [(&'static str, profile::ProfileLoop<f64>); 4] {
    let quarter = -(PI / 8.0).tan();
    [
        ("the needle", crate::revolve_common::needle_tip(PI / 2.0)),
        (
            "the needle through 1.2",
            crate::revolve_common::needle_tip(1.2),
        ),
        (
            "the lower needle",
            bulge_loop(vec![
                (Point2::new(0.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), quarter),
                (Point2::new(0.0, 0.0), 0.0),
            ]),
        ),
        ("the horn's circle", horns_circle()),
    ]
}

/// **A part-way horn's cap is parted from its sheet at the cusp, short of
/// half a turn**: each cap against the sheet asked alone, on the needles
/// from above and below, the needle through 1.2 and the horn's circle,
/// whose one sheet face comes to the cusp from each side. The cap's plane
/// holds the axis, and the sheet stands off it by `ρ(v)·sin(u − u₀)`, which
/// is one sign short of `u₀ + π` and zero only on their meridian and at the
/// cusp. The needles' rim at `v = π/2` is where the sheet's window halves,
/// so a cell there overlaps the face by a rounding. Red if the sheet is not
/// presented at its cusp, if its side there is read by a derivative that
/// vanishes at the cusp, or if that cell reads the meridian as reaching it.
#[test]
fn a_cap_is_parted_from_the_sheet_at_a_horns_cusp_short_of_half_a_turn() {
    let tol = Tol::witness();
    for theta in [0.5, 2.0, 3.0] {
        for (what, lp) in cusp_profiles() {
            let body = part_way(lp, theta, tol);
            let (caps, sheet) = caps_and_sheet(&body);
            for cap in caps {
                let verdict = asked_alone(&body, [(cap.min(sheet), cap.max(sheet))], tol);
                assert!(
                    matches!(verdict, topo::clearance::Embedding::Embedded),
                    "{what} turned by {theta}, cap {cap:?}: {verdict:?}"
                );
            }
        }
    }
}

/// **Past half a turn the sheet is not parted from a cap**: it comes round
/// to the far side of the axis from the cap, `u₀ ± π`, where the cap's
/// plane has it on both sides, and near the cusp the two are within ε of
/// each other. The bodies are valid, so a refusal is the most they may
/// read until another plane through the axis is
/// (`work/embed/past-half-a-turn-a-horns-sheet-is-behind-its-cap-at-the-cusp-and-no-reading-parts-them.md`).
/// Asked of the needle through 1.2 and the horn's circle, turned by 3.6.
/// Refused for the pair budget: the sheet's other meridian is behind the
/// plane, so tier 3's tie holds no cell at the cusp to the side the sheet
/// starts on, and each is split. Red if one is told it crosses, is refused
/// otherwise, or is embedded (then that row is stale).
#[test]
fn a_sheet_past_half_a_turn_from_its_cap_spends_its_budget_at_the_cusp() {
    let tol = Tol::witness();
    for (what, lp) in [
        ("the needle", crate::revolve_common::needle_tip(1.2)),
        ("the horn's circle", horns_circle()),
    ] {
        let body = part_way(lp, 3.6, tol);
        let ([cap, _], sheet) = caps_and_sheet(&body);
        let verdict = asked_alone(&body, [(cap.min(sheet), cap.max(sheet))], tol);
        assert!(
            matches!(
                verdict,
                topo::clearance::Embedding::Refused(topo::clearance::EngineRefusal::Budget {
                    stop: topo::clearance::CellBudget::Pairs { .. },
                    ..
                })
            ),
            "{what} turned by 3.6: {verdict:?}"
        );
    }
}

/// **Half a lemon, cut across its axis and revolved half a turn, finishes at
/// both scalars**: the sheet's one apex on its wall is where two meridians
/// half a turn apart meet, and the wall is asked on which side of it the
/// other apex lies. Red where the walk's step across the apex is held both
/// ways round at `Interval`: the other apex's side is then unread.
#[test]
fn half_a_lemon_revolved_half_a_turn_finishes_at_both_scalars() {
    fn rows<T: Scalar>(scalar: &str) {
        let (what, big, r) = FOOTBALLS[0];
        let (h, waist) = (half_length(big, r), big + r);
        let lp = bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(waist, 0.0), ((-big / r).acos() / 4.0).tan()),
            (Point2::new(0.0, h), 0.0),
        ]);
        let (volume, area) = pappus(big, r);
        let caps = cap(big, r) + PI * waist * waist / 2.0;
        for turn in [T::pi(), -T::pi()] {
            loop_finishes_at::<T>(
                &format!("half {what} revolved by {:?} at {scalar}", turn.lo()),
                &lp,
                Revolution::Partial(turn),
                (volume / 4.0, area / 4.0 + caps),
            );
        }
    }
    rows::<f64>("f64");
    rows::<geom_core::Interval>("Interval");
}
