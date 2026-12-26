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

/// A rod about `y`, 3 m long, of radius `r`.
fn rod(r: f64) -> AtRestBody<f64> {
    let outline = [(0.0, -1.5), (r, -1.5), (r, 1.5), (0.0, 1.5)];
    let corners = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}

/// A rod of radius [`WIDE`] about `y` united with one of radius `r` about
/// `x`, their axes crossing.
fn crossed(r: f64) -> Body<f64> {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        core::f64::consts::FRAC_PI_2,
    );
    let turn = geom_core::test_support::rigid(&turn, tol());
    let across = at_rest(&topo::transform_rigid(&rod(r), &turn).unwrap());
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
    let to = marched(to);
    let nearest = |p: Point3<f64>| {
        to.iter()
            .map(|(c, (lo, hi))| {
                let at = |k: usize| lo + (hi - lo) * k as f64 / 600.0;
                let gap = |t: f64| c.eval(t).distance(p);
                let k = (0..=600)
                    .min_by(|&i, &j| gap(at(i)).total_cmp(&gap(at(j))))
                    .unwrap();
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
            })
            .fold(f64::INFINITY, f64::min)
    };
    // The two pieces pass nearest at the middle of a half of a loop, where
    // the walls cross at the least angle over a stretch far shorter than the
    // edge: a sample there stands at a fixed ratio of the last one's distance.
    let samples = marched(from).into_iter().flat_map(|(c, (lo, hi))| {
        let at = [0.25, 0.5, 0.75].map(|middle| {
            (0..=120).flat_map(move |k| {
                let off = 0.25 * 0.9_f64.powi(k);
                [middle - off, middle + off]
            })
        });
        at.into_iter()
            .flatten()
            .map(move |x| c.eval(lo + (hi - lo) * x))
            .collect::<Vec<_>>()
    });
    samples.map(nearest).fold(0.0, f64::max)
}

/// The rods whose printed curves stand past the band from the built ones
/// at the run's ε.
fn radii() -> &'static [f64] {
    if eps() > 1e-7 {
        &[0.499]
    } else if eps() > 1e-10 {
        &[0.4999, 0.4999999]
    } else {
        &[]
    }
}

/// Whether the run's ε is one [`radii`] was measured at.
fn stands_down() -> bool {
    let down = radii().is_empty();
    if down {
        test_utils::vacuity::stood_down("rods of nearly one radius", "their union at a fine ε");
    }
    down
}

/// **The printed curves of rods of nearly one radius are read as their
/// edges**, and the import reports how far each was moved. Red if a curve is
/// asked only to stand within the band of the one the kernel marches: these
/// stand from 5 to 300 of it off.
#[test]
fn rods_of_nearly_one_radius_read_back() {
    if stands_down() {
        return;
    }
    for &r in radii() {
        let native = crossed(r);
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
    let text = exported(&crossed(radii()[0]));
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
