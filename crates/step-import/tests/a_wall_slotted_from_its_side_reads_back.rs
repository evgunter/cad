//! **A round wall with a wide slot open at its side reads back**, on a
//! cylinder and a cone, from outside and from inside a bore.
//!
//! The wall's two ends are cut obliquely, so the only circles in its outer
//! loop are the slot's floor and ceiling. The wall lies below the one and
//! above the other, so they run against the way a wall's lower and upper
//! rim do, and say nothing of which way the face is wound. The same file
//! with the wall stated inside out is refused.
//!
//! Beside it, a cone tip whose base is cut in a step, whose two rims run
//! the same way round, and a whole frustum with slanted ends, whose wall
//! holds the apex where it is stated inside out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, UnitVec3, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::splitting::{SplitPart, SplitPlane, split};
use topo::{AtRestBody, Body, BooleanResult};

use crate::common::{arena_census, at_rest};

fn tol() -> Tol {
    Tol::witness()
}

/// The polygon turned about `y` through `turn`, starting at azimuth `from`.
fn turned(poly: &[(f64, f64)], from: f64, turn: Revolution<f64>) -> AtRestBody<f64> {
    let verts = poly
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let body = at_rest(&ts::revolved_about_y(verts, turn, tol()));
    let by = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), from);
    at_rest(&topo::transform_rigid(&body, &geom_core::test_support::rigid(&by, tol())).unwrap())
}

/// `body` with its ends cut by planes leaning off the axis, through
/// `y = 0.4` and `y = 2.6` on it.
fn cut_obliquely(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let leaning = |body: &AtRestBody<f64>, y: f64, lean: f64, above: bool| {
        let band = Band::linear(tol()).unwrap();
        let normal = Vec3::new(lean.sin(), lean.cos(), 0.0);
        let plane = SplitPlane {
            origin: Point3::new(0.0, y, 0.0),
            normal: UnitVec3::new(normal, topo::PoseQueryRead::UnitNorm, band).unwrap(),
        };
        let halves = split(body, &plane, tol()).unwrap();
        match if above { halves.above } else { halves.below } {
            SplitPart::Body(half) => at_rest(&half),
            other => panic!("material on both sides: {other:?}"),
        }
    };
    leaning(&leaning(body, 0.4, 0.2, true), 2.6, -0.15, false)
}

/// `body`'s volume and the pad it is known within.
fn measured(body: &Body<f64>) -> (f64, f64) {
    let read = topo::test_support::pinned_volume("the measured body", &at_rest(body), tol());
    (read.volume, read.volume_pad)
}

/// `text` with the flag that ends each of its `keyword` entities that
/// `picked` takes turned over.
fn flags_turned(text: &str, keyword: &str, picked: impl Fn(&str) -> bool) -> String {
    let mut turned = 0;
    let out = text
        .split_inclusive('\n')
        .map(|line| {
            if !line.contains(keyword) || !picked(line) {
                return line.to_owned();
            }
            turned += 1;
            match line.trim_end().strip_suffix(".T.);") {
                Some(head) => format!("{head}.F.);\n"),
                None => format!("{}.T.);\n", line.trim_end().strip_suffix(".F.);").unwrap()),
            }
        })
        .collect();
    assert!(turned > 0, "a {keyword} to turn over");
    out
}

/// The text once for each of its faces on a `surface`, that face alone
/// stated the other way out.
fn one_wall_inverted(text: &str, surface: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(surface))
        .map(|l| {
            let on = format!(" {},", l.split_once(' ').unwrap().0);
            flags_turned(text, "ADVANCED_FACE(", |l| l.contains(&on))
        })
        .collect()
}

fn read(text: &str) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions::default(), tol())
}

/// `native`'s file, once it has come back with its counts and its volume.
fn comes_back(what: &str, native: &Body<f64>) -> String {
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&at_rest(native), &options, tol()).unwrap();
    let body = match read(&text) {
        Ok(StepImport::Solid { body, .. }) => body.into_body(),
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    };
    assert_eq!(arena_census(&body), arena_census(native), "{what}: census");
    let ((got, pad), (want, native_pad)) = (measured(&body), measured(native));
    assert!(
        (got - want).abs() <= pad + native_pad + 1e-9 * want,
        "{what}: volume {got} ± {pad} against the native {want} ± {native_pad}"
    );
    text
}

#[test]
fn a_wall_slotted_from_its_side_reads_back() {
    const TURN: f64 = 5.0;
    let rod = [(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (0.0, 3.0)];
    let ring = [(0.6, 0.0), (1.0, 0.0), (1.0, 3.0), (0.6, 3.0)];
    let frustum = [(0.0, 0.0), (1.3, 0.0), (0.7, 3.0), (0.0, 3.0)];
    let (cylinder, cone) = ("CYLINDRICAL_SURFACE(", "CONICAL_SURFACE(");
    for (what, outline, surface, (x0, x1), from) in [
        ("a rod", &rod[..], cylinder, (0.8, 1.5), -0.3),
        ("a rod, from its far side", &rod, cylinder, (0.8, 1.5), 2.5),
        (
            "a ring, through both walls",
            &ring,
            cylinder,
            (0.3, 1.5),
            -0.3,
        ),
        ("a ring, in its bore", &ring, cylinder, (0.3, 0.8), 2.5),
        ("a frustum", &frustum, cone, (0.5, 1.8), -0.3),
        (
            "a frustum, from its far side",
            &frustum,
            cone,
            (0.5, 1.8),
            2.5,
        ),
    ] {
        let whole = cut_obliquely(&turned(outline, 0.0, Revolution::Partial(TURN)));
        let slot = turned(
            &[(x0, 1.2), (x1, 1.2), (x1, 1.8), (x0, 1.8)],
            from,
            Revolution::Partial(2.8),
        );
        let native = match topo::subtract(&whole, &slot, tol()).unwrap() {
            BooleanResult::Body(r) => (*r.body).clone(),
            other => panic!("{what}: a slot leaves a body: {other:?}"),
        };
        let text = comes_back(what, &native);

        // A slotted cylinder wall is refused by the at-rest gate. A cone's
        // holds its apex then, and it and the slot's own round side, a
        // rectangle, are refused before a body is built.
        let (gate, early) = ("a curved face is inside-out", "ORIENTATION-INVERTED");
        let refusals: Vec<String> = one_wall_inverted(&text, surface)
            .iter()
            .map(|t| read(t).expect_err("a wall stated inside out").render())
            .collect();
        assert!(
            (surface == cone || refusals.iter().any(|r| r.contains(gate)))
                && !refusals.is_empty()
                && refusals
                    .iter()
                    .all(|r| r.contains(gate) || r.contains(early)),
            "{what}: {refusals:#?}"
        );
        let turned_out = flags_turned(&text, "ADVANCED_FACE(", |_| true);
        let turned_out = flags_turned(&turned_out, "FACE_OUTER_BOUND(", |_| true);
        assert!(
            read(&turned_out).is_err(),
            "{what}: the whole solid inside out"
        );
    }
}

/// The step's two rims stand at different levels and run the same way
/// round, so neither is the wall's lower rim nor its upper one: the wall
/// is above both where the tip points up its axis, and below both where
/// it points down. A side of the step runs along the tip's seam, which
/// else would end inside one of the rims and make it two.
#[test]
fn a_cone_tip_with_a_stepped_base_reads_back() {
    for (what, tip, (low, high)) in [
        (
            "a stepped tip, up",
            [(0.0, 0.0), (1.0, 0.0), (0.0, 3.0)],
            (-0.5, 0.5),
        ),
        (
            "a stepped tip, down",
            [(0.0, 0.0), (1.0, 3.0), (0.0, 3.0)],
            (2.5, 3.5),
        ),
    ] {
        let tip = turned(&tip, 0.0, Revolution::Full);
        let slab = [(0.0, low), (2.0, low), (2.0, high), (0.0, high)];
        let step = turned(&slab, 0.0, Revolution::Partial(2.8));
        let native = match topo::subtract(&tip, &step, tol()).unwrap() {
            BooleanResult::Body(r) => (*r.body).clone(),
            other => panic!("{what}: a step leaves a body: {other:?}"),
        };
        let text = comes_back(what, &native);
        let inverted = one_wall_inverted(&text, "CONICAL_SURFACE(");
        assert!(!inverted.is_empty(), "{what}: a cone wall to turn over");
        for text in inverted {
            let e = read(&text).expect_err("a wall stated inside out").render();
            assert!(
                e.contains("a curved face is inside-out") || e.contains("ORIENTATION-INVERTED"),
                "{what}: {e}"
            );
        }
    }
}

/// Stated inside out, the wall is all of the cone but itself, its apex
/// with it, and is refused as inverted and not for the wrap edge that a
/// face holding its apex owes.
#[test]
fn a_whole_frustum_with_slanted_ends_stated_inside_out_says_so() {
    let frustum = [(0.0, 0.0), (1.3, 0.0), (0.7, 3.0), (0.0, 3.0)];
    let native = cut_obliquely(&turned(&frustum, 0.0, Revolution::Full));
    let text = comes_back("a frustum with slanted ends", &native);
    let inverted = one_wall_inverted(&text, "CONICAL_SURFACE(");
    assert!(!inverted.is_empty(), "a cone wall to turn over");
    for text in inverted {
        let e = read(&text).expect_err("a wall stated inside out");
        assert!(
            e.render().contains("ORIENTATION-INVERTED cone wall face"),
            "{}",
            e.render()
        );
    }
}
