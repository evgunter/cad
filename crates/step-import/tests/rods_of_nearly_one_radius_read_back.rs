//! **Crossing rods of nearly one radius read back.** Their walls cross at
//! a small angle where the two pieces of the section pass nearest each
//! other, so a curve within ε of both walls may stand many ε from another
//! that is. The printed curve is then read as the edge itself: near both
//! walls, and the one piece in its tube.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::at_rest;

use geom::Curve3;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn eps() -> f64 {
    tol().get().eps
}

/// The wide rod's radius.
const WIDE: f64 = 0.5;

/// A rod about `y`, 3 m long, of radius `r`, its seam at `z` = 0.
fn rod(r: f64) -> AtRestBody<f64> {
    let outline = [(0.0, -1.5), (r, -1.5), (r, 1.5), (0.0, 1.5)];
    let corners = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}

/// A rod of radius [`WIDE`] about `y` united with one of radius `r` about
/// `x`, their axes crossing, the narrow one's seam turned `seam` degrees
/// about its axis.
fn crossed((r, seam): (f64, f64)) -> Body<f64> {
    let turned = |rod: &AtRestBody<f64>, axis, angle: f64| {
        let turn = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
        let turn = geom_core::test_support::rigid(&turn, tol());
        at_rest(&topo::transform_rigid(rod, &turn).unwrap())
    };
    let narrow = turned(&rod(r), Vec3::new(0.0, 1.0, 0.0), seam.to_radians());
    let quarter = core::f64::consts::FRAC_PI_2;
    let across = turned(&narrow, Vec3::new(0.0, 0.0, 1.0), quarter);
    match topo::union(&rod(WIDE), &across, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("two rods unite to a body: {other:?}"),
    }
}

fn exported(b: &Body<f64>) -> String {
    step_export::step_string(&at_rest(b), &step_export::StepOptions::default(), tol()).unwrap()
}

/// `text`'s body, and how far each edge built off its printed curve was
/// reported to move.
fn read(text: &str) -> Result<(Body<f64>, Vec<f64>), String> {
    match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid {
            body,
            normalizations,
            ..
        }) => {
            let moved = |n: &step_import::StructureNormalization| match n.kind {
                NormalizationKind::CarrierBuilt { moved_by } => Some(moved_by),
                _ => None,
            };
            Ok((
                body.into_body(),
                normalizations.iter().filter_map(moved).collect(),
            ))
        }
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    }
}

/// `b`'s volume and the pad it is known within.
fn measured(b: &Body<f64>) -> (f64, f64) {
    let read = topo::test_support::pinned_volume("the rods", &at_rest(b), tol());
    (read.volume, read.volume_pad)
}

/// The marched edges of `b`.
fn marched(b: &Body<f64>) -> Vec<(Curve3<f64>, (f64, f64))> {
    let curves = b
        .edges()
        .filter_map(|(_, e)| match b.get_curve_geom(e.curve) {
            Some(topo::CurveGeom::Certified(c)) if matches!(c.carrier(), Curve3::Nurbs(_)) => {
                Some((c.carrier().clone(), c.params()))
            }
            _ => None,
        });
    curves.collect()
}

/// The farthest a sampled point of `from`'s curves stands from the nearest
/// of `to`'s.
fn apart(from: &Body<f64>, to: &Body<f64>) -> f64 {
    let at = |(lo, hi): (f64, f64), k: usize| lo + (hi - lo) * k as f64 / 600.0;
    let to = marched(to).into_iter().map(|(c, span)| {
        let row: Vec<_> = (0..=600).map(|k| c.eval(at(span, k))).collect();
        (c, span, row)
    });
    let to: Vec<_> = to.collect();
    let nearest = |p: Point3<f64>| {
        to.iter()
            .map(|(c, span, row)| {
                let at = |k: usize| at(*span, k);
                let gap = |t: f64| c.eval(t).distance(p);
                let row: Vec<f64> = row.iter().map(|q| q.distance(p)).collect();
                let foot = |k: usize| {
                    let (mut a, mut b) = (at(k.saturating_sub(1)), at((k + 1).min(600)));
                    for _ in 0..80 {
                        let third = (b - a) / 3.0;
                        if gap(a + third) < gap(b - third) {
                            b -= third;
                        } else {
                            a += third;
                        }
                    }
                    gap(0.5 * (a + b))
                };
                // Two stretches may pass near one point.
                let least = |&k: &usize| {
                    row[k] <= row[k.saturating_sub(1)] && row[k] <= row[(k + 1).min(600)]
                };
                (0..=600)
                    .filter(least)
                    .filter(|&k| row[k] < 0.1)
                    .map(foot)
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(f64::INFINITY, f64::min)
    };
    // The two pieces pass nearest by the axes' crossing, where the walls cross
    // at the least angle over a stretch far shorter than the edge: a sample
    // there stands at a fixed ratio of the last one's distance.
    let samples = marched(from).into_iter().flat_map(|(c, (lo, hi))| {
        let at = |x: f64| c.eval(lo + (hi - lo) * x);
        let clear = |k: i32| {
            let p = at(f64::from(k.clamp(0, 600)) / 600.0);
            p.x.hypot(p.y)
        };
        let least = (0..=600).filter(|&k| clear(k) <= clear(k - 1) && clear(k) <= clear(k + 1));
        let near = least.flat_map(|k| {
            (0..=400).flat_map(move |j| {
                let off = 0.25 * 0.97_f64.powi(j);
                [-off, off].map(|off| (f64::from(k) / 600.0 + off).clamp(0.0, 1.0))
            })
        });
        near.map(at).collect::<Vec<_>>()
    });
    samples.map(nearest).fold(0.0, f64::max)
}

/// The narrow rods whose printed curves stand past the band from the built
/// ones at the run's ε: each one's radius, and its seam's turn in degrees.
fn rods() -> &'static [(f64, f64)] {
    if eps() > 1e-7 {
        &[(0.499, 0.0), (0.4999, 45.0)]
    } else if eps() > 1e-10 {
        &[(0.4999, 45.0)]
    } else {
        &[]
    }
}

/// Whether the run's ε is one [`rods`] was measured at.
fn stands_down() -> bool {
    let down = rods().is_empty();
    if down {
        test_utils::vacuity::stood_down("rods of nearly one radius", "their union at a fine ε");
    }
    down
}

/// **The printed curves of rods of nearly one radius are read as their
/// edges**, and the import reports how far each was moved. Red if a curve is
/// asked only to stand within the band of the one the kernel marches: these
/// stand from 2 to 10 of it off.
/// Pinned red since SECT's PR 11224: `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
#[test]
fn rods_of_nearly_one_radius_read_back() {
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6, geom_core::tolerance::DEFAULT_EPS],
        "rods_of_nearly_one_radius_read_back",
        &["past the band, at"],
        rods_of_nearly_one_radius_read_back_row,
    );
}

fn rods_of_nearly_one_radius_read_back_row() {
    if stands_down() {
        return;
    }
    for &rod in rods() {
        let (r, _) = rod;
        let native = crossed(rod);
        let (back, moved) =
            read(&exported(&native)).unwrap_or_else(|e| panic!("a rod of radius {r}: {e}"));
        assert_eq!(native.edges().count(), back.edges().count(), "{r}");
        assert_eq!(native.vertices().count(), back.vertices().count(), "{r}");
        let ((out, out_pad), (home, home_pad)) = (measured(&native), measured(&back));
        assert!(
            (home - out).abs() <= out_pad + home_pad,
            "{r}: {home} ± {home_pad} is {out} ± {out_pad}"
        );
        let moved = moved.into_iter().fold(0.0, f64::max);
        let stands = apart(&native, &back).max(apart(&back, &native));
        assert!(stands > 2.0 * eps(), "{r}: past the band, at {stands:e} m");
        assert!(
            stands <= moved && moved <= 1.25 * stands,
            "{r}: moved {stands:e} m, and reported {moved:e}"
        );
    }
}

/// The control points of `text`'s spline curves whose place `off` moves,
/// each moved by it.
fn moved_controls(text: &str, off: impl Fn(Point3<f64>) -> Vec3<f64>) -> String {
    let nets: std::collections::BTreeSet<&str> = text
        .lines()
        .filter(|l| l.contains("B_SPLINE_CURVE_WITH_KNOTS"))
        .flat_map(|l| {
            let from = l.find("(#").unwrap() + 1;
            let to = from + l[from..].find(')').unwrap();
            l[from..to].split(',').map(str::trim)
        })
        .collect();
    let point = |l: &str| -> Option<String> {
        let (id, _) = l.split_once(" = CARTESIAN_POINT")?;
        if !nets.contains(id) {
            return None;
        }
        let (from, to) = (l.rfind('(')? + 1, l.find(')')?);
        let at: Vec<f64> = l[from..to]
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect();
        let at = Point3::new(at[0], at[1], at[2]);
        let at = at + off(at);
        Some(format!(
            "{}{:?}, {:?}, {:?}{}",
            &l[..from],
            at.x,
            at.y,
            at.z,
            &l[to..]
        ))
    };
    let lines = text
        .lines()
        .map(|l| point(l).unwrap_or_else(|| l.to_owned()));
    lines.collect::<Vec<_>>().join("\n")
}

/// **A printed curve off its walls is no edge of them**, though it runs
/// inside the tube of the piece that it is beside: pushed 30 ε out of both
/// walls where the two pieces pass nearest each other. Red if the tube is
/// taken without the walls.
#[test]
fn a_printed_curve_off_its_walls_refuses() {
    if stands_down() {
        return;
    }
    let text = exported(&crossed(rods()[0]));
    assert!(read(&text).is_ok(), "the file as printed reads back");
    let pushed = moved_controls(&text, |p| {
        let near = p.x.hypot(p.y) < 0.1;
        Vec3::new(
            0.0,
            0.0,
            if near {
                30.0 * eps() * p.z.signum()
            } else {
                0.0
            },
        )
    });
    assert_ne!(text, pushed, "some control point stands there");
    let refused = read(&pushed).map(|_| ()).unwrap_err();
    assert!(refused.contains("EdgeOnDescription"), "{refused}");
}

/// Two rods crossing, the [`WIDE`] one about `y` and one of radius `r` at
/// `degrees` to it, each way they are cut or joined.
fn of_each_operation(r: f64, degrees: f64) -> Vec<(&'static str, AtRestBody<f64>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        degrees.to_radians(),
    );
    let turn = geom_core::test_support::rigid(&turn, tol());
    let across = at_rest(&topo::transform_rigid(&rod(r), &turn).unwrap());
    let wide = rod(WIDE);
    [
        ("their union", topo::union(&wide, &across, tol())),
        (
            "the wide less the other",
            topo::subtract(&wide, &across, tol()),
        ),
        (
            "the other less the wide",
            topo::subtract(&across, &wide, tol()),
        ),
        ("what they share", topo::intersect(&wide, &across, tol())),
    ]
    .into_iter()
    .map(|(what, made)| match made.unwrap() {
        BooleanResult::Body(made) => (what, made.body),
        other => panic!("{what}: a body, not {other:?}"),
    })
    .collect()
}

/// `native` back from its own export, as many cells as it went out with, and
/// how many findings the import has of it.
fn comes_back(what: &str, native: &AtRestBody<f64>) -> usize {
    let text = exported(native);
    let (body, findings) = match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, findings, .. }) => (body, findings),
        Ok(other) => panic!("{what}: one body, not {other:?}"),
        Err(e) => panic!("{what}: {}", e.render()),
    };
    let cells = |b: &Body<f64>| {
        [
            b.solids().count(),
            b.faces().count(),
            b.edges().count(),
            b.vertices().count(),
        ]
    };
    assert_eq!(cells(&body), cells(native), "{what}");
    for finding in &findings {
        let (a, b) = topo::census_finding_solids(&body, finding).unwrap();
        assert_ne!(a, b, "{what}: {finding:?}");
    }
    findings.len()
}

/// **Every result of two rods of nearly one radius comes back**, as the
/// cells it went out with.
#[test]
fn every_result_of_rods_of_nearly_one_radius_comes_back() {
    for r in [0.499, 0.4999] {
        for (what, native) in of_each_operation(r, 90.0) {
            let what = format!("{what}, r {r}");
            assert_eq!(comes_back(&what, &native), 0, "{what}: nothing found");
        }
    }
}

/// **A rod cut by a rod of its own radius comes back as its two pieces.** They
/// touch at two points, which the file cannot say, so the import reports what
/// it finds between the two and refuses nothing. The union and what the two
/// share are one piece each, with nothing to report.
#[test]
fn a_rod_cut_by_a_rod_of_its_own_radius_comes_back() {
    for degrees in [90.0, 45.0] {
        for (what, native) in of_each_operation(WIDE, degrees) {
            let what = format!("{what}, at {degrees}");
            let found = comes_back(&what, &native);
            let pieces = if what.contains("less") { 2 } else { 1 };
            assert_eq!(native.solids().count(), pieces, "{what}");
            assert_eq!(found > 0, pieces == 2, "{what}: {found} found");
        }
    }
}
