//! **A thin plug seated in a pipe's wall is read.** A prism on a thin
//! triangle stands through the pipe's wall, and the part of it inside the
//! pipe, the plug, is then met with the pipe again: its end is on the
//! wall, along edges of the plug, and the wall's island is closed along
//! their planes. The island is a few ε wide at the mean and its corner is
//! narrower still, and no movement within ε turns it over
//! (`topo`'s `loop_winding::wall`).
//!
//! The union and the difference of the two are not asked: the wall that
//! they keep has the thin ring in it, and no volume door computes one yet
//! (`work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};

/// The unit pipe along x, over `x ∈ [0, 4]`.
fn pipe(tol: Tol) -> AtRestBody<f64> {
    let circle = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let section = Profile::new(SketchPlane::yz(), vec![circle.into()])
        .validate(tol)
        .unwrap();
    let along = Extrusion::straight(4.0, ExtrudeSide::Along);
    finished("the pipe", extrude(&section, along, tol).unwrap().body, tol)
}

fn volume(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    (m.enclosure.volume, m.enclosure.volume_pad)
}

/// The plug and the pipe meet in the plug, whichever way the thin triangle
/// lies on the wall: 24ε across its base and 40ε long, along the wall,
/// round it and aslant. The meet passes every tier and has the plug's
/// volume, and the plug with the part of the bar outside the pipe has the
/// bar's. At an ε near the least, a body of 1e-21 m³ may refuse as one whose
/// volume is not told from none, and as nothing else.
///
/// Red where the wall's island is held against ε by its mean width, which
/// is 6 to 10ε here: `RingWindingUndecided`.
#[test]
fn a_thin_plug_met_with_its_pipe_is_the_plug() {
    let tol = Tol::witness();
    let e = tol.eps();
    let (w, l) = (24.0 * e, 40.0 * e);
    let (x, y) = (1.7, 0.1);
    let pipe = pipe(tol);
    let mut read = 0;
    for (lies, triangle) in [
        ("along the wall", [(x, y), (x + l, y), (x + l, y + w)]),
        ("round the wall", [(x, y), (x + w, y + l), (x, y + l)]),
        (
            "aslant",
            [
                (x, y),
                (x + 0.6 * l, y + 0.8 * l),
                (x + 0.6 * l - 0.8 * w, y + 0.8 * l + 0.6 * w),
            ],
        ),
    ] {
        let bar = topo::test_support::prism_z::<f64>(&triangle, 0.5, 1.5, tol).body;
        let bar = finished("the bar", bar, tol);
        let built = |what: &str, out: Result<BooleanResult<f64>, topo::BooleanError>| {
            let out = match out {
                Err(topo::BooleanError::ResultInvalid { findings })
                    if e < 1e-10
                        && matches!(
                            findings.as_slice(),
                            [topo::ValidationError::VolumeSignUnresolved { .. }]
                        ) =>
                {
                    return None;
                }
                out => out.unwrap_or_else(|e| panic!("{lies}, {what}: refused {e:?}")),
            };
            let BooleanResult::Body(out) = out else {
                panic!("{lies}, {what}: came back empty");
            };
            assert_eq!(
                topo::validate_geometric(&out.body, tol),
                Ok(()),
                "{lies}, {what}: tier 3"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
                Ok(()),
                "{lies}, {what}: tier 3′"
            );
            Some(out.body)
        };
        let plug = built("bar ∩ pipe", topo::intersect(&bar, &pipe, tol));
        let foot = built("bar ∖ pipe", topo::subtract(&bar, &pipe, tol));
        let (Some(plug), Some(foot)) = (plug, foot) else {
            continue;
        };
        let (v, pad) = volume(&plug, tol);
        let (outside, outside_pad) = volume(&foot, tol);
        let (whole, whole_pad) = volume(&bar, tol);
        assert!(
            (v + outside - whole).abs() <= pad + outside_pad + whole_pad + 1e-9 * whole,
            "{lies}: plug {v} and foot {outside} against the bar {whole}"
        );
        for (what, met) in [
            ("pipe ∩ plug", topo::intersect(&pipe, &plug, tol)),
            ("plug ∩ pipe", topo::intersect(&plug, &pipe, tol)),
        ] {
            let Some(met) = built(what, met) else {
                continue;
            };
            let (got, got_pad) = volume(&met, tol);
            read += 1;
            assert!(
                (got - v).abs() <= got_pad + pad + 1e-9 * v,
                "{lies}, {what}: {got} against the plug {v}"
            );
        }
    }
    assert!(read > 0, "no plug met its pipe");
}

/// **A small plug's volume is its closed form, however small its end on the
/// wall is beside the wall's distance from the pipe's axis**: the meet of a
/// prism on a triangle `24 × 40` with the pipe, at 10 µm, 1 µm and 1 ε to
/// the unit, against `∫ (√(1 − y²) − ½)` over the triangle, to the rounding
/// its corners are stored to. The end is a piece of the pipe cut aslant,
/// whose measure is a quadrature; its position is read about its own corner.
///
/// Red where the end's vector area is summed about the pipe's axis, 1.97
/// away: its rounding there, `1e-17`, is `1e-10` of the first volume, and
/// at the least ε ten thousand times the last, whose sign it turns.
#[test]
fn a_small_plugs_volume_keeps_its_digits() {
    let tol = Tol::witness();
    let pipe = pipe(tol);
    let (x, y) = (1.7, 0.1);
    for unit in [1e-5, 1e-6, tol.eps()] {
        let (x1, y1) = (x + 40.0 * unit, y + 24.0 * unit);
        let bar = topo::test_support::prism_z::<f64>(&[(x, y), (x1, y), (x1, y1)], 0.5, 1.5, tol);
        let bar = finished("the bar", bar.body, tol);
        let BooleanResult::Body(plug) = topo::intersect(&bar, &pipe, tol).unwrap() else {
            panic!("{unit:e}: the bar stands through the wall");
        };
        let (got, _) = volume(&plug.body, tol);
        // The wall's height over `y` by its Taylor series there, integrated
        // against the triangle's width.
        let (l, w) = (x1 - x, y1 - y);
        let z = (1.0 - y * y).sqrt();
        let want = l
            * w
            * ((z - 0.5) / 2.0
                - w * (y / z / 6.0 + w * (z.powi(-3) / 24.0 + w * y * z.powi(-5) / 40.0)));
        assert!(
            (got - want).abs() <= 4.0 * f64::EPSILON / w * want,
            "{unit:e} to the unit: {got:e} against {want:e}, off by {:e} of it",
            (got - want) / want
        );
    }
}
