//! **An aimed ray started far from a wall reads a split's side right.**
//! A unit cylinder split by a plane through a seam vertex, a hair off
//! the wall's tangent plane there, has a section ellipse of semi-major
//! axis `1/sin ψ`. The side reader's aimed rays start beyond every face
//! of the side: a reach that counted the ellipse's whole carrier put
//! the start `~1/sin ψ` out, where the ray × wall quadratic, read about
//! that start, lost the wall's roots, and a correctly oriented side was
//! read inside out (`NegativeVolume`). Every pose here builds both sides,
//! or refuses one with the ellipse's own rounding alone
//! (`split_seam_vanishing_tilt`), and no side reads inside out.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitFinishError, SplitPart, split};
use topo::{AtRestBody, Stop, ValidationError, mass_properties, validate_geometric};

use crate::split_seam_vanishing_tilt::{Seam, carrier_resolution};

/// The unit cylinder `0 ≤ z ≤ 1`, turned `phi` about its axis.
fn cylinder(phi: f64, tol: Tol) -> AtRestBody<f64> {
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let body = topo::finish(
        topo::Built::of(sweep::test_support::prism(circle, 1.0, tol)),
        tol,
    )
    .unwrap();
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        phi,
    );
    let turned = topo::transform_rigid(&body, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    topo::finish(topo::Built::of(turned), tol).unwrap()
}

/// How a split of the census reads: both sides built and holding the
/// cylinder's `π`, a side refused at its at-rest gate on the ellipse's
/// own rounding, a side whose side the reader could not read and whose
/// volume does not sign it, the split refused before it had sides, or a
/// side refused at rest inside out.
///
/// `Unsettled` is none of those: both sides built and one's measure
/// stopped at its floor short of the pinned resolution, where the
/// reading wanted is `Built`. It is here so the poses that do it are a
/// pin and not a panic: `the_seam_split_census_reads_no_side_inside_out`
/// holds which they are, [`read`] how wide they stop
/// ([`FLOOR_STOPS`]), and
/// `a_seam_split_a_hair_off_tangency_reads_no_side_inside_out` that its
/// family has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    Built,
    CarrierRefused,
    Unread,
    Refused,
    InsideOut,
    Unsettled,
}

/// The volume half-width (m³) an [`Read::Unsettled`] pose's sliver side
/// stops at, by the pose's tilt `ψ`: 2600 volumes at `5·10⁻⁷`. A pin of
/// what is read at ε 1e-9, held to 1% either way. The wanted measure meets
/// the pinned resolution
/// (work/spiricarm/a-seam-split-slivers-measure-stops-at-its-floor-2600-volumes-wide-since-the-rotational-cylinder-lane.md).
const FLOOR_STOPS: [(f64, f64); 2] = [(5e-7, 7.039_484e-7), (1e-6, 2.491_118e-7)];

impl Read {
    /// One letter per reading, for the census's line.
    const fn letter(self) -> char {
        match self {
            Self::Built => 'B',
            Self::CarrierRefused => 'C',
            Self::Unread => 'U',
            Self::Refused => 'R',
            Self::InsideOut => 'X',
            Self::Unsettled => 'S',
        }
    }
}

/// The volume a split tilted a small `psi` off the wall's tangent plane at
/// the rim leaves outside it, and the area of its cut. At height `z` the
/// plane is `ψz` inside the wall, where a segment of the unit disk so deep
/// has area `(4√2/3)(ψz)^{3/2}` on a chord `2√(2ψz)`, each but for a
/// relative `ψ`; integrated over the unit height, `(8√2/15)ψ^{3/2}` and
/// `(4√2/3)√ψ`. A split decides its cut at ε, so the volume it leaves is
/// this one within ε over the cut.
fn sliver_of(psi: f64) -> (f64, f64) {
    let root = 2.0_f64.sqrt();
    (
        8.0 * root / 15.0 * psi.powf(1.5),
        4.0 * root / 3.0 * psi.sqrt(),
    )
}

/// What the split through the seam vertex at `phi`, tilted `psi` off the
/// wall's tangent plane, its origin `l` along the rim's tangent, reads
/// ([`Read`]). A side returned that tier 3 refuses, sides that miss `π`,
/// a lesser side that misses [`sliver_of`] its tilt,
/// a measure that stops short of the pinned resolution anywhere but its
/// floor or at any width but its [`FLOOR_STOPS`], a side refused at rest
/// on anything but the ellipse's rounding or inside out, or a refusal
/// the at-rest gate should have made, panics.
fn read(phi: f64, psi: f64, l: f64, sign: f64, tol: Tol) -> Read {
    let pose = format!("φ {phi} ψ {psi:e} L {l} sign {sign}");
    let cyl = cylinder(phi, tol);
    let (c, s) = (phi.cos(), phi.sin());
    let v = Point3::new(c, s, 0.0);
    let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin()) * sign;
    let plane = topo::test_support::split_plane(v + Vec3::new(-s, c, 0.0) * l, n, tol);
    match split(&cyl, &plane, tol) {
        Ok(r) => {
            let mut volume = 0.0;
            let mut sliver = f64::INFINITY;
            let mut pad = 0.0;
            let mut unsettled = false;
            for (word, part) in [("above", &r.above), ("below", &r.below)] {
                let SplitPart::Body(b) = part else { continue };
                assert_eq!(
                    validate_geometric(b, tol),
                    Ok(()),
                    "{pose}: the {word} side"
                );
                let measured = mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap_or_else(|e| {
                        panic!(
                            "{pose}: {word} measures: {e_at}",
                            e_at = e.render(geom_brep::recourse::Reading::AtRest)
                        )
                    });
                volume += measured.enclosure.volume;
                sliver = sliver.min(measured.enclosure.volume);
                if measured.stop != Stop::Met {
                    assert_eq!(
                        measured.stop,
                        Stop::Floor,
                        "{pose}: the {word} side's measure stops at its floor"
                    );
                    pad += measured.enclosure.volume_pad;
                    unsettled = true;
                }
            }
            let two = [&r.above, &r.below].map(|part| part.body().is_some()) == [true; 2];
            if two && psi <= 1e-5 {
                let (want, cut) = sliver_of(psi);
                assert!(
                    (sliver - want).abs() <= tol.eps() * cut,
                    "{pose}: the lesser side measures {sliver:e}, not {want:e}"
                );
            }
            if unsettled {
                let pinned = FLOOR_STOPS.iter().find(|(tilt, _)| *tilt == psi);
                assert!(
                    pinned.is_some_and(|(_, wide)| (pad - wide).abs() <= 1e-2 * wide),
                    "{pose}: the measure stops as wide as pinned ({pinned:?}), got {pad:e}"
                );
                assert!(
                    (volume - PI).abs() <= pad + 1e-6,
                    "{pose}: the sides' brackets hold the cylinder's π: {volume} ± {pad}"
                );
                return Read::Unsettled;
            }
            assert!(
                (volume - PI).abs() < 1e-6,
                "{pose}: the sides hold the cylinder's π, not {volume}"
            );
            Read::Built
        }
        Err(SplitError::Finish(SplitFinishError::ResultNotAtRest {
            findings: errors, ..
        })) if errors
            .iter()
            .any(|e| matches!(e, ValidationError::NegativeVolume { .. })) =>
        {
            Read::InsideOut
        }
        Err(SplitError::Finish(SplitFinishError::ResultNotAtRest {
            findings: errors, ..
        })) if errors
            .iter()
            .all(|e| matches!(e, ValidationError::VolumeSignUnresolved { .. })) =>
        {
            Read::Unread
        }
        Err(SplitError::Finish(SplitFinishError::ResultNotAtRest {
            findings: errors, ..
        })) => {
            assert!(
                !errors.is_empty() && {
                    let seam = Seam::of(&cyl, &plane, psi, tol);
                    errors.iter().all(|e| carrier_resolution(e, &seam))
                },
                "{pose}: a side refuses on the ellipse's own rounding alone: {errors:?}"
            );
            Read::CarrierRefused
        }
        Err(e @ SplitError::Finish(SplitFinishError::ResultInvalid { .. })) => {
            panic!("{pose}: a side the at-rest gate refuses is `ResultNotAtRest`: {e:?}")
        }
        Err(_) => Read::Refused,
    }
}

/// The census's `i`th seam azimuth.
fn azimuth(i: u32) -> f64 {
    -3.1 + 6.2 * f64::from(i) / 23.0
}

/// The poses that read a side inside out while the reach counted the
/// ellipse's whole carrier, at every ε row: at 1e-9 the 13th azimuth
/// `2·10⁻⁷` and `5·10⁻⁷` off tangency, at both offsets and either
/// normal, and a seam at `φ 5.5` `10⁻⁵` off tangency at four offsets and
/// either normal; at 1e-12 the 8th, 9th and 15th azimuths.
#[test]
fn a_seam_split_a_hair_off_tangency_reads_no_side_inside_out() {
    // Pinned red at the least ε since EMBEDCORNER's PR 11495: beside the
    // ellipse's rounding, the side reads a decided crossing into a corner
    // (`work/embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a seam split a hair off tangency reads no side inside out",
        &[
            "a side refuses on the ellipse's own rounding alone",
            "EdgeIntoCornerUnparted {",
            "cause: Cross(",
        ],
        a_seam_split_a_hair_off_tangency_reads_no_side_inside_out_row,
    );
}

/// The row [`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`] runs, under its pin.
fn a_seam_split_a_hair_off_tangency_reads_no_side_inside_out_row() {
    let tol = Tol::witness();
    let family = [2e-7, 5e-7]
        .into_iter()
        .flat_map(|psi| [0.0, 0.1].map(|l| (psi, l)))
        .flat_map(|(psi, l)| [1.0, -1.0].map(|sign| (azimuth(13), psi, l, sign)))
        .chain(
            [0.0, 0.02, 0.1, 0.5]
                .into_iter()
                .flat_map(|l| [1.0, -1.0].map(|sign| (5.5, 1e-5, l, sign))),
        )
        .chain(
            [(8, 1e-7), (8, 2e-7), (9, 2e-7), (9, 5e-7), (15, 1e-7)]
                .into_iter()
                .map(|(i, psi)| (azimuth(i), psi, 0.0, 1.0)),
        );
    let reads: Vec<Read> = family
        .map(|(phi, psi, l, sign)| read(phi, psi, l, sign, tol))
        .collect();
    #[allow(clippy::print_stdout)]
    {
        println!("SEAM-FAMILY eps={:e}: {reads:?}", tol.eps());
    }
    assert!(
        !reads.contains(&Read::InsideOut),
        "no pose reads a side inside out: {reads:?}"
    );
    assert!(
        !reads.contains(&Read::Unsettled),
        "no pose of the family stops a measure short of the pinned resolution: {reads:?}"
    );
    // Measured: at 1e-9 19 build, and the 17th and 21st poses (`ψ 1e-7`)
    // refuse the split at their section end's pin
    // (work/curve/a-section-end-pin-reads-its-miss-along-a-grazing-ruling.md);
    // at 1e-12 none build, 3 refusing on the ellipse's rounding and 18
    // refusing the split, where five read inside out with the reach at
    // the ellipse's whole carrier; at 1e-6 8 build and 13 refuse the
    // split.
    let built = reads.iter().filter(|r| **r == Read::Built).count();
    let eps = tol.eps();
    let floor = if eps == 1e-9 {
        19
    } else if eps == 1e-6 {
        8
    } else {
        0
    };
    assert!(
        built >= floor,
        "at ε {:e} at least {floor} build: {reads:?}",
        tol.eps()
    );
}

/// The census: 24 seam azimuths, four tilts, two offsets, both normals.
/// No side reads inside out at any ε row, and the poses whose measure
/// stops at its floor are the ones pinned.
#[test]
fn the_seam_split_census_reads_no_side_inside_out() {
    // Pinned red at the least ε since EMBEDCORNER's PR 11495, as the hair-off row
    // above: beside the ellipse's rounding, the side reads a decided crossing into a
    // corner (`work/embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the seam split census reads no side inside out",
        &[
            "a side refuses on the ellipse's own rounding alone",
            "EdgeIntoCornerUnparted {",
            "cause: Cross(",
        ],
        || {
            // Pinned red at 1e-9 since ONEROUND PR 11642 (no door takes twelve
            // numbers as a rigid motion): the eight poses pinned as stopping at
            // the measure's floor no longer stop there, but refuse, four a side
            // on the ellipse's rounding and four the split, where the wanted
            // reading is `Built`
            // (`work/oneround/a-seam-splits-floor-stop-poses-refuse-at-1e-9-since-pr-11642.md`).
            test_utils::pinned_red::row(
                geom_core::Tol::witness().eps(),
                &[1e-9],
                "the seam split census reads no side inside out",
                &["the poses whose measure stops at its floor", "left: []"],
                the_seam_split_census_reads_no_side_inside_out_row,
            );
        },
    );
}

/// The row [`the_seam_split_census_reads_no_side_inside_out`] runs, under its pin.
fn the_seam_split_census_reads_no_side_inside_out_row() {
    let tol = Tol::witness();
    let mut reads = [0; 6];
    let mut line = String::new();
    let mut inside_out = Vec::new();
    let mut unsettled = Vec::new();
    for i in 0..24 {
        for psi in [1e-7_f64, 2e-7, 5e-7, 1e-6] {
            for l in [0.0, 0.1] {
                for sign in [1.0, -1.0] {
                    let got = read(azimuth(i), psi, l, sign, tol);
                    reads[got as usize] += 1;
                    line.push(got.letter());
                    if got == Read::InsideOut {
                        inside_out.push((azimuth(i), psi, l, sign));
                    }
                    if got == Read::Unsettled {
                        unsettled.push((i, psi, l, sign));
                    }
                }
            }
        }
    }
    #[allow(clippy::print_stdout)]
    {
        println!(
            "SEAM-CENSUS eps={:e}: of 384, {} build, {} refuse a side on the ellipse's \
             rounding, {} refuse a side unread, {} refuse the split, {} read a side inside \
             out: {inside_out:?}, {} stop a measure at its floor: {unsettled:?}\nSEAM-LINE \
             eps={:e}: {line}",
            tol.eps(),
            reads[0],
            reads[1],
            reads[2],
            reads[3],
            reads[4],
            reads[5],
            tol.eps()
        );
    }
    assert!(inside_out.is_empty(), "no side reads inside out");
    // Measured: at ε 1e-9 the second azimuth `5·10⁻⁷` and `10⁻⁶` off
    // tangency, at both offsets and either normal, builds both sides and a
    // side's measure stops at its floor short of the pinned resolution. The
    // wanted reading is `Built`, the resolution met:
    // work/spiricarm/a-seam-split-slivers-measure-stops-at-its-floor-2600-volumes-wide-since-the-rotational-cylinder-lane.md
    let floor_stops: Vec<(u32, f64, f64, f64)> = if tol.eps() == 1e-9 {
        FLOOR_STOPS
            .into_iter()
            .flat_map(|(psi, _)| [0.0, 0.1].map(|l| (psi, l)))
            .flat_map(|(psi, l)| [1.0, -1.0].map(|sign| (1, psi, l, sign)))
            .collect()
    } else {
        Vec::new()
    };
    assert_eq!(
        unsettled, floor_stops,
        "the poses whose measure stops at its floor"
    );
}

/// **The side reader's reach bounds a section's arc, not its ellipse.**
/// A seam split `10⁻³` off tangency (it builds at every ε row) cuts an
/// ellipse of semi-major `10³` m, of which each side keeps the arc
/// about the seam vertex up to height 1. Its aimed rays start twice the
/// reach out: about a metre with the arc's own ball, and past `10³` m
/// with the ellipse's.
#[test]
fn the_side_readers_reach_bounds_a_section_arc_not_its_ellipse() {
    let tol = Tol::witness();
    for phi in [azimuth(13), 2.2] {
        let psi: f64 = 1e-3;
        let cyl = cylinder(phi, tol);
        let (c, s) = (phi.cos(), phi.sin());
        let v = Point3::new(c, s, 0.0);
        let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let plane = topo::test_support::split_plane(v, n, tol);
        let parts = split(&cyl, &plane, tol).expect("ψ 10⁻³ builds at every ε row");
        for part in [&parts.above, &parts.below] {
            let SplitPart::Body(b) = part else { continue };
            let band = geom_core::Band::linear(tol).expect("a band");
            for reach in topo::test_support::aim_reach(b, v, band) {
                let reach = reach.expect("each solid has a reach");
                assert!(
                    reach < 5.0,
                    "φ {phi}: a side a metre across is reached within {reach} m"
                );
            }
        }
    }
}

/// **A ray from the session box's edge places a unit wall's crossings
/// within the band.** The line through `(0.3, 0, 0.5)` along
/// `(0.6, 0.8, 0)`, started `10³` m back, crosses the unit cylinder at
/// `10³ − 1.1507…` and `10³ + 0.7907…` (the exact roots of its `f64`
/// data, from 60-digit arithmetic). Read from the ray's datum, its
/// closest approach to the axis, each wall crossing is a point within
/// the band's zero of its true root; read from where the ray starts, the
/// residual loses `u·10⁶` against the radius's square. Read either way
/// the roots are off the true ones by their rounding, so the fixture
/// reads a root the rounding moves.
#[test]
fn a_far_rays_wall_crossings_lie_within_the_band_of_their_true_roots() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("a band");
    let body = cylinder(0.0, tol);
    let face = body.faces().next().map(|(f, _)| f).expect("a face");
    let big = 1e3;
    let q = Point3::new(0.3 - 0.6 * big, -0.8 * big, 0.5);
    let d = Vec3::new(0.6, 0.8, 0.0);
    let exact = [-1.150_772_887_960_942_6, 0.790_772_887_960_952_8];
    let crossings = topo::test_support::ray_counts(
        &body,
        face,
        &geom::Ray::new(q, geom::stated_direction(d)),
        band,
        (0, false),
    )
    .expect("the ray reads its crossings");
    let walls: Vec<_> = crossings.iter().filter(|c| c.2 != 0).collect();
    assert_eq!(walls.len(), 2, "two wall crossings: {crossings:?}");
    let mut off_any = false;
    for (&(from, to, _, _), truth) in walls.iter().zip(exact) {
        let (lo, hi) = (from - big, to - big);
        off_any |= (lo + hi) * 0.5 != truth;
        assert!(
            (lo - truth).abs() <= band.zero() && (hi - truth).abs() <= band.zero(),
            "the crossing [{lo}, {hi}] (less 10³) lies within the band of {truth}"
        );
    }
    assert!(off_any, "the roots read from 10³ m are off the true ones");
}

/// **A seam split at a grazing tilt refuses its vertex as the kernel's
/// limit, not the input's miss.** At the census's 8th and 15th azimuths,
/// `10⁻⁷` off tangency, through the seam vertex, the stored vertex is the
/// stored plane's origin to the bit. It lies `6.4576e-18` inside the
/// stored wall, so the stored plane and wall cross its ruling `6.4576e-11`
/// from it, inside the zero band. The minted section carrier is off each
/// surface by its rounding, which across the `10⁻⁷` dihedral reads
/// `2.2204e-9` at the vertex. That is the kernel's lever
/// (`chord_join::section_pin_refusal` reads `ρ / sin δ`), so the split
/// refuses `SectionUnresolved`, never `OnPlane`. At `0.5` rad off
/// tangency the lever is the carrier's own rounding, and the same seam
/// builds both sides.
#[test]
fn a_seam_split_at_a_grazing_tilt_refuses_its_vertex_as_the_kernels_limit() {
    use topo::JoinError;
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        test_utils::vacuity::stood_down(
            &format!("at ε {:e}", tol.eps()),
            "the grazing poses' lever sits past ε/K at 1e-9 alone",
        );
        return;
    }
    for i in [8, 15] {
        let phi = azimuth(i);
        let (c, s) = (phi.cos(), phi.sin());
        let cyl = cylinder(phi, tol);
        let at = |psi: f64| {
            let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
            split(
                &cyl,
                &topo::test_support::split_plane(Point3::new(c, s, 0.0), n, tol),
                tol,
            )
        };
        let got = at(1e-7);
        assert!(
            matches!(
                got,
                Err(SplitError::Join(JoinError::SectionUnresolved { .. }))
            ),
            "φ {phi} ψ 1e-7: the kernel's limit, not the input's: {:?}",
            got.err()
        );
        assert_eq!(read(phi, 0.5, 0.0, 1.0, tol), Read::Built, "φ {phi} ψ 0.5");
    }
}

/// **A shallow ray's plane crossing is read off the plane's offset.** A
/// brick 1.4 km across turned 0.2 rad about `x`, its top plane stored
/// through the origin, and a ray 5·10⁻⁴ m above it near the far corner,
/// leaving it at a rate of 10⁻⁴ per metre: the crossing lies where the
/// exact root of the stored data puts it, `5.000000025084732` (exact
/// rationals on the stored bits), to `10⁻¹²`. The start's offset is
/// read compensated (`geom::plane_offset`); read as a plain dot product
/// of `origin − q`, 750 m long, over the rate, the crossing is
/// `6.1·10⁻¹¹` off.
#[test]
fn a_shallow_rays_plane_crossing_is_read_off_the_planes_offset() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("a band");
    let raw = topo::test_support::brick::<f64>((-700.0, 700.0), (-700.0, 700.0), (-1.0, 0.0), tol);
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        0.2,
    );
    let body = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&turn, tol))
        .expect("a rigid motion carries the brick");
    let (face, frame) = body
        .faces()
        .find_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame })
                if frame.axis_unit().get().z.abs() > 0.9 && frame.origin().z > -0.5 =>
            {
                Some((f, *frame))
            }
            _ => None,
        })
        .expect("the brick's top face");
    let n = frame.axis_unit().get();
    let n = if n.z > 0.0 { n } else { -n };
    let q = turn.transform_point(Point3::new(690.0, 600.0, 0.0)) + n * 5e-4;
    let d = (Vec3::new(-1.0, 0.0, 0.0) - n * 1e-4).normalize();
    let crossings = topo::test_support::ray_counts(
        &body,
        face,
        &geom::Ray::new(q, geom::stated_direction(d)),
        band,
        (0, false),
    )
    .expect("the ray reads its crossings");
    let truth = 5.000_000_025_084_732;
    let near = crossings
        .iter()
        .map(|&(from, to, _, _)| (from + to) * 0.5)
        .min_by(|a, b| (a - truth).abs().total_cmp(&(b - truth).abs()))
        .expect("a crossing");
    assert!(
        (near - truth).abs() <= 1e-12,
        "the top plane's crossing {near} against the exact {truth}: {crossings:?}"
    );
}
