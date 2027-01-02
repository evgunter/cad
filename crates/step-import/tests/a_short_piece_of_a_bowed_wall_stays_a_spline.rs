//! **An edge whose section bows by less than a coarse file's uncertainty
//! keeps its spline.** The kernel builds the section to the run's ε however
//! coarse the file, and holds the edge to its wall there, so a line stands in
//! for the section only where the two are one at the run's ε. The files are
//! our own, of a slot through a corner of a bowed wall, with the uncertainty
//! they state raised to 1e-5 m: the slot's end on the wall is 3 mm long and
//! bows by some 1e-6 m.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::common::{arena_census, at_rest};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, test_support::rigid};
use profile::{SketchPlane, test_support::bulge_loop};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanResult};

/// A square of side 2 lofted through three places 1 apart, the middle one
/// moved by 0.5: two of its walls bow with a curvature of 1 at the middle.
fn bowed_prism() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let square = || {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0));
        vec![bulge_loop(corners.into())]
    };
    let places = [(0.0, 0.0), (0.5, 1.0), (0.0, 2.0)];
    let places = places.map(|(x, z)| SketchPlane::xy_at(Point3::new(x, 0.0, z)));
    let sections = [square(), square(), square()];
    let loft = sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol);
    at_rest(&loft.unwrap().body.into_body())
}

/// `body` written, with the uncertainty the file states raised to `coarse`
/// where one is given.
fn written(body: &AtRestBody<f64>, coarse: Option<&str>) -> String {
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(body, &options, Tol::witness()).unwrap();
    let Some(coarse) = coarse else { return text };
    let (before, stated) = text.split_once("LENGTH_MEASURE(").unwrap();
    let (_, after) = stated.split_once(')').unwrap();
    format!("{before}LENGTH_MEASURE({coarse}){after}")
}

fn read(what: &str, text: &str) -> AtRestBody<f64> {
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    }
}

/// The Boolean's file states each edge on its section whole, and the file of
/// the body read back states each on a spline of its own; both come back.
#[test]
fn a_slot_in_a_bowed_wall_reads_back_from_a_coarse_file() {
    let tol = Tol::witness();
    // Turned off the wall's own rows, so that its end is a section cut near
    // the edge and no row of the wall, which would run the wall's height.
    let slot = ts::brick((0.0, 3.0), (-2.0, -0.5), (0.8, 0.803), tol);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.2);
    let slot = topo::transform_rigid(&at_rest(&slot), &rigid(&turn, tol)).unwrap();
    let made = topo::subtract(&bowed_prism(), &at_rest(&slot), tol).unwrap();
    let BooleanResult::Body(made) = made else {
        panic!("a slot in a corner leaves one body")
    };
    let native = at_rest(&made.body);
    let whole = read("on whole sections", &written(&native, Some("1.E-05")));
    let cut = read("as stated", &written(&native, None));
    let own = read("on its own splines", &written(&cut, Some("1.E-05")));
    for (what, back) in [("whole", whole), ("own", own)] {
        assert_eq!(arena_census(&back), arena_census(&native), "{what}");
    }
}
